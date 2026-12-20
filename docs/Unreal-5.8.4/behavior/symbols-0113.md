# Записи 112001–113000

[По модулям](README.md) · [Предыдущий том](symbols-0112.md) · [Следующий том](symbols-0114.md)

<a id="sym-112001"></a>

## Chaos::FClothingSimulationCollider::FLODData::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 69 · function

```
void Chaos::FClothingSimulationCollider::FLODData::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,const FClothCollisionData & InClothCollisionData,const FClothCollisionDataExtended & InClothCollisionDataExtended,const FReal InComponentScale,const TArray<int32> & UsedBoneIndices,const TArray<int32> & UsedSubBoneIndices)
```

Границы Ctags · строки 69–421

```
78 Вызывает check(Solver)
79 Вызывает check(Cloth)
82 Записывает в ClothCollisionData значение InClothCollisionData
85 Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
86 Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
87 Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
88 Объявляет — const FReal InScale = InComponentScale * LocalSpaceScaleInv;
91 Объявляет — int32 NumSpheres = ClothCollisionData.Spheres.Num();
92 Объявляет — TBitArray<TInlineAllocator<8>> CapsuleEnds(false, NumSpheres);
94 Объявляет — const int32 NumCapsules = ClothCollisionData.SphereConnections.Num();
95 Цикл — for (int32 Index = 0; Index < NumCapsules; ++Index)
97   Объявляет — const FClothCollisionPrim_SphereConnection& Connection = ClothCollisionData.SphereConnections[Index];
98   Перебор — for (int32 SphereIndex : Connection.SphereIndices)
100     Объявляет — FBitReference IsCapsuleEnd = CapsuleEnds[SphereIndex];
101     Если (!IsCapsuleEnd)
103       Записывает в IsCapsuleEnd значение true
104       Операция — --NumSpheres
109 Объявляет — const int32 NumConvexes = ClothCollisionData.Convexes.Num();
110 Объявляет — const int32 NumBoxes = ClothCollisionData.Boxes.Num();
111 Объявляет — const int32 NumExtrudedCapsules = ClothCollisionData.ExtrudedTaperedCapsules.Num();
112 Объявляет — const int32 NumLevelSets = InClothCollisionDataExtended.LevelSets.Num();
113 Объявляет — const int32 NumSkinnedLevelSets = InClothCollisionDataExtended.SkinnedLevelSets.Num();
114 Объявляет — const int32 NumMLLevelSets = InClothCollisionDataExtended.MLLevelSets.Num();
115 Объявляет — const int32 NumSkinnedTriangleMeshes = InClothCollisionDataExtended.SkinnedTriangleMeshes.Num();
117 Объявляет — const bool bSupportsComplexColliders = !Solver->IsLegacySolver();
118 Объявляет — const int32 NumSimpleColliders = NumSpheres + NumCapsules + NumConvexes + NumBoxes + NumExtrudedCapsules + NumLevelSets;
119 Объявляет — const int32 NumComplexColliders = NumSkinnedLevelSets + NumMLLevelSets + NumSkinnedTriangleMeshes;
121 Записывает в NumGeometries значение NumSimpleColliders + (bSupportsComplexColliders ? NumComplexColliders : 0)
124 Объявляет — const uint32 GroupId = Cloth ? Cloth->GetGroupId() : INDEX_NONE;
128 Объявляет — int32* const CollisionRangeIdPtr = CollisionRangeIds.Find(FSolverClothPair(Solver, Cloth));
129 Объявляет — const bool bIsNewCollider = !CollisionRangeIdPtr;
130 Объявляет — int32& CollisionRangeId = bIsNewCollider ? CollisionRangeIds.Add(FSolverClothPair(Solver, Cloth)) : *CollisionRangeIdPtr;
131 Записывает в CollisionRangeId значение Solver->AddCollisionParticles(NumGeometries, GroupId, bIsNewCollider ? INDEX_NONE : CollisionRangeId)
134 Если (NumGeometries == 0)
136   Завершает вызов без значения
139 Объявляет — TArrayView<int32> BoneIndices = Solver->GetCollisionBoneIndicesView(CollisionRangeId);
140 Объявляет — TArrayView<Softs::FSolverRigidTransform3> BaseTransforms = Solver->GetCollisionBaseTransformsView(CollisionRangeId);
143 Объявляет — const int32 CapsuleIndexOffset = 0;
144 Если (NumCapsules)
146   Цикл — for (int32 Index = CapsuleIndexOffset; Index < CapsuleIndexOffset + NumCapsules; ++Index)
148     Объявляет — const FClothCollisionPrim_SphereConnection& Connection = ClothCollisionData.SphereConnections[Index];
150     Объявляет — const int32 SphereIndex0 = Connection.SphereIndices[0];
151     Объявляет — const int32 SphereIndex1 = Connection.SphereIndices[1];
152     Вызывает checkSlow(SphereIndex0 != SphereIndex1)
153     Объявляет — const FClothCollisionPrim_Sphere& Sphere0 = ClothCollisionData.Spheres[SphereIndex0];
154     Объявляет — const FClothCollisionPrim_Sphere& Sphere1 = ClothCollisionData.Spheres[SphereIndex1];
156     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, Sphere0.BoneIndex)
157     Вызывает checkSlow(Sphere0.BoneIndex == Sphere1.BoneIndex)
158     Вызывает UE_CLOGF(Sphere0.BoneIndex != Sphere1.BoneIndex, LogChaosCloth, Warning, "Found a legacy cloth asset with a collision capsule spanning across two bones. This is not supported with the current system.")
160     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision capsule on bone index %d.", BoneIndices[Index])
162     Объявляет — const FVec3 X0 = Sphere0.LocalPosition * InScale;
163     Объявляет — const FVec3 X1 = Sphere1.LocalPosition * InScale;
164     Объявляет — const FVec3 Center = (X0 + X1) * 0.5f;
165     Объявляет — const FVec3 Axis = (X1 - X0) * 0.5f;
166     Объявляет — const FVec3 P0 = Center - Axis;
167     Объявляет — const FVec3 P1 = Center + Axis;
169     Объявляет — const FReal Radius0 = Sphere0.Radius * InScale;
170     Объявляет — const FReal Radius1 = Sphere1.Radius * InScale;
171     Объявляет — FReal MinRadius, MaxRadius;
172     Если (Radius0 <= Radius1)
172       Записывает в MinRadius значение Radius0
172       Записывает в MaxRadius значение Radius1
173     Иначе
173       Записывает в MinRadius значение Radius1
173       Записывает в MaxRadius значение Radius0
175     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
177     Если (Axis.SizeSquared() < SMALL_NUMBER && Connection.OneSidedPlaneNormal.IsNearlyZero())
180       Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FSphere>(Center, MaxRadius))
183     Иначе
183       Если (MaxRadius - MinRadius < KINDA_SMALL_NUMBER && Connection.OneSidedPlaneNormal.IsNearlyZero())
186         Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FCapsule>(P0, P1, MaxRadius))
189       Иначе
191         Если (ClothingSimulationColliderConsoleVariables::CVarUseOptimizedTaperedCapsule.GetValueOnAnyThread())
193           Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FTaperedCapsule>(P0, P1, Radius0, Radius1, Connection.OneSidedPlaneNormal))
196         Иначе
199           Объявляет — TArray<FImplicitObjectPtr> Objects;
200           Вызывает Objects.Reserve(3)
201           Вызывает Objects.Add(MakeImplicitObjectPtr<FTaperedCylinder>(P0, P1, Radius0, Radius1))
202           Вызывает Objects.Add(MakeImplicitObjectPtr<FSphere>(P0, Radius0))
203           Вызывает Objects.Add(MakeImplicitObjectPtr<FSphere>(P1, Radius1))
204           Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FImplicitObjectUnion>(MoveTemp(Objects)))
211 Объявляет — const int32 SphereIndexOffset = CapsuleIndexOffset + NumCapsules;
212 Если (NumSpheres != 0)
214   Цикл — for (int32 Index = SphereIndexOffset, SphereIndex = 0; SphereIndex < ClothCollisionData.Spheres.Num(); ++SphereIndex)
217     Если (CapsuleEnds[SphereIndex])
220       Переходит к следующей итерации — continue;
223     Объявляет — const FClothCollisionPrim_Sphere& Sphere = ClothCollisionData.Spheres[SphereIndex];
225     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, Sphere.BoneIndex)
226     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision sphere on bone index %d.", BoneIndices[Index])
228     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
230     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FSphere>( Sphere.LocalPosition * InScale, Sphere.Radius * InScale))
235     Операция — ++Index
240 Объявляет — const int32 ConvexIndexOffset = SphereIndexOffset + NumSpheres;
241 Если (NumConvexes != 0)
243   Цикл — for (int32 Index = ConvexIndexOffset, ConvexIndex = 0; ConvexIndex < NumConvexes; ++Index, ++ConvexIndex)
245     Объявляет — const FClothCollisionPrim_Convex& Convex = ClothCollisionData.Convexes[ConvexIndex];
247     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3(Convex.LocalPosition, Convex.LocalRotation)
249     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, Convex.BoneIndex)
250     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision convex on bone index %d.", BoneIndices[Index])
252     Объявляет — TArray<FConvex::FPlaneType> Planes;
253     Объявляет — TArray<TArray<int32>> FaceIndices;
255     Объявляет — const int32 NumSurfacePoints = Convex.SurfacePoints.Num();
256     Объявляет — const int32 NumFaces = Convex.Faces.Num();
258     Если (NumSurfacePoints < 4)
260       Вызывает UE_LOGF(LogChaosCloth, Warning, "Invalid convex collision: not enough surface points.")
262     Иначе
262       Если (NumFaces < 4)
264         Вызывает UE_LOGF(LogChaosCloth, Warning, "Invalid convex collision: not enough faces.")
266       Иначе
269         Вызывает Planes.Reserve(NumFaces)
270         Вызывает FaceIndices.Reserve(NumFaces)
271         Перебор — for (const FClothCollisionPrim_ConvexFace& Face : Convex.Faces)
273           Объявляет — const FPlane& Plane = Face.Plane;
274           Объявляет — FPlane NormalizedPlane(Plane);
275           Если (!NormalizedPlane.Normalize())
277             Вызывает UE_LOGF(LogChaosCloth, Warning, "Invalid convex collision: bad plane normal.")
278             Выходит из ближайшего цикла или switch — break;
280           Если (!Face.Indices.Num())
282             Вызывает UE_LOGF(LogChaosCloth, Warning, "Invalid convex collision: no face indices, this asset might be using a deprecated Apex collision shape.")
283             Выходит из ближайшего цикла или switch — break;
285           Объявляет — const FConvex::FVec3Type Normal(static_cast<FVector>(NormalizedPlane));
286           Объявляет — const FConvex::FVec3Type Base = Normal * NormalizedPlane.W * InScale;
287           Вызывает Planes.Add(FConvex::FPlaneType(Base, Normal))
288           Вызывает FaceIndices.Add(Face.Indices)
292     Если (Planes.Num() == NumFaces)
294       Вызывает check(Planes.Num() == FaceIndices.Num())
297       Объявляет — TArray<FConvex::FVec3Type> Vertices;
298       Вызывает Vertices.SetNum(NumSurfacePoints)
299       Цикл — for (int32 ParticleIndex = 0; ParticleIndex < NumSurfacePoints; ++ParticleIndex)
301         Записывает в Vertices[ParticleIndex] значение Convex.SurfacePoints[ParticleIndex]
305       Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FConvex>(MoveTemp(Planes), MoveTemp(FaceIndices), MoveTemp(Vertices)))
307     Иначе
309       Вызывает UE_LOGF(LogChaosCloth, Warning, "Replacing invalid convex collision by a default unit sphere.")
310       Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FSphere>(FVec3(0.0f), 1.0f))
316 Объявляет — const int32 BoxIndexOffset = ConvexIndexOffset + NumConvexes;
317 Если (NumBoxes != 0)
319   Цикл — for (int32 Index = BoxIndexOffset, BoxIndex = 0; BoxIndex < NumBoxes; ++Index, ++BoxIndex)
321     Объявляет — const FClothCollisionPrim_Box& Box = ClothCollisionData.Boxes[BoxIndex];
323     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3(Box.LocalPosition, Box.LocalRotation)
325     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, Box.BoneIndex)
326     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision box on bone index %d.", BoneIndices[Index])
328     Объявляет — const FVec3 HalfExtents = Box.HalfExtents * InScale;
329     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<TBox<FReal, 3>>(-HalfExtents, HalfExtents))
334 Объявляет — const int32 ExtrudedCapsuleIndexOffset = BoxIndexOffset + NumBoxes;
335 Если (NumExtrudedCapsules != 0)
337   Цикл — for (int32 Index = ExtrudedCapsuleIndexOffset, ExtrudedCapsuleIndex = 0; ExtrudedCapsuleIndex < NumExtrudedCapsules; ++Index, ++ExtrudedCapsuleIndex)
339     Объявляет — const FClothCollisionPrim_ExtrudedTaperedCapsule ExtrudedCapsule = ClothCollisionData.ExtrudedTaperedCapsules[ExtrudedCapsuleIndex];
340     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
342     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, ExtrudedCapsule.BoneIndex)
343     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision ExtrudedCapsule on bone index %d.", BoneIndices[Index])
345     Объявляет — const FVec3f MajorAxis = FVec3f(ExtrudedCapsule.LocalRotation.RotateVector(FVector::UpVector));
346     Объявляет — const FVec3f MinorAxis = FVec3f(ExtrudedCapsule.LocalRotation.RotateVector(FVector::ForwardVector));
347     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MakeImplicitObjectPtr<FExtrudedTaperedCapsule>(FVec3f(ExtrudedCapsule.LocalPosition * InScale), MajorAxis, MinorAxis, ExtrudedCapsule.Length * InScale * .5f, ExtrudedCapsule.Width * InScale * .5f, ExtrudedCapsule.Radius1 * InScale, ExtrudedCapsule.Radius2 * InScale))
352 Объявляет — const int32 LevelSetIndexOffset = ExtrudedCapsuleIndexOffset + NumExtrudedCapsules;
353 Если (NumLevelSets != 0)
355   Цикл — for (int32 Index = LevelSetIndexOffset, LevelSetIndex = 0; LevelSetIndex < NumLevelSets; ++Index, ++LevelSetIndex)
358     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
360     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, InClothCollisionDataExtended.LevelSets[LevelSetIndex].BoneIndex)
361     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision level set on bone index %d.", BoneIndices[Index])
364     Объявляет — FImplicitObjectPtr TransformedLevelSet = MakeImplicitObjectPtr<TImplicitObjectTransformed<FReal, 3>>(InClothCollisionDataExtended.LevelSets[LevelSetIndex].LevelSet->DeepCopyGeometry(), TRigidTransform<FReal, 3>(InClothCollisionDataExtended.LevelSets[LevelSetIndex].Transform));
366     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MoveTemp(TransformedLevelSet))
370 Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Added collisions: %d spheres, %d capsules, %d convexes, %d boxes, %d extruded tapered capsules, %d level sets.", NumSpheres, NumCapsules, NumConvexes, NumBoxes, NumExtrudedCapsules, NumLevelSets)
372 Если (bSupportsComplexColliders)
374   Объявляет — FClothComplexColliders* const ComplexColliders = Solver->GetComplexColliders(CollisionRangeId);
375   Вызывает check(ComplexColliders)
376   Вызывает ComplexColliders->Reset()
377   Вызывает ComplexColliders->AddSubBoneIndices(UsedSubBoneIndices)
379   Объявляет — const int32 SkinnedLevelSetIndexOffset = LevelSetIndexOffset + NumLevelSets;
380   Цикл — for (int32 Index = SkinnedLevelSetIndexOffset, SkinnedLevelSetIndex = 0; SkinnedLevelSetIndex < NumSkinnedLevelSets; ++Index, ++SkinnedLevelSetIndex)
383     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
385     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, InClothCollisionDataExtended.SkinnedLevelSets[SkinnedLevelSetIndex].BoneIndex)
386     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision skinned level set on bone index %d.", BoneIndices[Index])
388     Объявляет — FImplicitObjectPtr SkinnedLevelSet = InClothCollisionDataExtended.SkinnedLevelSets[SkinnedLevelSetIndex].WeightedLevelSet->DeepCopyGeometry();
389     Вызывает ComplexColliders->AddSkinnedLevelSet(Index, InClothCollisionDataExtended.SkinnedLevelSets[SkinnedLevelSetIndex].MappedSkinnedBones, SkinnedLevelSet)
390     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MoveTemp(SkinnedLevelSet))
393   Объявляет — const int32 MLLevelSetIndexOffset = SkinnedLevelSetIndexOffset + NumSkinnedLevelSets;
394   Цикл — for (int32 Index = MLLevelSetIndexOffset, MLLevelsetIndex = 0; MLLevelsetIndex < NumMLLevelSets; ++Index, ++MLLevelsetIndex)
397     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
399     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, InClothCollisionDataExtended.MLLevelSets[MLLevelsetIndex].BoneIndex)
400     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision ml level set on bone index %d.", BoneIndices[Index])
402     Объявляет — FImplicitObjectPtr MLLevelSet = InClothCollisionDataExtended.MLLevelSets[MLLevelsetIndex].MLLevelSet->CopyGeometry();
403     Вызывает ComplexColliders->AddMLLevelSet(Index, InClothCollisionDataExtended.MLLevelSets[MLLevelsetIndex].MappedActiveBoneIndices, MLLevelSet)
404     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MoveTemp(MLLevelSet))
407   Объявляет — const int32 SkinnedTriMeshIndexOffset = MLLevelSetIndexOffset + NumMLLevelSets;
408   Цикл — for (int32 Index = SkinnedTriMeshIndexOffset, SkinnedTriMeshIndex = 0; SkinnedTriMeshIndex < NumSkinnedTriangleMeshes; ++Index, ++SkinnedTriMeshIndex)
411     Записывает в BaseTransforms[Index] значение Softs::FSolverRigidTransform3::Identity
413     Записывает в BoneIndices[Index] значение GetMappedBoneIndex(UsedBoneIndices, InClothCollisionDataExtended.SkinnedTriangleMeshes[SkinnedTriMeshIndex].BoneIndex)
414     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "Found collision skinned triangle mesh on bone index %d.", BoneIndices[Index])
416     Объявляет — FImplicitObjectPtr SkinnedTriMesh = InClothCollisionDataExtended.SkinnedTriangleMeshes[SkinnedTriMeshIndex].SkinnedTriangleMesh->CopyGeometry();
417     Вызывает ComplexColliders->AddSkinnedTriangleMesh(Index, InClothCollisionDataExtended.SkinnedTriangleMeshes[SkinnedTriMeshIndex].MappedSkinnedBones, SkinnedTriMesh)
418     Вызывает Solver->SetCollisionGeometry(CollisionRangeId, Index, MoveTemp(SkinnedTriMesh))
```

<a id="sym-112002"></a>

## Chaos::FClothingSimulationCollider::FLODData::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 423 · function

```
void Chaos::FClothingSimulationCollider::FLODData::Remove(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

Границы Ctags · строки 423–426

```
425 Вызывает CollisionRangeIds.Remove(FSolverClothPair(Solver, Cloth))
```

<a id="sym-112003"></a>

## Chaos::FClothingSimulationCollider::FLODData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 428 · function

```
void Chaos::FClothingSimulationCollider::FLODData::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,const FTransform & ComponentTransform,const TArray<FTransform> & BoneTransforms)
```

Границы Ctags · строки 428–466

```
434 Вызывает check(Solver)
435 Вызывает check(Cloth)
436 Если (NumGeometries)
438   Объявляет — const int32 CollisionRangeId = CollisionRangeIds.FindChecked(FSolverClothPair(Solver, Cloth));
439   Объявляет — TConstArrayView<int32> BoneIndices = Solver->GetCollisionBoneIndicesView(CollisionRangeId);
440   Объявляет — TConstArrayView<Softs::FSolverRigidTransform3> BaseTransforms = Solver->GetCollisionBaseTransformsView(CollisionRangeId);
441   Объявляет — TArrayView<Softs::FSolverRigidTransform3> CollisionTransforms = Solver->GetCollisionTransformsView(CollisionRangeId);
443   Объявляет — FTransform ComponentToLocalSpaceReal = ComponentTransform;
444   Вызывает ComponentToLocalSpaceReal.AddToTranslation(-Solver->GetLocalSpaceLocation())
445   Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
446   Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
447   Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
448   Вызывает ComponentToLocalSpaceReal.MultiplyScale3D(FVector(LocalSpaceScaleInv))
449   Вызывает ComponentToLocalSpaceReal.ScaleTranslation(LocalSpaceScaleInv)
450   Объявляет — const Softs::FSolverTransform3 ComponentToLocalSpace(ComponentToLocalSpaceReal);
453   Цикл — for (int32 Index = 0; Index < NumGeometries; ++Index)
455     Объявляет — const int32 BoneIndex = BoneIndices[Index];
456     Записывает в CollisionTransforms[Index] значение BoneTransforms.IsValidIndex(BoneIndex) ? BaseTransforms[Index] * Softs::FSolverTransform3(BoneTransforms[BoneIndex]) * ComponentToLocalSpace : // LWC requires the BoneTransform cast to the solver underlying type BaseTransforms[Index] * ComponentToLocalSpace
461   Если (FClothComplexColliders* const ComplexColliders = Solver->GetComplexColliders(CollisionRangeId))
463     Вызывает ComplexColliders->Update(ComponentToLocalSpace, BoneTransforms, CollisionTransforms)
```

<a id="sym-112004"></a>

## Chaos::FClothingSimulationCollider::FLODData::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 468 · function

```
void Chaos::FClothingSimulationCollider::FLODData::Enable(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,bool bEnable)
```

Границы Ctags · строки 468–477

```
470 Вызывает check(Solver)
471 Вызывает check(Cloth)
472 Если (NumGeometries)
474   Объявляет — const int32 CollisionRangeId = CollisionRangeIds.FindChecked(FSolverClothPair(Solver, Cloth));
475   Вызывает Solver->EnableCollisionParticles(CollisionRangeId, bEnable)
```

<a id="sym-112005"></a>

## Chaos::FClothingSimulationCollider::FLODData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 479 · function

```
void Chaos::FClothingSimulationCollider::FLODData::ResetStartPose(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

Границы Ctags · строки 479–493

```
481 Вызывает check(Solver)
482 Вызывает check(Cloth)
483 Если (NumGeometries)
485   Объявляет — const int32 CollisionRangeId = CollisionRangeIds.FindChecked(FSolverClothPair(Solver, Cloth));
486   Вызывает Solver->ResetCollisionStartPose(CollisionRangeId, NumGeometries)
488   Если (FClothComplexColliders* const ComplexColliders = Solver->GetComplexColliders(CollisionRangeId))
490     Вызывает ComplexColliders->ResetStartPose()
```

<a id="sym-112006"></a>

## Chaos::FClothingSimulationCollider::FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 495 · function

```
Chaos::FClothingSimulationCollider::FClothingSimulationCollider(const UPhysicsAsset * InPhysicsAsset,const FReferenceSkeleton * InReferenceSkeleton)
```

AST · строки 495–508

```
496 Инициализирует — : PhysicsAsset(InPhysicsAsset) , ReferenceSkeleton(InReferenceSkeleton)
502 Объявляет — const int32 NumLODData = (int32)ECollisionDataType::LODs;
503 Вызывает LODData.Reserve(NumLODData)
504 Цикл — for (int32 Index = 0; Index < NumLODData; ++Index)
506   Вызывает LODData.Add(MakeUnique<FLODData>())
```

<a id="sym-112007"></a>

## Chaos::FClothingSimulationCollider::~FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 511 · function

```
Chaos::FClothingSimulationCollider::~FClothingSimulationCollider()
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-112008"></a>

## Chaos::FClothingSimulationCollider::GetNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 515 · function

```
int32 Chaos::FClothingSimulationCollider::GetNumGeometries() const
```

AST · строки 515–523

```
517 Объявляет — int32 NumGeometries = 0;
518 Перебор — for (const TUniquePtr<FLODData>& LODDatum : LODData)
520   Обновляет NumGeometries операцией += с LODDatum->NumGeometries
522 Возвращает NumGeometries
```

<a id="sym-112009"></a>

## Chaos::FClothingSimulationCollider::GetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 525 · function

```
FClothCollisionData Chaos::FClothingSimulationCollider::GetCollisionData(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth) const
```

AST · строки 525–537

```
527 Объявляет — FClothCollisionData ClothCollisionData;
528 Вызывает ClothCollisionData.Append(LODData[(int32)ECollisionDataType::LODless]->ClothCollisionData)
529 Вызывает ClothCollisionData.Append(LODData[(int32)ECollisionDataType::External]->ClothCollisionData)
531 Объявляет — const int32 LODIndex = LODIndices.FindChecked(FSolverClothPair(Solver, Cloth));
532 Если (LODIndex >= (int32)ECollisionDataType::LODs)
534   Вызывает ClothCollisionData.Append(LODData[LODIndex]->ClothCollisionData)
536 Возвращает ClothCollisionData
```

<a id="sym-112010"></a>

## Chaos::FClothingSimulationCollider::ExtractPhysicsAssetCollision

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 539 · function

```
void Chaos::FClothingSimulationCollider::ExtractPhysicsAssetCollision(const UPhysicsAsset * PhysicsAsset,const FReferenceSkeleton * ReferenceSkeleton,FClothCollisionData & ClothCollisionData,FClothCollisionDataExtended & ClothCollisionDataExtended,TArray<int32> & UsedBoneIndices,TArray<int32> & UsedSubBoneIndices,bool bUseSphylsOnly,bool bSkipMissingBones)
```

AST · строки 539–790

```
549 Вызывает ClothCollisionData.Reset()
550 Вызывает ClothCollisionDataExtended.Reset()
551 Вызывает UsedBoneIndices.Reset()
552 Вызывает UsedSubBoneIndices.Reset()
554 Если (PhysicsAsset)
556   Вызывает UsedBoneIndices.Reserve(PhysicsAsset->SkeletalBodySetups.Num())
558   Перебор — for (const USkeletalBodySetup* BodySetup : PhysicsAsset->SkeletalBodySetups)
560     Если (!BodySetup)
562       Переходит к следующей итерации — continue;
565     Объявляет — const int32 MeshBoneIndex = ReferenceSkeleton ? ReferenceSkeleton->FindBoneIndex(BodySetup->BoneName) : INDEX_NONE;
566     Если (bSkipMissingBones && MeshBoneIndex == INDEX_NONE)
568       Переходит к следующей итерации — continue;
571     Объявляет — const int32 MappedBoneIndex = UsedBoneIndices.Add(MeshBoneIndex);
574     Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
575     Если (AggGeom.SphylElems.Num())
577       Перебор — for (const FKSphylElem& SphylElem : AggGeom.SphylElems)
579         Если (SphylElem.Length == 0.0f)
582           Объявляет — FClothCollisionPrim_Sphere Sphere;
583           Записывает в Sphere.LocalPosition значение SphylElem.Center
584           Записывает в Sphere.Radius значение SphylElem.Radius
585           Записывает в Sphere.BoneIndex значение MappedBoneIndex
586           Вызывает ClothCollisionData.Spheres.Add(Sphere)
588         Иначе
591           Объявляет — FClothCollisionPrim_Sphere Sphere0;
592           Объявляет — FClothCollisionPrim_Sphere Sphere1;
593           Объявляет — const FVector OrientedDirection = SphylElem.Rotation.RotateVector(FVector::UpVector);
594           Объявляет — const FVector HalfDim = OrientedDirection * (SphylElem.Length / 2.f);
595           Записывает в Sphere0.LocalPosition значение SphylElem.Center - HalfDim
596           Записывает в Sphere1.LocalPosition значение SphylElem.Center + HalfDim
597           Записывает в Sphere0.Radius значение SphylElem.Radius
598           Записывает в Sphere1.Radius значение SphylElem.Radius
599           Записывает в Sphere0.BoneIndex значение MappedBoneIndex
600           Записывает в Sphere1.BoneIndex значение MappedBoneIndex
603           Объявляет — FClothCollisionPrim_SphereConnection SphereConnection;
604           Записывает в SphereConnection.SphereIndices[0] значение ClothCollisionData.Spheres.Add(Sphere0)
605           Записывает в SphereConnection.SphereIndices[1] значение ClothCollisionData.Spheres.Add(Sphere1)
606           Вызывает ClothCollisionData.SphereConnections.Add(SphereConnection)
612     Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
615       Объявляет — FClothCollisionPrim_Sphere Sphere;
616       Записывает в Sphere.LocalPosition значение SphereElem.Center
617       Записывает в Sphere.Radius значение SphereElem.Radius
618       Записывает в Sphere.BoneIndex значение MappedBoneIndex
619       Вызывает ClothCollisionData.Spheres.Add(Sphere)
623     Перебор — for (const FKTaperedCapsuleElem& TaperedCapsuleElem : AggGeom.TaperedCapsuleElems)
625       Если (TaperedCapsuleElem.IsExtruded())
627         Объявляет — FClothCollisionPrim_ExtrudedTaperedCapsule Capsule;
628         Записывает в Capsule.LocalPosition значение TaperedCapsuleElem.Center
629         Записывает в Capsule.LocalRotation значение TaperedCapsuleElem.Rotation.Quaternion()
630         Записывает в Capsule.Length значение TaperedCapsuleElem.Length
631         Записывает в Capsule.Width значение TaperedCapsuleElem.Width
632         Записывает в Capsule.Radius1 значение TaperedCapsuleElem.Radius0
633         Записывает в Capsule.Radius2 значение TaperedCapsuleElem.Radius1
634         Записывает в Capsule.BoneIndex значение MappedBoneIndex
635         Вызывает ClothCollisionData.ExtrudedTaperedCapsules.Add(MoveTemp(Capsule))
637       Иначе
637         Если (TaperedCapsuleElem.Length == 0 && !TaperedCapsuleElem.IsOneSidedCollision())
640           Объявляет — FClothCollisionPrim_Sphere Sphere;
641           Записывает в Sphere.LocalPosition значение TaperedCapsuleElem.Center
642           Записывает в Sphere.Radius значение FMath::Max(TaperedCapsuleElem.Radius0, TaperedCapsuleElem.Radius1)
643           Записывает в Sphere.BoneIndex значение MappedBoneIndex
644           Вызывает ClothCollisionData.Spheres.Add(Sphere)
646         Иначе
649           Объявляет — FClothCollisionPrim_Sphere Sphere0;
650           Объявляет — FClothCollisionPrim_Sphere Sphere1;
651           Объявляет — const FVector OrientedDirection = TaperedCapsuleElem.Rotation.RotateVector(FVector::UpVector);
652           Объявляет — const FVector HalfDim = OrientedDirection * (TaperedCapsuleElem.Length / 2.f);
653           Записывает в Sphere0.LocalPosition значение TaperedCapsuleElem.Center + HalfDim
654           Записывает в Sphere1.LocalPosition значение TaperedCapsuleElem.Center - HalfDim
655           Записывает в Sphere0.Radius значение TaperedCapsuleElem.Radius0
656           Записывает в Sphere1.Radius значение TaperedCapsuleElem.Radius1
657           Записывает в Sphere0.BoneIndex значение MappedBoneIndex
658           Записывает в Sphere1.BoneIndex значение MappedBoneIndex
661           Объявляет — FClothCollisionPrim_SphereConnection SphereConnection;
662           Записывает в SphereConnection.SphereIndices[0] значение ClothCollisionData.Spheres.Add(Sphere0)
663           Записывает в SphereConnection.SphereIndices[1] значение ClothCollisionData.Spheres.Add(Sphere1)
664           Если (TaperedCapsuleElem.IsOneSidedCollision())
666             Записывает в SphereConnection.OneSidedPlaneNormal значение TaperedCapsuleElem.Rotation.RotateVector(FVector::ForwardVector)
668           Вызывает ClothCollisionData.SphereConnections.Add(SphereConnection)
672     Если (bUseSphylsOnly)
674       Переходит к следующей итерации — continue;
678     Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
681       Объявляет — FClothCollisionPrim_Box Box;
682       Записывает в Box.LocalPosition значение BoxElem.Center
683       Записывает в Box.LocalRotation значение BoxElem.Rotation.Quaternion()
684       Записывает в Box.HalfExtents значение FVector(BoxElem.X, BoxElem.Y, BoxElem.Z) * 0.5f
685       Записывает в Box.BoneIndex значение MappedBoneIndex
686       Вызывает ClothCollisionData.Boxes.Add(Box)
690     Перебор — for (const FKConvexElem& ConvexElem : AggGeom.ConvexElems)
693       Объявляет — FClothCollisionPrim_Convex Convex;
694       Записывает в Convex.BoneIndex значение MappedBoneIndex
695       Объявляет — const FImplicitObject& ChaosConvexMesh = *ConvexElem.GetChaosConvexMesh();
696       Объявляет — const FConvex& ChaosConvex = ChaosConvexMesh.GetObjectChecked<FConvex>();
699       Объявляет — const TArray<FConvex::FPlaneType>& Faces = ChaosConvex.GetFaces();
700       Вызывает Convex.Faces.SetNum(Faces.Num())
701       Цикл — for (int32 FaceIndex = 0; FaceIndex < Faces.Num(); ++FaceIndex)
703         Объявляет — FClothCollisionPrim_ConvexFace& Face = Convex.Faces[FaceIndex];
706         Объявляет — const FConvex::FPlaneType& PlaneConcrete = Faces[FaceIndex];
707         Записывает в Face.Plane значение FPlane((FVector)PlaneConcrete.X(), (FVector)PlaneConcrete.Normal())
710         Объявляет — const int32 NumVertexIndices = ChaosConvex.NumPlaneVertices(FaceIndex);
711         Вызывает Face.Indices.SetNum(NumVertexIndices)
712         Цикл — for (int32 Vertex = 0; Vertex < NumVertexIndices; ++Vertex)
714           Записывает в Face.Indices[Vertex] значение ChaosConvex.GetPlaneVertex(FaceIndex, Vertex)
719       Объявляет — const int32 NumSurfacePoints = ChaosConvex.NumVertices();
720       Вызывает Convex.SurfacePoints.Reserve(NumSurfacePoints)
721       Цикл — for (int32 ParticleIndex = 0; ParticleIndex < NumSurfacePoints; ++ParticleIndex)
723         Вызывает Convex.SurfacePoints.Add((FVector)ChaosConvex.GetVertex(ParticleIndex))
727       Вызывает ClothCollisionData.Convexes.Add(Convex)
730     Перебор — for (const FKLevelSetElem& LevelSetElem : AggGeom.LevelSetElems)
732       Если (LevelSetElem.GetLevelSet().IsValid())
734         Вызывает ClothCollisionDataExtended.LevelSets.Emplace( LevelSetElem.GetLevelSet(), LevelSetElem.GetTransform(), MappedBoneIndex )
738     Перебор — for (const FKSkinnedLevelSetElem& SkinnedLevelSetElem : AggGeom.SkinnedLevelSetElems)
740       Если (SkinnedLevelSetElem.WeightedLevelSet().IsValid())
742         Объявляет — TArray<int32> MappedSkinnedBones;
743         Объявляет — const TArray<FName>& SkinnedBones = SkinnedLevelSetElem.WeightedLevelSet()->GetUsedBones();
744         Вызывает MappedSkinnedBones.Reserve(SkinnedBones.Num())
745         Перебор — for (const FName& SkinnedBoneName : SkinnedBones)
747           Объявляет — const int32 SkinnedBoneIndex = ReferenceSkeleton ? ReferenceSkeleton->FindBoneIndex(SkinnedBoneName) : INDEX_NONE;
748           Объявляет — const int32 MappedSkinnedBoneIndex = UsedSubBoneIndices.AddUnique(SkinnedBoneIndex);
749           Вызывает MappedSkinnedBones.Add(MappedSkinnedBoneIndex)
751         Вызывает ClothCollisionDataExtended.SkinnedLevelSets.Emplace(SkinnedLevelSetElem.WeightedLevelSet(), MappedBoneIndex, MoveTemp(MappedSkinnedBones))
755     Перебор — for (const FKMLLevelSetElem& MLLevelSetElem : AggGeom.MLLevelSetElems)
757       Если (MLLevelSetElem.GetMLLevelSet().IsValid())
759         Объявляет — TArray<int32> MappedActiveBones;
760         Объявляет — const TArray<FName>& ActiveBoneNames = MLLevelSetElem.GetMLLevelSet()->GetActiveBoneNames();
761         Вызывает MappedActiveBones.Reserve(ActiveBoneNames.Num())
762         Перебор — for (const FName& ActiveBoneName : ActiveBoneNames)
764           Объявляет — const int32 ActiveBoneIndex = ReferenceSkeleton ? ReferenceSkeleton->FindBoneIndex(ActiveBoneName) : INDEX_NONE;
765           Объявляет — const int32 MappedActiveBoneIndex = UsedSubBoneIndices.AddUnique(ActiveBoneIndex);
766           Вызывает MappedActiveBones.Add(MappedActiveBoneIndex)
768         Вызывает ClothCollisionDataExtended.MLLevelSets.Emplace( MLLevelSetElem.GetMLLevelSet(), MappedBoneIndex, MoveTemp(MappedActiveBones))
772     Перебор — for (const FKSkinnedTriangleMeshElem& SkinnedTriangleMeshElem : AggGeom.SkinnedTriangleMeshElems)
774       Если (SkinnedTriangleMeshElem.GetSkinnedTriangleMesh().IsValid())
776         Объявляет — TArray<int32> MappedSkinnedBones;
777         Объявляет — const TArray<FName>& SkinnedBones = SkinnedTriangleMeshElem.GetSkinnedTriangleMesh()->GetUsedBones();
778         Вызывает MappedSkinnedBones.Reserve(SkinnedBones.Num())
779         Перебор — for (const FName& SkinnedBoneName : SkinnedBones)
781           Объявляет — const int32 SkinnedBoneIndex = ReferenceSkeleton ? ReferenceSkeleton->FindBoneIndex(SkinnedBoneName) : INDEX_NONE;
782           Объявляет — const int32 MappedSkinnedBoneIndex = UsedSubBoneIndices.AddUnique(SkinnedBoneIndex);
783           Вызывает MappedSkinnedBones.Add(MappedSkinnedBoneIndex)
785         Вызывает ClothCollisionDataExtended.SkinnedTriangleMeshes.Emplace(SkinnedTriangleMeshElem.GetSkinnedTriangleMesh(), MappedBoneIndex, MoveTemp(MappedSkinnedBones))
```

<a id="sym-112011"></a>

## Chaos::FClothingSimulationCollider::GetNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 793 · function

```
int32 Chaos::FClothingSimulationCollider::GetNumGeometries(int32 InSlotIndex) const
```

AST · строки 793–796

```
795 Возвращает LODData.IsValidIndex(InSlotIndex) ? LODData[InSlotIndex]->NumGeometries : 0
```

<a id="sym-112012"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 798 · function

```
int32 Chaos::FClothingSimulationCollider::GetCollisionRangeId(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,int32 InSlotIndex) const
```

AST · строки 798–802

```
800 Объявляет — const int32* const CollisionRangeId = LODData.IsValidIndex(InSlotIndex) ? LODData[InSlotIndex]->CollisionRangeIds.Find(FSolverClothPair(Solver, Cloth)) : nullptr;
801 Возвращает CollisionRangeId ? *CollisionRangeId : INDEX_NONE
```

<a id="sym-112013"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 804 · function

```
int32 Chaos::FClothingSimulationCollider::GetCollisionRangeId(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 804–812

```
806 Объявляет — const int32 LODIndex = LODIndices.FindChecked(FSolverClothPair(Solver, Cloth));
807 Объявляет — const int32 SlotIndex = (CollisionDataType < ECollisionDataType::LODs) ? (int32)CollisionDataType : (LODIndex >= (int32)ECollisionDataType::LODs) ? LODIndex : INDEX_NONE;
811 Возвращает GetCollisionRangeId(Solver, Cloth, SlotIndex)
```

<a id="sym-112014"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeIdAndNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 814 · function

```
bool Chaos::FClothingSimulationCollider::GetCollisionRangeIdAndNumGeometries(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType,int32 & OutCollisionRangeId,int32 & OutNumGeometries) const
```

AST · строки 814–831

```
816 Записывает в OutCollisionRangeId значение INDEX_NONE
817 Записывает в OutNumGeometries значение 0
819 Объявляет — const int32 LODIndex = LODIndices.FindChecked(FSolverClothPair(Solver, Cloth));
820 Объявляет — const int32 SlotIndex = (CollisionDataType < ECollisionDataType::LODs) ? (int32)CollisionDataType : (LODIndex >= (int32)ECollisionDataType::LODs) ? LODIndex : INDEX_NONE;
824 Если (LODData.IsValidIndex(SlotIndex))
826   Записывает в OutCollisionRangeId значение LODData[SlotIndex]->CollisionRangeIds.FindChecked(FSolverClothPair(Solver, Cloth))
827   Записывает в OutNumGeometries значение LODData[SlotIndex]->NumGeometries
830 Возвращает OutCollisionRangeId != INDEX_NONE && OutNumGeometries > 0
```

<a id="sym-112015"></a>

## Chaos::FClothingSimulationCollider::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 833 · function

```
void Chaos::FClothingSimulationCollider::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

AST с фрагментами · строки 833–870

```
835 Вызывает check(Solver)
836 Вызывает check(Cloth)
837 Вызывает check(Cloth->GetMesh())
840 Вызывает check(!LODIndices.Find(FSolverClothPair(Solver, Cloth)))
843 Объявляет — int32& LODIndex = LODIndices.Add(FSolverClothPair(Solver, Cloth));
844 Записывает в LODIndex значение INDEX_NONE
847 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVec3 Scale3D = (FVec3)Cloth->GetMesh()->GetComponentToWorldTransform().GetScale3D();
849 Вызывает UE_CLOGF(FMath::Abs(Scale3D.X - Scale3D.Y) > KINDA_SMALL_NUMBER || FMath::Abs(Scale3D.X - Scale3D.Z) > KINDA_SMALL_NUMBER, LogChaosCloth, Warning, "Object '%ls' has a non uniform scale, and has a cloth simulation attached. " "The collision volumes might no longer correctly match the shape of the mesh. " "Please update this component transform scale with the same value for all scale axis.", *Cloth->GetMesh()->GetDebugName())
854 Записывает в Scale значение Scale3D.X
855 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Bake in the authored ref pose scale of the root bone as set by the interchange importer const FReal RootBoneScale = ReferenceSkeleton && ReferenceSkeleton->GetRefBonePose().Num() ? ReferenceSkeleton->GetRefBonePose()[0].GetScale3D().X : 1.;
860 Обновляет Scale операцией *= с RootBoneScale
863 Объявляет — FClothCollisionData PhysicsAssetCollisionData;
864 Объявляет — FClothCollisionDataExtended PhysicsAssetCollisionDataExtended;
865 Объявляет — TArray<int32> UsedBoneIndices;
866 Объявляет — TArray<int32> UsedSubBoneIndices;
867 Вызывает ExtractPhysicsAssetCollision(PhysicsAsset, ReferenceSkeleton, PhysicsAssetCollisionData, PhysicsAssetCollisionDataExtended, UsedBoneIndices, UsedSubBoneIndices)
869 Вызывает LODData[(int32)ECollisionDataType::LODless]->Add(Solver, Cloth, PhysicsAssetCollisionData, PhysicsAssetCollisionDataExtended, Scale, UsedBoneIndices, UsedSubBoneIndices)
```

<a id="sym-112016"></a>

## Chaos::FClothingSimulationCollider::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 872 · function

```
void Chaos::FClothingSimulationCollider::Remove(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

AST · строки 872–880

```
874 Вызывает LODIndices.Remove(FSolverClothPair(Solver, Cloth))
876 Перебор — for (TUniquePtr<FLODData>& LODDatum: LODData)
878   Вызывает LODDatum->Remove(Solver, Cloth)
```

<a id="sym-112017"></a>

## Chaos::FClothingSimulationCollider::PreUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 882 · function

```
void Chaos::FClothingSimulationCollider::PreUpdate(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

AST · строки 882–903

```
884 Вызывает check(Solver)
885 Вызывает check(Cloth)
887 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationCollider_PreUpdate)
888 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothingSimulationColliderUpdate)
891 Объявляет — const int32 ExternalCollisionNumGeometries = GetNumGeometries((int32)ECollisionDataType::External);
892 Объявляет — const int32 ExternalCollisionCollisionRangeId = GetCollisionRangeId(Solver, Cloth, (int32)ECollisionDataType::External);
897 Вызывает LODData[(int32)ECollisionDataType::External]->Add(Solver, Cloth, CollisionData ? *CollisionData : FClothCollisionData(), FClothCollisionDataExtended())
900 Записывает в bHasExternalCollisionChanged значение ExternalCollisionNumGeometries != GetNumGeometries((int32)ECollisionDataType::External) || ExternalCollisionCollisionRangeId != GetCollisionRangeId(Solver, Cloth, (int32)ECollisionDataType::External)
```

<a id="sym-112018"></a>

## Chaos::FClothingSimulationCollider::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 905 · function

```
void Chaos::FClothingSimulationCollider::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

AST с фрагментами · строки 905–970

```
907 Вызывает check(Solver)
908 Вызывает check(Cloth)
909 Вызывает check(Cloth->GetMesh())
910 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationCollider_Update)
911 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothingSimulationColliderUpdate)
915 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FTransform& ComponentTransform = Cloth->GetMesh()->GetComponentToWorldTransform();
917 Объявляет — const TArray<FTransform>& BoneTransforms = Cloth->GetMesh()->GetBoneTransforms();
918 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (TUniquePtr<FLODData>& LODDatum : LODData)
921 Вызывает LODDatum->Update(Solver, Cloth, ComponentTransform, BoneTransforms)
925 Объявляет — int32& LODIndex = LODIndices.FindChecked(FSolverClothPair(Solver, Cloth));
926 Объявляет — const int32 PrevLODIndex = LODIndex;
927 Записывает в LODIndex значение (int32)ECollisionDataType::LODs + (Cloth ? Cloth->GetLODIndex(Solver) : INDEX_NONE)
928 Если (!LODData.IsValidIndex(LODIndex))
930   Записывает в LODIndex значение (int32)ECollisionDataType::LODs + INDEX_NONE
934 Если (bHasExternalCollisionChanged)
937   Вызывает LODData[(int32)ECollisionDataType::External]->Enable(Solver, Cloth, true)
940   Вызывает LODData[(int32)ECollisionDataType::External]->ResetStartPose(Solver, Cloth)
943 Если (LODIndex != PrevLODIndex)
945   Если (PrevLODIndex == INDEX_NONE)
948     Вызывает LODData[(int32)ECollisionDataType::LODless]->Enable(Solver, Cloth, true)
951     Вызывает LODData[(int32)ECollisionDataType::LODless]->ResetStartPose(Solver, Cloth)
953   Иначе
953     Если (PrevLODIndex >= (int32)ECollisionDataType::LODs)
956       Вызывает LODData[PrevLODIndex]->Enable(Solver, Cloth, false)
958   Если (LODIndex >= (int32)ECollisionDataType::LODs)
961     Вызывает LODData[LODIndex]->Enable(Solver, Cloth, true)
963     Если (PrevLODIndex == INDEX_NONE)
966       Вызывает LODData[LODIndex]->ResetStartPose(Solver, Cloth)
```

<a id="sym-112019"></a>

## Chaos::FClothingSimulationCollider::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 972 · function

```
void Chaos::FClothingSimulationCollider::ResetStartPose(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

AST · строки 972–978

```
974 Перебор — for (TUniquePtr<FLODData>& LODDatum : LODData)
976   Вызывает LODDatum->ResetStartPose(Solver, Cloth)
```

<a id="sym-112020"></a>

## Chaos::FClothingSimulationCollider::GetCollisionTranslations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 980 · function

```
TConstArrayView<FSolverVec3> Chaos::FClothingSimulationCollider::GetCollisionTranslations(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 980–987

```
982 Вызывает check(Solver)
983 Вызывает check(Cloth)
985 Объявляет — const int32 CollisionRangeId = GetCollisionRangeId(Solver, Cloth, CollisionDataType);
986 Возвращает CollisionRangeId != INDEX_NONE ? Solver->GetCollisionParticleXsView(CollisionRangeId) : TConstArrayView<FSolverVec3>()
```

<a id="sym-112021"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRotations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 989 · function

```
TConstArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationCollider::GetCollisionRotations(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 989–996

```
991 Вызывает check(Solver)
992 Вызывает check(Cloth)
994 Объявляет — const int32 CollisionRangeId = GetCollisionRangeId(Solver, Cloth, CollisionDataType);
995 Возвращает CollisionRangeId != INDEX_NONE ? Solver->GetCollisionParticleRsView(CollisionRangeId) : TConstArrayView<Softs::FSolverRotation3>()
```

<a id="sym-112022"></a>

## Chaos::FClothingSimulationCollider::GetOldCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 998 · function

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationCollider::GetOldCollisionTransforms(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 998–1005

```
1000 Вызывает check(Solver)
1001 Вызывает check(Cloth)
1003 Объявляет — const int32 CollisionRangeId = GetCollisionRangeId(Solver, Cloth, CollisionDataType);
1004 Возвращает CollisionRangeId != INDEX_NONE ? Solver->GetOldCollisionTransformsView(CollisionRangeId) : TConstArrayView<Softs::FSolverRigidTransform3>()
```

<a id="sym-112023"></a>

## Chaos::FClothingSimulationCollider::GetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 1007 · function

```
TConstArrayView<FImplicitObjectPtr> Chaos::FClothingSimulationCollider::GetCollisionGeometry(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 1007–1014

```
1009 Вызывает check(Solver)
1010 Вызывает check(Cloth)
1012 Объявляет — const int32 CollisionRangeId = GetCollisionRangeId(Solver, Cloth, CollisionDataType);
1013 Возвращает CollisionRangeId != INDEX_NONE ? Solver->GetCollisionGeometryView(CollisionRangeId) : TConstArrayView<FImplicitObjectPtr>()
```

<a id="sym-112024"></a>

## Chaos::FClothingSimulationCollider::GetCollisionStatus

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 1016 · function

```
TConstArrayView<bool> Chaos::FClothingSimulationCollider::GetCollisionStatus(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

AST · строки 1016–1023

```
1018 Вызывает check(Solver)
1019 Вызывает check(Cloth)
1021 Объявляет — const int32 CollisionRangeId = GetCollisionRangeId(Solver, Cloth, CollisionDataType);
1022 Возвращает CollisionRangeId != INDEX_NONE ? Solver->GetCollisionStatusView(CollisionRangeId) : TConstArrayView<bool>()
```

<a id="sym-112025"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 22 · function

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-112026"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 26 · function

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig(const TArray<TSharedPtr<const FManagedArrayCollection>> & InPropertyCollections)
```

AST · строки 26–30

```
28 Объявляет — constexpr bool bForceDirty = true;
29 Вызывает Initialize(InPropertyCollections, bForceDirty)
```

<a id="sym-112027"></a>

## Chaos::FClothingSimulationConfig::~FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 32 · prototype

```
Chaos::FClothingSimulationConfig::~FClothingSimulationConfig()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112028"></a>

## Chaos::FClothingSimulationConfig::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 34 · function

```
void Chaos::FClothingSimulationConfig::Initialize(const UChaosClothConfig * ClothConfig,const UChaosClothSharedSimConfig * ClothSharedConfig,bool bUseLegacyConfig)
```

AST · строки 34–260

```
36 Объявляет — using namespace ::Chaos::Softs;
37 Объявляет — constexpr ECollectionPropertyFlags NonAnimatablePropertyFlags = ECollectionPropertyFlags::Enabled | ECollectionPropertyFlags::Legacy;
40 Объявляет — constexpr ECollectionPropertyFlags AnimatablePropertyFlags = NonAnimatablePropertyFlags | ECollectionPropertyFlags::Animatable;
44 Вызывает PropertyCollections.Reset(1)
45 Вызывает Properties.Reset(1)
47 Записывает в bIsLegacySingleLOD значение true
48 Объявляет — TSharedPtr<FManagedArrayCollection>& PropertyCollection = PropertyCollections.Add_GetRef(MakeShared<FManagedArrayCollection>());
49 Объявляет — TUniquePtr<Softs::FCollectionPropertyMutableFacade>& Property = Properties.Add_GetRef(MakeUnique<Softs::FCollectionPropertyMutableFacade>(PropertyCollection));
50 Вызывает Property->DefineSchema()
53 Если (ClothSharedConfig)
55   Вызывает Property->AddValue(FClothingSimulationSolver::NumIterationsName, ClothSharedConfig->IterationCount, AnimatablePropertyFlags)
56   Вызывает Property->AddValue(FClothingSimulationSolver::MaxNumIterationsName, ClothSharedConfig->MaxIterationCount, AnimatablePropertyFlags)
57   Вызывает Property->AddValue(FClothingSimulationSolver::NumSubstepsName, ClothSharedConfig->SubdivisionCount, AnimatablePropertyFlags)
61 Если (ClothConfig)
65   Объявляет — float MassValue;
66   Выбор ветви — switch (ClothConfig->MassMode)
68     Ветка EClothMassMode::TotalMass
69       Записывает в MassValue значение ClothConfig->TotalMass
70       Выходит из ближайшего цикла или switch — break;
71     Ветка EClothMassMode::UniformMass
72       Записывает в MassValue значение ClothConfig->UniformMass
73       Выходит из ближайшего цикла или switch — break;
74     Ветка default
75     Ветка EClothMassMode::Density
76       Записывает в MassValue значение ClothConfig->Density
77       Выходит из ближайшего цикла или switch — break;
79   Вызывает Property->AddValue(FClothingSimulationCloth::MassModeName, (int32)ClothConfig->MassMode, NonAnimatablePropertyFlags | ECollectionPropertyFlags::Intrinsic)
80   Вызывает Property->AddValue(FClothingSimulationCloth::MassValueName, MassValue, NonAnimatablePropertyFlags | ECollectionPropertyFlags::Intrinsic)
81   Вызывает Property->AddValue(FClothingSimulationCloth::MinPerParticleMassName, ClothConfig->MinPerParticleMass, NonAnimatablePropertyFlags | ECollectionPropertyFlags::Intrinsic)
85   Если (ClothConfig->EdgeStiffnessWeighted.Low > 0.f || ClothConfig->EdgeStiffnessWeighted.High > 0.f)
87     Объявляет — const int32 EdgeSpringStiffnessIndex = Property->AddProperty(Softs::FPBDEdgeSpringConstraints::EdgeSpringStiffnessName, AnimatablePropertyFlags);
88     Вызывает Property->SetWeightedValue(EdgeSpringStiffnessIndex, ClothConfig->EdgeStiffnessWeighted.Low, ClothConfig->EdgeStiffnessWeighted.High)
89     Вызывает Property->SetStringValue(EdgeSpringStiffnessIndex, TEXT("EdgeStiffness"))
93   Если (ClothConfig->BendingStiffnessWeighted.Low > 0.f || ClothConfig->BendingStiffnessWeighted.High > 0.f || (ClothConfig->bUseBendingElements && (ClothConfig->BucklingStiffnessWeighted.Low > 0.f || ClothConfig->BucklingStiffnessWeighted.High > 0.f)))
96     Если (ClothConfig->bUseBendingElements)
98       Объявляет — const int32 BendingElementStiffnessIndex = Property->AddProperty(Softs::FPBDBendingConstraints::BendingElementStiffnessName, AnimatablePropertyFlags);
99       Вызывает Property->SetWeightedValue(BendingElementStiffnessIndex, ClothConfig->BendingStiffnessWeighted.Low, ClothConfig->BendingStiffnessWeighted.High)
100       Вызывает Property->SetStringValue(BendingElementStiffnessIndex, TEXT("BendingStiffness"))
102       Вызывает Property->AddValue(Softs::FPBDBendingConstraints::BucklingRatioName, ClothConfig->BucklingRatio, AnimatablePropertyFlags)
104       Объявляет — const int32 BucklingStiffnessIndex = Property->AddProperty(Softs::FPBDBendingConstraints::BucklingStiffnessName, AnimatablePropertyFlags);
105       Вызывает Property->SetWeightedValue(BucklingStiffnessIndex, ClothConfig->BucklingStiffnessWeighted.Low, ClothConfig->BucklingStiffnessWeighted.High)
106       Вызывает Property->SetStringValue(BucklingStiffnessIndex, TEXT("BucklingStiffness"))
108       Объявляет — const int32 RestAngleTypeIndex = Property->AddProperty(Softs::FPBDBendingConstraints::RestAngleTypeName, NonAnimatablePropertyFlags);
109       Вызывает Property->SetValue(RestAngleTypeIndex, (int32)Chaos::Softs::FPBDBendingConstraintsBase::ERestAngleConstructionType::FlatnessRatio)
111       Объявляет — const int32 FlatnessRatioIndex = Property->AddProperty(Softs::FPBDBendingConstraints::FlatnessRatioName, NonAnimatablePropertyFlags);
112       Вызывает Property->SetWeightedValue(FlatnessRatioIndex, ClothConfig->FlatnessRatio.Low, ClothConfig->FlatnessRatio.High)
113       Вызывает Property->SetStringValue(FlatnessRatioIndex, TEXT("FlatnessRatio"))
115     Иначе
117       Объявляет — const int32 BendingSpringStiffnessIndex = Property->AddProperty(Softs::FPBDBendingSpringConstraints::BendingSpringStiffnessName, AnimatablePropertyFlags);
118       Вызывает Property->SetWeightedValue(BendingSpringStiffnessIndex, ClothConfig->BendingStiffnessWeighted.Low, ClothConfig->BendingStiffnessWeighted.High)
119       Вызывает Property->SetStringValue(BendingSpringStiffnessIndex, TEXT("BendingStiffness"))
124   Если (ClothConfig->AreaStiffnessWeighted.Low > 0.f || ClothConfig->AreaStiffnessWeighted.High > 0.f)
126     Объявляет — const int32 AreaSpringStiffnessIndex = Property->AddProperty(Softs::FPBDAreaSpringConstraints::AreaSpringStiffnessName, AnimatablePropertyFlags);
127     Вызывает Property->SetWeightedValue(AreaSpringStiffnessIndex, ClothConfig->AreaStiffnessWeighted.Low, ClothConfig->AreaStiffnessWeighted.High)
128     Вызывает Property->SetStringValue(AreaSpringStiffnessIndex, TEXT("AreaStiffness"))
132   Если (ClothConfig->TetherStiffness.Low > 0.f || ClothConfig->TetherStiffness.High > 0.f)
134     Вызывает Property->AddValue(FClothingSimulationCloth::UseGeodesicTethersName, ClothConfig->bUseGeodesicDistance, NonAnimatablePropertyFlags)
136     Объявляет — const int32 TetherStiffnessIndex = Property->AddProperty(Softs::FPBDLongRangeConstraints::TetherStiffnessName, AnimatablePropertyFlags);
137     Вызывает Property->SetWeightedValue(TetherStiffnessIndex, ClothConfig->TetherStiffness.Low, ClothConfig->TetherStiffness.High)
138     Вызывает Property->SetStringValue(TetherStiffnessIndex, TEXT("TetherStiffness"))
140     Объявляет — const int32 TetherScaleIndex = Property->AddProperty(Softs::FPBDLongRangeConstraints::TetherScaleName, AnimatablePropertyFlags);
141     Вызывает Property->SetWeightedValue(TetherScaleIndex, ClothConfig->TetherScale.Low, ClothConfig->TetherScale.High)
142     Вызывает Property->SetStringValue(TetherScaleIndex, TEXT("TetherScale"))
146   Если (ClothConfig->AnimDriveStiffness.Low > 0.f || ClothConfig->AnimDriveStiffness.High > 0.f)
148     Объявляет — const int32 AnimDriveStiffnessIndex = Property->AddProperty(Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, AnimatablePropertyFlags);
149     Вызывает Property->SetWeightedValue(AnimDriveStiffnessIndex, ClothConfig->AnimDriveStiffness.Low, ClothConfig->AnimDriveStiffness.High)
150     Вызывает Property->SetStringValue(AnimDriveStiffnessIndex, TEXT("AnimDriveStiffness"))
152     Объявляет — const int32 AnimDriveDampingIndex = Property->AddProperty(Softs::FPBDAnimDriveConstraint::AnimDriveDampingName, AnimatablePropertyFlags);
153     Вызывает Property->SetWeightedValue(AnimDriveDampingIndex, ClothConfig->AnimDriveDamping.Low, ClothConfig->AnimDriveDamping.High)
154     Вызывает Property->SetStringValue(AnimDriveDampingIndex, TEXT("AnimDriveDamping"))
159   Вызывает Property->AddValue(FClothingSimulationCloth::GravityScaleName, ClothConfig->GravityScale, AnimatablePropertyFlags)
160   Вызывает Property->AddValue(FClothingSimulationCloth::UseGravityOverrideName, ClothConfig->bUseGravityOverride, AnimatablePropertyFlags)
161   Вызывает Property->AddValue(FClothingSimulationCloth::GravityOverrideName, FVector3f(ClothConfig->Gravity), AnimatablePropertyFlags)
166   Вызывает Property->AddValue(FClothingSimulationCloth::VelocityScaleSpaceName, (int32)ClothConfig->VelocityScaleSpace, AnimatablePropertyFlags)
167   Вызывает Property->AddValue(FClothingSimulationCloth::LinearVelocityScaleName, FVector3f(ClothConfig->LinearVelocityScale), AnimatablePropertyFlags)
168   Вызывает Property->AddValue(FClothingSimulationCloth::AngularVelocityScaleName, ClothConfig->AngularVelocityScale, AnimatablePropertyFlags)
169   Вызывает Property->AddValue(FClothingSimulationCloth::FictitiousAngularScaleName, ClothConfig->FictitiousAngularScale, AnimatablePropertyFlags)
170   Вызывает Property->AddValue(FClothingSimulationCloth::FictitiousForcesModelName, (int32)ClothConfig->FictitiousForcesModel, AnimatablePropertyFlags)
172   Объявляет — static const FVector3f DefaultLinearClamp = { TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max() };
173   Вызывает Property->AddValue(FClothingSimulationCloth::MaxLinearVelocityName, ClothConfig->bEnableLinearVelocityClamping ? ClothConfig->MaxLinearVelocity : DefaultLinearClamp, AnimatablePropertyFlags)
174   Вызывает Property->AddValue(FClothingSimulationCloth::MaxLinearAccelerationName, ClothConfig->bEnableLinearAccelerationClamping ? ClothConfig->MaxLinearAcceleration : DefaultLinearClamp, AnimatablePropertyFlags)
175   Вызывает Property->AddValue(FClothingSimulationCloth::MaxAngularVelocityName, ClothConfig->bEnableAngularVelocityClamping ? ClothConfig->MaxAngularVelocity : TNumericLimits<float>::Max(), AnimatablePropertyFlags)
176   Вызывает Property->AddValue(FClothingSimulationCloth::MaxAngularAccelerationName, ClothConfig->bEnableAngularAccelerationClamping ? ClothConfig->MaxAngularAcceleration : TNumericLimits<float>::Max(), AnimatablePropertyFlags)
180   Вызывает Property->AddValue(FClothingSimulationCloth::UsePointBasedWindModelName, ClothConfig->bUsePointBasedWindModel, NonAnimatablePropertyFlags)
182   Объявляет — const int32 DragIndex = Property->AddProperty(Softs::FVelocityAndPressureField::DragName, AnimatablePropertyFlags);
183   Вызывает Property->SetWeightedValue(DragIndex, ClothConfig->Drag.Low, ClothConfig->Drag.High)
184   Вызывает Property->SetStringValue(DragIndex, TEXT("Drag"))
186   Если (ClothConfig->bEnableOuterDrag)
188     Объявляет — const int32 OuterDragIndex = Property->AddProperty(Softs::FVelocityAndPressureField::OuterDragName, AnimatablePropertyFlags);
189     Вызывает Property->SetWeightedValue(OuterDragIndex, ClothConfig->OuterDrag.Low, ClothConfig->OuterDrag.High)
190     Вызывает Property->SetStringValue(OuterDragIndex, TEXT("OuterDrag"))
193   Объявляет — const int32 LiftIndex = Property->AddProperty(Softs::FVelocityAndPressureField::LiftName, AnimatablePropertyFlags);
194   Вызывает Property->SetWeightedValue(LiftIndex, ClothConfig->Lift.Low, ClothConfig->Lift.High)
195   Вызывает Property->SetStringValue(LiftIndex, TEXT("Lift"))
197   Если (ClothConfig->bEnableOuterLift)
199     Объявляет — const int32 OuterLiftIndex = Property->AddProperty(Softs::FVelocityAndPressureField::OuterLiftName, AnimatablePropertyFlags);
200     Вызывает Property->SetWeightedValue(OuterLiftIndex, ClothConfig->OuterLift.Low, ClothConfig->OuterLift.High)
201     Вызывает Property->SetStringValue(OuterLiftIndex, TEXT("OuterLift"))
204   Объявляет — constexpr float AirDensity = 1.225f;
205   Вызывает Property->AddValue(Softs::FVelocityAndPressureField::FluidDensityName, AirDensity, AnimatablePropertyFlags)
207   Вызывает Property->AddValue(Softs::FVelocityAndPressureField::WindVelocityName, FVector3f(0.f), AnimatablePropertyFlags)
212   Объявляет — const int32 PressureIndex = Property->AddProperty(Softs::FVelocityAndPressureField::PressureName, AnimatablePropertyFlags);
213   Вызывает Property->SetWeightedValue(PressureIndex, ClothConfig->Pressure.Low, ClothConfig->Pressure.High)
214   Вызывает Property->SetStringValue(PressureIndex, TEXT("Pressure"))
218   Вызывает Property->AddValue(FClothingSimulationCloth::DampingCoefficientName, ClothConfig->DampingCoefficient, AnimatablePropertyFlags)
219   Вызывает Property->AddValue(FClothingSimulationCloth::LocalDampingCoefficientName, ClothConfig->LocalDampingCoefficient, AnimatablePropertyFlags)
222   Вызывает Property->AddValue(FClothingSimulationCloth::CollisionThicknessName, ClothConfig->CollisionThickness, AnimatablePropertyFlags)
223   Вызывает Property->AddValue(FClothingSimulationCloth::FrictionCoefficientName, ClothConfig->FrictionCoefficient, AnimatablePropertyFlags)
224   Вызывает Property->AddValue(FClothingSimulationCloth::UseCCDName, ClothConfig->bUseCCD, AnimatablePropertyFlags)
225   Вызывает Property->AddValue(Softs::FPBDCollisionSpringConstraints::UseSelfCollisionsName, ClothConfig->bUseSelfCollisions, NonAnimatablePropertyFlags)
226   Вызывает Property->AddValue(Softs::FPBDCollisionSpringConstraints::SelfCollisionThicknessName, ClothConfig->SelfCollisionThickness, NonAnimatablePropertyFlags)
227   Вызывает Property->AddValue(Softs::FPBDTriangleMeshCollisions::UseSelfIntersectionsName, ClothConfig->bUseSelfIntersections, NonAnimatablePropertyFlags)
228   Вызывает Property->AddValue(Softs::FPBDCollisionSpringConstraints::SelfCollisionFrictionName, ClothConfig->SelfCollisionFriction, NonAnimatablePropertyFlags)
230   Если (ClothConfig->bUseSelfCollisionSpheres)
232     Вызывает Property->AddValue(Softs::FPBDSelfCollisionSphereConstraints::SelfCollisionSphereRadiusName, ClothConfig->SelfCollisionSphereRadius, NonAnimatablePropertyFlags)
233     Вызывает Property->AddValue(Softs::FPBDSelfCollisionSphereConstraints::SelfCollisionSphereStiffnessName, ClothConfig->SelfCollisionSphereStiffness, AnimatablePropertyFlags)
234     Вызывает Property->AddStringValue(Softs::FPBDSelfCollisionSphereConstraints::SelfCollisionSphereSetNameName, Softs::FPBDSelfCollisionSphereConstraints::SelfCollisionSphereSetNameName.ToString(), NonAnimatablePropertyFlags)
239   Объявляет — const int32 MaxDistanceIndex = Property->AddProperty(Softs::FPBDSphericalConstraint::MaxDistanceName, AnimatablePropertyFlags);
240   Вызывает Property->SetWeightedValue(MaxDistanceIndex, 0.f, 1.f)
241   Вызывает Property->SetStringValue(MaxDistanceIndex, TEXT("MaxDistance"))
246   Объявляет — const int32 BackstopDistanceIndex = Property->AddProperty(Softs::FPBDSphericalBackstopConstraint::BackstopDistanceName, AnimatablePropertyFlags);
247   Вызывает Property->SetWeightedValue(BackstopDistanceIndex, 0.f, 1.f)
248   Вызывает Property->SetStringValue(BackstopDistanceIndex, TEXT("BackstopDistance"))
250   Объявляет — const int32 BackstopRadiusIndex = Property->AddProperty(Softs::FPBDSphericalBackstopConstraint::BackstopRadiusName, AnimatablePropertyFlags);
251   Вызывает Property->SetWeightedValue(BackstopRadiusIndex, 0.f, 1.f)
252   Вызывает Property->SetStringValue(BackstopRadiusIndex, TEXT("BackstopRadius"))
254   Вызывает Property->AddValue(Softs::FPBDSphericalBackstopConstraint::UseLegacyBackstopName, ClothConfig->bUseLegacyBackstop, NonAnimatablePropertyFlags)
259 Вызывает Property->AddValue(UseLegacyConfigName, bUseLegacyConfig, NonAnimatablePropertyFlags)
```

<a id="sym-112029"></a>

## Chaos::FClothingSimulationConfig::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 262 · function

```
void Chaos::FClothingSimulationConfig::Initialize(const TArray<TSharedPtr<const FManagedArrayCollection>> & InPropertyCollections,bool bForceDirty,int32 LODIndex)
```

AST · строки 262–290

```
264 Если (LODIndex != INDEX_NONE && !InPropertyCollections.IsValidIndex(LODIndex))
266   Завершает вызов без значения
268 Вызывает PropertyCollections.SetNum(InPropertyCollections.Num())
269 Вызывает Properties.SetNum(InPropertyCollections.Num())
271 Объявляет — const int32 StartIndex = (LODIndex != INDEX_NONE) ? LODIndex : 0;
272 Объявляет — const int32 EndIndex = (LODIndex != INDEX_NONE) ? LODIndex : InPropertyCollections.Num() - 1;
274 Цикл — for (int32 Index = StartIndex; Index <= EndIndex; ++Index)
276   Объявляет — const TSharedPtr<const FManagedArrayCollection>& InPropertyCollection = InPropertyCollections[Index];
277   Объявляет — ::Chaos::Softs::FCollectionPropertyConstFacade InPropertyFacade(InPropertyCollection);
278   Если (bForceDirty || InPropertyFacade.IsDirty())
280     Объявляет — TSharedPtr<FManagedArrayCollection>& PropertyCollection = PropertyCollections[Index];
281     Объявляет — TUniquePtr<Softs::FCollectionPropertyMutableFacade>& Property = Properties[Index];
282     Если (!PropertyCollection || !Property)
284       Записывает в PropertyCollection значение MakeShared<FManagedArrayCollection>()
285       Записывает в Property значение MakeUnique<Softs::FCollectionPropertyMutableFacade>(PropertyCollection)
287     Вызывает Property->Copy(*InPropertyCollection)
```

<a id="sym-112030"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 292 · function

```
const Softs::FCollectionPropertyConstFacade & Chaos::FClothingSimulationConfig::GetProperties(int32 LODIndex) const
```

Границы Ctags · строки 292–295

```
294 Возвращает bIsLegacySingleLOD ? *Properties[0] : *Properties[LODIndex]
```

<a id="sym-112031"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationConfig.cpp, строка 297 · function

```
Softs::FCollectionPropertyFacade & Chaos::FClothingSimulationConfig::GetProperties(int32 LODIndex)
```

Границы Ctags · строки 297–300

```
299 Возвращает bIsLegacySingleLOD ? *Properties[0] : *Properties[LODIndex]
```

<a id="sym-112032"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::FClothingSimulationDefaultAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 9 · function

```
Chaos::FClothingSimulationDefaultAccessoryMesh::FClothingSimulationDefaultAccessoryMesh(const FClothingSimulationMesh & InMesh,const int32 InLODIndex)
```

AST · строки 9–13

```
10 Инициализирует — : FClothingSimulationAccessoryMesh(InMesh, DefaultAccessoryMeshName) , LODIndex(InLODIndex)
12 Пустое тело функции.
```

<a id="sym-112033"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::~FClothingSimulationDefaultAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 15 · prototype

```
Chaos::FClothingSimulationDefaultAccessoryMesh::~FClothingSimulationDefaultAccessoryMesh()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112034"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 17 · function

```
int32 Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPoints() const
```

Возвращает результат Mesh.GetNumPoints с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Mesh.GetNumPoints(LODIndex)
```

<a id="sym-112035"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 22 · function

```
int32 Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPatternPoints() const
```

Возвращает результат Mesh.GetNumPatternPoints с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Mesh.GetNumPatternPoints(LODIndex)
```

<a id="sym-112036"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 27 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetPositions() const
```

Возвращает результат Mesh.GetPositions с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Mesh.GetPositions(LODIndex)
```

<a id="sym-112037"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 32 · function

```
TConstArrayView<FVector2f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetPatternPositions() const
```

Возвращает результат Mesh.GetPatternPositions с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Mesh.GetPatternPositions(LODIndex)
```

<a id="sym-112038"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 37 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetNormals() const
```

Возвращает результат Mesh.GetNormals с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Mesh.GetNormals(LODIndex)
```

<a id="sym-112039"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 42 · function

```
TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationDefaultAccessoryMesh::GetBoneData() const
```

Возвращает результат Mesh.GetBoneData с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Mesh.GetBoneData(LODIndex)
```

<a id="sym-112040"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::FindMorphTargetByName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 47 · function

```
int32 Chaos::FClothingSimulationDefaultAccessoryMesh::FindMorphTargetByName(const FString & Name) const
```

Возвращает результат Mesh.FindMorphTargetByName с аргументами LODIndex, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Mesh.FindMorphTargetByName(LODIndex, Name)
```

<a id="sym-112041"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 52 · function

```
TConstArrayView<FString> Chaos::FClothingSimulationDefaultAccessoryMesh::GetAllMorphTargetNames() const
```

Возвращает результат Mesh.GetAllMorphTargetNames с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Mesh.GetAllMorphTargetNames(LODIndex)
```

<a id="sym-112042"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetPositionDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 57 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetPositionDeltas(int32 MorphTargetIndex) const
```

Возвращает результат Mesh.GetMorphTargetPositionDeltas с аргументами LODIndex, MorphTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Mesh.GetMorphTargetPositionDeltas(LODIndex, MorphTargetIndex)
```

<a id="sym-112043"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 62 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetTangentZDeltas(int32 MorphTargetIndex) const
```

Возвращает результат Mesh.GetMorphTargetTangentZDeltas с аргументами LODIndex, MorphTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Mesh.GetMorphTargetTangentZDeltas(LODIndex, MorphTargetIndex)
```

<a id="sym-112044"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.cpp, строка 67 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetIndices(int32 MorphTargetIndex) const
```

Возвращает результат Mesh.GetMorphTargetIndices с аргументами LODIndex, MorphTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Mesh.GetMorphTargetIndices(LODIndex, MorphTargetIndex)
```

<a id="sym-112045"></a>

## UChaosClothingSimulationFactory::CreateSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 12 · function

```
IClothingSimulationInterface * UChaosClothingSimulationFactory::CreateSimulation() const
```

AST с фрагментами · строки 12–17

```
14 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") return new Chaos::FClothingSimulation();
16 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112046"></a>

## UChaosClothingSimulationFactory::DestroySimulation

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 19 · function

```
void UChaosClothingSimulationFactory::DestroySimulation(IClothingSimulationInterface * InSimulation) const
```

AST · строки 19–22

```
21 Операция — delete InSimulation
```

<a id="sym-112047"></a>

## UChaosClothingSimulationFactory::SupportsAsset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 24 · function

```
bool UChaosClothingSimulationFactory::SupportsAsset(const UClothingAssetBase * InAsset) const
```

AST · строки 24–27

```
26 Возвращает Cast<UClothingAssetCommon>(InAsset) != nullptr
```

<a id="sym-112048"></a>

## UChaosClothingSimulationFactory::SupportsRuntimeInteraction

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 29 · function

```
bool UChaosClothingSimulationFactory::SupportsRuntimeInteraction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-112049"></a>

## UChaosClothingSimulationFactory::CreateInteractor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 34 · function

```
UClothingSimulationInteractor * UChaosClothingSimulationFactory::CreateInteractor()
```

AST · строки 34–37

```
36 Возвращает NewObject<UChaosClothingSimulationInteractor>(GetTransientPackage())
```

<a id="sym-112050"></a>

## UChaosClothingSimulationFactory::GetClothConfigClasses

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 39 · function

```
TArrayView<const TSubclassOf<UClothConfigBase>> UChaosClothingSimulationFactory::GetClothConfigClasses() const
```

AST · строки 39–47

```
41 Объявляет — static const TArray<TSubclassOf<UClothConfigBase>> ClothConfigClasses( { TSubclassOf<UClothConfigBase>(UChaosClothConfig::StaticClass()), TSubclassOf<UClothConfigBase>(UChaosClothSharedSimConfig::StaticClass()) });
46 Возвращает ClothConfigClasses
```

<a id="sym-112051"></a>

## UChaosClothingSimulationFactory::GetWeightMapTargetEnum

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationFactory.cpp, строка 49 · function

```
const UEnum * UChaosClothingSimulationFactory::GetWeightMapTargetEnum() const
```

AST · строки 49–52

```
51 Возвращает StaticEnum<EChaosWeightMapTarget>()
```

<a id="sym-112052"></a>

## UChaosClothingInteractor::Sync

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 27 · function

```
void UChaosClothingInteractor::Sync(IClothingSimulationInterface * Simulation)
```

AST с фрагментами · строки 27–53

```
29 Вызывает check(Simulation)
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothingInteractor_Sync)
32 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.")
47 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Call to base class' sync PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") UClothingInteractor::Sync(static_cast<IClothingSimulation*>(Simulation));
52 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112053"></a>

## UChaosClothingInteractor::SetMaterialLinear

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 55 · function

```
void UChaosClothingInteractor::SetMaterialLinear(float EdgeStiffnessLinear,float BendingStiffnessLinear,float AreaStiffnessLinear)
```

AST · строки 55–67

```
57 Объявляет — const FVector2f EdgeStiffness((FMath::Clamp(FMath::Loge(EdgeStiffnessLinear) * ChaosClothingInteractor::InvStiffnessLogBase + 1.f, 0.f, 1.f)), 1.f);
58 Объявляет — const FVector2f BendingStiffness((FMath::Clamp(FMath::Loge(BendingStiffnessLinear) * ChaosClothingInteractor::InvStiffnessLogBase + 1.f, 0.f, 1.f)), 1.f);
59 Объявляет — const FVector2f AreaStiffness((FMath::Clamp(FMath::Loge(AreaStiffnessLinear) * ChaosClothingInteractor::InvStiffnessLogBase + 1.f, 0.f, 1.f)), 1.f);
61 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([EdgeStiffness, BendingStiffness, AreaStiffness](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDEdgeSpringConstraints::EdgeSpringStiffnessName, EdgeStiffness); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingSpringConstraints::BendingSpringStiffnessName, BendingStiffness); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAreaSpringConstraints::AreaSpringStiffnessName, AreaStiffness); }))
```

<a id="sym-112054"></a>

## UChaosClothingInteractor::SetMaterialLinear::__anon37fb0ffc0102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 62 · function

```
UChaosClothingInteractor::SetMaterialLinear::__anon37fb0ffc0102(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [EdgeStiffness, BendingStiffness, AreaStiffness]
63 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDEdgeSpringConstraints::EdgeSpringStiffnessName, EdgeStiffness)
64 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingSpringConstraints::BendingSpringStiffnessName, BendingStiffness)
65 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAreaSpringConstraints::AreaSpringStiffnessName, AreaStiffness)
```

<a id="sym-112055"></a>

## UChaosClothingInteractor::SetMaterial

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 69 · function

```
void UChaosClothingInteractor::SetMaterial(FVector2D EdgeStiffness,FVector2D BendingStiffness,FVector2D AreaStiffness)
```

AST · строки 69–77

```
71 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([EdgeStiffness, BendingStiffness, AreaStiffness](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDEdgeSpringConstraints::EdgeSpringStiffnessName, FVector2f(EdgeStiffness)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingSpringConstraints::BendingSpringStiffnessName, FVector2f(BendingStiffness)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAreaSpringConstraints::AreaSpringStiffnessName, FVector2f(AreaStiffness)); }))
```

<a id="sym-112056"></a>

## UChaosClothingInteractor::SetMaterial::__anon37fb0ffc0202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 72 · function

```
UChaosClothingInteractor::SetMaterial::__anon37fb0ffc0202(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [EdgeStiffness, BendingStiffness, AreaStiffness]
73 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDEdgeSpringConstraints::EdgeSpringStiffnessName, FVector2f(EdgeStiffness))
74 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingSpringConstraints::BendingSpringStiffnessName, FVector2f(BendingStiffness))
75 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAreaSpringConstraints::AreaSpringStiffnessName, FVector2f(AreaStiffness))
```

<a id="sym-112057"></a>

## UChaosClothingInteractor::SetMaterialBuckling

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 79 · function

```
void UChaosClothingInteractor::SetMaterialBuckling(FVector2D BucklingRatio,FVector2D BucklingStiffness)
```

AST · строки 79–86

```
81 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([BucklingRatio, BucklingStiffness](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FPBDBendingConstraints::BucklingRatioName, (float)BucklingRatio[0]); // TODO: Make BuckingRatio weighted Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingConstraints::BucklingStiffnessName, FVector2f(BucklingStiffness)); }))
```

<a id="sym-112058"></a>

## UChaosClothingInteractor::SetMaterialBuckling::__anon37fb0ffc0302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 82 · function

```
UChaosClothingInteractor::SetMaterialBuckling::__anon37fb0ffc0302(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [BucklingRatio, BucklingStiffness]
83 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FPBDBendingConstraints::BucklingRatioName, (float)BucklingRatio[0])
84 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDBendingConstraints::BucklingStiffnessName, FVector2f(BucklingStiffness))
```

<a id="sym-112059"></a>

## UChaosClothingInteractor::SetLongRangeAttachmentLinear

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 88 · function

```
void UChaosClothingInteractor::SetLongRangeAttachmentLinear(float TetherStiffnessLinear,float TetherScale)
```

AST · строки 88–97

```
91 Объявляет — const FVector2f TetherStiffness((FMath::Clamp(FMath::Loge(TetherStiffnessLinear) * ChaosClothingInteractor::InvStiffnessLogBase + 1.f, 0.f, 1.f)), 1.f);
92 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([TetherStiffness, TetherScale](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherStiffnessName, TetherStiffness); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherScaleName, FVector2f(TetherScale)); }))
```

<a id="sym-112060"></a>

## UChaosClothingInteractor::SetLongRangeAttachmentLinear::__anon37fb0ffc0402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 93 · function

```
UChaosClothingInteractor::SetLongRangeAttachmentLinear::__anon37fb0ffc0402(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [TetherStiffness, TetherScale]
94 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherStiffnessName, TetherStiffness)
95 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherScaleName, FVector2f(TetherScale))
```

<a id="sym-112061"></a>

## UChaosClothingInteractor::SetLongRangeAttachment

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 99 · function

```
void UChaosClothingInteractor::SetLongRangeAttachment(FVector2D TetherStiffness,FVector2D TetherScale)
```

AST · строки 99–106

```
101 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([TetherStiffness, TetherScale](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherStiffnessName, FVector2f(TetherStiffness)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherScaleName, FVector2f(TetherScale)); }))
```

<a id="sym-112062"></a>

## UChaosClothingInteractor::SetLongRangeAttachment::__anon37fb0ffc0502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 102 · function

```
UChaosClothingInteractor::SetLongRangeAttachment::__anon37fb0ffc0502(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 102–105

```
101 Захват лямбды — [TetherStiffness, TetherScale]
103 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherStiffnessName, FVector2f(TetherStiffness))
104 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDLongRangeConstraints::TetherScaleName, FVector2f(TetherScale))
```

<a id="sym-112063"></a>

## UChaosClothingInteractor::SetCollision

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 108 · function

```
void UChaosClothingInteractor::SetCollision(float CollisionThickness,float FrictionCoefficient,bool bUseCCD,float SelfCollisionThickness)
```

AST · строки 108–117

```
110 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([CollisionThickness, FrictionCoefficient, bUseCCD, SelfCollisionThickness](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::CollisionThicknessName, CollisionThickness); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::FrictionCoefficientName, FrictionCoefficient); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::UseCCDName, bUseCCD); Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FPBDCollisionSpringConstraints::SelfCollisionThicknessName, SelfCollisionThickness); }))
```

<a id="sym-112064"></a>

## UChaosClothingInteractor::SetCollision::__anon37fb0ffc0602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 111 · function

```
UChaosClothingInteractor::SetCollision::__anon37fb0ffc0602(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [CollisionThickness, FrictionCoefficient, bUseCCD, SelfCollisionThickness]
112 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::CollisionThicknessName, CollisionThickness)
113 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::FrictionCoefficientName, FrictionCoefficient)
114 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::UseCCDName, bUseCCD)
115 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FPBDCollisionSpringConstraints::SelfCollisionThicknessName, SelfCollisionThickness)
```

<a id="sym-112065"></a>

## UChaosClothingInteractor::SetBackstop

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 119 · function

```
void UChaosClothingInteractor::SetBackstop(bool bEnabled)
```

AST · строки 119–125

```
121 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([bEnabled](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetEnabled(Chaos::Softs::FPBDSphericalBackstopConstraint::BackstopRadiusName, bEnabled); // BackstopRadius controls whether the backstop is enabled or not }))
```

<a id="sym-112066"></a>

## UChaosClothingInteractor::SetBackstop::__anon37fb0ffc0702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 122 · function

```
UChaosClothingInteractor::SetBackstop::__anon37fb0ffc0702(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [bEnabled]
123 Вызывает Config->GetProperties(LODIndex).SetEnabled(Chaos::Softs::FPBDSphericalBackstopConstraint::BackstopRadiusName, bEnabled)
```

<a id="sym-112067"></a>

## UChaosClothingInteractor::SetDamping

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 126 · function

```
void UChaosClothingInteractor::SetDamping(float DampingCoefficient,float LocalDampingCoefficient)
```

AST · строки 126–133

```
128 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([DampingCoefficient, LocalDampingCoefficient](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::DampingCoefficientName, DampingCoefficient); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::LocalDampingCoefficientName, LocalDampingCoefficient); }))
```

<a id="sym-112068"></a>

## UChaosClothingInteractor::SetDamping::__anon37fb0ffc0802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 129 · function

```
UChaosClothingInteractor::SetDamping::__anon37fb0ffc0802(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [DampingCoefficient, LocalDampingCoefficient]
130 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::DampingCoefficientName, DampingCoefficient)
131 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::LocalDampingCoefficientName, LocalDampingCoefficient)
```

<a id="sym-112069"></a>

## UChaosClothingInteractor::SetAerodynamics

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 135 · function

```
void UChaosClothingInteractor::SetAerodynamics(float DragCoefficient,float LiftCoefficient,FVector WindVelocity)
```

AST · строки 135–146

```
137 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([DragCoefficient, LiftCoefficient, WindVelocity](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { constexpr float AirDensity = 1.225f; constexpr float WorldScale = 100.f; // Unreal's world unit is the cm Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::DragName, FVector2f(DragCoefficient)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::LiftName, FVector2f(LiftCoefficient)); Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::FluidDensityName, AirDensity); Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::WindVelocityName, FVector3f(WindVelocity) / WorldScale); }))
```

<a id="sym-112070"></a>

## UChaosClothingInteractor::SetAerodynamics::__anon37fb0ffc0902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 138 · function

```
UChaosClothingInteractor::SetAerodynamics::__anon37fb0ffc0902(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 138–145

```
137 Захват лямбды — [DragCoefficient, LiftCoefficient, WindVelocity]
139 Объявляет — constexpr float AirDensity = 1.225f;
140 Объявляет — constexpr float WorldScale = 100.f;
141 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::DragName, FVector2f(DragCoefficient))
142 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::LiftName, FVector2f(LiftCoefficient))
143 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::FluidDensityName, AirDensity)
144 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::WindVelocityName, FVector3f(WindVelocity) / WorldScale)
```

<a id="sym-112071"></a>

## UChaosClothingInteractor::SetWind

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 148 · function

```
void UChaosClothingInteractor::SetWind(FVector2D Drag,FVector2D Lift,float AirDensity,FVector WindVelocity,FVector2D OuterDrag,FVector2D OuterLift)
```

AST · строки 148–160

```
150 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([Drag, Lift, AirDensity, WindVelocity, OuterDrag, OuterLift](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { constexpr float WorldScale = 100.f; // Unreal's world unit is the cm Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::DragName, FVector2f(Drag)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::OuterDragName, FVector2f(OuterDrag)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::LiftName, FVector2f(Lift)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::OuterLiftName, FVector2f(OuterLift)); Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::FluidDensityName, (float)AirDensity * FMath::Cube(WorldScale)); // AirDensity is here in kg/cm^3 for legacy reason but must be in kg/m^3 in the config UI Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::WindVelocityName, FVector3f(WindVelocity) / WorldScale); }))
```

<a id="sym-112072"></a>

## UChaosClothingInteractor::SetWind::__anon37fb0ffc0a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 151 · function

```
UChaosClothingInteractor::SetWind::__anon37fb0ffc0a02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 151–159

```
150 Захват лямбды — [Drag, Lift, AirDensity, WindVelocity, OuterDrag, OuterLift]
152 Объявляет — constexpr float WorldScale = 100.f;
153 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::DragName, FVector2f(Drag))
154 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::OuterDragName, FVector2f(OuterDrag))
155 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::LiftName, FVector2f(Lift))
156 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::OuterLiftName, FVector2f(OuterLift))
157 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::FluidDensityName, (float)AirDensity * FMath::Cube(WorldScale))
158 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::Softs::FVelocityAndPressureField::WindVelocityName, FVector3f(WindVelocity) / WorldScale)
```

<a id="sym-112073"></a>

## UChaosClothingInteractor::SetPressure

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 162 · function

```
void UChaosClothingInteractor::SetPressure(FVector2D Pressure)
```

AST · строки 162–168

```
164 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([Pressure](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::PressureName, FVector2f(Pressure)); }))
```

<a id="sym-112074"></a>

## UChaosClothingInteractor::SetPressure::__anon37fb0ffc0b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 165 · function

```
UChaosClothingInteractor::SetPressure::__anon37fb0ffc0b02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [Pressure]
166 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FVelocityAndPressureField::PressureName, FVector2f(Pressure))
```

<a id="sym-112075"></a>

## UChaosClothingInteractor::SetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 170 · function

```
void UChaosClothingInteractor::SetGravity(float GravityScale,bool bIsGravityOverridden,FVector GravityOverride)
```

AST · строки 170–178

```
172 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([GravityScale, bIsGravityOverridden, GravityOverride](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::GravityScaleName, GravityScale); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::UseGravityOverrideName, bIsGravityOverridden); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::GravityOverrideName, FVector3f(GravityOverride)); }))
```

<a id="sym-112076"></a>

## UChaosClothingInteractor::SetGravity::__anon37fb0ffc0c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 173 · function

```
UChaosClothingInteractor::SetGravity::__anon37fb0ffc0c02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 173–177

```
172 Захват лямбды — [GravityScale, bIsGravityOverridden, GravityOverride]
174 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::GravityScaleName, GravityScale)
175 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::UseGravityOverrideName, bIsGravityOverridden)
176 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::GravityOverrideName, FVector3f(GravityOverride))
```

<a id="sym-112077"></a>

## UChaosClothingInteractor::SetAnimDriveLinear

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 180 · function

```
void UChaosClothingInteractor::SetAnimDriveLinear(float AnimDriveStiffnessLinear)
```

AST · строки 180–191

```
183 Объявляет — const FVector2f AnimDriveStiffness(0.f, FMath::Clamp(FMath::Loge(AnimDriveStiffnessLinear) * ChaosClothingInteractor::InvStiffnessLogBase + 1.f, 0.f, 1.f));
184 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([AnimDriveStiffness](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { // The Anim Drive stiffness Low value needs to be 0 in order to keep backward compatibility with existing mask (this wouldn't be an issue if this property had no legacy mask) static const FVector2f AnimDriveDamping(0.f, 1.f); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, AnimDriveStiffness); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveDampingName, AnimDriveDamping); }))
```

<a id="sym-112078"></a>

## UChaosClothingInteractor::SetAnimDriveLinear::__anon37fb0ffc0d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 185 · function

```
UChaosClothingInteractor::SetAnimDriveLinear::__anon37fb0ffc0d02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 185–190

```
184 Захват лямбды — [AnimDriveStiffness]
187 Объявляет — static const FVector2f AnimDriveDamping(0.f, 1.f);
188 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, AnimDriveStiffness)
189 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveDampingName, AnimDriveDamping)
```

<a id="sym-112079"></a>

## UChaosClothingInteractor::SetAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 193 · function

```
void UChaosClothingInteractor::SetAnimDrive(FVector2D AnimDriveStiffness,FVector2D AnimDriveDamping)
```

AST · строки 193–200

```
195 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([AnimDriveStiffness, AnimDriveDamping](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, FVector2f(AnimDriveStiffness)); Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveDampingName, FVector2f(AnimDriveDamping)); }))
```

<a id="sym-112080"></a>

## UChaosClothingInteractor::SetAnimDrive::__anon37fb0ffc0e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 196 · function

```
UChaosClothingInteractor::SetAnimDrive::__anon37fb0ffc0e02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [AnimDriveStiffness, AnimDriveDamping]
197 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, FVector2f(AnimDriveStiffness))
198 Вызывает Config->GetProperties(LODIndex).SetWeightedFloatValue(Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveDampingName, FVector2f(AnimDriveDamping))
```

<a id="sym-112081"></a>

## UChaosClothingInteractor::SetVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 202 · function

```
void UChaosClothingInteractor::SetVelocityScale(FVector LinearVelocityScale,float AngularVelocityScale,float FictitiousAngularScale)
```

AST · строки 202–210

```
204 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([LinearVelocityScale, AngularVelocityScale, FictitiousAngularScale](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::LinearVelocityScaleName, FVector3f(LinearVelocityScale)); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::AngularVelocityScaleName, AngularVelocityScale); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::FictitiousAngularScaleName, FictitiousAngularScale); }))
```

<a id="sym-112082"></a>

## UChaosClothingInteractor::SetVelocityScale::__anon37fb0ffc0f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 205 · function

```
UChaosClothingInteractor::SetVelocityScale::__anon37fb0ffc0f02(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 205–209

```
204 Захват лямбды — [LinearVelocityScale, AngularVelocityScale, FictitiousAngularScale]
206 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::LinearVelocityScaleName, FVector3f(LinearVelocityScale))
207 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::AngularVelocityScaleName, AngularVelocityScale)
208 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::FictitiousAngularScaleName, FictitiousAngularScale)
```

<a id="sym-112083"></a>

## UChaosClothingInteractor::SetVelocityClamps

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 212 · function

```
void UChaosClothingInteractor::SetVelocityClamps(bool bEnableLinearVelocityClamping,FVector MaxLinearVelocity,bool bEnableLinearAccelerationClamping,FVector MaxLinearAcceleration,bool bEnableAngularVelocityClamping,float MaxAngularVelocity,bool bEnableAngularAccelerationClamping,float MaxAngularAcceleration)
```

AST · строки 212–223

```
215 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([bEnableLinearVelocityClamping, MaxLinearVelocity, bEnableLinearAccelerationClamping, MaxLinearAcceleration, bEnableAngularVelocityClamping, MaxAngularVelocity, bEnableAngularAccelerationClamping, MaxAngularAcceleration](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { static const FVector3f DefaultLinearClamp = { TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max() }; Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxLinearVelocityName, bEnableLinearVelocityClamping ? FVector3f(MaxLinearVelocity) : DefaultLinearClamp); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxLinearAccelerationName, bEnableLinearAccelerationClamping ? FVector3f(MaxLinearAcceleration) : DefaultLinearClamp); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxAngularVelocityName, bEnableAngularVelocityClamping ? MaxAngularVelocity : TNumericLimits<float>::Max()); Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxAngularAccelerationName, bEnableAngularAccelerationClamping ? MaxAngularAcceleration : TNumericLimits<float>::Max()); }))
```

<a id="sym-112084"></a>

## UChaosClothingInteractor::SetVelocityClamps::__anon37fb0ffc1002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 216 · function

```
UChaosClothingInteractor::SetVelocityClamps::__anon37fb0ffc1002(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [bEnableLinearVelocityClamping, MaxLinearVelocity, bEnableLinearAccelerationClamping, MaxLinearAcceleration, bEnableAngularVelocityClamping, MaxAngularVelocity, bEnableAngularAccelerationClamping, MaxAngularAcceleration]
217 Объявляет — static const FVector3f DefaultLinearClamp = { TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max() };
218 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxLinearVelocityName, bEnableLinearVelocityClamping ? FVector3f(MaxLinearVelocity) : DefaultLinearClamp)
219 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxLinearAccelerationName, bEnableLinearAccelerationClamping ? FVector3f(MaxLinearAcceleration) : DefaultLinearClamp)
220 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxAngularVelocityName, bEnableAngularVelocityClamping ? MaxAngularVelocity : TNumericLimits<float>::Max())
221 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationCloth::MaxAngularAccelerationName, bEnableAngularAccelerationClamping ? MaxAngularAcceleration : TNumericLimits<float>::Max())
```

<a id="sym-112085"></a>

## UChaosClothingInteractor::ResetAndTeleport

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 225 · function

```
void UChaosClothingInteractor::ResetAndTeleport(bool bReset,bool bTeleport)
```

AST · строки 225–241

```
227 Если (bReset)
229   Вызывает Commands.Add(Chaos::Internal::FClothingInteractorCommand::CreateLambda([](Chaos::FClothingSimulationCloth* Cloth) { Cloth->Reset(); }))
234 Если (bTeleport)
236   Вызывает Commands.Add(Chaos::Internal::FClothingInteractorCommand::CreateLambda([](Chaos::FClothingSimulationCloth* Cloth) { Cloth->Teleport(); }))
```

<a id="sym-112086"></a>

## UChaosClothingInteractor::ResetAndTeleport::__anon37fb0ffc1102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 230 · function

```
UChaosClothingInteractor::ResetAndTeleport::__anon37fb0ffc1102(Chaos::FClothingSimulationCloth* Cloth)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Вызывает Cloth->Reset()
```

<a id="sym-112087"></a>

## UChaosClothingInteractor::ResetAndTeleport::__anon37fb0ffc1202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 237 · function

```
UChaosClothingInteractor::ResetAndTeleport::__anon37fb0ffc1202(Chaos::FClothingSimulationCloth* Cloth)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — []
238 Вызывает Cloth->Teleport()
```

<a id="sym-112088"></a>

## UChaosClothingSimulationInteractor::Sync

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 243 · function

```
void UChaosClothingSimulationInteractor::Sync(IClothingSimulationInterface * Simulation,const IClothingSimulationContext * Context)
```

AST с фрагментами · строки 243–268

```
245 Вызывает check(Simulation)
246 Вызывает check(Context)
248 Перебор — for (Chaos::Internal::FClothingSimulationInteractorCommand& Command : Commands)
250   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") Command.Execute(static_cast<Chaos::FClothingSimulation*>(Simulation), static_cast<const Chaos::FClothingSimulationContext*>(Context));
252   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
254 Вызывает Commands.Reset()
255 Перебор — for (Chaos::Internal::FClothingInteractorConfigCommand& ConfigCommand : ConfigCommands)
257   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") ensure(static_cast<Chaos::FClothingSimulation*>(Simulation)->GetSolver()->GetConfig()->IsLegacySingleLOD());
259   Вызывает ConfigCommand.Execute(static_cast<Chaos::FClothingSimulation*>(Simulation)->GetSolver()->GetConfig(), 0)
260   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
262 Вызывает ConfigCommands.Reset()
265 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") UClothingSimulationInteractor::Sync(static_cast<IClothingSimulation*>(Simulation), const_cast<IClothingSimulationContext*>(Context));
267 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112089"></a>

## UChaosClothingSimulationInteractor::PhysicsAssetUpdated

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 270 · function

```
void UChaosClothingSimulationInteractor::PhysicsAssetUpdated()
```

AST с фрагментами · строки 270–278

```
272 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") Commands.Add(Chaos::Internal::FClothingSimulationInteractorCommand::CreateLambda([](Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* /*Context*/) { Simulation->RefreshPhysicsAsset(); }));
277 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112090"></a>

## UChaosClothingSimulationInteractor::PhysicsAssetUpdated::__anon37fb0ffc1302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 274 · function

```
UChaosClothingSimulationInteractor::PhysicsAssetUpdated::__anon37fb0ffc1302(Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* )
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — []
275 Вызывает Simulation->RefreshPhysicsAsset()
```

<a id="sym-112091"></a>

## UChaosClothingSimulationInteractor::ClothConfigUpdated

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 280 · function

```
void UChaosClothingSimulationInteractor::ClothConfigUpdated()
```

AST с фрагментами · строки 280–288

```
282 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") Commands.Add(Chaos::Internal::FClothingSimulationInteractorCommand::CreateLambda([](Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* Context) { Simulation->RefreshClothConfig(Context); }));
287 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112092"></a>

## UChaosClothingSimulationInteractor::ClothConfigUpdated::__anon37fb0ffc1402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 284 · function

```
UChaosClothingSimulationInteractor::ClothConfigUpdated::__anon37fb0ffc1402(Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* Context)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — []
285 Вызывает Simulation->RefreshClothConfig(Context)
```

<a id="sym-112093"></a>

## UChaosClothingSimulationInteractor::SetAnimDriveSpringStiffness

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 290 · function

```
void UChaosClothingSimulationInteractor::SetAnimDriveSpringStiffness(float Stiffness)
```

AST · строки 290–300

```
293 Перебор — for (const auto& ClothingInteractor : UClothingSimulationInteractor::ClothingInteractors)
295   Если (UChaosClothingInteractor* const ChaosClothingInteractor = Cast<UChaosClothingInteractor>(ClothingInteractor.Value))
297     Вызывает ChaosClothingInteractor->SetAnimDriveLinear(Stiffness)
```

<a id="sym-112094"></a>

## UChaosClothingSimulationInteractor::EnableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 302 · function

```
void UChaosClothingSimulationInteractor::EnableGravityOverride(const FVector & Gravity)
```

AST с фрагментами · строки 302–310

```
304 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") Commands.Add(Chaos::Internal::FClothingSimulationInteractorCommand::CreateLambda([Gravity](Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* /*Context*/) { Simulation->SetGravityOverride(Gravity); }));
309 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112095"></a>

## UChaosClothingSimulationInteractor::EnableGravityOverride::__anon37fb0ffc1502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 306 · function

```
UChaosClothingSimulationInteractor::EnableGravityOverride::__anon37fb0ffc1502(Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* )
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [Gravity]
307 Вызывает Simulation->SetGravityOverride(Gravity)
```

<a id="sym-112096"></a>

## UChaosClothingSimulationInteractor::DisableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 312 · function

```
void UChaosClothingSimulationInteractor::DisableGravityOverride()
```

AST с фрагментами · строки 312–320

```
314 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") Commands.Add(Chaos::Internal::FClothingSimulationInteractorCommand::CreateLambda([](Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* /*Context*/) { Simulation->DisableGravityOverride(); }));
319 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112097"></a>

## UChaosClothingSimulationInteractor::DisableGravityOverride::__anon37fb0ffc1602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 316 · function

```
UChaosClothingSimulationInteractor::DisableGravityOverride::__anon37fb0ffc1602(Chaos::FClothingSimulation* Simulation, const Chaos::FClothingSimulationContext* )
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Вызывает Simulation->DisableGravityOverride()
```

<a id="sym-112098"></a>

## UChaosClothingSimulationInteractor::SetNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 322 · function

```
void UChaosClothingSimulationInteractor::SetNumIterations(int32 NumIterations)
```

AST · строки 322–328

```
324 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([NumIterations](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::NumIterationsName, NumIterations); }))
```

<a id="sym-112099"></a>

## UChaosClothingSimulationInteractor::SetNumIterations::__anon37fb0ffc1702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 325 · function

```
UChaosClothingSimulationInteractor::SetNumIterations::__anon37fb0ffc1702(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [NumIterations]
326 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::NumIterationsName, NumIterations)
```

<a id="sym-112100"></a>

## UChaosClothingSimulationInteractor::SetMaxNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 330 · function

```
void UChaosClothingSimulationInteractor::SetMaxNumIterations(int32 MaxNumIterations)
```

AST · строки 330–336

```
332 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([MaxNumIterations](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::MaxNumIterationsName, MaxNumIterations); }))
```

<a id="sym-112101"></a>

## UChaosClothingSimulationInteractor::SetMaxNumIterations::__anon37fb0ffc1802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 333 · function

```
UChaosClothingSimulationInteractor::SetMaxNumIterations::__anon37fb0ffc1802(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [MaxNumIterations]
334 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::MaxNumIterationsName, MaxNumIterations)
```

<a id="sym-112102"></a>

## UChaosClothingSimulationInteractor::SetNumSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 338 · function

```
void UChaosClothingSimulationInteractor::SetNumSubsteps(int32 NumSubsteps)
```

AST · строки 338–344

```
340 Вызывает ConfigCommands.Add(Chaos::Internal::FClothingInteractorConfigCommand::CreateLambda([NumSubsteps](Chaos::FClothingSimulationConfig* Config, int32 LODIndex) { Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::NumSubstepsName, NumSubsteps); }))
```

<a id="sym-112103"></a>

## UChaosClothingSimulationInteractor::SetNumSubsteps::__anon37fb0ffc1902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 341 · function

```
UChaosClothingSimulationInteractor::SetNumSubsteps::__anon37fb0ffc1902(Chaos::FClothingSimulationConfig* Config, int32 LODIndex)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [NumSubsteps]
342 Вызывает Config->GetProperties(LODIndex).SetValue(Chaos::FClothingSimulationSolver::NumSubstepsName, NumSubsteps)
```

<a id="sym-112104"></a>

## UChaosClothingSimulationInteractor::CreateClothingInteractor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationInteractor.cpp, строка 346 · function

```
UClothingInteractor * UChaosClothingSimulationInteractor::CreateClothingInteractor()
```

AST · строки 346–349

```
348 Возвращает NewObject<UChaosClothingInteractor>(this)
```

<a id="sym-112105"></a>

## Chaos::FClothingSimulationMesh::FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 19 · function

```
Chaos::FClothingSimulationMesh::FClothingSimulationMesh(const FString & InDebugName)
```

Границы Ctags · строки 19–24

```
23 Пустое тело функции.
```

<a id="sym-112106"></a>

## Chaos::FClothingSimulationMesh::~FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 26 · prototype

```
Chaos::FClothingSimulationMesh::~FClothingSimulationMesh()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112107"></a>

## Chaos::FClothingSimulationMesh::GetScale

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 28 · function

```
Softs::FSolverReal Chaos::FClothingSimulationMesh::GetScale() const
```

AST · строки 28–31

```
30 Возвращает GetComponentToWorldTransform().GetScale3D().GetMax()
```

<a id="sym-112108"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 33 · function

```
bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const FSolverVec3 * Normals,const FSolverVec3 * Positions,FSolverVec3 * OutPositions) const
```

AST · строки 33–74

```
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_WrapDeformLOD)
41 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothWrapDeformMesh)
43 Объявляет — const int32 NumLODsPassed = FMath::Abs(LODIndex - PrevLODIndex);
44 Если (NumLODsPassed != 1 || !IsValidLODIndex(PrevLODIndex) || !IsValidLODIndex(LODIndex))
46   Возвращает false
49 Объявляет — const int32 NumPoints = GetNumPoints(LODIndex);
50 Объявляет — const TConstArrayView<FMeshToMeshVertData> SkinData = (PrevLODIndex < LODIndex) ? GetTransitionUpSkinData(LODIndex) : GetTransitionDownSkinData(LODIndex);
54 Если (SkinData.Num() != NumPoints)
56   Возвращает false
59 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index) // TODO: Profile for parallel for
61   Объявляет — const FMeshToMeshVertData& VertData = SkinData[Index];
63   Объявляет — const int32 VertIndex0 = (int32)VertData.SourceMeshVertIndices[0];
64   Объявляет — const int32 VertIndex1 = (int32)VertData.SourceMeshVertIndices[1];
65   Объявляет — const int32 VertIndex2 = (int32)VertData.SourceMeshVertIndices[2];
67   Записывает в OutPositions[Index] значение Positions[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.X + Normals[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + Positions[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Y + Normals[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + Positions[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Z + Normals[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W
73 Возвращает true
```

<a id="sym-112109"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 76 · function

```
bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const Softs::FSolverVec3 * Normals,const Softs::FPAndInvM * PositionAndInvMs,const Softs::FSolverVec3 * Velocities,Softs::FPAndInvM * OutPositionAndInvMs0,Softs::FSolverVec3 * OutPositions1,Softs::FSolverVec3 * OutVelocities) const
```

AST · строки 76–125

```
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_WrapDeformLOD)
87 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothWrapDeformClothLOD)
89 Объявляет — const int32 NumLODsPassed = FMath::Abs(LODIndex - PrevLODIndex);
90 Если (NumLODsPassed != 1 || !IsValidLODIndex(PrevLODIndex) || !IsValidLODIndex(LODIndex))
92   Возвращает false
95 Объявляет — const int32 NumPoints = GetNumPoints(LODIndex);
96 Объявляет — const TConstArrayView<FMeshToMeshVertData> SkinData = (PrevLODIndex < LODIndex) ? GetTransitionUpSkinData(LODIndex) : GetTransitionDownSkinData(LODIndex);
100 Если (SkinData.Num() != NumPoints)
102   Возвращает false
105 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index) // TODO: Profile for parallel for
107   Объявляет — const FMeshToMeshVertData& VertData = SkinData[Index];
109   Объявляет — const int32 VertIndex0 = (int32)VertData.SourceMeshVertIndices[0];
110   Объявляет — const int32 VertIndex1 = (int32)VertData.SourceMeshVertIndices[1];
111   Объявляет — const int32 VertIndex2 = (int32)VertData.SourceMeshVertIndices[2];
113   Записывает в OutPositionAndInvMs0[Index].P значение OutPositions1[Index] = PositionAndInvMs[VertIndex0].P * (FSolverReal)VertData.PositionBaryCoordsAndDist.X + Normals[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + PositionAndInvMs[VertIndex1].P * (FSolverReal)VertData.PositionBaryCoordsAndDist.Y + Normals[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + PositionAndInvMs[VertIndex2].P * (FSolverReal)VertData.PositionBaryCoordsAndDist.Z + Normals[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W
118   Записывает в OutVelocities[Index] значение Velocities[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.X + Velocities[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Y + Velocities[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Z
124 Возвращает true
```

<a id="sym-112110"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 127 · function

```
bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const TConstArrayView<Softs::FSolverVec3> & Positions,const TConstArrayView<Softs::FSolverVec3> & Normals,TArrayView<Softs::FSolverVec3> & OutPositions,TArrayView<Softs::FSolverVec3> & OutNormals) const
```

AST · строки 127–176

```
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_WrapDeformLOD)
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothWrapDeformMesh)
139 Объявляет — const int32 NumLODsPassed = FMath::Abs(LODIndex - PrevLODIndex);
140 Если (NumLODsPassed != 1 || !IsValidLODIndex(PrevLODIndex) || !IsValidLODIndex(LODIndex))
142   Возвращает false
145 Объявляет — const int32 NumPoints = OutPositions.Num();
147 Объявляет — const TConstArrayView<FMeshToMeshVertData> SkinData = (PrevLODIndex < LODIndex) ? GetTransitionUpSkinData(LODIndex) : GetTransitionDownSkinData(LODIndex);
151 Если (SkinData.Num() != NumPoints)
153   Возвращает false
156 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index) // TODO: Profile for parallel for
158   Объявляет — const FMeshToMeshVertData& VertData = SkinData[Index];
160   Объявляет — const int32 VertIndex0 = (int32)VertData.SourceMeshVertIndices[0];
161   Объявляет — const int32 VertIndex1 = (int32)VertData.SourceMeshVertIndices[1];
162   Объявляет — const int32 VertIndex2 = (int32)VertData.SourceMeshVertIndices[2];
164   Записывает в OutPositions[Index] значение Positions[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.X + Normals[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + Positions[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Y + Normals[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W + Positions[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Z + Normals[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.W
169   Записывает в OutNormals[Index] значение (Normals[VertIndex0] * (FSolverReal)VertData.PositionBaryCoordsAndDist.X + Normals[VertIndex1] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Y + Normals[VertIndex2] * (FSolverReal)VertData.PositionBaryCoordsAndDist.Z).GetSafeNormal()
175 Возвращает true
```

<a id="sym-112111"></a>

## Chaos::FClothingSimulationMesh::ApplyMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 178 · function

```
void Chaos::FClothingSimulationMesh::ApplyMorphTarget(int32 LODIndex,int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const TArrayView<Softs::FSolverVec3> & InOutPositions,const TArrayView<Softs::FSolverVec3> & InOutNormals) const
```

AST · строки 178–193

```
186 Если (!IsValidLODIndex(LODIndex))
188   Завершает вызов без значения
191 Объявляет — const FClothingSimulationDefaultAccessoryMesh DefaultMesh = GetDefaultAccessoryMesh(LODIndex);
192 Вызывает DefaultMesh.ApplyMorphTarget(ActiveMorphTargetIndex, ActiveMorphTargetWeight, InOutPositions, InOutNormals)
```

<a id="sym-112112"></a>

## Chaos::FClothingSimulationMesh::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationMesh.cpp, строка 196 · function

```
void Chaos::FClothingSimulationMesh::Update(FClothingSimulationSolver * Solver,int32 PrevLODIndex,int32 LODIndex,int32 PrevParticleRangeId,int32 ParticleRangeId,int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight)
```

AST · строки 196–243

```
205 Вызывает check(Solver)
208 Если (!IsValidLODIndex(LODIndex) || GetNumPoints(LODIndex) == 0)
210   Завершает вызов без значения
214 Объявляет — TArrayView<FSolverVec3> OutPositions = Solver->GetAnimationPositionsView(ParticleRangeId);
215 Объявляет — TArrayView<FSolverVec3> OutNormals = Solver->GetAnimationNormalsView(ParticleRangeId);
216 Объявляет — const FClothingSimulationDefaultAccessoryMesh DefaultMesh = GetDefaultAccessoryMesh(LODIndex);
217 Вызывает DefaultMesh.Update(Solver, OutPositions, OutNormals, ActiveMorphTargetIndex, ActiveMorphTargetWeight)
220 Если (LODIndex != PrevLODIndex)
222   Объявляет — bool bValidWrap = false;
223   Объявляет — TArrayView<FSolverVec3> OutOldPositions = Solver->GetOldAnimationPositionsView(ParticleRangeId);
224   Объявляет — TArrayView<FSolverVec3> OutOldNormals = Solver->GetOldAnimationNormalsView(ParticleRangeId);
225   Если (IsValidLODIndex(PrevLODIndex) && GetNumPoints(PrevLODIndex) > 0)
228     Объявляет — const TConstArrayView<FSolverVec3> SrcWrapPositions = Solver->GetOldAnimationPositionsView(PrevParticleRangeId);
229     Объявляет — const TConstArrayView<FSolverVec3> SrcWrapNormals = Solver->GetOldAnimationNormalsView(PrevParticleRangeId);
231     Записывает в bValidWrap значение WrapDeformLOD(PrevLODIndex, LODIndex, SrcWrapPositions, SrcWrapNormals, OutOldPositions, OutOldNormals)
233   Если (!bValidWrap)
236     Цикл — for (int32 Index = 0; Index < OutOldPositions.Num(); ++Index)
238       Записывает в OutOldPositions[Index] значение OutPositions[Index]
239       Записывает в OutOldNormals[Index] значение OutNormals[Index]
```

<a id="sym-112113"></a>

## Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 14 · function

```
Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh(const UClothingAssetCommon * InAsset,const USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 14–29

```
15 Инициализирует — : FClothingSimulationMesh(InSkeletalMeshComponent->GetOwner() ? FString::Format(TEXT("{0}|{1}"), { InSkeletalMeshComponent->GetOwner()->GetActorNameOrLabel(), InSkeletalMeshComponent->GetName() }) : InSkeletalMeshComponent->GetName()) , Asset(InAsset) , SkeletalMeshComponent(InSkeletalMeshComponent)
21 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
22   Объявляет — const FReferenceSkeleton* const ReferenceSkeleton = &CastChecked<USkeletalMesh>(Asset->GetOuter())->GetRefSkeleton();
23   Объявляет — const int32 ReferenceBoneIndex = GetReferenceBoneIndex();
24   Если (ReferenceSkeleton && ReferenceBoneIndex >= 0 && ReferenceBoneIndex < ReferenceSkeleton->GetNum())
26     Записывает в ReferenceBoneName значение ReferenceSkeleton->GetBoneName(ReferenceBoneIndex)
```

<a id="sym-112114"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumLODs

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 31 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumLODs() const
```

AST · строки 31–34

```
33 Возвращает Asset ? Asset->LodData.Num() : 0
```

<a id="sym-112115"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 36 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetLODIndex() const
```

AST · строки 36–46

```
38 Объявляет — int32 LODIndex = INDEX_NONE;
40 Если (SkeletalMeshComponent)
42   Объявляет — const int32 OwnerLODIndex = SkeletalMeshComponent->GetPredictedLODLevel();
43   Записывает в LODIndex значение GetLODIndexFromOwnerLODIndex(OwnerLODIndex)
45 Возвращает LODIndex
```

<a id="sym-112116"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetLODIndexFromOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 48 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetLODIndexFromOwnerLODIndex(int32 OwnerLODIndex) const
```

AST · строки 48–65

```
50 Объявляет — int32 LODIndex = INDEX_NONE;
52 Если (Asset)
54   Если (Asset->LodMap.IsValidIndex(OwnerLODIndex))
56     Объявляет — const int32 ClothLODIndex = Asset->LodMap[OwnerLODIndex];
57     Если (Asset->LodData.IsValidIndex(ClothLODIndex))
59       Записывает в LODIndex значение ClothLODIndex
63 Возвращает LODIndex
```

<a id="sym-112117"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 67 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetOwnerLODIndex(int32 LODIndex) const
```

AST · строки 67–71

```
69 Объявляет — const int32 OwnerLODIndex = Asset ? Asset->LodMap.Find(LODIndex) : INDEX_NONE;
70 Возвращает OwnerLODIndex != INDEX_NONE ? OwnerLODIndex : 0
```

<a id="sym-112118"></a>

## Chaos::FClothingSimulationSkeletalMesh::IsValidLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 73 · function

```
bool Chaos::FClothingSimulationSkeletalMesh::IsValidLODIndex(int32 LODIndex) const
```

AST · строки 73–76

```
75 Возвращает Asset && Asset->LodData.IsValidIndex(LODIndex)
```

<a id="sym-112119"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 78 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumPoints(int32 LODIndex) const
```

AST · строки 78–81

```
80 Возвращает IsValidLODIndex(LODIndex) ? Asset->LodData[LODIndex].PhysicalMeshData.Vertices.Num() : 0
```

<a id="sym-112120"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 83 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumPatternPoints(int32 LODIndex) const
```

AST · строки 83–86

```
85 Возвращает 0
```

<a id="sym-112121"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 88 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationSkeletalMesh::GetPositions(int32 LODIndex) const
```

AST · строки 88–97

```
90 Если (IsValidLODIndex(LODIndex))
92   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
93   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
94   Возвращает TConstArrayView<FVector3f>(ClothPhysicalMeshData.Vertices)
96 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112122"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 99 · function

```
TConstArrayView<FVector2f> Chaos::FClothingSimulationSkeletalMesh::GetPatternPositions(int32 LODIndex) const
```

AST · строки 99–102

```
101 Возвращает TConstArrayView<FVector2f>()
```

<a id="sym-112123"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 104 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationSkeletalMesh::GetNormals(int32 LODIndex) const
```

AST · строки 104–113

```
106 Если (IsValidLODIndex(LODIndex))
108   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
109   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
110   Возвращает TConstArrayView<FVector3f>(ClothPhysicalMeshData.Normals)
112 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112124"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 115 · function

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetIndices(int32 LODIndex) const
```

AST · строки 115–120

```
117 Возвращает IsValidLODIndex(LODIndex) ? TConstArrayView<uint32>(Asset->LodData[LODIndex].PhysicalMeshData.Indices) : TConstArrayView<uint32>()
```

<a id="sym-112125"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 122 · function

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetPatternIndices(int32 LODIndex) const
```

AST · строки 122–125

```
124 Возвращает TConstArrayView<uint32>()
```

<a id="sym-112126"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternToWeldedIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 127 · function

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetPatternToWeldedIndices(int32 LODIndex) const
```

AST · строки 127–130

```
129 Возвращает TConstArrayView<uint32>()
```

<a id="sym-112127"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 132 · function

```
TArray<FName> Chaos::FClothingSimulationSkeletalMesh::GetWeightMapNames(int32 LODIndex) const
```

AST · строки 132–150

```
134 Объявляет — TArray<FName> WeightMapNames;
135 Если (IsValidLODIndex(LODIndex))
138   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
139   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
140   Вызывает WeightMapNames.Reserve(ClothPhysicalMeshData.WeightMaps.Num())
142   Объявляет — const UEnum* const ChaosWeightMapTargetEnum = StaticEnum<EChaosWeightMapTarget>();
143   Перебор — for (const TPair<uint32, FPointWeightMap>& TargetIDAndMap : ClothPhysicalMeshData.WeightMaps)
145     Вызывает WeightMapNames.Add(FName(ChaosWeightMapTargetEnum->GetNameStringByValue(TargetIDAndMap.Get<0>())))
149 Возвращает WeightMapNames
```

<a id="sym-112128"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMapIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 152 · function

```
TMap<FString,int32> Chaos::FClothingSimulationSkeletalMesh::GetWeightMapIndices(int32 LODIndex) const
```

AST · строки 152–163

```
154 Объявляет — TMap<FString, int32> WeightMapIndices;
155 Объявляет — const TArray<FName> WeightMapNames = GetWeightMapNames(LODIndex);
156 Вызывает WeightMapIndices.Reserve(WeightMapNames.Num())
157 Цикл — for (int32 WeightMapIndex = 0; WeightMapIndex < WeightMapNames.Num(); ++WeightMapIndex)
159   Объявляет — const FName& WeightMapName = WeightMapNames[WeightMapIndex];
160   Вызывает WeightMapIndices.Emplace(WeightMapName.ToString(), WeightMapIndex)
162 Возвращает WeightMapIndices
```

<a id="sym-112129"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMaps

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 165 · function

```
TArray<TConstArrayView<FRealSingle>> Chaos::FClothingSimulationSkeletalMesh::GetWeightMaps(int32 LODIndex) const
```

AST · строки 165–181

```
167 Объявляет — TArray<TConstArrayView<FRealSingle>> WeightMaps;
168 Если (IsValidLODIndex(LODIndex))
171   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
172   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
174   Вызывает WeightMaps.Reserve(ClothPhysicalMeshData.WeightMaps.Num())
175   Перебор — for (const TPair<uint32, FPointWeightMap>& TargetIDAndMap : ClothPhysicalMeshData.WeightMaps)
177     Вызывает WeightMaps.Add(TargetIDAndMap.Get<1>().Values)
180 Возвращает WeightMaps
```

<a id="sym-112130"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetVertexSets

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 183 · function

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationSkeletalMesh::GetVertexSets(int32 LODIndex) const
```

AST · строки 183–195

```
185 Объявляет — TMap<FString, const TSet<int32>*> VertexSets;
186 Если (IsValidLODIndex(LODIndex))
188   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
189   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
190   Объявляет — static const FString SelfCollisionSphereSetName(TEXT("SelfCollisionSphereSetName"));
191   Вызывает VertexSets.Add(SelfCollisionSphereSetName, &ClothPhysicalMeshData.SelfCollisionVertexSet)
194 Возвращает VertexSets
```

<a id="sym-112131"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetFaceSets

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 197 · function

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationSkeletalMesh::GetFaceSets(int32 LODIndex) const
```

AST · строки 197–201

```
200 Возвращает TMap<FString, const TSet<int32>*>()
```

<a id="sym-112132"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetFaceIntMaps

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 203 · function

```
TMap<FString,TConstArrayView<int32>> Chaos::FClothingSimulationSkeletalMesh::GetFaceIntMaps(int32 LODIndex) const
```

AST · строки 203–207

```
206 Возвращает TMap<FString, TConstArrayView<int32>>()
```

<a id="sym-112133"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTethers

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 209 · function

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> Chaos::FClothingSimulationSkeletalMesh::GetTethers(int32 LODIndex,bool bUseGeodesicTethers) const
```

AST · строки 209–226

```
211 Объявляет — TArray<TConstArrayView<TTuple<int32, int32, float>>> Tethers;
212 Если (IsValidLODIndex(LODIndex))
214   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
215   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
216   Объявляет — const FClothTetherData& ClothTetherData = bUseGeodesicTethers ? ClothPhysicalMeshData.GeodesicTethers : ClothPhysicalMeshData.EuclideanTethers;
218   Объявляет — const int32 NumTetherBatches = ClothTetherData.Tethers.Num();
219   Вызывает Tethers.Reserve(NumTetherBatches)
220   Цикл — for (int32 Index = 0; Index < NumTetherBatches; ++Index)
222     Вызывает Tethers.Emplace(TConstArrayView<TTuple<int32, int32, float>>(ClothTetherData.Tethers[Index]))
225 Возвращает Tethers
```

<a id="sym-112134"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 228 · function

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneIndex() const
```

Выбирает возвращаемое выражение по условию Asset. При истинном условии вычисляется Asset->ReferenceBoneIndex, при ложном — INDEX_NONE.

AST · строки 228–231

```
230 Возвращает Asset ? Asset->ReferenceBoneIndex : INDEX_NONE
```

<a id="sym-112135"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneTransform

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 233 · function

```
FTransform Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneTransform() const
```

AST · строки 233–245

```
235 Если (const FClothingSimulationContextCommon* const Context = GetContext())
237   Объявляет — const int32 ReferenceBoneIndex = GetReferenceBoneIndex();
238   Объявляет — const TArray<FTransform>& BoneTransforms = Context->BoneTransforms;
240   Возвращает BoneTransforms.IsValidIndex(ReferenceBoneIndex) ? BoneTransforms[ReferenceBoneIndex] * Context->ComponentToWorld : Context->ComponentToWorld
244 Возвращает FTransform::Identity
```

<a id="sym-112136"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 247 · function

```
const TArray<FTransform> & Chaos::FClothingSimulationSkeletalMesh::GetBoneTransforms() const
```

Границы Ctags · строки 247–251

```
249 Объявляет — static TArray<FTransform> EmptyArray;
250 Возвращает GetContext() ? GetContext()->BoneTransforms : EmptyArray
```

<a id="sym-112137"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetComponentToWorldTransform

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 253 · function

```
const FTransform & Chaos::FClothingSimulationSkeletalMesh::GetComponentToWorldTransform() const
```

Границы Ctags · строки 253–256

```
255 Возвращает GetContext() ? GetContext()->ComponentToWorld : FTransform::Identity
```

<a id="sym-112138"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetRefToLocalMatrices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 258 · function

```
const TArray<FMatrix44f> & Chaos::FClothingSimulationSkeletalMesh::GetRefToLocalMatrices() const
```

Границы Ctags · строки 258–262

```
260 Объявляет — static TArray<FMatrix44f> EmptyArray;
261 Возвращает GetContext() ? GetContext()->RefToLocals : EmptyArray
```

<a id="sym-112139"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneMap

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 264 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationSkeletalMesh::GetBoneMap() const
```

AST · строки 264–267

```
266 Возвращает Asset ? Asset->UsedBoneIndices : TConstArrayView<int32>()
```

<a id="sym-112140"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 269 · function

```
TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationSkeletalMesh::GetBoneData(int32 LODIndex) const
```

AST · строки 269–279

```
271 Если (IsValidLODIndex(LODIndex))
273   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[LODIndex];
274   Объявляет — const FClothPhysicalMeshData& ClothPhysicalMeshData = ClothLODData.PhysicalMeshData;
275   Вызывает UE_CLOGF(ClothPhysicalMeshData.MaxBoneWeights > 12, LogChaosCloth, Warning, "The cloth physics mesh skinning code can't cope with more than 12 bone influences.")
276   Возвращает ClothPhysicalMeshData.BoneData
278 Возвращает TConstArrayView<FClothVertBoneData>()
```

<a id="sym-112141"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTransitionUpSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 281 · function

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationSkeletalMesh::GetTransitionUpSkinData(int32 LODIndex) const
```

AST · строки 281–284

```
283 Возвращает IsValidLODIndex(LODIndex) ? TConstArrayView<FMeshToMeshVertData>(Asset->LodData[LODIndex].TransitionUpSkinData) : TConstArrayView<FMeshToMeshVertData>()
```

<a id="sym-112142"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTransitionDownSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 286 · function

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationSkeletalMesh::GetTransitionDownSkinData(int32 LODIndex) const
```

AST · строки 286–289

```
288 Возвращает IsValidLODIndex(LODIndex) ? TConstArrayView<FMeshToMeshVertData>(Asset->LodData[LODIndex].TransitionDownSkinData) : TConstArrayView<FMeshToMeshVertData>()
```

<a id="sym-112143"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetContext

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSkeletalMesh.cpp, строка 291 · function

```
const FClothingSimulationContextCommon * Chaos::FClothingSimulationSkeletalMesh::GetContext() const
```

AST · строки 291–307

```
293 Если (SkeletalMeshComponent)
295   Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : SkeletalMeshComponent->GetClothingSimulationInstances())
297     Если (UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationInstance.GetClothingSimulationFactory())
299       Если (ClothingSimulationFactory->SupportsAsset(Asset))
301         Возвращает static_cast<const FClothingSimulationContextCommon*>(ClothingSimulationInstance.GetClothingSimulationContext())
306 Возвращает nullptr
```

<a id="sym-112144"></a>

## Chaos::Private::GetPBDParticleConstArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 124 · function

```
TConstArrayView<T> Chaos::Private::GetPBDParticleConstArrayView(const TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,const TArray<T> & Array)
```

AST · строки 124–127

```
126 Возвращает ParticleRangeId == INDEX_NONE ? TConstArrayView<T>() : TConstArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetParticleRangeSize(ParticleRangeId))
```

<a id="sym-112145"></a>

## Chaos::Private::GetPBDParticleArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 130 · function

```
TArrayView<T> Chaos::Private::GetPBDParticleArrayView(TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,TArray<T> & Array)
```

AST · строки 130–133

```
132 Возвращает ParticleRangeId == INDEX_NONE ? TArrayView<T>() : TArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetParticleRangeSize(ParticleRangeId))
```

<a id="sym-112146"></a>

## Chaos::Private::GetParticleConstArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 136 · function

```
TConstArrayView<T> Chaos::Private::GetParticleConstArrayView(const TUniquePtr<Softs::FEvolution> & Evolution,const TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,const TArray<T> & Array)
```

AST · строки 136–141

```
139 Возвращает ParticleRangeId == INDEX_NONE ? TConstArrayView<T>() : (Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetConstArrayView(Array) : TConstArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetParticleRangeSize(ParticleRangeId)))
```

<a id="sym-112147"></a>

## Chaos::Private::GetParticleArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 144 · function

```
TArrayView<T> Chaos::Private::GetParticleArrayView(TUniquePtr<Softs::FEvolution> & Evolution,TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,TArray<T> & Array)
```

AST · строки 144–149

```
147 Возвращает ParticleRangeId == INDEX_NONE ? TArrayView<T>() : (Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetArrayView(Array) : TArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetParticleRangeSize(ParticleRangeId)))
```

<a id="sym-112148"></a>

## Chaos::Private::GetPBDCollisionParticleConstArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 152 · function

```
TConstArrayView<T> Chaos::Private::GetPBDCollisionParticleConstArrayView(const TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,const TArray<T> & Array)
```

AST · строки 152–155

```
154 Возвращает ParticleRangeId == INDEX_NONE ? TConstArrayView<T>() : TConstArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetCollisionParticleRangeSize(ParticleRangeId))
```

<a id="sym-112149"></a>

## Chaos::Private::GetPBDCollisionParticleArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 158 · function

```
TArrayView<T> Chaos::Private::GetPBDCollisionParticleArrayView(TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,TArray<T> & Array)
```

AST · строки 158–161

```
160 Возвращает ParticleRangeId == INDEX_NONE ? TArrayView<T>() : TArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetCollisionParticleRangeSize(ParticleRangeId))
```

<a id="sym-112150"></a>

## Chaos::Private::GetCollisionParticleConstArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 164 · function

```
TConstArrayView<T> Chaos::Private::GetCollisionParticleConstArrayView(const TUniquePtr<Softs::FEvolution> & Evolution,const TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,const TArray<T> & Array)
```

AST · строки 164–169

```
167 Возвращает ParticleRangeId == INDEX_NONE ? TConstArrayView<T>() : (Evolution ? Evolution->GetCollisionParticleRange(ParticleRangeId).GetConstArrayView(Array) : TConstArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetCollisionParticleRangeSize(ParticleRangeId)))
```

<a id="sym-112151"></a>

## Chaos::Private::GetCollisionParticleArrayView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 172 · function

```
TArrayView<T> Chaos::Private::GetCollisionParticleArrayView(TUniquePtr<Softs::FEvolution> & Evolution,TUniquePtr<Softs::FPBDEvolution> & PBDEvolution,const int32 ParticleRangeId,TArray<T> & Array)
```

AST · строки 172–177

```
175 Возвращает ParticleRangeId == INDEX_NONE ? TArrayView<T>() : (Evolution ? Evolution->GetCollisionParticleRange(ParticleRangeId).GetArrayView(Array) : TArrayView<T>(Array.GetData() + ParticleRangeId, PBDEvolution->GetCollisionParticleRangeSize(ParticleRangeId)))
```

<a id="sym-112152"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 180 · function

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver(FClothingSimulationConfig * InConfig,bool bUseLegacySolver)
```

AST · строки 180–357

```
181 Инициализирует — : Evolution(nullptr), PBDEvolution(nullptr) , OldLocalSpaceLocation(0.) , LocalSpaceLocation(0.) , LocalSpaceRotation(FRotation3::Identity) , VelocityScale(1.) , Time(0.) , DeltaTime(ClothingSimulationSolverConstant::StartDeltaTime) , CollisionParticlesOffset(0) , CollisionParticlesSize(0) , Gravity(ClothingSimulationSolverDefault::Gravity) , WindVelocity(ClothingSimulationSolverDefault::WindVelocity) , LegacyWindAdaption(0.f) , bIsClothGravityOverrideEnabled(false) , bEnableSolver(true)
196 Вызывает SetConfig(InConfig)
198 Если (!bUseLegacySolver)
200   Вызывает Evolution.Reset( new Softs::FEvolution( Config->GetProperties(SolverLOD) ) )
207   Вызывает Evolution->AddGroupArray(&PreSimulationTransforms)
208   Вызывает Evolution->AddGroupArray(&FictitiousAngularVelocities)
209   Вызывает Evolution->AddGroupArray(&ReferenceSpaceLocations)
210   Вызывает Evolution->AddGroupArray(&AppliedReferenceSpaceVelocities)
211   Вызывает Evolution->AddGroupArray(&AppliedReferenceSpaceAngularVelocities)
212   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
213     Вызывает Evolution->AddGroupArray(&OriginalReferenceSpaceVelocities)
214     Вызывает Evolution->AddGroupArray(&OriginalReferenceSpaceAngularVelocities)
217   Вызывает Evolution->AddParticleArray(&Normals)
218   Вызывает Evolution->AddParticleArray(&OldAnimationPositions)
219   Вызывает Evolution->AddParticleArray(&AnimationPositions)
220   Вызывает Evolution->AddParticleArray(&InterpolatedAnimationPositions)
221   Вызывает Evolution->AddParticleArray(&OldAnimationNormals)
222   Вызывает Evolution->AddParticleArray(&AnimationNormals)
223   Вызывает Evolution->AddParticleArray(&InterpolatedAnimationNormals)
224   Вызывает Evolution->AddParticleArray(&AnimationVelocities)
226   Вызывает Evolution->AddCollisionParticleArray(&CollisionBoneIndices)
227   Вызывает Evolution->AddCollisionParticleArray(&CollisionBaseTransforms)
228   Вызывает Evolution->AddCollisionParticleArray(&OldCollisionTransforms)
229   Вызывает Evolution->AddCollisionParticleArray(&CollisionTransforms)
230   Вызывает Evolution->AddCollisionParticleArray(&Collided)
231   Вызывает Evolution->AddCollisionParticleArray(&LastSubframeCollisionTransformsCCD)
233   Вызывает Evolution->SetKinematicUpdateFunction( [this](Softs::FSolverParticlesRange& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime) { Softs::FPAndInvM* const PAndInvM = ParticlesInput.GetPAndInvM().GetData(); Softs::FSolverVec3* const V = ParticlesInput.GetV().GetData(); const Softs::FSolverVec3* const InterpPos = ParticlesInput.GetConstArrayView(InterpolatedAnimationPositions).GetData(); const Softs::FSolverVec3* const AnimV = ParticlesInput.GetConstArrayView(AnimationVelocities).GetData(); for (int32 Index = 0; Index < ParticlesInput.GetRangeSize(); ++Index) { if (PAndInvM[Index].InvM == (FSolverReal)0.) { PAndInvM[Index].P = InterpPos[Index]; // X is the step initial condition, here it's P that needs to be updated so that constraints works with the correct step target

					// This could be set per frame since we currently use linear interpolation, but it's cleaner to set here. V[Index] = AnimV[Index]; } } })
252   Вызывает Evolution->SetCollisionKinematicUpdateFunction( [this](Softs::FSolverCollisionParticlesRange& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime) { checkSlow(Dt > SMALL_NUMBER && DeltaTime > SMALL_NUMBER); const Softs::FSolverReal Alpha = (LocalTime - Time) / DeltaTime; const Softs::FSolverRigidTransform3* const CollisionTransformsLocal = ParticlesInput.GetConstArrayView(CollisionTransforms).GetData(); const Softs::FSolverRigidTransform3* const OldCollisionTransformsLocal = ParticlesInput.GetConstArrayView(OldCollisionTransforms).GetData(); Softs::FSolverRigidTransform3* const LastSubframeCollisionTransformsCCDLocal = ParticlesInput.GetArrayView(LastSubframeCollisionTransformsCCD).GetData(); Softs::FSolverVec3* const X = ParticlesInput.XArray().GetData(); Softs::FSolverVec3* const V = ParticlesInput.GetV().GetData(); Softs::FSolverVec3* const W = ParticlesInput.GetW().GetData(); Softs::FSolverRotation3* const R = ParticlesInput.GetR().GetData(); for (int32 Index = 0; Index < ParticlesInput.GetRangeSize(); ++Index) { LastSubframeCollisionTransformsCCDLocal[Index] = Softs::FSolverRigidTransform3(X[Index], R[Index]); const Softs::FSolverVec3 NewX = Alpha * CollisionTransformsLocal[Index].GetTranslation() + ((Softs::FSolverReal)1. - Alpha) * OldCollisionTransformsLocal[Index].GetTranslation(); V[Index] = (NewX - X[Index]) / Dt; X[Index] = NewX; const Softs::FSolverRotation3 NewR = Softs::FSolverRotation3::Slerp(OldCollisionTransformsLocal[Index].GetRotation(), CollisionTransformsLocal[Index].GetRotation(), Alpha); const Softs::FSolverRotation3 Delta = NewR * R[Index].Inverse(); const Softs::FSolverReal Angle = Delta.GetAngle(); const Softs::FSolverVec3 Axis = Delta.GetRotationAxis(); W[Index] = (Softs::FSolverVec3)Axis * Angle / Dt; R[Index] = NewR; } const int32 CollisionRangeId = ParticlesInput.GetRangeId(); if (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId)) { Colliders->KinematicUpdate(ParticlesInput, Dt, Alpha); } })
287 Иначе
289   Объявляет — Softs::FSolverParticles LocalParticles;
290   Объявляет — Softs::FSolverCollisionParticles RigidParticles;
291   Вызывает PBDEvolution.Reset( new Softs::FPBDEvolution( MoveTemp(LocalParticles), MoveTemp(RigidParticles), {}, // CollisionTriangles FMath::Min(ClothingSimulationSolverDefault::NumIterations, ClothingSimulationSolverDefault::MaxNumIterations), (Softs::FSolverReal)ClothingSimulationSolverDefault::CollisionThickness, (Softs::FSolverReal)ClothingSimulationSolverDefault::SelfCollisionThickness, (Softs::FSolverReal)ClothingSimulationSolverDefault::FrictionCoefficient, (Softs::FSolverReal)ClothingSimulationSolverDefault::DampingCoefficient, (Softs::FSolverReal)ClothingSimulationSolverDefault::LocalDampingCoefficient))
304   Вызывает PBDEvolution->AddArray(&PreSimulationTransforms)
305   Вызывает PBDEvolution->AddArray(&FictitiousAngularVelocities)
306   Вызывает PBDEvolution->AddArray(&ReferenceSpaceLocations)
307   Вызывает PBDEvolution->AddArray(&AppliedReferenceSpaceVelocities)
308   Вызывает PBDEvolution->AddArray(&AppliedReferenceSpaceAngularVelocities)
309   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
310     Вызывает PBDEvolution->AddArray(&OriginalReferenceSpaceVelocities)
311     Вызывает PBDEvolution->AddArray(&OriginalReferenceSpaceAngularVelocities)
314   Вызывает PBDEvolution->Particles().AddArray(&Normals)
315   Вызывает PBDEvolution->Particles().AddArray(&OldAnimationPositions)
316   Вызывает PBDEvolution->Particles().AddArray(&AnimationPositions)
317   Вызывает PBDEvolution->Particles().AddArray(&InterpolatedAnimationPositions)
318   Вызывает PBDEvolution->Particles().AddArray(&OldAnimationNormals)
319   Вызывает PBDEvolution->Particles().AddArray(&AnimationNormals)
320   Вызывает PBDEvolution->Particles().AddArray(&InterpolatedAnimationNormals)
321   Вызывает PBDEvolution->Particles().AddArray(&AnimationVelocities)
323   Вызывает PBDEvolution->CollisionParticles().AddArray(&CollisionBoneIndices)
324   Вызывает PBDEvolution->CollisionParticles().AddArray(&CollisionBaseTransforms)
325   Вызывает PBDEvolution->CollisionParticles().AddArray(&OldCollisionTransforms)
326   Вызывает PBDEvolution->CollisionParticles().AddArray(&CollisionTransforms)
327   Вызывает PBDEvolution->CollisionParticles().AddArray(&Collided)
328   Вызывает PBDEvolution->CollisionParticles().AddArray(&LastSubframeCollisionTransformsCCD)
330   Вызывает PBDEvolution->SetKinematicUpdateFunction( [this](Softs::FSolverParticles& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime, const int32 Index) { ParticlesInput.P(Index) = InterpolatedAnimationPositions[Index]; // X is the step initial condition, here it's P that needs to be updated so that constraints works with the correct step target
			// This could be set per frame since we currently use linear interpolation, but it's cleaner to set here. ParticlesInput.V(Index) = AnimationVelocities[Index]; })
338   Вызывает PBDEvolution->SetCollisionKinematicUpdateFunction( [this](Softs::FSolverCollisionParticles& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime, const int32 Index) { LastSubframeCollisionTransformsCCD[Index] = Softs::FSolverRigidTransform3(ParticlesInput.GetX(Index), ParticlesInput.GetR(Index)); checkSlow(Dt > SMALL_NUMBER && DeltaTime > SMALL_NUMBER); const Softs::FSolverReal Alpha = (LocalTime - Time) / DeltaTime; const Softs::FSolverVec3 NewX = Alpha * CollisionTransforms[Index].GetTranslation() + ((Softs::FSolverReal)1. - Alpha) * OldCollisionTransforms[Index].GetTranslation(); ParticlesInput.V(Index) = (NewX - ParticlesInput.GetX(Index)) / Dt; ParticlesInput.X(Index) = NewX; const Softs::FSolverRotation3 NewR = Softs::FSolverRotation3::Slerp(OldCollisionTransforms[Index].GetRotation(), CollisionTransforms[Index].GetRotation(), Alpha); const Softs::FSolverRotation3 Delta = NewR * ParticlesInput.GetR(Index).Inverse(); const Softs::FSolverReal Angle = Delta.GetAngle(); const Softs::FSolverVec3 Axis = Delta.GetRotationAxis(); ParticlesInput.W(Index) = (Softs::FSolverVec3)Axis * Angle / Dt; ParticlesInput.SetR(Index, NewR); })
```

<a id="sym-112153"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 235 · function

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0102(Softs::FSolverParticlesRange& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime)
```

Лямбда AST · строки 235–250

```
234 Захват лямбды — [this]
236 Объявляет — Softs::FPAndInvM* const PAndInvM = ParticlesInput.GetPAndInvM().GetData();
237 Объявляет — Softs::FSolverVec3* const V = ParticlesInput.GetV().GetData();
238 Объявляет — const Softs::FSolverVec3* const InterpPos = ParticlesInput.GetConstArrayView(InterpolatedAnimationPositions).GetData();
239 Объявляет — const Softs::FSolverVec3* const AnimV = ParticlesInput.GetConstArrayView(AnimationVelocities).GetData();
240 Цикл — for (int32 Index = 0; Index < ParticlesInput.GetRangeSize(); ++Index)
242   Если (PAndInvM[Index].InvM == (FSolverReal)0.)
244     Записывает в PAndInvM[Index].P значение InterpPos[Index]
247     Записывает в V[Index] значение AnimV[Index]
```

<a id="sym-112154"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 254 · function

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0202(Softs::FSolverCollisionParticlesRange& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime)
```

Лямбда AST · строки 254–285

```
253 Захват лямбды — [this]
255 Вызывает checkSlow(Dt > SMALL_NUMBER && DeltaTime > SMALL_NUMBER)
256 Объявляет — const Softs::FSolverReal Alpha = (LocalTime - Time) / DeltaTime;
257 Объявляет — const Softs::FSolverRigidTransform3* const CollisionTransformsLocal = ParticlesInput.GetConstArrayView(CollisionTransforms).GetData();
258 Объявляет — const Softs::FSolverRigidTransform3* const OldCollisionTransformsLocal = ParticlesInput.GetConstArrayView(OldCollisionTransforms).GetData();
259 Объявляет — Softs::FSolverRigidTransform3* const LastSubframeCollisionTransformsCCDLocal = ParticlesInput.GetArrayView(LastSubframeCollisionTransformsCCD).GetData();
260 Объявляет — Softs::FSolverVec3* const X = ParticlesInput.XArray().GetData();
261 Объявляет — Softs::FSolverVec3* const V = ParticlesInput.GetV().GetData();
262 Объявляет — Softs::FSolverVec3* const W = ParticlesInput.GetW().GetData();
263 Объявляет — Softs::FSolverRotation3* const R = ParticlesInput.GetR().GetData();
265 Цикл — for (int32 Index = 0; Index < ParticlesInput.GetRangeSize(); ++Index)
267   Записывает в LastSubframeCollisionTransformsCCDLocal[Index] значение Softs::FSolverRigidTransform3(X[Index], R[Index])
268   Объявляет — const Softs::FSolverVec3 NewX = Alpha * CollisionTransformsLocal[Index].GetTranslation() + ((Softs::FSolverReal)1. - Alpha) * OldCollisionTransformsLocal[Index].GetTranslation();
270   Записывает в V[Index] значение (NewX - X[Index]) / Dt
271   Записывает в X[Index] значение NewX
272   Объявляет — const Softs::FSolverRotation3 NewR = Softs::FSolverRotation3::Slerp(OldCollisionTransformsLocal[Index].GetRotation(), CollisionTransformsLocal[Index].GetRotation(), Alpha);
273   Объявляет — const Softs::FSolverRotation3 Delta = NewR * R[Index].Inverse();
274   Объявляет — const Softs::FSolverReal Angle = Delta.GetAngle();
275   Объявляет — const Softs::FSolverVec3 Axis = Delta.GetRotationAxis();
276   Записывает в W[Index] значение (Softs::FSolverVec3)Axis * Angle / Dt
277   Записывает в R[Index] значение NewR
280 Объявляет — const int32 CollisionRangeId = ParticlesInput.GetRangeId();
281 Если (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId))
283   Вызывает Colliders->KinematicUpdate(ParticlesInput, Dt, Alpha)
```

<a id="sym-112155"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 332 · function

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0302(Softs::FSolverParticles& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime, const int32 Index)
```

Лямбда AST · строки 332–336

```
331 Захват лямбды — [this]
333 Записывает в ParticlesInput.P(Index) значение InterpolatedAnimationPositions[Index]
335 Записывает в ParticlesInput.V(Index) значение AnimationVelocities[Index]
```

<a id="sym-112156"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 340 · function

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver::__anonee0f4b3c0402(Softs::FSolverCollisionParticles& ParticlesInput, const Softs::FSolverReal Dt, const Softs::FSolverReal LocalTime, const int32 Index)
```

Лямбда AST · строки 340–355

```
339 Захват лямбды — [this]
341 Записывает в LastSubframeCollisionTransformsCCD[Index] значение Softs::FSolverRigidTransform3(ParticlesInput.GetX(Index), ParticlesInput.GetR(Index))
343 Вызывает checkSlow(Dt > SMALL_NUMBER && DeltaTime > SMALL_NUMBER)
344 Объявляет — const Softs::FSolverReal Alpha = (LocalTime - Time) / DeltaTime;
345 Объявляет — const Softs::FSolverVec3 NewX = Alpha * CollisionTransforms[Index].GetTranslation() + ((Softs::FSolverReal)1. - Alpha) * OldCollisionTransforms[Index].GetTranslation();
347 Записывает в ParticlesInput.V(Index) значение (NewX - ParticlesInput.GetX(Index)) / Dt
348 Записывает в ParticlesInput.X(Index) значение NewX
349 Объявляет — const Softs::FSolverRotation3 NewR = Softs::FSolverRotation3::Slerp(OldCollisionTransforms[Index].GetRotation(), CollisionTransforms[Index].GetRotation(), Alpha);
350 Объявляет — const Softs::FSolverRotation3 Delta = NewR * ParticlesInput.GetR(Index).Inverse();
351 Объявляет — const Softs::FSolverReal Angle = Delta.GetAngle();
352 Объявляет — const Softs::FSolverVec3 Axis = Delta.GetRotationAxis();
353 Записывает в ParticlesInput.W(Index) значение (Softs::FSolverVec3)Axis * Angle / Dt
354 Вызывает ParticlesInput.SetR(Index, NewR)
```

<a id="sym-112157"></a>

## Chaos::FClothingSimulationSolver::~FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 359 · function

```
Chaos::FClothingSimulationSolver::~FClothingSimulationSolver()
```

AST · строки 359–366

```
362 Если (PropertyCollection.IsValid())
364   Операция — delete Config
```

<a id="sym-112158"></a>

## Chaos::FClothingSimulationSolver::SetLocalSpaceLocation

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 368 · function

```
void Chaos::FClothingSimulationSolver::SetLocalSpaceLocation(const FVec3 & InLocalSpaceLocation,bool bReset)
```

AST · строки 368–375

```
370 Записывает в LocalSpaceLocation значение InLocalSpaceLocation
371 Если (bReset)
373   Записывает в OldLocalSpaceLocation значение InLocalSpaceLocation
```

<a id="sym-112159"></a>

## Chaos::FClothingSimulationSolver::SetLocalSpaceScale

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 377 · function

```
void Chaos::FClothingSimulationSolver::SetLocalSpaceScale(FReal InLocalSpaceScale,bool bReset)
```

AST · строки 377–384

```
379 Записывает в LocalSpaceScale значение InLocalSpaceScale
380 Если (bReset)
382   Записывает в OldLocalSpaceScale значение InLocalSpaceScale
```

<a id="sym-112160"></a>

## Chaos::FClothingSimulationSolver::SetCloths

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 386 · function

```
void Chaos::FClothingSimulationSolver::SetCloths(TArray<FClothingSimulationCloth * > && InCloths)
```

AST · строки 386–412

```
389 Вызывает RemoveCloths()
392 Записывает в Cloths значение MoveTemp(InCloths)
395 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
397   Вызывает check(Cloth)
400   Вызывает Cloth->Add(this)
403   Вызывает Cloth->PreUpdate(this)
404   Вызывает Cloth->Update(this)
408 Если (PBDEvolution)
410   Записывает в CollisionParticlesOffset значение PBDEvolution->CollisionParticles().Size()
```

<a id="sym-112161"></a>

## Chaos::FClothingSimulationSolver::AddCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 414 · function

```
void Chaos::FClothingSimulationSolver::AddCloth(FClothingSimulationCloth * InCloth)
```

AST · строки 414–438

```
416 Вызывает check(InCloth)
418 Если (Cloths.Find(InCloth) != INDEX_NONE)
420   Завершает вызов без значения
424 Вызывает Cloths.Emplace(InCloth)
427 Вызывает ResetCollisionParticles(CollisionParticlesOffset)
430 Вызывает InCloth->Add(this)
433 Вызывает InCloth->PreUpdate(this)
434 Вызывает InCloth->Update(this)
437 Записывает в CollisionParticlesOffset значение PBDEvolution ? PBDEvolution->CollisionParticles().Size() : 0
```

<a id="sym-112162"></a>

## Chaos::FClothingSimulationSolver::RemoveCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 440 · function

```
void Chaos::FClothingSimulationSolver::RemoveCloth(FClothingSimulationCloth * InCloth)
```

AST · строки 440–469

```
442 Если (Cloths.Find(InCloth) == INDEX_NONE)
444   Завершает вызов без значения
448 Вызывает InCloth->Remove(this)
451 Вызывает Cloths.RemoveSwap(InCloth)
454 Вызывает Reset()
457 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
460   Вызывает Cloth->Add(this)
463   Вызывает Cloth->PreUpdate(this)
464   Вызывает Cloth->Update(this)
468 Записывает в CollisionParticlesOffset значение PBDEvolution ? PBDEvolution->CollisionParticles().Size() : 0
```

<a id="sym-112163"></a>

## Chaos::FClothingSimulationSolver::RemoveCloths

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 471 · function

```
void Chaos::FClothingSimulationSolver::RemoveCloths()
```

AST · строки 471–483

```
474 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
476   Вызывает Cloth->Remove(this)
478 Вызывает Cloths.Reset()
482 Вызывает Reset()
```

<a id="sym-112164"></a>

## Chaos::FClothingSimulationSolver::RefreshCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 485 · function

```
void Chaos::FClothingSimulationSolver::RefreshCloth(FClothingSimulationCloth * InCloth)
```

AST · строки 485–494

```
487 Если (Cloths.Find(InCloth) == INDEX_NONE)
489   Завершает вызов без значения
493 Вызывает RefreshCloths()
```

<a id="sym-112165"></a>

## Chaos::FClothingSimulationSolver::RefreshCloths

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 496 · function

```
void Chaos::FClothingSimulationSolver::RefreshCloths()
```

AST · строки 496–521

```
499 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
502   Вызывает Cloth->Remove(this)
506 Вызывает Reset()
509 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
512   Вызывает Cloth->Add(this)
515   Вызывает Cloth->PreUpdate(this)
516   Вызывает Cloth->Update(this)
520 Записывает в CollisionParticlesOffset значение PBDEvolution ? PBDEvolution->CollisionParticles().Size() : 0
```

<a id="sym-112166"></a>

## Chaos::FClothingSimulationSolver::SetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 523 · function

```
void Chaos::FClothingSimulationSolver::SetConfig(FClothingSimulationConfig * InConfig)
```

AST с фрагментами · строки 523–544

```
526 Если (PropertyCollection.IsValid())
528   Операция — delete Config
529   Вызывает PropertyCollection.Reset()
532 Если (InConfig)
534   Записывает в Config значение InConfig
536 Иначе
539   Записывает в PropertyCollection значение MakeShared<FManagedArrayCollection>()
540   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove these pragmas when the method is removed and the TArray can be correctly deducted again Config = new FClothingSimulationConfig({ PropertyCollection });
542   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-112167"></a>

## Chaos::FClothingSimulationSolver::SetSolverLOD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 546 · function

```
void Chaos::FClothingSimulationSolver::SetSolverLOD(int32 LODIndex)
```

AST · строки 546–550

```
548 Вызывает checkfSlow(Config && Config->GetNumLODs(), TEXT("Config must be initialized first."))
549 Записывает в SolverLOD значение FMath::Min(LODIndex, Config->GetNumLODs() - 1)
```

<a id="sym-112168"></a>

## Chaos::FClothingSimulationSolver::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 552 · function

```
void Chaos::FClothingSimulationSolver::Reset()
```

AST · строки 552–565

```
554 Если (Evolution)
556   Объявляет — constexpr bool bResetGlobalRules = false;
557   Вызывает Evolution->Reset(bResetGlobalRules)
558   Вызывает ClothsConstraints.Reset()
560 Иначе
562   Вызывает ResetParticles()
563   Вызывает ResetCollisionParticles()
```

<a id="sym-112169"></a>

## Chaos::FClothingSimulationSolver::ResetParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 567 · function

```
void Chaos::FClothingSimulationSolver::ResetParticles()
```

AST · строки 567–575

```
569 Если (PBDEvolution)
571   Вызывает PBDEvolution->ResetParticles()
572   Вызывает PBDEvolution->ResetConstraintRules()
573   Вызывает ClothsConstraints.Reset()
```

<a id="sym-112170"></a>

## Chaos::FClothingSimulationSolver::ResetCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 577 · function

```
void Chaos::FClothingSimulationSolver::ResetCollisionParticles(int32 InCollisionParticlesOffset)
```

AST · строки 577–585

```
579 Если (PBDEvolution)
581   Вызывает PBDEvolution->ResetCollisionParticles(InCollisionParticlesOffset)
582   Записывает в CollisionParticlesOffset значение InCollisionParticlesOffset
583   Записывает в CollisionParticlesSize значение 0
```

<a id="sym-112171"></a>

## Chaos::FClothingSimulationSolver::AddParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 587 · function

```
int32 Chaos::FClothingSimulationSolver::AddParticles(int32 NumParticles,uint32 GroupId)
```

AST · строки 587–628

```
589 Если (!NumParticles)
591   Возвращает INDEX_NONE
593 Объявляет — constexpr bool bActivateFalse = false;
594 Объявляет — const int32 ParticleRangeId = Evolution ? Evolution->AddSoftBody(GroupId, NumParticles, bActivateFalse) : PBDEvolution->AddParticleRange(NumParticles, GroupId, bActivateFalse);
598 Вызывает check(!ClothsConstraints.Find(ParticleRangeId))
600 Если (Evolution)
602   Вызывает ClothsConstraints.Emplace(ParticleRangeId, MakeUnique<FClothConstraints>()) ->Initialize( Evolution.Get(), &PerSolverField, InterpolatedAnimationPositions, InterpolatedAnimationNormals, AnimationVelocities, Normals, LastSubframeCollisionTransformsCCD, Collided, CollisionContacts, CollisionNormals, CollisionPhis, ParticleRangeId)
617 Иначе
619   Вызывает check(PBDEvolution)
620   Вызывает ClothsConstraints.Emplace(ParticleRangeId, MakeUnique<FClothConstraints>()) ->Initialize(PBDEvolution.Get(), InterpolatedAnimationPositions, OldAnimationPositions, InterpolatedAnimationNormals, AnimationVelocities, ParticleRangeId, NumParticles)
625 Вызывает EnableParticles(ParticleRangeId, false)
627 Возвращает ParticleRangeId
```

<a id="sym-112172"></a>

## Chaos::FClothingSimulationSolver::EnableParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 630 · function

```
void Chaos::FClothingSimulationSolver::EnableParticles(int32 ParticleRangeId,bool bEnable)
```

AST · строки 630–641

```
632 Если (Evolution)
634   Вызывает Evolution->ActivateSoftBody(ParticleRangeId, bEnable)
636 Иначе
638   Вызывает PBDEvolution->ActivateParticleRange(ParticleRangeId, bEnable)
639   Вызывает GetClothConstraints(ParticleRangeId).Enable(bEnable)
```

<a id="sym-112173"></a>

## Chaos::FClothingSimulationSolver::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 643 · function

```
void Chaos::FClothingSimulationSolver::ResetStartPose(int32 ParticleRangeId,int32 NumParticles)
```

AST · строки 643–662

```
645 Объявляет — Softs::FPAndInvM* const PandInvMs = GetParticlePandInvMs(ParticleRangeId);
646 Объявляет — Softs::FSolverVec3* const Xs = GetParticleXs(ParticleRangeId);
647 Объявляет — Softs::FSolverVec3* const Vs = GetParticleVs(ParticleRangeId);
648 Объявляет — const Softs::FSolverVec3* const Positions = GetAnimationPositions(ParticleRangeId);
649 Объявляет — const Softs::FSolverVec3* const AnimNormals = GetAnimationNormals(ParticleRangeId);
650 Объявляет — Softs::FSolverVec3* const OldPositions = GetOldAnimationPositions(ParticleRangeId);
651 Объявляет — Softs::FSolverVec3* const InterpolatedPositions = GetInterpolatedAnimationPositions(ParticleRangeId);
652 Объявляет — Softs::FSolverVec3* const AnimationVs = GetAnimationVelocities(ParticleRangeId);
653 Объявляет — Softs::FSolverVec3* const OldAnimNormals = GetOldAnimationNormals(ParticleRangeId);
654 Объявляет — Softs::FSolverVec3* const InterpolatedNormals = GetInterpolatedAnimationNormals(ParticleRangeId);
656 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
658   Записывает в PandInvMs[Index].P значение Xs[Index] = OldPositions[Index] = InterpolatedPositions[Index] = Positions[Index]
659   Записывает в OldAnimNormals[Index] значение InterpolatedNormals[Index] = AnimNormals[Index]
660   Записывает в Vs[Index] значение AnimationVelocities[Index] = Softs::FSolverVec3(0.)
```

<a id="sym-112174"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMs

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 664 · function

```
const TArray<Softs::FPAndInvM> & Chaos::FClothingSimulationSolver::GetParticlePandInvMs() const
```

Границы Ctags · строки 664–667

```
666 Возвращает Evolution ? Evolution->GetParticles().GetPAndInvM() : PBDEvolution->GetParticles().GetPAndInvM()
```

<a id="sym-112175"></a>

## Chaos::FClothingSimulationSolver::GetParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 669 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetParticleXs() const
```

Границы Ctags · строки 669–672

```
671 Возвращает Evolution ? Evolution->GetParticles().XArray() : PBDEvolution->GetParticles().XArray()
```

<a id="sym-112176"></a>

## Chaos::FClothingSimulationSolver::GetParticleVs

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 674 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetParticleVs() const
```

Границы Ctags · строки 674–677

```
676 Возвращает Evolution ? Evolution->GetParticles().GetV() : PBDEvolution->GetParticles().GetV()
```

<a id="sym-112177"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMasses

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 679 · function

```
const TArray<Softs::FSolverReal> & Chaos::FClothingSimulationSolver::GetParticleInvMasses() const
```

Границы Ctags · строки 679–682

```
681 Возвращает Evolution ? Evolution->GetParticles().GetInvM() : PBDEvolution->GetParticles().GetInvM()
```

<a id="sym-112178"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 684 · function

```
TConstArrayView<Softs::FPAndInvM> Chaos::FClothingSimulationSolver::GetParticlePandInvMsView(int32 ParticleRangeId) const
```

AST · строки 684–687

```
686 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetPAndInvM() : Private::GetPBDParticleConstArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetPAndInvM())
```

<a id="sym-112179"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 689 · function

```
TArrayView<Softs::FPAndInvM> Chaos::FClothingSimulationSolver::GetParticlePandInvMsView(int32 ParticleRangeId)
```

AST · строки 689–692

```
691 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetPAndInvM() : Private::GetPBDParticleArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetPAndInvM())
```

<a id="sym-112180"></a>

## Chaos::FClothingSimulationSolver::GetParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 694 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleXsView(int32 ParticleRangeId) const
```

AST · строки 694–697

```
696 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).XArray() : Private::GetPBDParticleConstArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().XArray())
```

<a id="sym-112181"></a>

## Chaos::FClothingSimulationSolver::GetParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 699 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleXsView(int32 ParticleRangeId)
```

AST · строки 699–702

```
701 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).XArray() : Private::GetPBDParticleArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().XArray())
```

<a id="sym-112182"></a>

## Chaos::FClothingSimulationSolver::GetParticleVsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 704 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleVsView(int32 ParticleRangeId) const
```

AST · строки 704–707

```
706 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetV() : Private::GetPBDParticleConstArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetV())
```

<a id="sym-112183"></a>

## Chaos::FClothingSimulationSolver::GetParticleVsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 709 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleVsView(int32 ParticleRangeId)
```

AST · строки 709–712

```
711 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetV() : Private::GetPBDParticleArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetV())
```

<a id="sym-112184"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMassesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 714 · function

```
TConstArrayView<Softs::FSolverReal> Chaos::FClothingSimulationSolver::GetParticleInvMassesView(int32 ParticleRangeId) const
```

AST · строки 714–717

```
716 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetInvM() : Private::GetPBDParticleConstArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetInvM())
```

<a id="sym-112185"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMassesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 719 · function

```
TArrayView<Softs::FSolverReal> Chaos::FClothingSimulationSolver::GetParticleInvMassesView(int32 ParticleRangeId)
```

AST · строки 719–722

```
721 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetInvM() : Private::GetPBDParticleArrayView(PBDEvolution, ParticleRangeId, PBDEvolution->GetParticles().GetInvM())
```

<a id="sym-112186"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 724 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, OldAnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, OldAnimationPositions)
```

<a id="sym-112187"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 729 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, OldAnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, OldAnimationPositions)
```

<a id="sym-112188"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 734 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationPositionsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationPositions)
```

<a id="sym-112189"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 739 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationPositionsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationPositions)
```

<a id="sym-112190"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 744 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationPositions)
```

<a id="sym-112191"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 749 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationPositions)
```

<a id="sym-112192"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 754 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, OldAnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, OldAnimationNormals)
```

<a id="sym-112193"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 759 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, OldAnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, OldAnimationNormals)
```

<a id="sym-112194"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 764 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationNormalsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationNormals)
```

<a id="sym-112195"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 769 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationNormalsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationNormals)
```

<a id="sym-112196"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 774 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationNormals)
```

<a id="sym-112197"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 779 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, InterpolatedAnimationNormals)
```

<a id="sym-112198"></a>

## Chaos::FClothingSimulationSolver::GetNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 784 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetNormalsView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, Normals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, Normals)
```

<a id="sym-112199"></a>

## Chaos::FClothingSimulationSolver::GetNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 789 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetNormalsView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, Normals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, Normals)
```

<a id="sym-112200"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 794 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView(int32 ParticleRangeId) const
```

Возвращает результат Private::GetParticleConstArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationVelocities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает Private::GetParticleConstArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationVelocities)
```

<a id="sym-112201"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 799 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView(int32 ParticleRangeId)
```

Возвращает результат Private::GetParticleArrayView с аргументами Evolution, PBDEvolution, ParticleRangeId, AnimationVelocities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает Private::GetParticleArrayView(Evolution, PBDEvolution, ParticleRangeId, AnimationVelocities)
```

<a id="sym-112202"></a>

## Chaos::FClothingSimulationSolver::AddCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 804 · function

```
int32 Chaos::FClothingSimulationSolver::AddCollisionParticles(int32 NumCollisionParticles,uint32 GroupId,int32 RecycledCollisionRangeId)
```

AST · строки 804–881

```
806 Объявляет — constexpr bool bActivateFalse = false;
808 Объявляет — int32 CollisionRangeId = INDEX_NONE;
809 Если (Evolution)
811   Если (Evolution->IsValidCollisionParticleRange(RecycledCollisionRangeId))
813     Если (Evolution->GetCollisionParticleRange(RecycledCollisionRangeId).GetRangeSize() == NumCollisionParticles)
815       Возвращает RecycledCollisionRangeId
818     Вызывает Evolution->RemoveCollisionParticleRange(RecycledCollisionRangeId)
819     Вызывает ComplexColliders.Remove(RecycledCollisionRangeId)
820     Объявляет — const TArray<int32>& GroupSoftBodies = Evolution->GetGroupSoftBodies(GroupId);
821     Перебор — for (int32 SoftBodyId : GroupSoftBodies)
823       Если (TUniquePtr<FClothConstraints>* ClothConstraints = ClothsConstraints.Find(SoftBodyId))
825         Вызывает check(ClothConstraints)
826         Вызывает (*ClothConstraints)->OnCollisionRangeRemoved(RecycledCollisionRangeId)
830   Если (NumCollisionParticles)
832     Записывает в CollisionRangeId значение Evolution->AddCollisionParticleRange(GroupId, NumCollisionParticles, bActivateFalse)
835     Вызывает ComplexColliders.Emplace(CollisionRangeId, MakeUnique<FClothComplexColliders>(Evolution.Get(), CollisionRangeId))
838 Иначе
844   Если (RecycledCollisionRangeId == CollisionParticlesOffset + CollisionParticlesSize)
846     Обновляет CollisionParticlesSize операцией += с NumCollisionParticles
849     Если (CollisionParticlesOffset + CollisionParticlesSize <= (int32)PBDEvolution->CollisionParticles().Size() && // Check first that the range hasn't been reset NumCollisionParticles == PBDEvolution->GetCollisionParticleRangeSize(RecycledCollisionRangeId))
852       Возвращает RecycledCollisionRangeId
855     Вызывает PBDEvolution->ResetCollisionParticles(RecycledCollisionRangeId)
858   Если (NumCollisionParticles)
860     Записывает в CollisionRangeId значение PBDEvolution->AddCollisionParticleRange(NumCollisionParticles, GroupId, /*bActivate =*/ false)
864 Если (CollisionRangeId != INDEX_NONE)
867   Объявляет — Softs::FSolverRotation3* const Rs = GetCollisionParticleRs(CollisionRangeId);
868   Объявляет — Softs::FSolverVec3* const Xs = GetCollisionParticleXs(CollisionRangeId);
870   Цикл — for (int32 Index = 0; Index < NumCollisionParticles; ++Index)
872     Записывает в Xs[Index] значение Softs::FSolverVec3(0.)
873     Записывает в Rs[Index] значение Softs::FSolverRotation3::FromIdentity()
877   Вызывает EnableCollisionParticles(CollisionRangeId, false)
880 Возвращает CollisionRangeId
```

<a id="sym-112203"></a>

## Chaos::FClothingSimulationSolver::EnableCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 883 · function

```
void Chaos::FClothingSimulationSolver::EnableCollisionParticles(int32 Offset,bool bEnable)
```

AST · строки 883–899

```
885 Ветка препроцессора — #if !UE_BUILD_SHIPPING
886   Объявляет — const bool bFilteredEnable = bClothSolverDisableCollision ? false : bEnable;
887   Ветка препроцессора — #else
888     Объявляет — const bool bFilteredEnable = bEnable;
890 Если (Evolution)
892   Вызывает Evolution->ActivateCollisionParticleRange(Offset, bFilteredEnable)
894 Иначе
896   Вызывает check(PBDEvolution)
897   Вызывает PBDEvolution->ActivateCollisionParticleRange(Offset, bFilteredEnable)
```

<a id="sym-112204"></a>

## Chaos::FClothingSimulationSolver::ResetCollisionStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 901 · function

```
void Chaos::FClothingSimulationSolver::ResetCollisionStartPose(int32 CollisionRangeId,int32 NumCollisionParticles)
```

AST · строки 901–916

```
903 Объявляет — const Softs::FSolverRigidTransform3* const Transforms = GetCollisionTransforms(CollisionRangeId);
904 Объявляет — Softs::FSolverRigidTransform3* const OldTransforms = GetOldCollisionTransforms(CollisionRangeId);
905 Объявляет — Softs::FSolverRotation3* const Rs = GetCollisionParticleRs(CollisionRangeId);
906 Объявляет — Softs::FSolverVec3* const Xs = GetCollisionParticleXs(CollisionRangeId);
907 Объявляет — Softs::FSolverRigidTransform3* const LastSubframeCollisionTransformsCCDs = GetLastSubframeCollisionTransformsCCD(CollisionRangeId);
909 Цикл — for (int32 Index = 0; Index < NumCollisionParticles; ++Index)
911   Записывает в OldTransforms[Index] значение Transforms[Index]
912   Записывает в Xs[Index] значение Transforms[Index].GetTranslation()
913   Записывает в Rs[Index] значение Transforms[Index].GetRotation()
914   Записывает в LastSubframeCollisionTransformsCCDs[Index] значение Transforms[Index]
```

<a id="sym-112205"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 918 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView(int32 CollisionRangeId) const
```

Возвращает результат Private::GetCollisionParticleConstArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionBoneIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает Private::GetCollisionParticleConstArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionBoneIndices)
```

<a id="sym-112206"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 923 · function

```
TArrayView<int32> Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView(int32 CollisionRangeId)
```

Возвращает результат Private::GetCollisionParticleArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionBoneIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–926

```
925 Возвращает Private::GetCollisionParticleArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionBoneIndices)
```

<a id="sym-112207"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 928 · function

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView(int32 CollisionRangeId) const
```

Возвращает результат Private::GetCollisionParticleConstArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionBaseTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает Private::GetCollisionParticleConstArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionBaseTransforms)
```

<a id="sym-112208"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 933 · function

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView(int32 CollisionRangeId)
```

Возвращает результат Private::GetCollisionParticleArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionBaseTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–936

```
935 Возвращает Private::GetCollisionParticleArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionBaseTransforms)
```

<a id="sym-112209"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 938 · function

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView(int32 CollisionRangeId) const
```

Возвращает результат Private::GetCollisionParticleConstArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, OldCollisionTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–941

```
940 Возвращает Private::GetCollisionParticleConstArrayView(Evolution, PBDEvolution, CollisionRangeId, OldCollisionTransforms)
```

<a id="sym-112210"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 943 · function

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView(int32 CollisionRangeId)
```

Возвращает результат Private::GetCollisionParticleArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, OldCollisionTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает Private::GetCollisionParticleArrayView(Evolution, PBDEvolution, CollisionRangeId, OldCollisionTransforms)
```

<a id="sym-112211"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 948 · function

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionTransformsView(int32 CollisionRangeId) const
```

Возвращает результат Private::GetCollisionParticleConstArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–951

```
950 Возвращает Private::GetCollisionParticleConstArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionTransforms)
```

<a id="sym-112212"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 953 · function

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionTransformsView(int32 CollisionRangeId)
```

Возвращает результат Private::GetCollisionParticleArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, CollisionTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–956

```
955 Возвращает Private::GetCollisionParticleArrayView(Evolution, PBDEvolution, CollisionRangeId, CollisionTransforms)
```

<a id="sym-112213"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 958 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetCollisionParticleXsView(int32 CollisionRangeId) const
```

AST · строки 958–961

```
960 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).XArray() : Private::GetPBDCollisionParticleConstArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->CollisionParticles().XArray())
```

<a id="sym-112214"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 963 · function

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetCollisionParticleXsView(int32 CollisionRangeId)
```

AST · строки 963–966

```
965 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).XArray() : Private::GetPBDCollisionParticleArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->CollisionParticles().XArray())
```

<a id="sym-112215"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 968 · function

```
TConstArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationSolver::GetCollisionParticleRsView(int32 CollisionRangeId) const
```

AST · строки 968–971

```
970 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).GetR() : Private::GetPBDCollisionParticleConstArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->CollisionParticles().GetR())
```

<a id="sym-112216"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRsView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 973 · function

```
TArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationSolver::GetCollisionParticleRsView(int32 CollisionRangeId)
```

AST · строки 973–976

```
975 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).GetR() : Private::GetPBDCollisionParticleArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->CollisionParticles().GetR())
```

<a id="sym-112217"></a>

## Chaos::FClothingSimulationSolver::GetCollisionGeometryView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 978 · function

```
TConstArrayView<FImplicitObjectPtr> Chaos::FClothingSimulationSolver::GetCollisionGeometryView(int32 CollisionRangeId) const
```

AST · строки 978–981

```
980 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).GetAllGeometry() : Private::GetPBDCollisionParticleConstArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->CollisionParticles().GetAllGeometry())
```

<a id="sym-112218"></a>

## Chaos::FClothingSimulationSolver::GetCollisionStatusView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 983 · function

```
TConstArrayView<bool> Chaos::FClothingSimulationSolver::GetCollisionStatusView(int32 CollisionRangeId) const
```

AST · строки 983–986

```
985 Возвращает Evolution ? Evolution->GetCollisionParticleRange(CollisionRangeId).GetConstArrayView(Collided) : Private::GetPBDCollisionParticleConstArrayView(PBDEvolution, CollisionRangeId, PBDEvolution->GetCollisionStatus())
```

<a id="sym-112219"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 988 · function

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView(int32 CollisionRangeId) const
```

Возвращает результат Private::GetCollisionParticleConstArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, LastSubframeCollisionTransformsCCD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает Private::GetCollisionParticleConstArrayView(Evolution, PBDEvolution, CollisionRangeId, LastSubframeCollisionTransformsCCD)
```

<a id="sym-112220"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 993 · function

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView(int32 CollisionRangeId)
```

Возвращает результат Private::GetCollisionParticleArrayView с аргументами Evolution, PBDEvolution, CollisionRangeId, LastSubframeCollisionTransformsCCD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает Private::GetCollisionParticleArrayView(Evolution, PBDEvolution, CollisionRangeId, LastSubframeCollisionTransformsCCD)
```

<a id="sym-112221"></a>

## Chaos::FClothingSimulationSolver::SetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 998 · function

```
void Chaos::FClothingSimulationSolver::SetCollisionGeometry(int32 CollisionRangeId,int32 Index,FImplicitObjectPtr && Geometry)
```

AST · строки 998–1008

```
1000 Если (Evolution)
1002   Вызывает Evolution->GetCollisionParticleRange(CollisionRangeId).SetGeometry(Index, MoveTemp(Geometry))
1004 Иначе
1006   Вызывает PBDEvolution->CollisionParticles().SetGeometry(CollisionRangeId + Index, MoveTemp(Geometry))
```

<a id="sym-112222"></a>

## Chaos::FClothingSimulationSolver::GetCollisionContacts

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1010 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetCollisionContacts() const
```

Границы Ctags · строки 1010–1013

```
1012 Возвращает Evolution ? CollisionContacts : PBDEvolution->GetCollisionContacts()
```

<a id="sym-112223"></a>

## Chaos::FClothingSimulationSolver::GetCollisionPhis

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1015 · function

```
const TArray<Softs::FSolverReal> & Chaos::FClothingSimulationSolver::GetCollisionPhis() const
```

Границы Ctags · строки 1015–1018

```
1017 Возвращает Evolution ? CollisionPhis : PBDEvolution->GetCollisionPhis()
```

<a id="sym-112224"></a>

## Chaos::FClothingSimulationSolver::GetCollisionNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1020 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetCollisionNormals() const
```

Границы Ctags · строки 1020–1023

```
1022 Возвращает Evolution ? CollisionNormals : PBDEvolution->GetCollisionNormals()
```

<a id="sym-112225"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassUniform

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1025 · function

```
void Chaos::FClothingSimulationSolver::SetParticleMassUniform(int32 ParticleRangeId,const FVector2f & UniformMass,const TConstArrayView<FRealSingle> & UniformMassMultipliers,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 1025–1057

```
1027 Если (Evolution)
1029   Объявляет — Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(ParticleRangeId);
1031   Объявляет — const Softs::FPBDFlatWeightMapView UniformMasses(UniformMass, UniformMassMultipliers, Particles.GetRangeSize());
1034   Объявляет — const TSet<int32> Vertices = Mesh.GetVertices();
1035   Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
1037     Записывает в Particles.M(Index) значение Vertices.Contains(Index) ? UniformMasses.GetValue(Index) : (Softs::FSolverReal)0.
1039   Вызывает ParticleMassClampAndKinematicStateUpdate(Particles, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
1041 Иначе
1044   Объявляет — const int32 Size = PBDEvolution->GetParticleRangeSize(ParticleRangeId);
1045   Объявляет — const Softs::FPBDFlatWeightMapView UniformMasses(UniformMass, UniformMassMultipliers, Size);
1048   Объявляет — const TSet<int32> Vertices = Mesh.GetVertices();
1049   Объявляет — Softs::FSolverParticles& Particles = PBDEvolution->Particles();
1050   Цикл — for (int32 Index = 0; Index < Size; ++Index)
1052     Объявляет — const int32 IndexWithOffset = Index + ParticleRangeId;
1053     Записывает в Particles.M(IndexWithOffset) значение Vertices.Contains(IndexWithOffset) ? UniformMasses.GetValue(Index) : (Softs::FSolverReal)0.
1055   Вызывает ParticleMassClampAndKinematicStateUpdate(ParticleRangeId, Size, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
```

<a id="sym-112226"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassFromTotalMass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1059 · function

```
void Chaos::FClothingSimulationSolver::SetParticleMassFromTotalMass(int32 ParticleRangeId,FRealSingle TotalMass,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 1059–1092

```
1061 Если (Evolution)
1063   Объявляет — Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(ParticleRangeId);
1066   Объявляет — const Softs::FSolverReal TotalArea = SetParticleMassPerArea(Particles, Mesh);
1069   Объявляет — const Softs::FSolverReal Density = TotalArea > (Softs::FSolverReal)0. ? (Softs::FSolverReal)TotalMass / TotalArea : (Softs::FSolverReal)1.;
1072   Вызывает ParticleMassUpdateDensity(Particles, Mesh, Softs::FSolverVec2(Density), TConstArrayView<FRealSingle>())
1074   Вызывает ParticleMassClampAndKinematicStateUpdate(Particles, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
1076 Иначе
1079   Объявляет — const int32 Size = PBDEvolution->GetParticleRangeSize(ParticleRangeId);
1082   Объявляет — const Softs::FSolverReal TotalArea = SetParticleMassPerArea(ParticleRangeId, Size, Mesh);
1085   Объявляет — const Softs::FSolverReal Density = TotalArea > (Softs::FSolverReal)0. ? (Softs::FSolverReal)TotalMass / TotalArea : (Softs::FSolverReal)1.;
1088   Вызывает ParticleMassUpdateDensity(Mesh, ParticleRangeId, Size, Softs::FSolverVec2(Density), TConstArrayView<FRealSingle>())
1090   Вызывает ParticleMassClampAndKinematicStateUpdate(ParticleRangeId, Size, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
```

<a id="sym-112227"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassFromDensity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1094 · function

```
void Chaos::FClothingSimulationSolver::SetParticleMassFromDensity(int32 ParticleRangeId,const FVector2f & Density,const TConstArrayView<float> & DensityMultipliers,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 1094–1127

```
1096 Если (Evolution)
1098   Объявляет — Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(ParticleRangeId);
1101   Объявляет — const Softs::FSolverReal TotalArea = SetParticleMassPerArea(Particles, Mesh);
1104   Объявляет — const Softs::FSolverVec2 DensityScaled = Density / FMath::Square(ClothingSimulationSolverConstant::WorldScale);
1107   Вызывает ParticleMassUpdateDensity(Particles, Mesh, DensityScaled, DensityMultipliers)
1109   Вызывает ParticleMassClampAndKinematicStateUpdate(Particles, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
1111 Иначе
1114   Объявляет — const int32 Size = PBDEvolution->GetParticleRangeSize(ParticleRangeId);
1117   Объявляет — const Softs::FSolverReal TotalArea = SetParticleMassPerArea(ParticleRangeId, Size, Mesh);
1120   Объявляет — const Softs::FSolverVec2 DensityScaled = Density / FMath::Square(ClothingSimulationSolverConstant::WorldScale);
1123   Вызывает ParticleMassUpdateDensity(Mesh, ParticleRangeId, Size, DensityScaled, DensityMultipliers)
1125   Вызывает ParticleMassClampAndKinematicStateUpdate(ParticleRangeId, Size, (Softs::FSolverReal)MinPerParticleMass, KinematicPredicate)
```

<a id="sym-112228"></a>

## Chaos::FClothingSimulationSolver::SetReferenceVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1129 · function

```
void Chaos::FClothingSimulationSolver::SetReferenceVelocityScale(uint32 GroupId,const FRigidTransform3 & OldReferenceSpaceTransform,const FRigidTransform3 & ReferenceSpaceTransform,TVec3<FReal> & InOutAppliedReferenceVelocity,TVec3<FReal> & InOutAppliedReferenceAngularVelocity,const EChaosSoftsSimulationSpace VelocityScaleSpace,const TVec3<FRealSingle> & LinearVelocityScale,const TVec3<FRealSingle> & MaxLinearVelocity,const TVec3<FRealSingle> & MaxLinearAcceleration,FRealSingle AngularVelocityScale,FRealSingle MaxAngularVelocity,FRealSingle MaxAngularAcceleration,FRealSingle FictitiousAngularScale,FRealSingle MaxVelocityScale,EFictitiousForcesModel FictitiousForcesModel)
```

AST · строки 1129–1356

```
1146 Объявляет — FRigidTransform3 OldRootBoneLocalTransform = OldReferenceSpaceTransform;
1147 Вызывает OldRootBoneLocalTransform.AddToTranslation(-OldLocalSpaceLocation)
1148 Вызывает check(OldLocalSpaceScale > UE_SMALL_NUMBER)
1149 Объявляет — const FReal OldLocalSpaceScaleInv = 1. / OldLocalSpaceScale;
1150 Вызывает OldRootBoneLocalTransform.ScaleTranslation(OldLocalSpaceScaleInv)
1152 Объявляет — const FVec3 OldAppliedReferenceVelocity(InOutAppliedReferenceVelocity);
1153 Объявляет — const FVec3 OldAppliedReferenceAngularVelocity(InOutAppliedReferenceAngularVelocity);
1155 Объявляет — const FReal SolverVelocityScale = bClothSolverUseVelocityScale ? VelocityScale : (FReal)1.;
1157 Объявляет — auto CalculateClampedVelocityScale = [MaxVelocityScale, SolverVelocityScale](FRealSingle InVelocityScale) { FReal CombinedVelocityScale = SolverVelocityScale * InVelocityScale; if (CombinedVelocityScale <= FMath::Min((FReal)1., (FReal)MaxVelocityScale)) { // When combined velocity scale is <= 1 (or smaller max velocity scale), just use it. return CombinedVelocityScale; } // Otherwise, clamp SolverVelocityScale (what's calculated when doing delta time smoothing) to 1, and apply MaxVelocityScale clamp on the user supplied value. return FMath::Clamp(SolverVelocityScale, (FReal)0., (FReal)1.) * FMath::Clamp(InVelocityScale, (FReal)0., (FReal)MaxVelocityScale); };
1170 Объявляет — const FRotation3 OldReferenceSpaceRotationInverse = OldReferenceSpaceTransform.GetRotation().Inverse();
1171 Объявляет — const FVec3 WorldDeltaTranslation = FRigidTransform3::SubtractTranslations(ReferenceSpaceTransform, OldReferenceSpaceTransform);
1172 Объявляет — const FRotation3 FullDeltaRotationQ = OldReferenceSpaceRotationInverse * ReferenceSpaceTransform.GetRotation();
1173 Объявляет — FReal FullDeltaAngle = FullDeltaRotationQ.GetAngle();
1174 Объявляет — const FVec3 FullAxis = FullDeltaRotationQ.GetRotationAxis();
1175 Если (FullDeltaAngle > (FReal)PI)
1177   Обновляет FullDeltaAngle операцией -= с (FReal)2. * (FReal)PI
1179 Объявляет — const FVec3 FullDeltaRotation = FullDeltaAngle * FullAxis;
1182 Объявляет — FRotation3 VelocityScaleSpaceToOldRefSpace;
1183 Объявляет — FVec3 VelocityScaleSpaceDeltaTranslation;
1184 Выбор ветви — switch (VelocityScaleSpace)
1186   Ветка EChaosSoftsSimulationSpace::WorldSpace
1187     Записывает в VelocityScaleSpaceToOldRefSpace значение OldReferenceSpaceRotationInverse
1188     Записывает в VelocityScaleSpaceDeltaTranslation значение WorldDeltaTranslation
1189     Выходит из ближайшего цикла или switch — break;
1190   Ветка EChaosSoftsSimulationSpace::ComponentSpace
1191     Записывает в VelocityScaleSpaceToOldRefSpace значение OldReferenceSpaceRotationInverse * LocalSpaceRotation
1192     Записывает в VelocityScaleSpaceDeltaTranslation значение LocalSpaceRotation.UnrotateVector(WorldDeltaTranslation)
1193     Выходит из ближайшего цикла или switch — break;
1194   Ветка EChaosSoftsSimulationSpace::ReferenceBoneSpace
1195   Ветка default
1196     Записывает в VelocityScaleSpaceToOldRefSpace значение FRotation3::Identity
1197     Записывает в VelocityScaleSpaceDeltaTranslation значение OldReferenceSpaceRotationInverse * WorldDeltaTranslation
1198     Выходит из ближайшего цикла или switch — break;
1202 Объявляет — const FVec3 LinearRatio = FVec3( CalculateClampedVelocityScale(LinearVelocityScale[0]), CalculateClampedVelocityScale(LinearVelocityScale[1]), CalculateClampedVelocityScale(LinearVelocityScale[2]));
1207 Объявляет — FVec3 AppliedDeltaTranslation = LinearRatio * VelocityScaleSpaceDeltaTranslation;
1210 Объявляет — const FReal AngularRatio = CalculateClampedVelocityScale(AngularVelocityScale);
1211 Объявляет — FVec3 AppliedDeltaRotation = AngularRatio * FullDeltaRotation;
1214 Если (DeltaTime > 0.f)
1216   Объявляет — FVec3 AppliedLinearVelocity = AppliedDeltaTranslation / DeltaTime;
1217   Объявляет — FVec3 AppliedAngularVelocity = AppliedDeltaRotation / DeltaTime;
1220   Если (MaxLinearAcceleration != TVec3<FRealSingle>(TNumericLimits<FRealSingle>::Max()))
1222     Объявляет — FVec3 OldScaledVelocity;
1223     Выбор ветви — switch (VelocityScaleSpace)
1225       Ветка EChaosSoftsSimulationSpace::WorldSpace
1226         Записывает в OldScaledVelocity значение OldAppliedReferenceVelocity
1227         Выходит из ближайшего цикла или switch — break;
1228       Ветка EChaosSoftsSimulationSpace::ComponentSpace
1229         Записывает в OldScaledVelocity значение LocalSpaceRotation.UnrotateVector(OldAppliedReferenceVelocity)
1230         Выходит из ближайшего цикла или switch — break;
1231       Ветка EChaosSoftsSimulationSpace::ReferenceBoneSpace
1232       Ветка default
1233         Записывает в OldScaledVelocity значение (OldReferenceSpaceRotationInverse * OldAppliedReferenceVelocity)
1234         Выходит из ближайшего цикла или switch — break;
1237     Объявляет — const FVec3 ScaledAccelerationTimesDt = AppliedLinearVelocity - OldScaledVelocity;
1238     Цикл — for (int32 Index = 0; Index < 3; ++Index)
1240       Если (MaxLinearAcceleration[Index] != TNumericLimits<FRealSingle>::Max() && MaxLinearAcceleration[Index] >= 0.f && FMath::Abs(ScaledAccelerationTimesDt[Index]) > (FReal)(MaxLinearAcceleration[Index] * DeltaTime * LocalSpaceScale))
1243         Записывает в AppliedLinearVelocity[Index] значение OldScaledVelocity[Index] + FMath::Sign(ScaledAccelerationTimesDt[Index]) * (FReal)(MaxLinearAcceleration[Index] * DeltaTime * LocalSpaceScale)
1249   Если (MaxLinearVelocity != TVec3<FRealSingle>(TNumericLimits<FRealSingle>::Max()))
1251     Цикл — for (int32 Index = 0; Index < 3; ++Index)
1253       Если (MaxLinearVelocity[Index] != TNumericLimits<FRealSingle>::Max() && MaxLinearVelocity[Index] >= 0.f && FMath::Abs(AppliedLinearVelocity[Index]) > (FReal)MaxLinearVelocity[Index] * LocalSpaceScale)
1256         Записывает в AppliedLinearVelocity[Index] значение FMath::Sign(AppliedLinearVelocity[Index]) * (FReal)MaxLinearVelocity[Index] * LocalSpaceScale
1262   Если (!bClothSolverBrokenAccelerationClampingToZero)
1265     Выбор ветви — switch (VelocityScaleSpace)
1267       Ветка EChaosSoftsSimulationSpace::WorldSpace
1268         Записывает в InOutAppliedReferenceVelocity значение AppliedLinearVelocity
1269         Выходит из ближайшего цикла или switch — break;
1270       Ветка EChaosSoftsSimulationSpace::ComponentSpace
1271         Записывает в InOutAppliedReferenceVelocity значение LocalSpaceRotation.RotateVector(AppliedLinearVelocity)
1272         Выходит из ближайшего цикла или switch — break;
1273       Ветка EChaosSoftsSimulationSpace::ReferenceBoneSpace
1274       Ветка default
1275         Записывает в InOutAppliedReferenceVelocity значение OldReferenceSpaceTransform.GetRotation().RotateVector(AppliedLinearVelocity)
1276         Выходит из ближайшего цикла или switch — break;
1280   Записывает в AppliedDeltaTranslation значение AppliedLinearVelocity * DeltaTime
1283   Если (MaxAngularAcceleration != TNumericLimits<FRealSingle>::Max() && MaxAngularAcceleration >= 0.f)
1285     Объявляет — const FVec3 OldScaledAngularVelocity = OldAppliedReferenceAngularVelocity;
1286     Объявляет — const FVec3 ScaledReferenceSpaceAngularAccelerationTimesDt = AppliedAngularVelocity - OldScaledAngularVelocity;
1287     Объявляет — const FReal LenSq = ScaledReferenceSpaceAngularAccelerationTimesDt.SquaredLength();
1288     Если (LenSq > FMath::Square(MaxAngularAcceleration * DeltaTime))
1290       Объявляет — const FReal Scale = MaxAngularAcceleration * DeltaTime * FMath::InvSqrt(LenSq);
1291       Записывает в AppliedAngularVelocity значение OldScaledAngularVelocity + Scale * ScaledReferenceSpaceAngularAccelerationTimesDt
1295   Если (MaxAngularVelocity != TNumericLimits<FRealSingle>::Max() && MaxAngularVelocity >= 0.f)
1297     Объявляет — const FReal LenSq = AppliedAngularVelocity.SquaredLength();
1298     Если (LenSq > FMath::Square(MaxAngularVelocity))
1300       Объявляет — const FReal Scale = MaxAngularVelocity * FMath::InvSqrt(LenSq);
1301       Обновляет AppliedAngularVelocity операцией *= с Scale
1305   Записывает в InOutAppliedReferenceAngularVelocity значение AppliedAngularVelocity
1307   Записывает в AppliedDeltaRotation значение AppliedAngularVelocity * DeltaTime
1310 Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
1311 Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
1312 Объявляет — const FVec3 DeltaPosition = VelocityScaleSpaceToOldRefSpace * (LocalSpaceScaleInv * (VelocityScaleSpaceDeltaTranslation - AppliedDeltaTranslation));
1313 Объявляет — const FVec3 DeltaRotation = FullDeltaRotation - AppliedDeltaRotation;
1314 Объявляет — const FReal DeltaAngle = DeltaRotation.Length();
1315 Объявляет — const FVec3 Axis = DeltaAngle > UE_KINDA_SMALL_NUMBER ? DeltaRotation / DeltaAngle : FVec3::XAxisVector;
1317 Объявляет — const UE::Math::TQuat<FReal> DeltaRotationQuat(Axis, DeltaAngle);
1320 Объявляет — const FRigidTransform3 PreSimulationTransform = OldRootBoneLocalTransform.Inverse() * FRigidTransform3(DeltaPosition, DeltaRotationQuat) * OldRootBoneLocalTransform;
1321 Записывает в PreSimulationTransforms[GroupId] значение Softs::FSolverRigidTransform3( // Store the delta in solver precision, no need for LWC here Softs::FSolverVec3(PreSimulationTransform.GetTranslation()), Softs::FSolverRotation3(PreSimulationTransform.GetRotation()))
1326 Объявляет — const FReal AppliedFictitiousAngularScale = (FictitiousForcesModel == EFictitiousForcesModel::None) ? (FReal)0.f : (PBDEvolution ? FMath::Min((FReal)2., (FReal)FictitiousAngularScale) : (FReal)1.);
1328 Объявляет — FVec3 FictitiousAngularDisplacement;
1329 Выбор ветви — switch (FictitiousForcesModel)
1331   Ветка default
1332   Ветка EFictitiousForcesModel::None
1333     Записывает в FictitiousAngularDisplacement значение FVec3(0)
1334     Выходит из ближайшего цикла или switch — break;
1335   Ветка EFictitiousForcesModel::Legacy
1336     Записывает в FictitiousAngularDisplacement значение ReferenceSpaceTransform.TransformVector(DeltaRotation) * AppliedFictitiousAngularScale
1337     Выходит из ближайшего цикла или switch — break;
1338   Ветка EFictitiousForcesModel::AppliedScale
1339     Записывает в FictitiousAngularDisplacement значение ReferenceSpaceTransform.TransformVector(AppliedDeltaRotation) * AppliedFictitiousAngularScale
1340     Выходит из ближайшего цикла или switch — break;
1341   Ветка EFictitiousForcesModel::FullScale
1342     Записывает в FictitiousAngularDisplacement значение ReferenceSpaceTransform.TransformVector(FullDeltaRotation) * AppliedFictitiousAngularScale
1343     Выходит из ближайшего цикла или switch — break;
1347 Объявляет — const bool bHasNonZeroDeltaTime = (DeltaTime > (Softs::FSolverReal)0.f);
1348 Записывает в FictitiousAngularVelocities[GroupId] значение bHasNonZeroDeltaTime ? Softs::FSolverVec3(FictitiousAngularDisplacement) / DeltaTime : Softs::FSolverVec3(0.f)
1349 Записывает в ReferenceSpaceLocations[GroupId] значение LocalSpaceScaleInv * (ReferenceSpaceTransform.GetLocation() - LocalSpaceLocation)
1350 Записывает в AppliedReferenceSpaceVelocities[GroupId] значение bHasNonZeroDeltaTime ? FSolverVec3(LocalSpaceScaleInv * InOutAppliedReferenceVelocity) : Softs::FSolverVec3(0.f)
1351 Записывает в AppliedReferenceSpaceAngularVelocities[GroupId] значение bHasNonZeroDeltaTime ? FSolverVec3(InOutAppliedReferenceAngularVelocity) : Softs::FSolverVec3(0.f)
1352 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1353   Записывает в OriginalReferenceSpaceVelocities[GroupId] значение bHasNonZeroDeltaTime ? FSolverVec3(LocalSpaceScaleInv * WorldDeltaTranslation / DeltaTime) : Softs::FSolverVec3(0.f)
1354   Записывает в OriginalReferenceSpaceAngularVelocities[GroupId] значение bHasNonZeroDeltaTime ? FSolverVec3(FullDeltaRotation / DeltaTime) : Softs::FSolverVec3(0.f)
```

<a id="sym-112229"></a>

## Chaos::FClothingSimulationSolver::SetReferenceVelocityScale::__anonee0f4b3c0502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1158 · function

```
Chaos::FClothingSimulationSolver::SetReferenceVelocityScale::__anonee0f4b3c0502(FRealSingle InVelocityScale)
```

Лямбда AST · строки 1158–1167

```
1157 Захват лямбды — [MaxVelocityScale, SolverVelocityScale]
1159 Объявляет — FReal CombinedVelocityScale = SolverVelocityScale * InVelocityScale;
1160 Если (CombinedVelocityScale <= FMath::Min((FReal)1., (FReal)MaxVelocityScale))
1163   Возвращает CombinedVelocityScale
1166 Возвращает FMath::Clamp(SolverVelocityScale, (FReal)0., (FReal)1.) * FMath::Clamp(InVelocityScale, (FReal)0., (FReal)MaxVelocityScale)
```

<a id="sym-112230"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassPerArea

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1358 · function

```
Softs::FSolverReal Chaos::FClothingSimulationSolver::SetParticleMassPerArea(Softs::FSolverParticlesRange & Particles,const FTriangleMesh & Mesh)
```

AST · строки 1358–1384

```
1361 Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
1363   Записывает в Particles.M(Index) значение (Softs::FSolverReal)0.
1367 Объявляет — const TArray<TVec3<int32>>& SurfaceElements = Mesh.GetSurfaceElements();
1368 Объявляет — Softs::FSolverReal TotalArea = (Softs::FSolverReal)0.;
1369 Перебор — for (const TVec3<int32>& Tri : SurfaceElements)
1371   Объявляет — const Softs::FSolverReal TriArea = (Softs::FSolverReal)0.5 * Softs::FSolverVec3::CrossProduct( Particles.X(Tri[1]) - Particles.X(Tri[0]), Particles.X(Tri[2]) - Particles.X(Tri[0])).Size();
1374   Обновляет TotalArea операцией += с TriArea
1375   Объявляет — const Softs::FSolverReal ThirdTriArea = TriArea / (Softs::FSolverReal)3.;
1376   Обновляет Particles.M(Tri[0]) операцией += с ThirdTriArea
1377   Обновляет Particles.M(Tri[1]) операцией += с ThirdTriArea
1378   Обновляет Particles.M(Tri[2]) операцией += с ThirdTriArea
1381 Вызывает UE_LOGF(LogChaosCloth, Verbose, "Total area: %f, SI total area: %f", TotalArea, TotalArea / FMath::Square(ClothingSimulationSolverConstant::WorldScale))
1382 Возвращает TotalArea
```

<a id="sym-112231"></a>

## Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1386 · function

```
void Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity(Softs::FSolverParticlesRange & Particles,const FTriangleMesh & Mesh,const Softs::FSolverVec2 & Density,const TConstArrayView<float> & DensityMultipliers)
```

AST · строки 1386–1398

```
1388 Объявляет — const Softs::FPBDFlatWeightMapView Densities(Density, DensityMultipliers, Particles.GetRangeSize());
1389 Объявляет — const TSet<int32> Vertices = Mesh.GetVertices();
1390 Объявляет — FReal TotalMass = 0.f;
1391 Перебор — for (const int32 Vertex : Vertices)
1393   Обновляет Particles.M(Vertex) операцией *= с Densities.GetValue(Vertex)
1394   Обновляет TotalMass операцией += с Particles.M(Vertex)
1397 Вызывает UE_LOGF(LogChaosCloth, Verbose, "Total mass: %f, ", TotalMass)
```

<a id="sym-112232"></a>

## Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1400 · function

```
void Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate(Softs::FSolverParticlesRange & Particles,Softs::FSolverReal MinPerParticleMass,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 1400–1407

```
1402 Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
1404   Записывает в Particles.M(Index) значение FMath::Max(Particles.M(Index), MinPerParticleMass)
1405   Записывает в Particles.InvM(Index) значение KinematicPredicate(Index) ? (Softs::FSolverReal)0. : (Softs::FSolverReal)1. / Particles.M(Index)
```

<a id="sym-112233"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassPerArea

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1409 · function

```
Softs::FSolverReal Chaos::FClothingSimulationSolver::SetParticleMassPerArea(int32 Offset,int32 Size,const FTriangleMesh & Mesh)
```

AST · строки 1409–1437

```
1411 Вызывает check(PBDEvolution)
1414 Объявляет — Softs::FSolverParticles& Particles = PBDEvolution->Particles();
1415 Цикл — for (int32 Index = Offset; Index < Offset + Size; ++Index)
1417   Записывает в Particles.M(Index) значение (Softs::FSolverReal)0.
1421 Объявляет — const TArray<TVec3<int32>>& SurfaceElements = Mesh.GetSurfaceElements();
1422 Объявляет — Softs::FSolverReal TotalArea = (Softs::FSolverReal)0.;
1423 Перебор — for (const TVec3<int32>& Tri : SurfaceElements)
1425   Объявляет — const Softs::FSolverReal TriArea = (Softs::FSolverReal)0.5 * Softs::FSolverVec3::CrossProduct( Particles.X(Tri[1]) - Particles.X(Tri[0]), Particles.X(Tri[2]) - Particles.X(Tri[0])).Size();
1428   Обновляет TotalArea операцией += с TriArea
1429   Объявляет — const Softs::FSolverReal ThirdTriArea = TriArea / (Softs::FSolverReal)3.;
1430   Обновляет Particles.M(Tri[0]) операцией += с ThirdTriArea
1431   Обновляет Particles.M(Tri[1]) операцией += с ThirdTriArea
1432   Обновляет Particles.M(Tri[2]) операцией += с ThirdTriArea
1435 Вызывает UE_LOGF(LogChaosCloth, Verbose, "Total area: %f, SI total area: %f", TotalArea, TotalArea / FMath::Square(ClothingSimulationSolverConstant::WorldScale))
1436 Возвращает TotalArea
```

<a id="sym-112234"></a>

## Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1439 · function

```
void Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity(const FTriangleMesh & Mesh,int32 Offset,int32 Size,const Softs::FSolverVec2 & Density,const TConstArrayView<float> & DensityMultipliers)
```

AST · строки 1439–1454

```
1441 Вызывает check(PBDEvolution)
1443 Объявляет — const Softs::FPBDFlatWeightMapView Densities(Density, DensityMultipliers, Size);
1444 Объявляет — const TSet<int32> Vertices = Mesh.GetVertices();
1445 Объявляет — Softs::FSolverParticles& Particles = PBDEvolution->Particles();
1446 Объявляет — FReal TotalMass = 0.f;
1447 Перебор — for (const int32 Vertex : Vertices)
1449   Обновляет Particles.M(Vertex) операцией *= с Densities.GetValue(Vertex - Offset)
1450   Обновляет TotalMass операцией += с Particles.M(Vertex)
1453 Вызывает UE_LOGF(LogChaosCloth, Verbose, "Total mass: %f, ", TotalMass)
```

<a id="sym-112235"></a>

## Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1456 · function

```
void Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate(int32 Offset,int32 Size,Softs::FSolverReal MinPerParticleMass,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 1456–1466

```
1458 Вызывает check(PBDEvolution)
1460 Объявляет — Softs::FSolverParticles& Particles = PBDEvolution->Particles();
1461 Цикл — for (int32 Index = Offset; Index < Offset + Size; ++Index)
1463   Записывает в Particles.M(Index) значение FMath::Max(Particles.M(Index), MinPerParticleMass)
1464   Записывает в Particles.InvM(Index) значение KinematicPredicate(Index - Offset) ? (Softs::FSolverReal)0. : (Softs::FSolverReal)1. / Particles.M(Index)
```

<a id="sym-112236"></a>

## Chaos::FClothingSimulationSolver::SetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1468 · function

```
void Chaos::FClothingSimulationSolver::SetProperties(int32 ParticleRangeId,const Softs::FCollectionPropertyConstFacade & InPropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 1468–1482

```
1471 Если (Evolution)
1473   Объявляет — const uint32 GroupId = Evolution->GetSoftBodyGroupId(ParticleRangeId);
1474   Вызывает Evolution->SetSoftBodyProperties(ParticleRangeId, InPropertyCollection, WeightMaps, ReferenceSpaceLocations[GroupId], AppliedReferenceSpaceVelocities[GroupId], AppliedReferenceSpaceAngularVelocities[GroupId])
1477   Вызывает GetClothConstraints(ParticleRangeId).UpdateFromSolver( Gravity, bIsClothGravityOverrideEnabled, FictitiousAngularVelocities[GroupId], ReferenceSpaceLocations[GroupId], WindVelocity, LegacyWindAdaption)
```

<a id="sym-112237"></a>

## Chaos::FClothingSimulationSolver::SetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1484 · function

```
void Chaos::FClothingSimulationSolver::SetProperties(uint32 GroupId,FRealSingle DampingCoefficient,FRealSingle LocalDampingCoefficient,FRealSingle CollisionThickness,FRealSingle FrictionCoefficient)
```

AST · строки 1484–1493

```
1486 Если (PBDEvolution)
1488   Вызывает PBDEvolution->SetDamping(DampingCoefficient, GroupId)
1489   Вызывает PBDEvolution->SetLocalDamping(LocalDampingCoefficient, GroupId)
1490   Вызывает PBDEvolution->SetCollisionThickness(CollisionThickness, GroupId)
1491   Вызывает PBDEvolution->SetCoefficientOfFriction(FrictionCoefficient, GroupId)
```

<a id="sym-112238"></a>

## Chaos::FClothingSimulationSolver::SetUseCCD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1495 · function

```
void Chaos::FClothingSimulationSolver::SetUseCCD(uint32 GroupId,bool bUseCCD)
```

AST · строки 1495–1501

```
1497 Если (PBDEvolution)
1499   Вызывает PBDEvolution->SetUseCCD(bUseCCD, GroupId)
```

<a id="sym-112239"></a>

## Chaos::FClothingSimulationSolver::SetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1503 · function

```
void Chaos::FClothingSimulationSolver::SetGravity(uint32 GroupId,const TVec3<FRealSingle> & InGravity)
```

AST · строки 1503–1509

```
1505 Если (PBDEvolution)
1507   Вызывает PBDEvolution->SetGravity(Softs::FSolverVec3(InGravity), GroupId)
```

<a id="sym-112240"></a>

## Chaos::FClothingSimulationSolver::SetWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1511 · function

```
void Chaos::FClothingSimulationSolver::SetWindVelocity(const TVec3<FRealSingle> & InWindVelocity,FRealSingle InLegacyWindAdaption)
```

AST · строки 1511–1515

```
1513 Записывает в WindVelocity значение InWindVelocity * ClothingSimulationSolverConstant::WorldScale
1514 Записывает в LegacyWindAdaption значение InLegacyWindAdaption
```

<a id="sym-112241"></a>

## Chaos::FClothingSimulationSolver::GetNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1517 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumIterations() const
```

AST · строки 1517–1521

```
1519 Возвращает Config ? GetNumIterations(Config->GetProperties(SolverLOD), ClothingSimulationSolverDefault::NumIterations) : ClothingSimulationSolverDefault::NumIterations
```

<a id="sym-112242"></a>

## Chaos::FClothingSimulationSolver::GetMaxNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1523 · function

```
int32 Chaos::FClothingSimulationSolver::GetMaxNumIterations() const
```

AST · строки 1523–1528

```
1525 Возвращает Config ? GetMaxNumIterations(Config->GetProperties(SolverLOD), ClothingSimulationSolverDefault::MaxNumIterations) : ClothingSimulationSolverDefault::MaxNumIterations
```

<a id="sym-112243"></a>

## Chaos::FClothingSimulationSolver::GetNumSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1530 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumSubsteps() const
```

AST · строки 1530–1535

```
1532 Возвращает Config ? GetNumSubsteps(Config->GetProperties(SolverLOD), ClothingSimulationSolverDefault::NumSubsteps) : ClothingSimulationSolverDefault::NumSubsteps
```

<a id="sym-112244"></a>

## Chaos::FClothingSimulationSolver::SetWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1537 · function

```
void Chaos::FClothingSimulationSolver::SetWindVelocity(uint32 GroupId,const TVec3<FRealSingle> & InWindVelocity)
```

AST · строки 1537–1544

```
1539 Если (PBDEvolution)
1541   Объявляет — Softs::FVelocityAndPressureField& VelocityAndPressureField = PBDEvolution->GetVelocityAndPressureField(GroupId);
1542   Вызывает VelocityAndPressureField.SetVelocity(Softs::FSolverVec3(InWindVelocity))
```

<a id="sym-112245"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1546 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry(uint32 GroupId,const FTriangleMesh & TriangleMesh,const Softs::FCollectionPropertyConstFacade & InPropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 1546–1557

```
1552 Если (PBDEvolution)
1554   Объявляет — Softs::FVelocityAndPressureField& VelocityAndPressureField = PBDEvolution->GetVelocityAndPressureField(GroupId);
1555   Вызывает VelocityAndPressureField.SetGeometry(&TriangleMesh, InPropertyCollection, WeightMaps, ClothingSimulationSolverConstant::WorldScale)
```

<a id="sym-112246"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1559 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry(uint32 GroupId,const FTriangleMesh & TriangleMesh,const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & OuterDragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & OuterLiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers)
```

AST · строки 1559–1573

```
1568 Если (PBDEvolution)
1570   Объявляет — Softs::FVelocityAndPressureField& VelocityAndPressureField = PBDEvolution->GetVelocityAndPressureField(GroupId);
1571   Вызывает VelocityAndPressureField.SetGeometry(&TriangleMesh, DragMultipliers, OuterDragMultipliers, LiftMultipliers, OuterLiftMultipliers, PressureMultipliers)
```

<a id="sym-112247"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1575 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureProperties(uint32 GroupId,const Softs::FCollectionPropertyConstFacade & InPropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,bool bEnableAerodynamics)
```

AST · строки 1575–1586

```
1581 Если (PBDEvolution)
1583   Объявляет — Softs::FVelocityAndPressureField& VelocityAndPressureField = PBDEvolution->GetVelocityAndPressureField(GroupId);
1584   Вызывает VelocityAndPressureField.SetProperties(InPropertyCollection, WeightMaps, ClothingSimulationSolverConstant::WorldScale, bEnableAerodynamics)
```

<a id="sym-112248"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1588 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureProperties(uint32 GroupId,const TVec2<FRealSingle> & Drag,const TVec2<FRealSingle> & OuterDrag,const TVec2<FRealSingle> & Lift,const TVec2<FRealSingle> & OuterLift,FRealSingle FluidDensity,const TVec2<FRealSingle> & Pressure)
```

AST · строки 1588–1608

```
1597 Если (PBDEvolution)
1599   Объявляет — Softs::FVelocityAndPressureField& VelocityAndPressureField = PBDEvolution->GetVelocityAndPressureField(GroupId);
1600   Вызывает VelocityAndPressureField.SetProperties( Drag, OuterDrag, Lift, OuterLift, FluidDensity / FMath::Cube(ClothingSimulationSolverConstant::WorldScale), // Fluid density is given in kg/m^3. Need to convert to kg/cm^3 for solver. Pressure / ClothingSimulationSolverConstant::WorldScale)
```

<a id="sym-112249"></a>

## Chaos::FClothingSimulationSolver::GetWindVelocityAndPressureField

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1610 · function

```
const Softs::FVelocityAndPressureField & Chaos::FClothingSimulationSolver::GetWindVelocityAndPressureField(uint32 GroupId) const
```

Границы Ctags · строки 1610–1631

```
1612 Если (Evolution)
1615   Объявляет — const TSet<int32>& ParticleRanges = Evolution->GetGroupActiveSoftBodies(GroupId);
1616   Если (auto It = ParticleRanges.CreateConstIterator(); It)
1618     Объявляет — const int32 ParticleRangeId = *It;
1619     Объявляет — const TSharedPtr<Softs::FVelocityAndPressureField>& VelocityField = GetClothConstraints(ParticleRangeId).GetVelocityAndPressureField();
1620     Вызывает check(VelocityField)
1621     Возвращает *VelocityField.Get()
1623   Вызывает checkf(false, TEXT("No active velocity field found for this groupId %i"), GroupId)
1624   Объявляет — static Softs::FVelocityAndPressureField DummyField;
1625   Возвращает DummyField
1627 Иначе
1629   Возвращает PBDEvolution->GetVelocityAndPressureField(GroupId)
```

<a id="sym-112250"></a>

## Chaos::FClothingSimulationSolver::AddExternalForces

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1633 · function

```
void Chaos::FClothingSimulationSolver::AddExternalForces(uint32 GroupId,bool bUseLegacyWind)
```

AST · строки 1633–1693

```
1635 Если (PBDEvolution)
1637   Объявляет — const FVec3& AngularVelocity = FictitiousAngularVelocities[GroupId];
1638   Объявляет — const FVec3& ReferenceSpaceLocation = ReferenceSpaceLocations[GroupId];
1639   Объявляет — const bool bHasFictitiousForces = !AngularVelocity.IsNearlyZero();
1641   Объявляет — static const FReal LegacyWindMultiplier = (FReal)25.;
1642   Объявляет — const FVec3 LegacyWindVelocity = WindVelocity * LegacyWindMultiplier;
1644   Записывает в PBDEvolution->GetForceFunction(GroupId) значение [this, bHasFictitiousForces, bUseLegacyWind, LegacyWindVelocity, AngularVelocity, ReferenceSpaceLocation](Softs::FSolverParticles& Particles, const FReal Dt, const int32 Index) { FVec3 Forces((FReal)0.); const TArray<FVector>& LinearVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearVelocity); if (!LinearVelocities.IsEmpty()) { Forces += LinearVelocities[Index] * Particles.M(Index) / Dt; } const TArray<FVector>& LinearForces = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearForce); if (!LinearForces.IsEmpty()) { Forces += LinearForces[Index]; } if (bHasFictitiousForces) { const FVec3 X = Particles.X(Index) - ReferenceSpaceLocation; const FReal& M = Particles.M(Index); #if 0 // Coriolis + Centrifugal seems a bit overkilled, but let's keep the code around in case it's ever required const FVec3& V = Particles.V(Index); Forces -= (FVec3::CrossProduct(AngularVelocity, V) * 2.f + FVec3::CrossProduct(AngularVelocity, FVec3::CrossProduct(AngularVelocity, X))) * M; #else // Centrifugal force Forces -= FVec3::CrossProduct(AngularVelocity, FVec3::CrossProduct(AngularVelocity, X)) * M; #endif } if (bUseLegacyWind) { // Calculate wind velocity delta const FVec3 VelocityDelta = LegacyWindVelocity - Particles.V(Index); FVec3 Direction = VelocityDelta; if (Direction.Normalize()) { // Scale by angle const FReal DirectionDot = FVec3::DotProduct(Direction, Normals[Index]); const FReal ScaleFactor = FMath::Min(1.f, FMath::Abs(DirectionDot) * LegacyWindAdaption); Forces += VelocityDelta * ScaleFactor * Particles.M(Index); } } Particles.Acceleration(Index) += FVector3f(Forces) * Particles.InvM(Index); }
```

<a id="sym-112251"></a>

## Chaos::FClothingSimulationSolver::AddExternalForces::__anonee0f4b3c0602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1646 · function

```
Chaos::FClothingSimulationSolver::AddExternalForces::__anonee0f4b3c0602(Softs::FSolverParticles& Particles, const FReal Dt, const int32 Index)
```

Лямбда AST · строки 1646–1691

```
1645 Захват лямбды — [this, bHasFictitiousForces, bUseLegacyWind, LegacyWindVelocity, AngularVelocity, ReferenceSpaceLocation]
1647 Объявляет — FVec3 Forces((FReal)0.);
1649 Объявляет — const TArray<FVector>& LinearVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearVelocity);
1650 Если (!LinearVelocities.IsEmpty())
1652   Обновляет Forces операцией += с LinearVelocities[Index] * Particles.M(Index) / Dt
1655 Объявляет — const TArray<FVector>& LinearForces = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearForce);
1656 Если (!LinearForces.IsEmpty())
1658   Обновляет Forces операцией += с LinearForces[Index]
1661 Если (bHasFictitiousForces)
1663   Объявляет — const FVec3 X = Particles.X(Index) - ReferenceSpaceLocation;
1664   Объявляет — const FReal& M = Particles.M(Index);
1665   Ветка препроцессора — #if 0
1667     Объявляет — const FVec3& V = Particles.V(Index);
1668     Обновляет Forces операцией -= с (FVec3::CrossProduct(AngularVelocity, V) * 2.f + FVec3::CrossProduct(AngularVelocity, FVec3::CrossProduct(AngularVelocity, X))) * M
1669     Ветка препроцессора — #else
1671       Обновляет Forces операцией -= с FVec3::CrossProduct(AngularVelocity, FVec3::CrossProduct(AngularVelocity, X)) * M
1675 Если (bUseLegacyWind)
1678   Объявляет — const FVec3 VelocityDelta = LegacyWindVelocity - Particles.V(Index);
1680   Объявляет — FVec3 Direction = VelocityDelta;
1681   Если (Direction.Normalize())
1684     Объявляет — const FReal DirectionDot = FVec3::DotProduct(Direction, Normals[Index]);
1685     Объявляет — const FReal ScaleFactor = FMath::Min(1.f, FMath::Abs(DirectionDot) * LegacyWindAdaption);
1686     Обновляет Forces операцией += с VelocityDelta * ScaleFactor * Particles.M(Index)
1690 Обновляет Particles.Acceleration(Index) операцией += с FVector3f(Forces) * Particles.InvM(Index)
```

<a id="sym-112252"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1695 · function

```
void Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms()
```

AST с фрагментами · строки 1695–1926

```
1697 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ApplyPreSimulationTransforms)
1698 Вызывает check(FMath::IsNearlyEqual(OldLocalSpaceScale, LocalSpaceScale))
1699 Объявляет — const Softs::FSolverVec3 DeltaLocalSpaceLocation((LocalSpaceLocation - OldLocalSpaceLocation) / LocalSpaceScale);
1701 Объявляет — const FSolverReal MaxVelocitySquared = (ClothSolverMaxVelocity > 0.f) ? FMath::Square((FSolverReal)ClothSolverMaxVelocity) : TNumericLimits<FSolverReal>::Max();
1703 Если (Evolution)
1705   Объявляет — const TArray<uint32> ActiveGroups = Evolution->GetActiveGroupsArray();
1706   Вызывает PhysicsParallelFor(ActiveGroups.Num(), [this, &ActiveGroups, &DeltaLocalSpaceLocation, MaxVelocitySquared](int32 ActiveGroupIndex) { const uint32 GroupId = ActiveGroups[ActiveGroupIndex]; // Update particles const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId); const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[GroupId]; for (const int32 SoftBodyId : ActiveSoftBodies) { Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId); #if INTEL_ISPC if (bRealTypeCompatibleWithISPC && bChaos_PreSimulationTransforms_ISPC_Enabled) // TODO: Make the ISPC works with both Single and Double depending on the FSolverReal type { if (MaxVelocitySquared == TNumericLimits<FSolverReal>::Max()) { ispc::ApplyPreSimulationTransform( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)Particles.GetArrayView(OldAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(AnimationVelocities).GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FTransform3f&)GroupSpaceTransform, (const ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Particles.GetRangeSize()); } else { ispc::ApplyPreSimulationTransformAndClampVelocity( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)Particles.GetArrayView(OldAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(AnimationVelocities).GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FTransform3f&)GroupSpaceTransform, (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Particles.GetRangeSize(), MaxVelocitySquared); } } else #endif { TArrayView<Softs::FSolverVec3> OldAnimationPositionsView = Particles.GetArrayView(OldAnimationPositions); TArrayView<Softs::FSolverVec3> AnimationVelocitiesView = Particles.GetArrayView(AnimationVelocities); TConstArrayView<Softs::FSolverVec3> AnimationPositionsView = Particles.GetConstArrayView(AnimationPositions); PhysicsParallelFor(Particles.GetRangeSize(), [this, &GroupSpaceTransform, &OldAnimationPositionsView, &AnimationVelocitiesView, &AnimationPositionsView, &DeltaLocalSpaceLocation, &Particles, MaxVelocitySquared](int32 Index) { // Update initial state for particles Particles.P(Index) = Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation; Particles.V(Index) = GroupSpaceTransform.TransformVector(Particles.V(Index)); // Copy InvM over to PAndInvM Particles.PAndInvM(Index).InvM = Particles.InvM(Index); // Update anim initial state (target updated by skinning) OldAnimationPositionsView[Index] = GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositionsView[Index]) - DeltaLocalSpaceLocation; // Update Animation velocities AnimationVelocitiesView[Index] = (AnimationPositionsView[Index] - OldAnimationPositionsView[Index]) / DeltaTime; // Clamp relative velocity const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocitiesView[Index]; const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength(); if (RelVelocitySquaredLength > MaxVelocitySquared) { Particles.V(Index) = AnimationVelocitiesView[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength); } }, Particles.GetRangeSize() < ClothSolverMinParallelBatchSize); } } // Update collision particles const TSet<int32>& ActiveCollisionRanges = Evolution->GetGroupActiveCollisionParticleRanges(GroupId); for (const int32 CollisionRangeId : ActiveCollisionRanges) { Softs::FSolverCollisionParticlesRange& CollisionParticles = Evolution->GetCollisionParticleRange(CollisionRangeId); TArrayView<Softs::FSolverRigidTransform3> OldCollisionTransformsView = CollisionParticles.GetArrayView(OldCollisionTransforms); for (int32 Index = 0; Index < CollisionParticles.GetRangeSize(); ++Index) { // Update initial state for collisions OldCollisionTransformsView[Index] = OldCollisionTransformsView[Index] * GroupSpaceTransform; OldCollisionTransformsView[Index].AddToTranslation(-DeltaLocalSpaceLocation); CollisionParticles.X(Index) = OldCollisionTransformsView[Index].GetTranslation(); CollisionParticles.SetR(Index, OldCollisionTransformsView[Index].GetRotation()); } if (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId)) { Colliders->ApplyPreSimulationTransforms(GroupSpaceTransform, DeltaLocalSpaceLocation, CollisionParticles.GetConstArrayView(OldCollisionTransforms), CollisionParticles.GetConstArrayView(CollisionTransforms), DeltaTime); } } }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPreUpdate)
1808 Иначе
1810   Объявляет — const TPBDActiveView<Softs::FSolverParticles>& ParticlesActiveView = PBDEvolution->ParticlesActiveView();
1811   Объявляет — const TArray<uint32>& ParticleGroupIds = PBDEvolution->ParticleGroupIds();
1813   Вызывает ParticlesActiveView.RangeFor( [this, &ParticleGroupIds, &DeltaLocalSpaceLocation, MaxVelocitySquared](Softs::FSolverParticles& Particles, int32 Offset, int32 Range) { TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSimulationTransforms); SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSimulationTransforms); const int32 RangeSize = Range - Offset; #if INTEL_ISPC if (bRealTypeCompatibleWithISPC && bChaos_PreSimulationTransforms_ISPC_Enabled) // TODO: Make the ISPC works with both Single and Double depending on the FSolverReal type { if (MaxVelocitySquared == TNumericLimits<FSolverReal>::Max()) { ispc::ApplyPreSimulationTransforms( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)OldAnimationPositions.GetData(), (ispc::FVector3f*)AnimationVelocities.GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), ParticleGroupIds.GetData(), (ispc::FTransform3f*)PreSimulationTransforms.GetData(), (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Offset, Range); } else { ispc::ApplyPreSimulationTransformsAndClampVelocity( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)OldAnimationPositions.GetData(), (ispc::FVector3f*)AnimationVelocities.GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), ParticleGroupIds.GetData(), (ispc::FTransform3f*)PreSimulationTransforms.GetData(), (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Offset, Range, MaxVelocitySquared); } } else #endif { PhysicsParallelFor(RangeSize, [this, &ParticleGroupIds, &DeltaLocalSpaceLocation, &Particles, Offset, MaxVelocitySquared](int32 i) { const int32 Index = Offset + i; const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[ParticleGroupIds[Index]]; // Update initial state for particles Particles.P(Index) = Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation; Particles.V(Index) = GroupSpaceTransform.TransformVector(Particles.V(Index)); // Copy InvM over to PAndInvM Particles.PAndInvM(Index).InvM = Particles.InvM(Index); // Update anim initial state (target updated by skinning) OldAnimationPositions[Index] = GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositions[Index]) - DeltaLocalSpaceLocation; // Update Animation velocities AnimationVelocities[Index] = (AnimationPositions[Index] - OldAnimationPositions[Index]) / DeltaTime; // Clamp relative velocity const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocities[Index]; const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength(); if (RelVelocitySquaredLength > MaxVelocitySquared) { Particles.V(Index) = AnimationVelocities[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength); } }, RangeSize < ClothSolverMinParallelBatchSize); } }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPreUpdate)
1893   Ветка препроцессора — #if FRAMEPRO_ENABLED
1894     Вызывает FRAMEPRO_CUSTOM_STAT("ChaosClothSolverMinParallelBatchSize", ClothSolverMinParallelBatchSize, "ChaosClothSolver", "Particles", FRAMEPRO_COLOUR(128, 0, 255))
1895     Вызывает FRAMEPRO_CUSTOM_STAT("ChaosClothSolverParallelClothPreUpdate", bClothSolverParallelClothPreUpdate, "ChaosClothSolver", "Enabled", FRAMEPRO_COLOUR(128, 128, 64))
1899   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_CollisionPreSimulationTransforms)
1900   Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothCollisionPreSimulationTransforms)
1902   Объявляет — const TPBDActiveView<Softs::FSolverCollisionParticles>& CollisionParticlesActiveView = PBDEvolution->CollisionParticlesActiveView();
1903   Объявляет — const TArray<uint32>& CollisionParticleGroupIds = PBDEvolution->CollisionParticleGroupIds();
1905   Вызывает CollisionParticlesActiveView.SequentialFor( // There's unlikely to ever have enough collision particles for a parallel for [this, &CollisionParticleGroupIds, &DeltaLocalSpaceLocation](Softs::FSolverCollisionParticles& CollisionParticles, int32 Index) { const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[CollisionParticleGroupIds[Index]]; // Update initial state for collisions OldCollisionTransforms[Index] = OldCollisionTransforms[Index] * GroupSpaceTransform; OldCollisionTransforms[Index].AddToTranslation(-DeltaLocalSpaceLocation); CollisionParticles.X(Index) = OldCollisionTransforms[Index].GetTranslation(); CollisionParticles.SetR(Index, OldCollisionTransforms[Index].GetRotation()); })
1919 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
1921   Если (Cloth && PreSimulationTransforms.IsValidIndex(Cloth->GetGroupId()))
1923     Вызывает Cloth->ApplyPreSimulationTransforms(this, DeltaLocalSpaceLocation, PreSimulationTransforms[Cloth->GetGroupId()], DeltaTime)
```

<a id="sym-112253"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1707 · function

```
Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0702(int32 ActiveGroupIndex)
```

Лямбда AST с фрагментами · строки 1707–1806

```
1706 Захват лямбды — [this, &ActiveGroups, &DeltaLocalSpaceLocation, MaxVelocitySquared]
1708 Объявляет — const uint32 GroupId = ActiveGroups[ActiveGroupIndex];
1711 Объявляет — const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId);
1712 Объявляет — const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[GroupId];
1713 Перебор — for (const int32 SoftBodyId : ActiveSoftBodies)
1715   Объявляет — Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId);
1716   Ветка препроцессора — #if INTEL_ISPC
1717     Если (bRealTypeCompatibleWithISPC && bChaos_PreSimulationTransforms_ISPC_Enabled)
1719       Если (MaxVelocitySquared == TNumericLimits<FSolverReal>::Max())
1721         Вызывает ispc::ApplyPreSimulationTransform( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)Particles.GetArrayView(OldAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(AnimationVelocities).GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FTransform3f&)GroupSpaceTransform, (const ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Particles.GetRangeSize())
1734       Иначе
1736         Вызывает ispc::ApplyPreSimulationTransformAndClampVelocity( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)Particles.GetArrayView(OldAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(AnimationVelocities).GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FTransform3f&)GroupSpaceTransform, (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Particles.GetRangeSize(), MaxVelocitySquared)
1751     Фрагмент с неоднозначным синтаксисом — else
1754   Объявляет — TArrayView<Softs::FSolverVec3> OldAnimationPositionsView = Particles.GetArrayView(OldAnimationPositions);
1755   Объявляет — TArrayView<Softs::FSolverVec3> AnimationVelocitiesView = Particles.GetArrayView(AnimationVelocities);
1756   Объявляет — TConstArrayView<Softs::FSolverVec3> AnimationPositionsView = Particles.GetConstArrayView(AnimationPositions);
1758   Вызывает PhysicsParallelFor(Particles.GetRangeSize(), [this, &GroupSpaceTransform, &OldAnimationPositionsView, &AnimationVelocitiesView, &AnimationPositionsView, &DeltaLocalSpaceLocation, &Particles, MaxVelocitySquared](int32 Index) { // Update initial state for particles Particles.P(Index) = Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation; Particles.V(Index) = GroupSpaceTransform.TransformVector(Particles.V(Index)); // Copy InvM over to PAndInvM Particles.PAndInvM(Index).InvM = Particles.InvM(Index); // Update anim initial state (target updated by skinning) OldAnimationPositionsView[Index] = GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositionsView[Index]) - DeltaLocalSpaceLocation; // Update Animation velocities AnimationVelocitiesView[Index] = (AnimationPositionsView[Index] - OldAnimationPositionsView[Index]) / DeltaTime; // Clamp relative velocity const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocitiesView[Index]; const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength(); if (RelVelocitySquaredLength > MaxVelocitySquared) { Particles.V(Index) = AnimationVelocitiesView[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength); } }, Particles.GetRangeSize() < ClothSolverMinParallelBatchSize)
1787 Объявляет — const TSet<int32>& ActiveCollisionRanges = Evolution->GetGroupActiveCollisionParticleRanges(GroupId);
1788 Перебор — for (const int32 CollisionRangeId : ActiveCollisionRanges)
1790   Объявляет — Softs::FSolverCollisionParticlesRange& CollisionParticles = Evolution->GetCollisionParticleRange(CollisionRangeId);
1791   Объявляет — TArrayView<Softs::FSolverRigidTransform3> OldCollisionTransformsView = CollisionParticles.GetArrayView(OldCollisionTransforms);
1792   Цикл — for (int32 Index = 0; Index < CollisionParticles.GetRangeSize(); ++Index)
1795     Записывает в OldCollisionTransformsView[Index] значение OldCollisionTransformsView[Index] * GroupSpaceTransform
1796     Вызывает OldCollisionTransformsView[Index].AddToTranslation(-DeltaLocalSpaceLocation)
1797     Записывает в CollisionParticles.X(Index) значение OldCollisionTransformsView[Index].GetTranslation()
1798     Вызывает CollisionParticles.SetR(Index, OldCollisionTransformsView[Index].GetRotation())
1800   Если (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId))
1802     Вызывает Colliders->ApplyPreSimulationTransforms(GroupSpaceTransform, DeltaLocalSpaceLocation, CollisionParticles.GetConstArrayView(OldCollisionTransforms), CollisionParticles.GetConstArrayView(CollisionTransforms), DeltaTime)
```

<a id="sym-112254"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0702::__anonee0f4b3c0802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1760 · function

```
Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0702::__anonee0f4b3c0802(int32 Index)
```

Лямбда AST · строки 1760–1782

```
1759 Захват лямбды — [this, &GroupSpaceTransform, &OldAnimationPositionsView, &AnimationVelocitiesView, &AnimationPositionsView, &DeltaLocalSpaceLocation, &Particles, MaxVelocitySquared]
1763 Записывает в Particles.P(Index) значение Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation
1764 Записывает в Particles.V(Index) значение GroupSpaceTransform.TransformVector(Particles.V(Index))
1767 Записывает в Particles.PAndInvM(Index).InvM значение Particles.InvM(Index)
1770 Записывает в OldAnimationPositionsView[Index] значение GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositionsView[Index]) - DeltaLocalSpaceLocation
1773 Записывает в AnimationVelocitiesView[Index] значение (AnimationPositionsView[Index] - OldAnimationPositionsView[Index]) / DeltaTime
1776 Объявляет — const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocitiesView[Index];
1777 Объявляет — const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength();
1778 Если (RelVelocitySquaredLength > MaxVelocitySquared)
1780   Записывает в Particles.V(Index) значение AnimationVelocitiesView[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength)
```

<a id="sym-112255"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1815 · function

```
Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0902(Softs::FSolverParticles& Particles, int32 Offset, int32 Range)
```

Лямбда AST с фрагментами · строки 1815–1891

```
1814 Захват лямбды — [this, &ParticleGroupIds, &DeltaLocalSpaceLocation, MaxVelocitySquared]
1816 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSimulationTransforms)
1817 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSimulationTransforms)
1819 Объявляет — const int32 RangeSize = Range - Offset;
1821 Ветка препроцессора — #if INTEL_ISPC
1822   Если (bRealTypeCompatibleWithISPC && bChaos_PreSimulationTransforms_ISPC_Enabled)
1824     Если (MaxVelocitySquared == TNumericLimits<FSolverReal>::Max())
1826       Вызывает ispc::ApplyPreSimulationTransforms( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)OldAnimationPositions.GetData(), (ispc::FVector3f*)AnimationVelocities.GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), ParticleGroupIds.GetData(), (ispc::FTransform3f*)PreSimulationTransforms.GetData(), (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Offset, Range)
1841     Иначе
1843       Вызывает ispc::ApplyPreSimulationTransformsAndClampVelocity( (ispc::FVector4f*)Particles.GetPAndInvM().GetData(), (ispc::FVector3f*)Particles.GetV().GetData(), (ispc::FVector3f*)Particles.XArray().GetData(), (ispc::FVector3f*)OldAnimationPositions.GetData(), (ispc::FVector3f*)AnimationVelocities.GetData(), Particles.GetInvM().GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), ParticleGroupIds.GetData(), (ispc::FTransform3f*)PreSimulationTransforms.GetData(), (ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, Offset, Range, MaxVelocitySquared)
1860   Фрагмент с неоднозначным синтаксисом — else
1863 Вызывает PhysicsParallelFor(RangeSize, [this, &ParticleGroupIds, &DeltaLocalSpaceLocation, &Particles, Offset, MaxVelocitySquared](int32 i) { const int32 Index = Offset + i; const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[ParticleGroupIds[Index]]; // Update initial state for particles Particles.P(Index) = Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation; Particles.V(Index) = GroupSpaceTransform.TransformVector(Particles.V(Index)); // Copy InvM over to PAndInvM Particles.PAndInvM(Index).InvM = Particles.InvM(Index); // Update anim initial state (target updated by skinning) OldAnimationPositions[Index] = GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositions[Index]) - DeltaLocalSpaceLocation; // Update Animation velocities AnimationVelocities[Index] = (AnimationPositions[Index] - OldAnimationPositions[Index]) / DeltaTime; // Clamp relative velocity const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocities[Index]; const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength(); if (RelVelocitySquaredLength > MaxVelocitySquared) { Particles.V(Index) = AnimationVelocities[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength); } }, RangeSize < ClothSolverMinParallelBatchSize)
```

<a id="sym-112256"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0902::__anonee0f4b3c0a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1865 · function

```
Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0902::__anonee0f4b3c0a02(int32 i)
```

Лямбда AST · строки 1865–1889

```
1864 Захват лямбды — [this, &ParticleGroupIds, &DeltaLocalSpaceLocation, &Particles, Offset, MaxVelocitySquared]
1866 Объявляет — const int32 Index = Offset + i;
1867 Объявляет — const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[ParticleGroupIds[Index]];
1870 Записывает в Particles.P(Index) значение Particles.X(Index) = GroupSpaceTransform.TransformPositionNoScale(Particles.X(Index)) - DeltaLocalSpaceLocation
1871 Записывает в Particles.V(Index) значение GroupSpaceTransform.TransformVector(Particles.V(Index))
1874 Записывает в Particles.PAndInvM(Index).InvM значение Particles.InvM(Index)
1877 Записывает в OldAnimationPositions[Index] значение GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositions[Index]) - DeltaLocalSpaceLocation
1880 Записывает в AnimationVelocities[Index] значение (AnimationPositions[Index] - OldAnimationPositions[Index]) / DeltaTime
1883 Объявляет — const FSolverVec3 RelVelocity = Particles.V(Index) - AnimationVelocities[Index];
1884 Объявляет — const FSolverReal RelVelocitySquaredLength = RelVelocity.SquaredLength();
1885 Если (RelVelocitySquaredLength > MaxVelocitySquared)
1887   Записывает в Particles.V(Index) значение AnimationVelocities[Index] + RelVelocity * FMath::Sqrt(MaxVelocitySquared / RelVelocitySquaredLength)
```

<a id="sym-112257"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1907 · function

```
Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms::__anonee0f4b3c0b02(Softs::FSolverCollisionParticles& CollisionParticles, int32 Index)
```

Лямбда AST · строки 1907–1915

```
1906 Захват лямбды — [this, &CollisionParticleGroupIds, &DeltaLocalSpaceLocation]
1908 Объявляет — const Softs::FSolverRigidTransform3& GroupSpaceTransform = PreSimulationTransforms[CollisionParticleGroupIds[Index]];
1911 Записывает в OldCollisionTransforms[Index] значение OldCollisionTransforms[Index] * GroupSpaceTransform
1912 Вызывает OldCollisionTransforms[Index].AddToTranslation(-DeltaLocalSpaceLocation)
1913 Записывает в CollisionParticles.X(Index) значение OldCollisionTransforms[Index].GetTranslation()
1914 Вызывает CollisionParticles.SetR(Index, OldCollisionTransforms[Index].GetRotation())
```

<a id="sym-112258"></a>

## Chaos::FClothingSimulationSolver::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1928 · function

```
void Chaos::FClothingSimulationSolver::PreSubstep(const Softs::FSolverReal InterpolationAlpha,bool bDetectSelfCollisions)
```

AST с фрагментами · строки 1928–2055

```
1930 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_PreSubstep)
1932 Если (Evolution)
1934   Объявляет — const TArray<uint32> ActiveGroups = Evolution->GetActiveGroupsArray();
1935   Вызывает PhysicsParallelFor(ActiveGroups.Num(), [this, &ActiveGroups, InterpolationAlpha, bDetectSelfCollisions](int32 ActiveGroupIndex) { const uint32 GroupId = ActiveGroups[ActiveGroupIndex]; const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId); bool bDoTriangleMeshUpdate = false; for (const int32 SoftBodyId : ActiveSoftBodies) { TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSubstepKinematicInterpolation); SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSubstepKinematicInterpolation); Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId); FClothConstraints& Constraints = GetClothConstraints(SoftBodyId); Constraints.SetSkipSelfCollisionInit(!bDetectSelfCollisions); if (const TSharedPtr<Softs::FPBDSkinnedTriangleMeshCollisionConstraints>& TriMeshConstraint = Constraints.GetSkinnedTriangleCollisionsConstraint()) { bDoTriangleMeshUpdate |= TriMeshConstraint->IsEnabled() && (!TriMeshConstraint->GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes() || bDetectSelfCollisions); } #if INTEL_ISPC if (bRealTypeCompatibleWithISPC && bChaos_PreSubstepInterpolation_ISPC_Enabled) // TODO: Make the ISPC works with both Single and Double depending on the FSolverReal type { ispc::PreSubstepInterpolation( (ispc::FVector3f*)Particles.GetArrayView(InterpolatedAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(InterpolatedAnimationNormals).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(OldAnimationPositions).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationNormals).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(OldAnimationNormals).GetData(), InterpolationAlpha, 0, Particles.GetRangeSize()); } else #endif { TArrayView<Softs::FSolverVec3> InterpolatedAnimationPositionsView = Particles.GetArrayView(InterpolatedAnimationPositions); TArrayView<Softs::FSolverVec3> InterpolatedAnimationNormalsView = Particles.GetArrayView(InterpolatedAnimationNormals); TConstArrayView<Softs::FSolverVec3> AnimationPositionsView = Particles.GetConstArrayView(AnimationPositions); TConstArrayView<Softs::FSolverVec3> OldAnimationPositionsView = Particles.GetConstArrayView(OldAnimationPositions); TConstArrayView<Softs::FSolverVec3> AnimationNormalsView = Particles.GetConstArrayView(AnimationNormals); TConstArrayView<Softs::FSolverVec3> OldAnimationNormalsView = Particles.GetConstArrayView(OldAnimationNormals); PhysicsParallelFor(Particles.GetRangeSize(), [&InterpolatedAnimationPositionsView, &InterpolatedAnimationNormalsView, &AnimationPositionsView, &OldAnimationPositionsView, &AnimationNormalsView, &OldAnimationNormalsView, InterpolationAlpha](int32 Index) { InterpolatedAnimationPositionsView[Index] = InterpolationAlpha * AnimationPositionsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositionsView[Index]; InterpolatedAnimationNormalsView[Index] = (InterpolationAlpha * AnimationNormalsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormalsView[Index]).GetSafeNormal(); }, Particles.GetRangeSize() < ClothSolverMinParallelBatchSize); } } const TSet<int32>& ActiveCollisionRanges = Evolution->GetGroupActiveCollisionParticleRanges(GroupId); for (const int32 CollisionRangeId : ActiveCollisionRanges) { if (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId)) { Colliders->SetSkipSkinnedTriangleMeshKinematicUpdate(!bDoTriangleMeshUpdate); } } }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPreUpdate)
2001   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosPBDClearCollidedArray)
2002   Вызывает memset(Collided.GetData(), 0, Collided.Num() * sizeof(bool))
2004   Вызывает CollisionContacts.Reset()
2005   Вызывает CollisionNormals.Reset()
2006   Вызывает CollisionPhis.Reset()
2008 Иначе
2010   Объявляет — const TPBDActiveView<Softs::FSolverParticles>& ParticlesActiveView = PBDEvolution->ParticlesActiveView();
2011   Вызывает ParticlesActiveView.RangeFor( [this, InterpolationAlpha, bDetectSelfCollisions](Softs::FSolverParticles& Particles, int32 Offset, int32 Range) { TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSubstepKinematicInterpolation); SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSubstepKinematicInterpolation); GetClothConstraints(Offset).SetSkipSelfCollisionInit(!bDetectSelfCollisions); const int32 RangeSize = Range - Offset; #if INTEL_ISPC if (bRealTypeCompatibleWithISPC && bChaos_PreSubstepInterpolation_ISPC_Enabled) // TODO: Make the ISPC works with both Single and Double depending on the FSolverReal type { ispc::PreSubstepInterpolation( (ispc::FVector3f*)InterpolatedAnimationPositions.GetData(), (ispc::FVector3f*)InterpolatedAnimationNormals.GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), (const ispc::FVector3f*)OldAnimationPositions.GetData(), (const ispc::FVector3f*)AnimationNormals.GetData(), (const ispc::FVector3f*)OldAnimationNormals.GetData(), InterpolationAlpha, Offset, Range); } else #endif { PhysicsParallelFor(RangeSize, [this, Offset, InterpolationAlpha](int32 i) { const int32 Index = Offset + i; InterpolatedAnimationPositions[Index] = InterpolationAlpha * AnimationPositions[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositions[Index]; InterpolatedAnimationNormals[Index] = (InterpolationAlpha * AnimationNormals[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormals[Index]).GetSafeNormal(); }, RangeSize < ClothSolverMinParallelBatchSize); } }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPreUpdate)
2050 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
2052   Вызывает check(Cloth)
2053   Вызывает Cloth->PreSubstep(this, InterpolationAlpha)
```

<a id="sym-112259"></a>

## Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1936 · function

```
Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0c02(int32 ActiveGroupIndex)
```

Лямбда AST с фрагментами · строки 1936–1998

```
1935 Захват лямбды — [this, &ActiveGroups, InterpolationAlpha, bDetectSelfCollisions]
1937 Объявляет — const uint32 GroupId = ActiveGroups[ActiveGroupIndex];
1938 Объявляет — const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId);
1940 Объявляет — bool bDoTriangleMeshUpdate = false;
1942 Перебор — for (const int32 SoftBodyId : ActiveSoftBodies)
1944   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSubstepKinematicInterpolation)
1945   Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSubstepKinematicInterpolation)
1946   Объявляет — Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId);
1948   Объявляет — FClothConstraints& Constraints = GetClothConstraints(SoftBodyId);
1950   Вызывает Constraints.SetSkipSelfCollisionInit(!bDetectSelfCollisions)
1951   Если (const TSharedPtr<Softs::FPBDSkinnedTriangleMeshCollisionConstraints>& TriMeshConstraint = Constraints.GetSkinnedTriangleCollisionsConstraint())
1953     Обновляет bDoTriangleMeshUpdate операцией |= с TriMeshConstraint->IsEnabled() && (!TriMeshConstraint->GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes() || bDetectSelfCollisions)
1955   Ветка препроцессора — #if INTEL_ISPC
1956     Если (bRealTypeCompatibleWithISPC && bChaos_PreSubstepInterpolation_ISPC_Enabled)
1958       Вызывает ispc::PreSubstepInterpolation( (ispc::FVector3f*)Particles.GetArrayView(InterpolatedAnimationPositions).GetData(), (ispc::FVector3f*)Particles.GetArrayView(InterpolatedAnimationNormals).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationPositions).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(OldAnimationPositions).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(AnimationNormals).GetData(), (const ispc::FVector3f*)Particles.GetConstArrayView(OldAnimationNormals).GetData(), InterpolationAlpha, 0, Particles.GetRangeSize())
1969     Фрагмент с неоднозначным синтаксисом — else
1972   Объявляет — TArrayView<Softs::FSolverVec3> InterpolatedAnimationPositionsView = Particles.GetArrayView(InterpolatedAnimationPositions);
1973   Объявляет — TArrayView<Softs::FSolverVec3> InterpolatedAnimationNormalsView = Particles.GetArrayView(InterpolatedAnimationNormals);
1974   Объявляет — TConstArrayView<Softs::FSolverVec3> AnimationPositionsView = Particles.GetConstArrayView(AnimationPositions);
1975   Объявляет — TConstArrayView<Softs::FSolverVec3> OldAnimationPositionsView = Particles.GetConstArrayView(OldAnimationPositions);
1976   Объявляет — TConstArrayView<Softs::FSolverVec3> AnimationNormalsView = Particles.GetConstArrayView(AnimationNormals);
1977   Объявляет — TConstArrayView<Softs::FSolverVec3> OldAnimationNormalsView = Particles.GetConstArrayView(OldAnimationNormals);
1978   Вызывает PhysicsParallelFor(Particles.GetRangeSize(), [&InterpolatedAnimationPositionsView, &InterpolatedAnimationNormalsView, &AnimationPositionsView, &OldAnimationPositionsView, &AnimationNormalsView, &OldAnimationNormalsView, InterpolationAlpha](int32 Index) { InterpolatedAnimationPositionsView[Index] = InterpolationAlpha * AnimationPositionsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositionsView[Index]; InterpolatedAnimationNormalsView[Index] = (InterpolationAlpha * AnimationNormalsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormalsView[Index]).GetSafeNormal(); }, Particles.GetRangeSize() < ClothSolverMinParallelBatchSize)
1989 Объявляет — const TSet<int32>& ActiveCollisionRanges = Evolution->GetGroupActiveCollisionParticleRanges(GroupId);
1990 Перебор — for (const int32 CollisionRangeId : ActiveCollisionRanges)
1992   Если (FClothComplexColliders* const Colliders = GetComplexColliders(CollisionRangeId))
1994     Вызывает Colliders->SetSkipSkinnedTriangleMeshKinematicUpdate(!bDoTriangleMeshUpdate)
```

<a id="sym-112260"></a>

## Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0c02::__anonee0f4b3c0d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 1981 · function

```
Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0c02::__anonee0f4b3c0d02(int32 Index)
```

Лямбда AST · строки 1981–1985

```
1979 Захват лямбды — [&InterpolatedAnimationPositionsView, &InterpolatedAnimationNormalsView, &AnimationPositionsView, &OldAnimationPositionsView, &AnimationNormalsView, &OldAnimationNormalsView, InterpolationAlpha]
1982 Записывает в InterpolatedAnimationPositionsView[Index] значение InterpolationAlpha * AnimationPositionsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositionsView[Index]
1983 Записывает в InterpolatedAnimationNormalsView[Index] значение (InterpolationAlpha * AnimationNormalsView[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormalsView[Index]).GetSafeNormal()
```

<a id="sym-112261"></a>

## Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2013 · function

```
Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0e02(Softs::FSolverParticles& Particles, int32 Offset, int32 Range)
```

Лямбда AST с фрагментами · строки 2013–2047

```
2012 Захват лямбды — [this, InterpolationAlpha, bDetectSelfCollisions]
2014 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_ParticlePreSubstepKinematicInterpolation)
2015 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothParticlePreSubstepKinematicInterpolation)
2017 Вызывает GetClothConstraints(Offset).SetSkipSelfCollisionInit(!bDetectSelfCollisions)
2019 Объявляет — const int32 RangeSize = Range - Offset;
2021 Ветка препроцессора — #if INTEL_ISPC
2022   Если (bRealTypeCompatibleWithISPC && bChaos_PreSubstepInterpolation_ISPC_Enabled)
2024     Вызывает ispc::PreSubstepInterpolation( (ispc::FVector3f*)InterpolatedAnimationPositions.GetData(), (ispc::FVector3f*)InterpolatedAnimationNormals.GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), (const ispc::FVector3f*)OldAnimationPositions.GetData(), (const ispc::FVector3f*)AnimationNormals.GetData(), (const ispc::FVector3f*)OldAnimationNormals.GetData(), InterpolationAlpha, Offset, Range)
2035   Фрагмент с неоднозначным синтаксисом — else
2038 Вызывает PhysicsParallelFor(RangeSize, [this, Offset, InterpolationAlpha](int32 i) { const int32 Index = Offset + i; InterpolatedAnimationPositions[Index] = InterpolationAlpha * AnimationPositions[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositions[Index]; InterpolatedAnimationNormals[Index] = (InterpolationAlpha * AnimationNormals[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormals[Index]).GetSafeNormal(); }, RangeSize < ClothSolverMinParallelBatchSize)
```

<a id="sym-112262"></a>

## Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0e02::__anonee0f4b3c0f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2040 · function

```
Chaos::FClothingSimulationSolver::PreSubstep::__anonee0f4b3c0e02::__anonee0f4b3c0f02(int32 i)
```

Лямбда AST · строки 2040–2045

```
2039 Захват лямбды — [this, Offset, InterpolationAlpha]
2041 Объявляет — const int32 Index = Offset + i;
2042 Записывает в InterpolatedAnimationPositions[Index] значение InterpolationAlpha * AnimationPositions[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositions[Index]
2043 Записывает в InterpolatedAnimationNormals[Index] значение (InterpolationAlpha * AnimationNormals[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormals[Index]).GetSafeNormal()
```

<a id="sym-112263"></a>

## Chaos::FClothingSimulationSolver::UpdateSolverField

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2057 · function

```
void Chaos::FClothingSimulationSolver::UpdateSolverField()
```

AST · строки 2057–2114

```
2059 Если ((Evolution || PBDEvolution) && !PerSolverField.IsEmpty())
2061   Объявляет — TArray<FVector>& SamplePositions = PerSolverField.GetSamplePositions();
2062   Объявляет — TArray<FFieldContextIndex>& SampleIndices = PerSolverField.GetSampleIndices();
2064   Если (Evolution)
2066     Объявляет — const uint32 NumParticles = Evolution->GetParticles().Size();
2067     Объявляет — const uint32 NumActiveParticles = Evolution->NumActiveParticles();
2069     Вызывает SamplePositions.SetNum(NumParticles, EAllowShrinking::No)
2070     Вызывает SampleIndices.SetNum(NumActiveParticles, EAllowShrinking::No)
2072     Объявляет — int32 SampleIndex = 0;
2073     Перебор — for (const uint32 GroupId : Evolution->GetActiveGroupsArray())
2075       Перебор — for (const int32 SoftBodyId : Evolution->GetGroupActiveSoftBodies(GroupId))
2077         Объявляет — const Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId);
2078         Цикл — for (int32 LocalParticleIndex = 0; LocalParticleIndex < Particles.GetRangeSize(); ++LocalParticleIndex)
2080           Объявляет — const int32 GlobalParticleIndex = LocalParticleIndex + Particles.GetOffset();
2081           Записывает в SamplePositions[GlobalParticleIndex] значение LocalSpaceScale * FVector(Particles.X(LocalParticleIndex)) + LocalSpaceLocation
2082           Записывает в SampleIndices[SampleIndex] значение FFieldContextIndex(GlobalParticleIndex, SampleIndex)
2083           Операция — ++SampleIndex
2088   Иначе
2090     Объявляет — const uint32 NumParticles = PBDEvolution->Particles().Size();
2091     Объявляет — const uint32 NumActiveParticles = PBDEvolution->ParticlesActiveView().GetActiveSize();
2093     Вызывает SamplePositions.SetNum(NumParticles, EAllowShrinking::No)
2094     Вызывает SampleIndices.SetNum(NumActiveParticles, EAllowShrinking::No)
2096     Объявляет — int32 SampleIndex = 0;
2097     Вызывает PBDEvolution->ParticlesActiveView().SequentialFor( [this, &SamplePositions, &SampleIndices, &SampleIndex](Softs::FSolverParticles& Particles, int32 ParticleIndex) { SamplePositions[ParticleIndex] = LocalSpaceScale * FVector(Particles.X(ParticleIndex)) + LocalSpaceLocation; SampleIndices[SampleIndex] = FFieldContextIndex(ParticleIndex, SampleIndex); ++SampleIndex; })
2106   Вызывает PerSolverField.ComputeFieldLinearImpulse(GetTime())
2108 Иначе
2111   Вызывает PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearVelocity).Reset()
2112   Вызывает PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearForce).Reset()
```

<a id="sym-112264"></a>

## Chaos::FClothingSimulationSolver::UpdateSolverField::__anonee0f4b3c1002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2099 · function

```
Chaos::FClothingSimulationSolver::UpdateSolverField::__anonee0f4b3c1002(Softs::FSolverParticles& Particles, int32 ParticleIndex)
```

Лямбда AST · строки 2099–2103

```
2098 Захват лямбды — [this, &SamplePositions, &SampleIndices, &SampleIndex]
2100 Записывает в SamplePositions[ParticleIndex] значение LocalSpaceScale * FVector(Particles.X(ParticleIndex)) + LocalSpaceLocation
2101 Записывает в SampleIndices[SampleIndex] значение FFieldContextIndex(ParticleIndex, SampleIndex)
2102 Операция — ++SampleIndex
```

<a id="sym-112265"></a>

## Chaos::FClothingSimulationSolver::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2116 · function

```
void Chaos::FClothingSimulationSolver::Update(Softs::FSolverReal InDeltaTime)
```

AST · строки 2116–2291

```
2118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_Update)
2119 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdate)
2121 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2123   Если (ClothSolverDebugHitchLength && ClothSolverDebugHitchInterval)
2125     Объявляет — static int32 HitchCounter = 0;
2126     Если (--HitchCounter < 0)
2128       Вызывает UE_LOGF(LogChaosCloth, Warning, "Hitching for %dms", ClothSolverDebugHitchLength)
2129       Вызывает FPlatformProcess::Sleep((float)ClothSolverDebugHitchLength * 0.001f)
2130       Записывает в HitchCounter значение ClothSolverDebugHitchInterval
2136 Записывает в DeltaTime значение InDeltaTime
2140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_UpdateCloths)
2141 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdateCloths)
2143 Вызывает Swap(OldCollisionTransforms, CollisionTransforms)
2144 Вызывает Swap(OldAnimationPositions, AnimationPositions)
2145 Вызывает Swap(OldAnimationNormals, AnimationNormals)
2146 Перебор — for (TPair<int32, TUniquePtr<FClothComplexColliders>>& Collider : ComplexColliders)
2148   Если (Collider.Value)
2150     Вызывает Collider.Value->SwapBuffersForFrameFlip()
2155 Записывает в CollisionParticlesSize значение 0
2158 Перебор — for (FClothingSimulationCloth* const Cloth : Cloths)
2160   Вызывает Cloth->PreUpdate(this)
2164 Вызывает PhysicsParallelFor(Cloths.Num(), [this](int32 ClothIndex) { FClothingSimulationCloth* const Cloth = Cloths[ClothIndex]; const uint32 GroupId = Cloth->GetGroupId(); if (PBDEvolution) { // Pre-update overridable solver properties first PBDEvolution->SetGravity(Gravity, GroupId); PBDEvolution->GetVelocityAndPressureField(GroupId).SetVelocity(WindVelocity); } Cloth->Update(this); }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothUpdate)
2182 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_UpdatePreSolverStep)
2183 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdatePreSolverStep)
2185 Вызывает ApplyPreSimulationTransforms()
2187 Вызывает EventPreSolve.Broadcast(DeltaTime)
2190 Объявляет — const bool bAdvanceTimeStep = (DeltaTime > Softs::FSolverReal(0.));
2191 Если (bAdvanceTimeStep)
2195   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_UpdateSolverFields)
2196   Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdateSolverFields)
2198   Вызывает UpdateSolverField()
2202   Если (bEnableSolver)
2204     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_UpdateSolverStep)
2205     Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdateSolverStep)
2206     Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothInternalSolve)
2208     Вызывает check(Config)
2209     Объявляет — const Softs::FCollectionPropertyFacade& Properties = Config->GetProperties(SolverLOD);
2211     Объявляет — const int32 ConfigNumSubsteps = FMath::Max(GetNumSubsteps(Properties, ClothingSimulationSolverDefault::NumSubsteps), ClothingSimulationSolverDefault::MinNumSubsteps);
2214     Объявляет — const Softs::FSolverReal ConfigDynamicSubstepDeltaTime = GetDynamicSubstepDeltaTime(Properties, ClothingSimulationSolverDefault::DynamicSubstepDeltaTime);
2217     Записывает в NumUsedSubsteps значение ConfigDynamicSubstepDeltaTime > (Softs::FSolverReal)0.f ? FMath::Clamp(FMath::RoundToInt32(DeltaTime * 1000.f / ConfigDynamicSubstepDeltaTime), 1, ConfigNumSubsteps) : ConfigNumSubsteps
2219     Объявляет — const bool bConfigEnableNumSelfCollisionSubsteps = GetEnableNumSelfCollisionSubsteps(Properties, ClothingSimulationSolverDefault::bEnableNumSelfCollisionSubsteps);
2221     Объявляет — const int32 ConfigNumSelfCollisionSubsteps = bConfigEnableNumSelfCollisionSubsteps ? FMath::Clamp(GetNumSelfCollisionSubsteps(Properties, ClothingSimulationSolverDefault::NumSelfCollisionSubsteps), ClothingSimulationSolverDefault::MinNumSubsteps, NumUsedSubsteps) : NumUsedSubsteps;
2223     Объявляет — const int32 NumSubstepsPerSelfCollisionSubstep = (NumUsedSubsteps - 1) / ConfigNumSelfCollisionSubsteps + 1;
2225     Если (Evolution)
2227       Вызывает Evolution->SetSolverProperties(Properties)
2228       Вызывает Evolution->SetDisableTimeDependentNumIterations(bClothSolverDisableTimeDependentNumIterations)
2230     Иначе
2232       Объявляет — const int32 ConfigMaxNumIterations = FMath::Max( GetMaxNumIterations(Properties, ClothingSimulationSolverDefault::MaxNumIterations), ClothingSimulationSolverDefault::MinNumIterations);
2236       Объявляет — const int32 ConfigNumIterations = FMath::Clamp( GetNumIterations(Properties, ClothingSimulationSolverDefault::NumIterations), ClothingSimulationSolverDefault::MinNumIterations, ConfigMaxNumIterations);
2242       Объявляет — const Softs::FSolverReal SolverFrequency = (Softs::FSolverReal)ClothingSimulationSolverDefault::SolverFrequency;
2244       Объявляет — const int32 TimeDependentNumIterations = bClothSolverDisableTimeDependentNumIterations ? ConfigNumIterations : FMath::RoundToInt32(SolverFrequency * DeltaTime * (Softs::FSolverReal)ConfigNumIterations);
2248       Вызывает PBDEvolution->SetIterations(FMath::Clamp(TimeDependentNumIterations, 1, ConfigMaxNumIterations))
2252     Объявляет — const Softs::FSolverReal SubstepDeltaTime = DeltaTime / (Softs::FSolverReal)NumUsedSubsteps;
2254     Цикл — for (int32 i = 0; i < NumUsedSubsteps; ++i)
2256       Вызывает PreSubstep(FMath::Clamp((Softs::FSolverReal)(i + 1) / (Softs::FSolverReal)NumUsedSubsteps, (Softs::FSolverReal)0., (Softs::FSolverReal)1.), i% NumSubstepsPerSelfCollisionSubstep == 0)
2257       Если (Evolution)
2259         Вызывает Evolution->AdvanceOneTimeStep(SubstepDeltaTime, (Softs::FSolverReal)NumUsedSubsteps)
2261       Иначе
2263         Вызывает PBDEvolution->AdvanceOneTimeStep(SubstepDeltaTime)
2267     Записывает в Time значение Evolution ? Evolution->GetTime() : PBDEvolution->GetTime()
2268     Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "DeltaTime: %.6f, Time = %.6f", DeltaTime, Time)
2274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_UpdatePostSolverStep)
2275 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverUpdatePostSolverStep)
2276 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothComputeNormals)
2278 Вызывает ExtremeDeformationReset()
2280 Вызывает EventPostSolve.Broadcast(DeltaTime)
2282 Вызывает PhysicsParallelFor(Cloths.Num(), [this](int32 ClothIndex) { FClothingSimulationCloth* const Cloth = Cloths[ClothIndex]; Cloth->PostUpdate(this); }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPostUpdate)
2290 Записывает в OldLocalSpaceLocation значение LocalSpaceLocation
```

<a id="sym-112266"></a>

## Chaos::FClothingSimulationSolver::Update::__anonee0f4b3c1102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2165 · function

```
Chaos::FClothingSimulationSolver::Update::__anonee0f4b3c1102(int32 ClothIndex)
```

Лямбда AST · строки 2165–2177

```
2164 Захват лямбды — [this]
2166 Объявляет — FClothingSimulationCloth* const Cloth = Cloths[ClothIndex];
2167 Объявляет — const uint32 GroupId = Cloth->GetGroupId();
2169 Если (PBDEvolution)
2172   Вызывает PBDEvolution->SetGravity(Gravity, GroupId)
2173   Вызывает PBDEvolution->GetVelocityAndPressureField(GroupId).SetVelocity(WindVelocity)
2176 Вызывает Cloth->Update(this)
```

<a id="sym-112267"></a>

## Chaos::FClothingSimulationSolver::Update::__anonee0f4b3c1202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2283 · function

```
Chaos::FClothingSimulationSolver::Update::__anonee0f4b3c1202(int32 ClothIndex)
```

Лямбда AST · строки 2283–2286

```
2282 Захват лямбды — [this]
2284 Объявляет — FClothingSimulationCloth* const Cloth = Cloths[ClothIndex];
2285 Вызывает Cloth->PostUpdate(this)
```

<a id="sym-112268"></a>

## Chaos::FClothingSimulationSolver::ExtremeDeformationReset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2293 · function

```
void Chaos::FClothingSimulationSolver::ExtremeDeformationReset()
```

AST · строки 2293–2332

```
2295 Если (bClothSolverEnableResetIfExtremeEdgeDeformation)
2297   Если (Evolution)
2299     Объявляет — const TArray<uint32> ActiveGroups = Evolution->GetActiveGroupsArray();
2300     Вызывает PhysicsParallelFor(ActiveGroups.Num(), [this, &ActiveGroups](int32 ActiveGroupIndex) { const uint32 GroupId = ActiveGroups[ActiveGroupIndex]; const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId); for (const int32 SoftBodyId : ActiveSoftBodies) { if (const Softs::FPBDExtremeDeformationConstraints* const ExtremeDeformationConstraints = GetClothConstraints(SoftBodyId).GetExtremeDeformationConstraints().Get()) { if (ExtremeDeformationConstraints->IsExtremelyDeformed(GetParticleXsView(SoftBodyId))) { ResetStartPose(SoftBodyId, Evolution->GetSoftBodyParticleNum(SoftBodyId)); } } } })
2316   Иначе
2318     Объявляет — const TPBDActiveView<Softs::FSolverParticles>& ParticlesActiveView = PBDEvolution->ParticlesActiveView();
2319     Вызывает ParticlesActiveView.RangeFor( [this](Softs::FSolverParticles& Particles, int32 Offset, int32 Range) { if (const Softs::FPBDExtremeDeformationConstraints* const ExtremeDeformationConstraints = GetClothConstraints(Offset).GetExtremeDeformationConstraints().Get()) { if (ExtremeDeformationConstraints->IsExtremelyDeformed(GetParticleXs())) { ResetStartPose(Offset, PBDEvolution->GetParticleRangeSize(Offset)); } } }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPostUpdate)
```

<a id="sym-112269"></a>

## Chaos::FClothingSimulationSolver::ExtremeDeformationReset::__anonee0f4b3c1302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2301 · function

```
Chaos::FClothingSimulationSolver::ExtremeDeformationReset::__anonee0f4b3c1302(int32 ActiveGroupIndex)
```

Лямбда AST · строки 2301–2314

```
2300 Захват лямбды — [this, &ActiveGroups]
2302 Объявляет — const uint32 GroupId = ActiveGroups[ActiveGroupIndex];
2303 Объявляет — const TSet<int32>& ActiveSoftBodies = Evolution->GetGroupActiveSoftBodies(GroupId);
2304 Перебор — for (const int32 SoftBodyId : ActiveSoftBodies)
2306   Если (const Softs::FPBDExtremeDeformationConstraints* const ExtremeDeformationConstraints = GetClothConstraints(SoftBodyId).GetExtremeDeformationConstraints().Get())
2308     Если (ExtremeDeformationConstraints->IsExtremelyDeformed(GetParticleXsView(SoftBodyId)))
2310       Вызывает ResetStartPose(SoftBodyId, Evolution->GetSoftBodyParticleNum(SoftBodyId))
```

<a id="sym-112270"></a>

## Chaos::FClothingSimulationSolver::ExtremeDeformationReset::__anonee0f4b3c1402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2321 · function

```
Chaos::FClothingSimulationSolver::ExtremeDeformationReset::__anonee0f4b3c1402(Softs::FSolverParticles& Particles, int32 Offset, int32 Range)
```

Лямбда AST · строки 2321–2329

```
2320 Захват лямбды — [this]
2322 Если (const Softs::FPBDExtremeDeformationConstraints* const ExtremeDeformationConstraints = GetClothConstraints(Offset).GetExtremeDeformationConstraints().Get())
2324   Если (ExtremeDeformationConstraints->IsExtremelyDeformed(GetParticleXs()))
2326     Вызывает ResetStartPose(Offset, PBDEvolution->GetParticleRangeSize(Offset))
```

<a id="sym-112271"></a>

## Chaos::FClothingSimulationSolver::UpdateFromCache

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2334 · function

```
void Chaos::FClothingSimulationSolver::UpdateFromCache(const FClothingSimulationCacheData & CacheData)
```

AST · строки 2334–2356

```
2336 Объявляет — Chaos::Softs::FSolverParticles& SolverParticles = Evolution ? Evolution->GetParticles() : PBDEvolution->GetParticles();
2337 Объявляет — const int32 NumParticles = GetNumParticles();
2338 Объявляет — const int32 NumCachedParticles = CacheData.CacheIndices.Num();
2339 Объявляет — const bool bHasVelocity = CacheData.CachedVelocities.Num() > 0;
2340 Цикл — for (int32 CacheIndex = 0; CacheIndex < NumCachedParticles; ++CacheIndex)
2342   Объявляет — const int32 ParticleIndex = CacheData.CacheIndices[CacheIndex];
2343   Если (ensure(ParticleIndex < NumParticles))
2345     Записывает в SolverParticles.X(ParticleIndex) значение CacheData.CachedPositions[CacheIndex]
2346     Записывает в SolverParticles.V(ParticleIndex) значение bHasVelocity ? (FSolverVec3)CacheData.CachedVelocities[CacheIndex] : FSolverVec3::ZeroVector
2349 Вызывает PhysicsParallelFor(Cloths.Num(), [this, &CacheData](int32 ClothIndex) { FClothingSimulationCloth* const Cloth = Cloths[ClothIndex]; Cloth->UpdateFromCache(CacheData); Cloth->PostUpdate(this); }, /*bForceSingleThreaded =*/ !bClothSolverParallelClothPostUpdate)
```

<a id="sym-112272"></a>

## Chaos::FClothingSimulationSolver::UpdateFromCache::__anonee0f4b3c1502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2350 · function

```
Chaos::FClothingSimulationSolver::UpdateFromCache::__anonee0f4b3c1502(int32 ClothIndex)
```

Лямбда AST · строки 2350–2354

```
2349 Захват лямбды — [this, &CacheData]
2351 Объявляет — FClothingSimulationCloth* const Cloth = Cloths[ClothIndex];
2352 Вызывает Cloth->UpdateFromCache(CacheData)
2353 Вызывает Cloth->PostUpdate(this)
```

<a id="sym-112273"></a>

## Chaos::FClothingSimulationSolver::GetNumUsedIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2358 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumUsedIterations() const
```

AST · строки 2358–2361

```
2360 Возвращает Evolution ? Evolution->GetNumUsedIterations() : PBDEvolution->GetIterations()
```

<a id="sym-112274"></a>

## Chaos::FClothingSimulationSolver::GetNumLinearSolverIterations

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2363 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumLinearSolverIterations(int32 ParticleRangeId) const
```

AST · строки 2363–2366

```
2365 Возвращает Evolution ? Evolution->GetLastLinearSolveIterations(ParticleRangeId) : 0
```

<a id="sym-112275"></a>

## Chaos::FClothingSimulationSolver::GetLinearSolverError

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2368 · function

```
FRealSingle Chaos::FClothingSimulationSolver::GetLinearSolverError(int32 ParticleRangeId) const
```

AST · строки 2368–2371

```
2370 Возвращает Evolution ? Evolution->GetLastLinearSolveError(ParticleRangeId) : 0.f
```

<a id="sym-112276"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2373 · function

```
FBoxSphereBounds Chaos::FClothingSimulationSolver::CalculateBounds() const
```

AST с фрагментами · строки 2373–2524

```
2375 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationSolver_CalculateBounds)
2376 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSolverCalculateBounds)
2378 Если (Evolution)
2381   Объявляет — Softs::FSolverAABB3 BoundingBox = Softs::FSolverAABB3::EmptyAABB();
2382   Объявляет — const TArray<uint32> ActiveGroupsArray = Evolution->GetActiveGroupsArray();
2383   Перебор — for (const uint32 GroupId : ActiveGroupsArray)
2385     Перебор — for (const int32 SoftBodyId : Evolution->GetGroupActiveSoftBodies(GroupId))
2387       Объявляет — const Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId);
2388       Ветка препроцессора — #if INTEL_ISPC
2389         Если (bRealTypeCompatibleWithISPC && bChaos_CalculateBounds_ISPC_Enabled)
2391           Объявляет — Softs::FSolverVec3 NewMin = BoundingBox.Min();
2392           Объявляет — Softs::FSolverVec3 NewMax = BoundingBox.Max();
2394           Вызывает ispc::CalculateBounds( (ispc::FVector3f&)NewMin, (ispc::FVector3f&)NewMax, (const ispc::FVector3f*)Particles.XArray().GetData(), 0, Particles.GetRangeSize())
2401           Вызывает BoundingBox.GrowToInclude(Softs::FSolverAABB3(NewMin, NewMax))
2403         Фрагмент с неоднозначным синтаксисом — else
2406       Перебор — for (const Softs::FSolverVec3& X : Particles.XArray())
2408         Вызывает BoundingBox.GrowToInclude(X)
2414   Если (BoundingBox.IsEmpty())
2416     Возвращает FBoxSphereBounds(LocalSpaceLocation, FVector(0.f), 0.f)
2420   Объявляет — const Softs::FSolverVec3 Center = BoundingBox.Center();
2421   Объявляет — Softs::FSolverReal SquaredRadius = (Softs::FSolverReal)0.;
2423   Перебор — for (const uint32 GroupId : ActiveGroupsArray)
2425     Перебор — for (const int32 SoftBodyId : Evolution->GetGroupActiveSoftBodies(GroupId))
2427       Объявляет — const Softs::FSolverParticlesRange& Particles = Evolution->GetSoftBodyParticles(SoftBodyId);
2428       Ветка препроцессора — #if INTEL_ISPC
2429         Если (bRealTypeCompatibleWithISPC && bChaos_CalculateBounds_ISPC_Enabled)
2431           Вызывает ispc::CalculateSquaredRadius( SquaredRadius, (const ispc::FVector3f&)Center, (const ispc::FVector3f*)Particles.XArray().GetData(), 0, Particles.GetRangeSize())
2438         Фрагмент с неоднозначным синтаксисом — else
2441       Перебор — for (const Softs::FSolverVec3& X : Particles.XArray())
2443         Записывает в SquaredRadius значение FMath::Max(SquaredRadius, (X - Center).SizeSquared())
2450   Возвращает FBoxSphereBounds(LocalSpaceLocation + LocalSpaceScale * BoundingBox.Center(), LocalSpaceScale * FVector(BoundingBox.Extents() * 0.5f), LocalSpaceScale * FMath::Sqrt(SquaredRadius))
2452 Иначе
2454   Объявляет — const TPBDActiveView<Softs::FSolverParticles>& ParticlesActiveView = PBDEvolution->ParticlesActiveView();
2456   Если (ParticlesActiveView.HasActiveRange())
2459     Объявляет — Softs::FSolverAABB3 BoundingBox = Softs::FSolverAABB3::EmptyAABB();
2461     Ветка препроцессора — #if INTEL_ISPC
2462       Если (bRealTypeCompatibleWithISPC && bChaos_CalculateBounds_ISPC_Enabled)
2464         Вызывает ParticlesActiveView.RangeFor( [&BoundingBox](Softs::FSolverParticles& Particles, int32 Offset, int32 Range) { Softs::FSolverVec3 NewMin = BoundingBox.Min(); Softs::FSolverVec3 NewMax = BoundingBox.Max(); ispc::CalculateBounds( (ispc::FVector3f&)NewMin, (ispc::FVector3f&)NewMax, (const ispc::FVector3f*)Particles.XArray().GetData(), Offset, Range); BoundingBox.GrowToInclude(Softs::FSolverAABB3(NewMin, NewMax)); })
2480       Фрагмент с неоднозначным синтаксисом — else
2483     Вызывает ParticlesActiveView.SequentialFor( [&BoundingBox](Softs::FSolverParticles& Particles, int32 Index) { BoundingBox.GrowToInclude(Particles.X(Index)); })
2491     Объявляет — const Softs::FSolverVec3 Center = BoundingBox.Center();
2492     Объявляет — Softs::FSolverReal SquaredRadius = (Softs::FSolverReal)0.;
2494     Ветка препроцессора — #if INTEL_ISPC
2495       Если (bRealTypeCompatibleWithISPC && bChaos_CalculateBounds_ISPC_Enabled)
2497         Вызывает ParticlesActiveView.RangeFor( [&SquaredRadius, &Center](Softs::FSolverParticles& Particles, int32 Offset, int32 Range) { ispc::CalculateSquaredRadius( SquaredRadius, (const ispc::FVector3f&)Center, (const ispc::FVector3f*)Particles.XArray().GetData(), Offset, Range); })
2508       Фрагмент с неоднозначным синтаксисом — else
2511     Вызывает ParticlesActiveView.SequentialFor( [&SquaredRadius, &Center](Softs::FSolverParticles& Particles, int32 Index) { SquaredRadius = FMath::Max(SquaredRadius, (Particles.X(Index) - Center).SizeSquared()); })
2519     Возвращает FBoxSphereBounds(LocalSpaceLocation + LocalSpaceScale * BoundingBox.Center(), LocalSpaceScale * FVector(BoundingBox.Extents() * 0.5f), LocalSpaceScale * FMath::Sqrt(SquaredRadius))
2522   Возвращает FBoxSphereBounds(LocalSpaceLocation, FVector(0.f), 0.f)
```

<a id="sym-112277"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2466 · function

```
Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1602(Softs::FSolverParticles& Particles, int32 Offset, int32 Range)
```

Лямбда AST · строки 2466–2478

```
2465 Захват лямбды — [&BoundingBox]
2467 Объявляет — Softs::FSolverVec3 NewMin = BoundingBox.Min();
2468 Объявляет — Softs::FSolverVec3 NewMax = BoundingBox.Max();
2470 Вызывает ispc::CalculateBounds( (ispc::FVector3f&)NewMin, (ispc::FVector3f&)NewMax, (const ispc::FVector3f*)Particles.XArray().GetData(), Offset, Range)
2477 Вызывает BoundingBox.GrowToInclude(Softs::FSolverAABB3(NewMin, NewMax))
```

<a id="sym-112278"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2485 · function

```
Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1702(Softs::FSolverParticles& Particles, int32 Index)
```

Лямбда AST · строки 2485–2487

```
2484 Захват лямбды — [&BoundingBox]
2486 Вызывает BoundingBox.GrowToInclude(Particles.X(Index))
```

<a id="sym-112279"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2499 · function

```
Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1802(Softs::FSolverParticles& Particles, int32 Offset, int32 Range)
```

Лямбда AST · строки 2499–2506

```
2498 Захват лямбды — [&SquaredRadius, &Center]
2500 Вызывает ispc::CalculateSquaredRadius( SquaredRadius, (const ispc::FVector3f&)Center, (const ispc::FVector3f*)Particles.XArray().GetData(), Offset, Range)
```

<a id="sym-112280"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2513 · function

```
Chaos::FClothingSimulationSolver::CalculateBounds::__anonee0f4b3c1902(Softs::FSolverParticles& Particles, int32 Index)
```

Лямбда AST · строки 2513–2515

```
2512 Захват лямбды — [&SquaredRadius, &Center]
2514 Записывает в SquaredRadius значение FMath::Max(SquaredRadius, (Particles.X(Index) - Center).SizeSquared())
```

<a id="sym-112281"></a>

## Chaos::FClothingSimulationSolver::UsesBuoyancy

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2527 · function

```
bool Chaos::FClothingSimulationSolver::UsesBuoyancy()
```

AST · строки 2527–2531

```
2529 Объявляет — static IConsoleVariable* const UsesBuoyancy = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Chaos.Cloth.EnableBuoyancy"));
2530 Возвращает UsesBuoyancy ? UsesBuoyancy->GetBool() && !IsLegacySolver() : false
```

<a id="sym-112282"></a>

## Chaos::FClothingSimulationSolver::PreSimulateBuoyancyField_GameThread

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2533 · function

```
void Chaos::FClothingSimulationSolver::PreSimulateBuoyancyField_GameThread(float dt,const UWorld * World,const FBox BoundingBox)
```

AST · строки 2533–2547

```
2535 Объявляет — auto& AllConstraints = ClothsConstraints;
2537 Перебор — for (auto& Pair : AllConstraints)
2539   Объявляет — int32 Key = Pair.Key;
2540   Объявляет — ::Chaos::FClothConstraints* Constraints = Pair.Value.Get();
2542   Если (Buoyancy::FBuoyancyField *BuoyancyField = Constraints->GetBuoyancyField().Get())
2544     Вызывает BuoyancyField->PreSimulate_GameThread(dt, World, BoundingBox)
```

<a id="sym-112283"></a>

## Chaos::FClothingSimulationSolver::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2549 · function

```
uint32 Chaos::FClothingSimulationSolver::GetNumParticles() const
```

AST · строки 2549–2552

```
2551 Возвращает Evolution ? Evolution->GetParticles().Size() : PBDEvolution->GetParticles().Size()
```

<a id="sym-112284"></a>

## Chaos::FClothingSimulationSolver::GetNumActiveParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2554 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumActiveParticles() const
```

AST · строки 2554–2557

```
2556 Возвращает Evolution ? Evolution->NumActiveParticles() : PBDEvolution->ParticlesActiveView().GetActiveSize()
```

<a id="sym-112285"></a>

## Chaos::FClothingSimulationSolver::GetGlobalParticleOffset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationSolver.cpp, строка 2559 · function

```
int32 Chaos::FClothingSimulationSolver::GetGlobalParticleOffset(int32 ParticleRangeId) const
```

AST · строки 2559–2562

```
2561 Возвращает Evolution ? Evolution->GetSoftBodyParticles(ParticleRangeId).GetOffset() : ParticleRangeId
```

<a id="sym-112286"></a>

## FIspcTestChaosClothingSimulationSolverAABB::RunTest

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/IspcTestChaosClothingSimulationSolver.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestChaosClothingSimulationSolverAABB,"Ispc.Physics.ChaosClothingSimulationSolver.AABB",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestChaosClothingSimulationSolverAABB::RunTest(const FString & Parameters)
```

AST · строки 10–67

```
12 Объявляет — using namespace Chaos;
14 Объявляет — bool InitialState = bChaos_CalculateBounds_ISPC_Enabled;
16 Объявляет — const int32 NumParticles = 100;
18 Записывает в bChaos_CalculateBounds_ISPC_Enabled значение true
19 Объявляет — FBoxSphereBounds ISPCAABB;
21 Объявляет — FClothingSimulationSolver ClothingSimulationSolver;
22 Вызывает ClothingSimulationSolver.AddParticles(NumParticles, 0)
23 Вызывает ClothingSimulationSolver.EnableParticles(0, true)
25 Цикл — for (int32 i = 0; i < NumParticles; ++i)
27   Объявляет — double Value = (i % 2) ? (double)i * 100. : (double)(-i) * 100.;
29   Объявляет — Softs::FSolverVec3* Solver = ClothingSimulationSolver.GetParticleXs(i);
30   Если (Solver != nullptr)
32     Записывает в *Solver значение FSolverVec3(Value)
36 Записывает в ISPCAABB значение ClothingSimulationSolver.CalculateBounds()
39 Записывает в bChaos_CalculateBounds_ISPC_Enabled значение false
40 Объявляет — FBoxSphereBounds CPPAABB;
42 Объявляет — FClothingSimulationSolver ClothingSimulationSolver;
43 Вызывает ClothingSimulationSolver.AddParticles(NumParticles, 0)
44 Вызывает ClothingSimulationSolver.EnableParticles(0, true)
46 Цикл — for (int32 i = 0; i < NumParticles; ++i)
48   Объявляет — double Value = (i % 2) ? (double)i * 100. : (double)(-i) * 100.;
50   Объявляет — Softs::FSolverVec3* Solver = ClothingSimulationSolver.GetParticleXs(i);
51   Если (Solver != nullptr)
53     Записывает в *Solver значение FSolverVec3(Value)
57 Записывает в CPPAABB значение ClothingSimulationSolver.CalculateBounds()
60 Записывает в bChaos_CalculateBounds_ISPC_Enabled значение InitialState
62 Вызывает TestTrue(TEXT("Origin"), ISPCAABB.Origin.Equals(CPPAABB.Origin))
63 Вызывает TestTrue(TEXT("Extent"), ISPCAABB.BoxExtent.Equals(CPPAABB.BoxExtent))
64 Вызывает TestEqual(TEXT("Radius"), ISPCAABB.SphereRadius, CPPAABB.SphereRadius)
66 Возвращает true
```

<a id="sym-112287"></a>

## FIspcTestChaosClothingSimulationSolverPreSimulation::RunTest

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/IspcTestChaosClothingSimulationSolver.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestChaosClothingSimulationSolverPreSimulation,"Ispc.Physics.ChaosClothingSimulationSolver.PreSimulation",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestChaosClothingSimulationSolverPreSimulation::RunTest(const FString & Parameters)
```

AST · строки 70–236

```
72 Объявляет — using namespace Chaos;
74 Объявляет — bool InitialState = bChaos_PreSimulationTransforms_ISPC_Enabled;
76 Объявляет — const int32 NumParticles = 100;
78 Объявляет — const Softs::FSolverReal InvMValue = .5f;
79 Объявляет — Softs::FPAndInvM FPInvMData;
80 Записывает в FPInvMData.P значение Softs::FSolverVec3(0.f)
81 Записывает в FPInvMData.InvM значение InvMValue
83 Объявляет — const Softs::FSolverVec3 XSolverVec(5.f);
84 Объявляет — const Softs::FSolverVec3 VSolverVec(2.f);
85 Объявляет — const Softs::FSolverVec3 CurrentAnimationVec(1.f);
86 Объявляет — const Softs::FSolverVec3 OldAnimationVec(5.f);
88 Объявляет — const FQuat4d Rotation(1., 1., 1., 1.);
90 Объявляет — const FQuat4d NormalizedRotation(Rotation.GetNormalized());
92 Объявляет — constexpr uint32 GroupId = 0;
93 Объявляет — const FRigidTransform3 OldTransform(Softs::FSolverVec3(1.), NormalizedRotation);
94 Объявляет — const FRigidTransform3 NewTransform(Softs::FSolverVec3(10.), NormalizedRotation);
95 Объявляет — TVec3<FReal> ReferenceVelocity(0.);
96 Объявляет — TVec3<FReal> ReferenceAngularVelocity(0.);
97 Объявляет — const TVec3<FRealSingle> LinearVelocity(10.f);
98 Объявляет — const TVec3<FRealSingle> MaxLinearVelocity(TNumericLimits<FRealSingle>::Max());
99 Объявляет — const TVec3<FRealSingle> MaxLinearAcceleration(TNumericLimits<FRealSingle>::Max());
100 Объявляет — const FRealSingle AngularVelocityScale = 1.f;
101 Объявляет — const FRealSingle MaxAngularVelocity = TNumericLimits<FRealSingle>::Max();
102 Объявляет — const FRealSingle MaxAngularAcceleration = TNumericLimits<FRealSingle>::Max();
103 Объявляет — const FRealSingle FicticiousAngularScale = 1.f;
104 Объявляет — constexpr FRealSingle MaxVelocityScale = 1.f;
106 Записывает в bChaos_PreSimulationTransforms_ISPC_Enabled значение true
107 Объявляет — FClothingSimulationSolver ISPCSimulation;
109 Вызывает ISPCSimulation.AddParticles(NumParticles, 0)
110 Вызывает ISPCSimulation.EnableParticles(0, true)
112 Цикл — for (int32 i = 0; i < NumParticles; ++i)
114   Объявляет — Softs::FSolverVec3* XSolver = ISPCSimulation.GetParticleXs(i);
115   Объявляет — Softs::FSolverVec3* VSolver = ISPCSimulation.GetParticleVs(i);
116   Объявляет — Softs::FSolverVec3* CurrentAnimation = ISPCSimulation.GetAnimationPositions(i);
117   Объявляет — Softs::FSolverVec3* OldAnimation = ISPCSimulation.GetOldAnimationPositions(i);
118   Объявляет — Softs::FPAndInvM* InvM = ISPCSimulation.GetParticlePandInvMs(i);
119   Если ((XSolver != nullptr) && (VSolver != nullptr) && (CurrentAnimation != nullptr) && (OldAnimation != nullptr) && (InvM != nullptr))
125     Записывает в *XSolver значение XSolverVec
126     Записывает в *VSolver значение VSolverVec
127     Записывает в *CurrentAnimation значение CurrentAnimationVec
128     Записывает в *OldAnimation значение OldAnimationVec
129     Записывает в InvM->P значение FPInvMData.P
130     Записывает в InvM->InvM значение FPInvMData.InvM
134 Вызывает ISPCSimulation.ResetStartPose(0, NumParticles)
136 Вызывает ISPCSimulation.SetReferenceVelocityScale( GroupId, OldTransform, NewTransform, ReferenceVelocity, ReferenceAngularVelocity, EChaosSoftsSimulationSpace::ReferenceBoneSpace, LinearVelocity, MaxLinearVelocity, MaxLinearAcceleration, AngularVelocityScale, MaxAngularVelocity, MaxAngularAcceleration, FicticiousAngularScale, MaxVelocityScale, FClothingSimulationSolver::EFictitiousForcesModel::None)
153 Вызывает ISPCSimulation.Update(.5)
156 Записывает в bChaos_PreSimulationTransforms_ISPC_Enabled значение false
157 Объявляет — FClothingSimulationSolver CPPSimulation;
159 Вызывает CPPSimulation.AddParticles(NumParticles, 0)
160 Вызывает CPPSimulation.EnableParticles(0, true)
162 Цикл — for (int32 i = 0; i < NumParticles; ++i)
164   Объявляет — Softs::FSolverVec3* XSolver = CPPSimulation.GetParticleXs(i);
165   Объявляет — Softs::FSolverVec3* VSolver = CPPSimulation.GetParticleVs(i);
166   Объявляет — Softs::FSolverVec3* CurrentAnimation = CPPSimulation.GetAnimationPositions(i);
167   Объявляет — Softs::FSolverVec3* OldAnimation = CPPSimulation.GetOldAnimationPositions(i);
168   Объявляет — Softs::FPAndInvM* InvM = CPPSimulation.GetParticlePandInvMs(i);
169   Если ((XSolver != nullptr) && (VSolver != nullptr) && (CurrentAnimation != nullptr) && (OldAnimation != nullptr) && (InvM != nullptr))
175     Записывает в *XSolver значение XSolverVec
176     Записывает в *VSolver значение VSolverVec
177     Записывает в *CurrentAnimation значение CurrentAnimationVec
178     Записывает в *OldAnimation значение OldAnimationVec
179     Записывает в InvM->P значение FPInvMData.P
180     Записывает в InvM->InvM значение FPInvMData.InvM
184 Вызывает CPPSimulation.ResetStartPose(0, NumParticles)
186 Вызывает CPPSimulation.SetReferenceVelocityScale( GroupId, OldTransform, NewTransform, ReferenceVelocity, ReferenceAngularVelocity, EChaosSoftsSimulationSpace::ReferenceBoneSpace, LinearVelocity, MaxLinearVelocity, MaxLinearAcceleration, AngularVelocityScale, MaxAngularVelocity, MaxAngularAcceleration, FicticiousAngularScale, MaxVelocityScale, FClothingSimulationSolver::EFictitiousForcesModel::None)
203 Вызывает CPPSimulation.Update(.5)
206 Записывает в bChaos_PreSimulationTransforms_ISPC_Enabled значение InitialState
208 Цикл — for (int32 i = 0; i < NumParticles; ++i)
211   Объявляет — Softs::FSolverVec3& ISPCXSolver = *ISPCSimulation.GetParticleXs(i);
212   Объявляет — Softs::FSolverVec3& CPPXSolver = *CPPSimulation.GetParticleXs(i);
213   Объявляет — const FString Message(FString::Format(TEXT("X Solver {0}: ISPC {1}, CPP {2}"), { i, ISPCXSolver.ToString(), CPPXSolver.ToString() }));
214   Вызывает TestTrue(*Message, ISPCXSolver.Equals(CPPXSolver))
218   Объявляет — Softs::FSolverVec3& ISPCVSolver = *ISPCSimulation.GetParticleVs(i);
219   Объявляет — Softs::FSolverVec3& CPPVSolver = *CPPSimulation.GetParticleVs(i);
220   Объявляет — const FString Message(FString::Format(TEXT("V Solver {0}: ISPC {1}, CPP {2}"), { i, ISPCVSolver.ToString(), CPPVSolver.ToString() }));
221   Вызывает TestTrue(*Message, ISPCVSolver.Equals(CPPVSolver))
225   Объявляет — Softs::FPAndInvM& ISPCInvM = *ISPCSimulation.GetParticlePandInvMs(i);
226   Объявляет — Softs::FPAndInvM& CPPInvM = *CPPSimulation.GetParticlePandInvMs(i);
228   Объявляет — const FString PMessage(FString::Format(TEXT("P Vec {0}: ISPC {1}, CPP {2}"), { i, ISPCInvM.P.ToString(), CPPInvM.P.ToString() }));
229   Объявляет — const FString InvMMessage(FString::Format(TEXT("InvM {0}: ISPC {1}, CPP {2}"), { i, ISPCInvM.InvM, CPPInvM.InvM }));
230   Вызывает TestTrue(*PMessage, ISPCInvM.P.Equals(CPPInvM.P))
231   Вызывает TestEqual(*InvMMessage, ISPCInvM.InvM, CPPInvM.InvM)
235 Возвращает true
```

<a id="sym-112288"></a>

## Chaos::FSkeletalMeshCacheAdapter::SupportsComponentClass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 17 · function

```
FComponentCacheAdapter::SupportType Chaos::FSkeletalMeshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 17–30

```
19 Объявляет — const UClass* Desired = GetDesiredClass();
20 Если (InComponentClass == Desired)
22   Возвращает FComponentCacheAdapter::SupportType::Direct
24 Иначе
24   Если (InComponentClass->IsChildOf(Desired))
26     Возвращает FComponentCacheAdapter::SupportType::Derived
29 Возвращает FComponentCacheAdapter::SupportType::None
```

<a id="sym-112289"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetDesiredClass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 32 · function

```
UClass * Chaos::FSkeletalMeshCacheAdapter::GetDesiredClass() const
```

Возвращает результат USkeletalMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает USkeletalMeshComponent::StaticClass()
```

<a id="sym-112290"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetPriority

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 37 · function

```
uint8 Chaos::FSkeletalMeshCacheAdapter::GetPriority() const
```

AST · строки 37–40

```
39 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-112291"></a>

## Chaos::FSkeletalMeshCacheAdapter::Record_PostSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 42 · function

```
void Chaos::FSkeletalMeshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComponent,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

AST · строки 42–48

```
44 Если ( const FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
46   Вызывает FClothingCacheSchema::RecordPostSolve(*ClothSolver, OutFrame, InTime)
```

<a id="sym-112292"></a>

## Chaos::FSkeletalMeshCacheAdapter::Playback_PreSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 50 · function

```
void Chaos::FSkeletalMeshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 50–57

```
52 Вызывает check(InCache)
53 Если (FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
55   Вызывает FClothingCacheSchema::PlaybackPreSolve(*InCache, InTime, TickRecord, *ClothSolver)
```

<a id="sym-112293"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetGuid

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 59 · function

```
FGuid Chaos::FSkeletalMeshCacheAdapter::GetGuid() const
```

AST · строки 59–64

```
61 Объявляет — FGuid NewGuid;
62 Вызывает checkSlow(FGuid::Parse(TEXT("4328BED8C52D4E07BE0CA2433940AF6D"), NewGuid))
63 Возвращает NewGuid
```

<a id="sym-112294"></a>

## Chaos::FSkeletalMeshCacheAdapter::ValidForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 66 · function

```
bool Chaos::FSkeletalMeshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 66–71

```
69 Объявляет — const USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent);
70 Возвращает MeshComp && MeshComp->GetSkinnedAsset() && Chaos::FClothingCacheSchema::CacheIsValidForPlayback(InCache)
```

<a id="sym-112295"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetClothSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 73 · function

```
FClothingSimulationSolver * Chaos::FSkeletalMeshCacheAdapter::GetClothSolver(UPrimitiveComponent * InComponent) const
```

AST с фрагментами · строки 73–103

```
75 Если (InComponent)
77   Если ( USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent) )
79     Если (MeshComp->GetClothingSimulationInstances().Num() > 1)
81       Объявляет — static bool bErroredOnce = false;
82       Вызывает UE_CLOGF(!bErroredOnce, LogChaosCloth, Error, "SkeletalMeshComponent [%ls] has more than one clothing simulation running, but cloth caching can only deal with a single one.", *MeshComp->GetName())
84       Записывает в bErroredOnce значение true
87     Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : MeshComp->GetClothingSimulationInstances())
89       Если (ClothingSimulationInstance.GetClothingSimulation() && ClothingSimulationInstance.GetClothingSimulationFactory())
92         Если (ClothingSimulationInstance.GetClothingSimulationFactory()->GetClass() == UChaosClothingSimulationFactory::StaticClass())
94           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") return StaticCast<FClothingSimulation*>(ClothingSimulationInstance.GetClothingSimulation())->Solver.Get();
96           Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
102 Возвращает nullptr
```

<a id="sym-112296"></a>

## Chaos::FSkeletalMeshCacheAdapter::BuildEventsSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 105 · function

```
FPhysicsSolverEvents * Chaos::FSkeletalMeshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 105–116

```
107 Если (USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent))
110   Вызывает MeshComp->RecreatePhysicsState()
111   Вызывает MeshComp->RecreateClothingActors()
113   Возвращает GetClothSolver(InComponent)
115 Возвращает nullptr
```

<a id="sym-112297"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetComponentSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 118 · function

```
FPhysicsSolver * Chaos::FSkeletalMeshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–121

```
120 Возвращает nullptr
```

<a id="sym-112298"></a>

## Chaos::FSkeletalMeshCacheAdapter::SetRestState

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 123 · function

```
void Chaos::FSkeletalMeshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,FReal InTime) const
```

AST · строки 123–142

```
125 Если (!InCache || InCache->GetDuration() == 0.0f)
127   Завершает вызов без значения
130 Если (USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent))
132   Вызывает InitializeForRestState(InComponent)
134   Если ( MeshComp->GetClothingSimulationContext())
136     Объявляет — FClothingSimulationCacheData& SimulationContextData = StaticCast<FClothingSimulationContext*>(MeshComp->GetClothingSimulationContext())->CacheData;
139     Вызывает FClothingCacheSchema::LoadCacheData(InCache, InTime, SimulationContextData)
```

<a id="sym-112299"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForRestState

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 144 · function

```
void Chaos::FSkeletalMeshCacheAdapter::InitializeForRestState(UPrimitiveComponent * InComponent) const
```

AST · строки 144–164

```
146 Если (USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent))
148   Ветка препроцессора — #if WITH_EDITOR
149     Если (!MeshComp->GetUpdateClothInEditor() || !MeshComp->GetUpdateAnimationInEditor())
151       Вызывает MeshComp->SetUpdateAnimationInEditor(true)
152       Вызывает MeshComp->SetUpdateClothInEditor(true)
156   Вызывает MeshComp->RecreatePhysicsState()
157   Вызывает MeshComp->RecreateClothingActors()
160 Если ( FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
162   Вызывает ClothSolver->SetEnableSolver(false)
```

<a id="sym-112300"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForRecord

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 166 · function

```
bool Chaos::FSkeletalMeshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 166–173

```
168 Если ( FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
170   Вызывает ClothSolver->SetEnableSolver(true)
172 Возвращает true
```

<a id="sym-112301"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 175 · function

```
bool Chaos::FSkeletalMeshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

AST · строки 175–184

```
177 Вызывает EnsureIsInGameThreadContext()
179 Если ( FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
181   Вызывает ClothSolver->SetEnableSolver(false)
183 Возвращает true
```

<a id="sym-112302"></a>

## Chaos::FSkeletalMeshCacheAdapter::WaitForSolverTasks

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.cpp, строка 186 · function

```
void Chaos::FSkeletalMeshCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

AST · строки 186–194

```
188 Вызывает EnsureIsInGameThreadContext()
190 Если (USkeletalMeshComponent* MeshComp = CastChecked<USkeletalMeshComponent>(InComponent))
192   Вызывает MeshComp->WaitForExistingParallelClothSimulation_GameThread()
```

<a id="sym-112303"></a>

## Chaos::FSkeletalMeshCacheAdapter::~FSkeletalMeshCacheAdapter

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 18 · prototype

```
Chaos::FSkeletalMeshCacheAdapter::~FSkeletalMeshCacheAdapter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112304"></a>

## Chaos::FSkeletalMeshCacheAdapter::SupportsComponentClass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 21 · prototype

```
SupportType Chaos::FSkeletalMeshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112288)

Комментарий исходника

```
~Begin FComponentCacheAdapter interface
```

<a id="sym-112305"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetDesiredClass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 22 · prototype

```
UClass * Chaos::FSkeletalMeshCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112289)

<a id="sym-112306"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetPriority

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 23 · prototype

```
uint8 Chaos::FSkeletalMeshCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112290)

<a id="sym-112307"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetGuid

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 24 · prototype

```
FGuid Chaos::FSkeletalMeshCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112293)

<a id="sym-112308"></a>

## Chaos::FSkeletalMeshCacheAdapter::ValidForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 25 · prototype

```
bool Chaos::FSkeletalMeshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112294)

<a id="sym-112309"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetComponentSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 26 · prototype

```
Chaos::FPhysicsSolver * Chaos::FSkeletalMeshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112297)

<a id="sym-112310"></a>

## Chaos::FSkeletalMeshCacheAdapter::BuildEventsSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 27 · prototype

```
Chaos::FPhysicsSolverEvents * Chaos::FSkeletalMeshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112296)

<a id="sym-112311"></a>

## Chaos::FSkeletalMeshCacheAdapter::SetRestState

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 28 · prototype

```
void Chaos::FSkeletalMeshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-112312"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForRecord

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 29 · prototype

```
bool Chaos::FSkeletalMeshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0113.md#sym-112300)

<a id="sym-112313"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 30 · prototype

```
bool Chaos::FSkeletalMeshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

[Разбор связанной реализации](symbols-0113.md#sym-112301)

<a id="sym-112314"></a>

## Chaos::FSkeletalMeshCacheAdapter::Record_PostSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 31 · prototype

```
void Chaos::FSkeletalMeshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112291)

<a id="sym-112315"></a>

## Chaos::FSkeletalMeshCacheAdapter::Playback_PreSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 32 · prototype

```
void Chaos::FSkeletalMeshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112292)

<a id="sym-112316"></a>

## Chaos::FSkeletalMeshCacheAdapter::WaitForSolverTasks

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 37 · prototype

```
void Chaos::FSkeletalMeshCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112302)

<a id="sym-112317"></a>

## Chaos::FSkeletalMeshCacheAdapter::GetClothSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 46 · prototype

```
Chaos::FClothingSimulationSolver * Chaos::FSkeletalMeshCacheAdapter::GetClothSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112295)

Комментарий исходника

```
Return the adapter component cloth solver
@param InComponent skelmesh component from which the cloth solver will be extracted
@return Cloth solver used by the skelmesh component
```

<a id="sym-112318"></a>

## Chaos::FSkeletalMeshCacheAdapter::InitializeForRestState

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/SkeletalMeshComponentCacheAdapter.h, строка 51 · prototype

```
void Chaos::FSkeletalMeshCacheAdapter::InitializeForRestState(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112299)

Комментарий исходника

```
Initialize the skelmesh adapter when changing the rest state 
@param InComponent skelmesh component from which the cloth solver will be extracted
```

<a id="sym-112319"></a>

## Chaos::FClothComplexColliders::FClothComplexColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 21 · prototype

```
Chaos::FClothComplexColliders::FClothComplexColliders(Softs::FEvolution * InEvolution,int32 InCollisionRangeId)
```

[Разбор связанной реализации](symbols-0112.md#sym-111542)

<a id="sym-112320"></a>

## Chaos::FClothComplexColliders::~FClothComplexColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 25 · prototype

```
Chaos::FClothComplexColliders::~FClothComplexColliders()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112321"></a>

## Chaos::FClothComplexColliders::GetCollisionRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 27 · function

```
int32 Chaos::FClothComplexColliders::GetCollisionRangeId() const
```

AST · строки 27–27

```
27 Возвращает CollisionRangeId
```

<a id="sym-112322"></a>

## Chaos::FClothComplexColliders::SwapBuffersForFrameFlip

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 30 · prototype

```
void Chaos::FClothComplexColliders::SwapBuffersForFrameFlip()
```

[Разбор связанной реализации](symbols-0112.md#sym-111550)

Комментарий исходника

```
--- Solver interface ----
```

<a id="sym-112323"></a>

## Chaos::FClothComplexColliders::KinematicUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 31 · prototype

```
void Chaos::FClothComplexColliders::KinematicUpdate(const Softs::FSolverCollisionParticlesRange & Particles,const Softs::FSolverReal Dt,const Softs::FSolverReal Alpha)
```

[Разбор связанной реализации](symbols-0112.md#sym-111551)

<a id="sym-112324"></a>

## Chaos::FClothComplexColliders::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 32 · prototype

```
void Chaos::FClothComplexColliders::ApplyPreSimulationTransforms(const Softs::FSolverRigidTransform3 & PreSimulationTransform,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const TConstArrayView<Softs::FSolverRigidTransform3> & OldParticleTransforms,const TConstArrayView<Softs::FSolverRigidTransform3> & ParticleTransforms,const Softs::FSolverReal Dt)
```

[Разбор связанной реализации](symbols-0112.md#sym-111552)

<a id="sym-112325"></a>

## Chaos::FClothComplexColliders::SetSkipSkinnedTriangleMeshKinematicUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 34 · function

```
void Chaos::FClothComplexColliders::SetSkipSkinnedTriangleMeshKinematicUpdate(bool bSkip)
```

Выполняет присваивание bSkipSkinnedTriangleMeshKinematicUpdate из bSkip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в bSkipSkinnedTriangleMeshKinematicUpdate значение bSkip
```

<a id="sym-112326"></a>

## Chaos::FClothComplexColliders::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 42 · prototype

```
void Chaos::FClothComplexColliders::Reset()
```

[Разбор связанной реализации](symbols-0112.md#sym-111543)

Комментарий исходника

```
---- Collider interface ----
Warning: changing subbone indices can cause any extracted FPBDComplexColliderBoneData to go stale. You must re-extract after calling these methods.
```

<a id="sym-112327"></a>

## Chaos::FClothComplexColliders::AddSubBoneIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 43 · prototype

```
void Chaos::FClothComplexColliders::AddSubBoneIndices(const TArray<int32> & SubBoneIndices)
```

[Разбор связанной реализации](symbols-0112.md#sym-111544)

<a id="sym-112328"></a>

## Chaos::FClothComplexColliders::AddSkinnedLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 45 · prototype

```
void Chaos::FClothComplexColliders::AddSkinnedLevelSet(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & SkinnedLevelSet)
```

[Разбор связанной реализации](symbols-0112.md#sym-111545)

<a id="sym-112329"></a>

## Chaos::FClothComplexColliders::AddMLLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 46 · prototype

```
void Chaos::FClothComplexColliders::AddMLLevelSet(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & MLLevelSet)
```

[Разбор связанной реализации](symbols-0112.md#sym-111546)

<a id="sym-112330"></a>

## Chaos::FClothComplexColliders::AddSkinnedTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 47 · prototype

```
void Chaos::FClothComplexColliders::AddSkinnedTriangleMesh(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & SkinnedTriangleMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111547)

<a id="sym-112331"></a>

## Chaos::FClothComplexColliders::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 48 · prototype

```
void Chaos::FClothComplexColliders::Update(const Softs::FSolverTransform3 & ComponentToLocalSpace,const TArray<FTransform> & BoneTransforms,const TConstArrayView<Softs::FSolverRigidTransform3> & CollisionRangeTransforms)
```

[Разбор связанной реализации](symbols-0112.md#sym-111548)

<a id="sym-112332"></a>

## Chaos::FClothComplexColliders::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 49 · prototype

```
void Chaos::FClothComplexColliders::ResetStartPose()
```

[Разбор связанной реализации](symbols-0112.md#sym-111549)

<a id="sym-112333"></a>

## Chaos::FClothComplexColliders::SetMinLODSize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 51 · function

```
void Chaos::FClothComplexColliders::SetMinLODSize(const Softs::FSolverReal InMinLODSize)
```

Выполняет присваивание MinLODSize из InMinLODSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в MinLODSize значение InMinLODSize
```

<a id="sym-112334"></a>

## Chaos::FClothComplexColliders::ExtractComplexColliderBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 58 · prototype

```
void Chaos::FClothComplexColliders::ExtractComplexColliderBoneData(TMap<Softs::FParticleRangeIndex,Softs::FPBDComplexColliderBoneData> & Data) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111553)

Комментарий исходника

```
-- Constraints interface ----
```

<a id="sym-112335"></a>

## Chaos::FClothComplexColliders::GetNumSkinnedTriangleMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 59 · function

```
int32 Chaos::FClothComplexColliders::GetNumSkinnedTriangleMeshes() const
```

Возвращает результат SkinnedTriangleMeshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает SkinnedTriangleMeshes.Num()
```

<a id="sym-112336"></a>

## Chaos::FClothComplexColliders::GetSkinnedTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 63 · function

```
const FImplicitObjectPtr & Chaos::FClothComplexColliders::GetSkinnedTriangleMesh(int32 Index) const
```

Границы Ctags · строки 63–66

```
65 Возвращает SkinnedTriangleMeshes[Index].SkinnedTriangleMesh
```

<a id="sym-112337"></a>

## Chaos::FClothComplexColliders::GetSkinnedTriangleMeshIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 67 · function

```
int32 Chaos::FClothComplexColliders::GetSkinnedTriangleMeshIndex(int32 Index) const
```

AST · строки 67–70

```
69 Возвращает SkinnedTriangleMeshes[Index].Index
```

<a id="sym-112338"></a>

## Chaos::FClothComplexColliders::GetSkinnedTriangleMeshVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 71 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothComplexColliders::GetSkinnedTriangleMeshVelocities(int32 Index) const
```

Границы Ctags · строки 71–74

```
73 Возвращает SkinnedTriangleMeshes[Index].SkinnedPositions.SolverSpaceVelocities
```

<a id="sym-112339"></a>

## Chaos::FClothComplexColliders::FCollisionSubBones::FCollisionSubBones

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 83 · function

```
Chaos::FClothComplexColliders::FCollisionSubBones::FCollisionSubBones()
```

AST · строки 83–93

```
85 Вызывает TArrayCollection::AddArray(&BoneIndices)
86 Вызывает TArrayCollection::AddArray(&BaseTransforms)
87 Вызывает TArrayCollection::AddArray(&OldTransforms)
88 Вызывает TArrayCollection::AddArray(&Transforms)
89 Вызывает TArrayCollection::AddArray(&X)
90 Вызывает TArrayCollection::AddArray(&V)
91 Вызывает TArrayCollection::AddArray(&R)
92 Вызывает TArrayCollection::AddArray(&W)
```

<a id="sym-112340"></a>

## Chaos::FClothComplexColliders::FCollisionSubBones::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 95 · function

```
void Chaos::FClothComplexColliders::FCollisionSubBones::Reset()
```

Передаёт управление ResizeHelper с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает ResizeHelper(0)
```

<a id="sym-112341"></a>

## Chaos::FClothComplexColliders::FCollisionSubBones::AddSubBones

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 100 · function

```
void Chaos::FClothComplexColliders::FCollisionSubBones::AddSubBones(int32 Num)
```

AST · строки 100–104

```
102 Вызывает check(Num >= 0)
103 Вызывает ResizeHelper(Size() + Num)
```

<a id="sym-112342"></a>

## Chaos::FClothComplexColliders::FSkinnedTriangleMeshData::FSkinnedPositions::FSkinnedPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 140 · function

```
Chaos::FClothComplexColliders::FSkinnedTriangleMeshData::FSkinnedPositions::FSkinnedPositions()
```

AST · строки 140–145

```
142 Вызывает TArrayCollection::AddArray(&OldPositions)
143 Вызывает TArrayCollection::AddArray(&Positions)
144 Вызывает TArrayCollection::AddArray(&SolverSpaceVelocities)
```

<a id="sym-112343"></a>

## Chaos::FClothComplexColliders::FSkinnedTriangleMeshData::FSkinnedPositions::SetNum

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothComplexColliders.h, строка 147 · function

```
void Chaos::FClothComplexColliders::FSkinnedTriangleMeshData::FSkinnedPositions::SetNum(int32 Num)
```

Передаёт управление ResizeHelper с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает ResizeHelper(Num)
```

<a id="sym-112344"></a>

## UChaosClothConfig::UChaosClothConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 60 · prototype

```
UChaosClothConfig::UChaosClothConfig()
```

[Разбор связанной реализации](symbols-0112.md#sym-111554)

<a id="sym-112345"></a>

## UChaosClothConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 64 · prototype

```
void UChaosClothConfig::MigrateFrom(const FClothConfig_Legacy &)
```

[Разбор связанной реализации](symbols-0112.md#sym-111556)

Комментарий исходника

```
Migrate from the legacy FClothConfig structure.
```

<a id="sym-112346"></a>

## UChaosClothConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 67 · prototype

```
void UChaosClothConfig::MigrateFrom(const UClothSharedConfigCommon * ClothSharedConfig)
```

[Разбор связанной реализации](symbols-0112.md#sym-111557)

Комментарий исходника

```
Migrate from shared config.
```

<a id="sym-112347"></a>

## UChaosClothConfig::Serialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 70 · prototype

```
void UChaosClothConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0112.md#sym-111558)

Комментарий исходника

```
Serialize override used to set the current custom version.
```

<a id="sym-112348"></a>

## UChaosClothConfig::PostLoad

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 73 · prototype

```
void UChaosClothConfig::PostLoad()
```

[Разбор связанной реализации](symbols-0112.md#sym-111559)

Комментарий исходника

```
PostLoad override used to deal with updates/changes in properties.
```

<a id="sym-112349"></a>

## UChaosClothConfig::NeedsSelfCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 75 · function

```
bool UChaosClothConfig::NeedsSelfCollisionData() const
```

AST · строки 75–75

```
75 Возвращает bUseSelfCollisionSpheres && SelfCollisionSphereRadius * SelfCollisionSphereRadiusCullMultiplier > 0.f
```

<a id="sym-112350"></a>

## UChaosClothConfig::NeedsInverseMasses

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 78 · function

```
bool UChaosClothConfig::NeedsInverseMasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-112351"></a>

## UChaosClothConfig::NeedsTethers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 81 · function

```
bool UChaosClothConfig::NeedsTethers() const
```

AST · строки 81–81

```
81 Возвращает TetherStiffness.Low > 0.f || TetherStiffness.High > 0.f
```

<a id="sym-112352"></a>

## UChaosClothConfig::GetSelfCollisionRadius

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 84 · function

```
float UChaosClothConfig::GetSelfCollisionRadius() const
```

AST · строки 84–84

```
84 Возвращает SelfCollisionSphereRadius * SelfCollisionSphereRadiusCullMultiplier
```

<a id="sym-112353"></a>

## UChaosClothConfig::TethersUseGeodesicDistance

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 87 · function

```
bool UChaosClothConfig::TethersUseGeodesicDistance() const
```

AST · строки 87–87

```
87 Возвращает bUseGeodesicDistance
```

<a id="sym-112354"></a>

## UChaosClothConfig::GetMassValue

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 90 · prototype

```
float UChaosClothConfig::GetMassValue() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111560)

Комментарий исходника

```
Return the mass value, from whichever mass mode (Density, UniformMass, or TotalMass) is selected.
```

<a id="sym-112355"></a>

## UChaosClothSharedSimConfig::UChaosClothSharedSimConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 550 · prototype

```
UChaosClothSharedSimConfig::UChaosClothSharedSimConfig()
```

[Разбор связанной реализации](symbols-0112.md#sym-111561)

<a id="sym-112356"></a>

## UChaosClothSharedSimConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 554 · prototype

```
void UChaosClothSharedSimConfig::MigrateFrom(const FClothConfig_Legacy & ClothConfig)
```

[Разбор связанной реализации](symbols-0112.md#sym-111563)

Комментарий исходника

```
Migrate from the legacy FClothConfig structure.
```

<a id="sym-112357"></a>

## UChaosClothSharedSimConfig::Serialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 557 · prototype

```
void UChaosClothSharedSimConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0112.md#sym-111564)

Комментарий исходника

```
Serialize override used to set the current custom version.
```

<a id="sym-112358"></a>

## UChaosClothSharedSimConfig::PostLoad

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 560 · prototype

```
void UChaosClothSharedSimConfig::PostLoad()
```

[Разбор связанной реализации](symbols-0112.md#sym-111565)

Комментарий исходника

```
PostLoad override used to deal with updates/changes in properties.
```

<a id="sym-112359"></a>

## UChaosClothSharedSimConfig::PostEditChangeChainProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConfig.h, строка 564 · prototype

```
void UChaosClothSharedSimConfig::PostEditChangeChainProperty(FPropertyChangedChainEvent & ChainEvent)
```

[Разбор связанной реализации](symbols-0112.md#sym-111566)

Комментарий исходника

```
Called after changes in any of the asset properties.
```

<a id="sym-112360"></a>

## Chaos::FClothConstraints::FClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 30 · prototype

```
Chaos::FClothConstraints::FClothConstraints()
```

[Разбор связанной реализации](symbols-0112.md#sym-111596)

<a id="sym-112361"></a>

## Chaos::FClothConstraints::~FClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 31 · prototype

```
Chaos::FClothConstraints::~FClothConstraints()
```

[Разбор связанной реализации](symbols-0112.md#sym-111597)

<a id="sym-112362"></a>

## Chaos::FClothConstraints::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 35 · prototype

```
void Chaos::FClothConstraints::Initialize(Softs::FEvolution * InEvolution,FPerSolverFieldSystem * InPerSolverField,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationPositions,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationNormals,const TArray<Softs::FSolverVec3> & InAnimationVelocities,const TArray<Softs::FSolverVec3> & InNormals,const TArray<Softs::FSolverRigidTransform3> & InLastSubframeCollisionTransformsCCD,TArray<bool> & InCollisionParticleCollided,TArray<Softs::FSolverVec3> & InCollisionContacts,TArray<Softs::FSolverVec3> & InCollisionNormals,TArray<Softs::FSolverReal> & InCollisionPhis,int32 InParticleRangeId)
```

[Разбор связанной реализации](symbols-0112.md#sym-111598)

Комментарий исходника

```
---- Solver interface ----
Force-based solver
```

<a id="sym-112363"></a>

## Chaos::FClothConstraints::UpdateFromSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 50 · prototype

```
void Chaos::FClothConstraints::UpdateFromSolver(const Softs::FSolverVec3 & SolverGravity,bool bPerClothGravityOverrideEnabled,const Softs::FSolverVec3 & FictitiousAngularVelocity,const Softs::FSolverVec3 & ReferenceSpaceLocation,const Softs::FSolverVec3 & SolverWindVelocity,const Softs::FSolverReal LegacyWindAdaptation)
```

Комментарий исходника

```
Force-based solver
```

<a id="sym-112364"></a>

## Chaos::FClothConstraints::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 55 · prototype

```
void Chaos::FClothConstraints::Initialize(Softs::FPBDEvolution * InEvolution,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationPositions,const TArray<Softs::FSolverVec3> &,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationNormals,const TArray<Softs::FSolverVec3> & InAnimationVelocities,int32 InParticleOffset,int32 InNumParticles)
```

[Разбор связанной реализации](symbols-0112.md#sym-111599)

Комментарий исходника

```
PBD solver
```

<a id="sym-112365"></a>

## Chaos::FClothConstraints::SetSkipSelfCollisionInit

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 64 · function

```
void Chaos::FClothConstraints::SetSkipSelfCollisionInit(bool bValue)
```

Выполняет присваивание bSkipSelfCollisionInit из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в bSkipSelfCollisionInit значение bValue
```

<a id="sym-112366"></a>

## Chaos::FClothConstraints::OnCollisionRangeRemoved

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 66 · prototype

```
void Chaos::FClothConstraints::OnCollisionRangeRemoved(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0112.md#sym-111601)

<a id="sym-112367"></a>

## Chaos::FClothConstraints::AddRules

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 70 · prototype

```
void Chaos::FClothConstraints::AddRules(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & Tethers,Softs::FSolverReal MeshScale,bool bEnabled,const TArray<const FClothComplexColliders * > & ComplexColliders=TArray<const FClothComplexColliders * > (),const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection=TSharedPtr<const FManagedArrayCollection> (),const TMap<FName,FClothingAccessoryMeshData> * AccessoryMeshes=nullptr)
```

[Разбор связанной реализации](symbols-0112.md#sym-111602)

Комментарий исходника

```
---- Cloth interface ----
```

<a id="sym-112368"></a>

## Chaos::FClothConstraints::AddRules

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 86 · function

```
void Chaos::FClothConstraints::AddRules(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & Tethers,Softs::FSolverReal MeshScale,bool bEnabled,const FTriangleMesh * MultiResCoarseLODMesh=nullptr,const int32 MultiResCoarseLODParticleRangeId=INDEX_NONE,const TSharedPtr<Softs::FMultiResConstraints> & FineLODMultiResConstraint=TSharedPtr<Softs::FMultiResConstraints> (nullptr),const TArray<const FClothComplexColliders * > & ComplexColliders=TArray<const FClothComplexColliders * > (),const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection=TSharedPtr<const FManagedArrayCollection> (),const TMap<FName,FClothingAccessoryMeshData> * AccessoryMeshes=nullptr)
```

Передаёт управление AddRules с аргументами ConfigProperties, TriangleMesh, PatternData, WeightMaps, VertexSets, FaceSets, FaceIntMaps, Tethers, MeshScale, bEnabled, ComplexColliders, ManagedArrayCollection, AccessoryMeshes. Сам вызов записан как отдельная инструкция.

AST · строки 86–105

```
104 Вызывает AddRules(ConfigProperties, TriangleMesh, PatternData, WeightMaps, VertexSets, FaceSets, FaceIntMaps, Tethers, MeshScale, bEnabled, ComplexColliders, ManagedArrayCollection, AccessoryMeshes)
```

<a id="sym-112369"></a>

## Chaos::FClothConstraints::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 107 · prototype

```
void Chaos::FClothConstraints::Update(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,Softs::FSolverReal MeshScale,Softs::FSolverReal MaxDistancesScale=(Softs::FSolverReal)1.,const FRotation3 & LocalSpaceRotation=FRotation3::Identity,const FRotation3 & ReferenceSpaceRotation=FRotation3::Identity,const FReal LocalSpaceScale=(Softs::FSolverReal)1.,const FSolverVec3 LocalSpaceLocation=FSolverVec3::ZeroVector)
```

[Разбор связанной реализации](symbols-0112.md#sym-111663)

<a id="sym-112370"></a>

## Chaos::FClothConstraints::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 122 · prototype

```
void Chaos::FClothConstraints::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-0112.md#sym-111600)

Комментарий исходника

```
NOTE: this only does something if using the PBDSolver. Force-based solver constraints are activated automatically
when activating a particle range.
```

<a id="sym-112371"></a>

## Chaos::FClothConstraints::ResetRestLengths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 124 · prototype

```
void Chaos::FClothConstraints::ResetRestLengths(const TConstArrayView<Softs::FSolverVec3> & NewRestLengthPositions,const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-0112.md#sym-111664)

<a id="sym-112372"></a>

## Chaos::FClothConstraints::GetEdgeSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 131 · function

```
const TSharedPtr<Softs::FPBDEdgeSpringConstraints> & Chaos::FClothConstraints::GetEdgeSpringConstraints() const
```

Границы Ctags · строки 131–131

```
131 Возвращает EdgeConstraints
```

<a id="sym-112373"></a>

## Chaos::FClothConstraints::GetXEdgeSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 132 · function

```
const TSharedPtr<Softs::FXPBDEdgeSpringConstraints> & Chaos::FClothConstraints::GetXEdgeSpringConstraints() const
```

Границы Ctags · строки 132–132

```
132 Возвращает XEdgeConstraints
```

<a id="sym-112374"></a>

## Chaos::FClothConstraints::GetXStretchBiasConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 133 · function

```
const TSharedPtr<Softs::FXPBDStretchBiasElementConstraints> & Chaos::FClothConstraints::GetXStretchBiasConstraints() const
```

Границы Ctags · строки 133–133

```
133 Возвращает XStretchBiasConstraints
```

<a id="sym-112375"></a>

## Chaos::FClothConstraints::GetXAnisoSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 134 · function

```
const TSharedPtr<Softs::FXPBDAnisotropicSpringConstraints> & Chaos::FClothConstraints::GetXAnisoSpringConstraints() const
```

Границы Ctags · строки 134–134

```
134 Возвращает XAnisoSpringConstraints
```

<a id="sym-112376"></a>

## Chaos::FClothConstraints::GetBendingSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 135 · function

```
const TSharedPtr<Softs::FPBDBendingSpringConstraints> & Chaos::FClothConstraints::GetBendingSpringConstraints() const
```

Границы Ctags · строки 135–135

```
135 Возвращает BendingConstraints
```

<a id="sym-112377"></a>

## Chaos::FClothConstraints::GetXBendingSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 136 · function

```
const TSharedPtr<Softs::FXPBDBendingSpringConstraints> & Chaos::FClothConstraints::GetXBendingSpringConstraints() const
```

Границы Ctags · строки 136–136

```
136 Возвращает XBendingConstraints
```

<a id="sym-112378"></a>

## Chaos::FClothConstraints::GetBendingElementConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 137 · function

```
const TSharedPtr<Softs::FPBDBendingConstraints> & Chaos::FClothConstraints::GetBendingElementConstraints() const
```

Границы Ctags · строки 137–137

```
137 Возвращает BendingElementConstraints
```

<a id="sym-112379"></a>

## Chaos::FClothConstraints::GetXBendingElementConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 138 · function

```
const TSharedPtr<Softs::FXPBDBendingConstraints> & Chaos::FClothConstraints::GetXBendingElementConstraints() const
```

Границы Ctags · строки 138–138

```
138 Возвращает XBendingElementConstraints
```

<a id="sym-112380"></a>

## Chaos::FClothConstraints::GetXAnisoBendingElementConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 139 · function

```
const TSharedPtr<Softs::FXPBDAnisotropicBendingConstraints> & Chaos::FClothConstraints::GetXAnisoBendingElementConstraints() const
```

Границы Ctags · строки 139–139

```
139 Возвращает XAnisoBendingElementConstraints
```

<a id="sym-112381"></a>

## Chaos::FClothConstraints::GetExtremeDeformationConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 140 · function

```
const TSharedPtr<Softs::FPBDExtremeDeformationConstraints> & Chaos::FClothConstraints::GetExtremeDeformationConstraints() const
```

Границы Ctags · строки 140–140

```
140 Возвращает ExtremeDeformationConstraints
```

<a id="sym-112382"></a>

## Chaos::FClothConstraints::GetAreaSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 141 · function

```
const TSharedPtr<Softs::FPBDAreaSpringConstraints> & Chaos::FClothConstraints::GetAreaSpringConstraints() const
```

Границы Ctags · строки 141–141

```
141 Возвращает AreaConstraints
```

<a id="sym-112383"></a>

## Chaos::FClothConstraints::GetXAreaSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 142 · function

```
const TSharedPtr<Softs::FXPBDAreaSpringConstraints> & Chaos::FClothConstraints::GetXAreaSpringConstraints() const
```

Границы Ctags · строки 142–142

```
142 Возвращает XAreaConstraints
```

<a id="sym-112384"></a>

## Chaos::FClothConstraints::GetLongRangeConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 143 · function

```
const TSharedPtr<Softs::FPBDLongRangeConstraints> & Chaos::FClothConstraints::GetLongRangeConstraints() const
```

Границы Ctags · строки 143–143

```
143 Возвращает LongRangeConstraints
```

<a id="sym-112385"></a>

## Chaos::FClothConstraints::GetMaximumDistanceConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 144 · function

```
const TSharedPtr<Softs::FPBDSphericalConstraint> & Chaos::FClothConstraints::GetMaximumDistanceConstraints() const
```

Границы Ctags · строки 144–144

```
144 Возвращает MaximumDistanceConstraints
```

<a id="sym-112386"></a>

## Chaos::FClothConstraints::GetBackstopConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 145 · function

```
const TSharedPtr<Softs::FPBDSphericalBackstopConstraint> & Chaos::FClothConstraints::GetBackstopConstraints() const
```

Границы Ctags · строки 145–145

```
145 Возвращает BackstopConstraints
```

<a id="sym-112387"></a>

## Chaos::FClothConstraints::GetAnimDriveConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 146 · function

```
const TSharedPtr<Softs::FPBDAnimDriveConstraint> & Chaos::FClothConstraints::GetAnimDriveConstraints() const
```

Границы Ctags · строки 146–146

```
146 Возвращает AnimDriveConstraints
```

<a id="sym-112388"></a>

## Chaos::FClothConstraints::GetSelfCollisionConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 147 · function

```
const TSharedPtr<Softs::FPBDCollisionSpringConstraints> & Chaos::FClothConstraints::GetSelfCollisionConstraints() const
```

Границы Ctags · строки 147–147

```
147 Возвращает SelfCollisionConstraints
```

<a id="sym-112389"></a>

## Chaos::FClothConstraints::GetSelfIntersectionConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 148 · function

```
const TSharedPtr<Softs::FPBDTriangleMeshIntersections> & Chaos::FClothConstraints::GetSelfIntersectionConstraints() const
```

Границы Ctags · строки 148–148

```
148 Возвращает SelfIntersectionConstraints
```

<a id="sym-112390"></a>

## Chaos::FClothConstraints::GetSelfCollisionInit

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 149 · function

```
const TSharedPtr<Softs::FPBDTriangleMeshCollisions> & Chaos::FClothConstraints::GetSelfCollisionInit() const
```

Границы Ctags · строки 149–149

```
149 Возвращает SelfCollisionInit
```

<a id="sym-112391"></a>

## Chaos::FClothConstraints::GetSelfCollisionSphereConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 150 · function

```
const TSharedPtr<Softs::FPBDSelfCollisionSphereConstraints> & Chaos::FClothConstraints::GetSelfCollisionSphereConstraints() const
```

Границы Ctags · строки 150–151

```
151 Возвращает SelfCollisionSphereConstraints
```

<a id="sym-112392"></a>

## Chaos::FClothConstraints::GetVelocityAndPressureField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 152 · function

```
const TSharedPtr<Softs::FVelocityAndPressureField> & Chaos::FClothConstraints::GetVelocityAndPressureField() const
```

Границы Ctags · строки 152–152

```
152 Возвращает VelocityAndPressureField
```

<a id="sym-112393"></a>

## Chaos::FClothConstraints::GetBuoyancyField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 154 · function

```
const TSharedPtr<Buoyancy::FBuoyancyField> & Chaos::FClothConstraints::GetBuoyancyField() const
```

Границы Ctags · строки 154–154

```
154 Возвращает VelocityPressureAndBuoyancyField
```

<a id="sym-112394"></a>

## Chaos::FClothConstraints::GetExternalForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 156 · function

```
const TSharedPtr<Softs::FExternalForces> & Chaos::FClothConstraints::GetExternalForces() const
```

Границы Ctags · строки 156–156

```
156 Возвращает ExternalForces
```

<a id="sym-112395"></a>

## Chaos::FClothConstraints::GetCollisionConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 157 · function

```
const TSharedPtr<Softs::FPBDSoftBodyCollisionConstraint> & Chaos::FClothConstraints::GetCollisionConstraint() const
```

Границы Ctags · строки 157–157

```
157 Возвращает CollisionConstraint
```

<a id="sym-112396"></a>

## Chaos::FClothConstraints::GetSkinnedTriangleCollisionsConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 158 · function

```
const TSharedPtr<Softs::FPBDSkinnedTriangleMeshCollisionConstraints> & Chaos::FClothConstraints::GetSkinnedTriangleCollisionsConstraint() const
```

Границы Ctags · строки 158–158

```
158 Возвращает SkinnedTriangleCollisionsConstraint
```

<a id="sym-112397"></a>

## Chaos::FClothConstraints::GetMultiResConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 160 · function

```
const TSharedPtr<Softs::FMultiResConstraints> & Chaos::FClothConstraints::GetMultiResConstraints() const
```

Границы Ctags · строки 160–160

```
160 Объявляет — static TSharedPtr<Softs::FMultiResConstraints> Dummy;
160 Возвращает Dummy
```

<a id="sym-112398"></a>

## Chaos::FClothConstraints::GetClothVertexSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 161 · function

```
const TSharedPtr<Softs::FXPBDVertexConstraints> & Chaos::FClothConstraints::GetClothVertexSpringConstraints() const
```

Границы Ctags · строки 161–161

```
161 Возвращает ClothVertexSpringConstraints
```

<a id="sym-112399"></a>

## Chaos::FClothConstraints::GetClothVertexFaceSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 162 · function

```
const TSharedPtr<Softs::FXPBDVertexFaceConstraints> & Chaos::FClothConstraints::GetClothVertexFaceSpringConstraints() const
```

Границы Ctags · строки 162–162

```
162 Возвращает ClothVertexFaceSpringConstraints
```

<a id="sym-112400"></a>

## Chaos::FClothConstraints::GetClothFaceSpringConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 163 · function

```
const TSharedPtr<Softs::FXPBDFaceConstraints> & Chaos::FClothConstraints::GetClothFaceSpringConstraints() const
```

Границы Ctags · строки 163–163

```
163 Возвращает ClothFaceSpringConstraints
```

<a id="sym-112401"></a>

## Chaos::FClothConstraints::GetRepulsionConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 164 · function

```
const TSharedPtr<Softs::FPBDVertexFaceRepulsionConstraints> & Chaos::FClothConstraints::GetRepulsionConstraints() const
```

Границы Ctags · строки 164–164

```
164 Возвращает RepulsionConstraints
```

<a id="sym-112402"></a>

## Chaos::FClothConstraints::CreateSelfCollisionConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 168 · prototype

```
void Chaos::FClothConstraints::CreateSelfCollisionConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const FTriangleMesh & TriangleMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111603)

<a id="sym-112403"></a>

## Chaos::FClothConstraints::CreateStretchConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 175 · prototype

```
void Chaos::FClothConstraints::CreateStretchConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData,const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection,Softs::FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-0112.md#sym-111604)

<a id="sym-112404"></a>

## Chaos::FClothConstraints::CreateBendingConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 182 · prototype

```
void Chaos::FClothConstraints::CreateBendingConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

[Разбор связанной реализации](symbols-0112.md#sym-111605)

<a id="sym-112405"></a>

## Chaos::FClothConstraints::CreateExtremeDeformationConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 187 · prototype

```
void Chaos::FClothConstraints::CreateExtremeDeformationConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

[Разбор связанной реализации](symbols-0112.md#sym-111606)

<a id="sym-112406"></a>

## Chaos::FClothConstraints::CreateAreaConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 193 · prototype

```
void Chaos::FClothConstraints::CreateAreaConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

[Разбор связанной реализации](symbols-0112.md#sym-111607)

<a id="sym-112407"></a>

## Chaos::FClothConstraints::CreateLongRangeConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 198 · prototype

```
void Chaos::FClothConstraints::CreateLongRangeConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & Tethers,Softs::FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-0112.md#sym-111608)

<a id="sym-112408"></a>

## Chaos::FClothConstraints::CreateMaxDistanceConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 203 · prototype

```
void Chaos::FClothConstraints::CreateMaxDistanceConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,Softs::FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-0112.md#sym-111609)

<a id="sym-112409"></a>

## Chaos::FClothConstraints::CreateBackstopConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 207 · prototype

```
void Chaos::FClothConstraints::CreateBackstopConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,Softs::FSolverReal MeshScale,const TMap<FName,FClothingAccessoryMeshData> * AccessoryMeshes)
```

[Разбор связанной реализации](symbols-0112.md#sym-111610)

<a id="sym-112410"></a>

## Chaos::FClothConstraints::CreateAnimDriveConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 212 · prototype

```
void Chaos::FClothConstraints::CreateAnimDriveConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-0112.md#sym-111611)

<a id="sym-112411"></a>

## Chaos::FClothConstraints::CreateVelocityAndPressureField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 215 · prototype

```
void Chaos::FClothConstraints::CreateVelocityAndPressureField(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111612)

<a id="sym-112412"></a>

## Chaos::FClothConstraints::CreateVelocityPressureAndBuoyancyField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 220 · prototype

```
void Chaos::FClothConstraints::CreateVelocityPressureAndBuoyancyField(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111613)

<a id="sym-112413"></a>

## Chaos::FClothConstraints::CreateExternalForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 226 · prototype

```
void Chaos::FClothConstraints::CreateExternalForces(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-0112.md#sym-111614)

<a id="sym-112414"></a>

## Chaos::FClothConstraints::CreateCollisionConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 230 · prototype

```
void Chaos::FClothConstraints::CreateCollisionConstraint(const Softs::FCollectionPropertyConstFacade & ConfigProperties,Softs::FSolverReal MeshScale,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TArray<const FClothComplexColliders * > & ComplexColliders)
```

[Разбор связанной реализации](symbols-0112.md#sym-111615)

<a id="sym-112415"></a>

## Chaos::FClothConstraints::CreateClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 235 · prototype

```
void Chaos::FClothConstraints::CreateClothClothConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0112.md#sym-111616)

<a id="sym-112416"></a>

## Chaos::FClothConstraints::CreateForceBasedRules

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 239 · prototype

```
void Chaos::FClothConstraints::CreateForceBasedRules()
```

[Разбор связанной реализации](symbols-0112.md#sym-111617)

<a id="sym-112417"></a>

## Chaos::FClothConstraints::CreatePBDRules

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothConstraints.h, строка 240 · prototype

```
void Chaos::FClothConstraints::CreatePBDRules()
```

[Разбор связанной реализации](symbols-0112.md#sym-111627)

<a id="sym-112418"></a>

## Chaos::FClothVisualizationNoGC::FClothVisualizationNoGC

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 26 · prototype

```
Chaos::FClothVisualizationNoGC::FClothVisualizationNoGC(const::Chaos::FClothingSimulationSolver * InSolver=nullptr)
```

[Разбор связанной реализации](symbols-0112.md#sym-111689)

<a id="sym-112419"></a>

## Chaos::FClothVisualizationNoGC::~FClothVisualizationNoGC

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 27 · prototype

```
Chaos::FClothVisualizationNoGC::~FClothVisualizationNoGC()
```

[Разбор связанной реализации](symbols-0112.md#sym-111690)

<a id="sym-112420"></a>

## Chaos::FClothVisualizationNoGC::FDrawContext::FDrawContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 37 · function

```
Chaos::FClothVisualizationNoGC::FDrawContext::FDrawContext(FPrimitiveDrawInterface * InPDI=nullptr)
```

AST · строки 37–40

```
38 Инициализирует — : PDI(InPDI)
39 Пустое тело функции.
```

<a id="sym-112421"></a>

## Chaos::FClothVisualizationNoGC::FDrawTextsContext::FDrawTextsContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 47 · function

```
Chaos::FClothVisualizationNoGC::FDrawTextsContext::FDrawTextsContext(FCanvas * InCanvas=nullptr,const FSceneView * InSceneView=nullptr)
```

AST · строки 47–50

```
48 Инициализирует — : Canvas(InCanvas), SceneView(InSceneView)
49 Пустое тело функции.
```

<a id="sym-112422"></a>

## Chaos::FClothVisualizationNoGC::SetSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 58 · prototype

```
void Chaos::FClothVisualizationNoGC::SetSolver(const::Chaos::FClothingSimulationSolver * InSolver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111691)

Комментарий исходника

```
Editor & runtime functions
```

<a id="sym-112423"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 60 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawParticleIndices(const FDrawTextsContext & Context=FDrawTextsContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111703)

<a id="sym-112424"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 61 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawElementIndices(const FDrawTextsContext & Context=FDrawTextsContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111705)

<a id="sym-112425"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 62 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues(const FDrawTextsContext & Context=FDrawTextsContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111707)

<a id="sym-112426"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 63 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames(const FDrawTextsContext & Context=FDrawTextsContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111709)

<a id="sym-112427"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 65 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshWired(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111733)

<a id="sym-112428"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 66 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAnimMeshWired(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111735)

<a id="sym-112429"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 67 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(const FDrawContext & Context=FDrawContext (),const FReal Length=20.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111745)

<a id="sym-112430"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 68 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAnimVelocities(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111747)

<a id="sym-112431"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 69 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawOpenEdges(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111741)

<a id="sym-112432"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 70 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(const FDrawContext & Context=FDrawContext (),const FReal Length=20.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111750)

<a id="sym-112433"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 71 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawPointVelocities(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111752)

<a id="sym-112434"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 72 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawCollision(const FDrawContext & Context=FDrawContext (),const bool bWireframe=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-112435"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 73 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawBackstops(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111756)

<a id="sym-112436"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 74 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawBackstopDistances(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111759)

<a id="sym-112437"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 75 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistances(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111761)

<a id="sym-112438"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 76 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAnimDrive(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111763)

<a id="sym-112439"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 77 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawEdgeConstraint(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111783)

<a id="sym-112440"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 78 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawBendingConstraint(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111793)

<a id="sym-112441"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 79 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111800)

<a id="sym-112442"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 80 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(const FDrawContext & Context=FDrawContext (),const FReal LengthScale=10.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111804)

<a id="sym-112443"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 81 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(const FDrawContext & Context=FDrawContext (),const FReal LengthScale=0.1) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111806)

<a id="sym-112444"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 82 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(const FDrawContext & Context=FDrawContext (),const FReal LengthScale=1.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111807)

<a id="sym-112445"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 83 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(const FDrawContext & Context=FDrawContext (),const FReal LengthScale=0.1) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111808)

<a id="sym-112446"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 84 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollision(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111809)

<a id="sym-112447"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 85 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawSelfIntersection(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111813)

<a id="sym-112448"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 86 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111815)

<a id="sym-112449"></a>

## Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 87 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111819)

<a id="sym-112450"></a>

## Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 88 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111821)

<a id="sym-112451"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 89 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111823)

<a id="sym-112452"></a>

## Chaos::FClothVisualizationNoGC::DrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 90 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawBounds(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111728)

<a id="sym-112453"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 91 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawGravity(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111729)

<a id="sym-112454"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 92 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111731)

<a id="sym-112455"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 93 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawClothClothConstraints(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111824)

<a id="sym-112456"></a>

## Chaos::FClothVisualizationNoGC::DrawTeleportReset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 94 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawTeleportReset(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111829)

<a id="sym-112457"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 95 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111830)

<a id="sym-112458"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 96 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMesh(const FDrawContext & Context=FDrawContext (),const FName & AccessoryMeshName=NAME_None) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111737)

<a id="sym-112459"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 97 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals(const FDrawContext & Context=FDrawContext (),const FName & AccessoryMeshName=NAME_None,const FReal Length=20.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111739)

<a id="sym-112460"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 100 · function

```
void Chaos::FClothVisualizationNoGC::DrawParticleIndices(FCanvas * Canvas,const FSceneView * SceneView=nullptr) const
```

AST · строки 100–103

```
102 Возвращает DrawParticleIndices(FDrawTextsContext(Canvas,SceneView))
```

<a id="sym-112461"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 105 · function

```
void Chaos::FClothVisualizationNoGC::DrawElementIndices(FCanvas * Canvas,const FSceneView * SceneView=nullptr) const
```

AST · строки 105–108

```
107 Возвращает DrawElementIndices(FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112462"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 110 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues(FCanvas * Canvas,const FSceneView * SceneView=nullptr) const
```

AST · строки 110–113

```
112 Возвращает DrawMaxDistanceValues(FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112463"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 115 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames(FCanvas * Canvas,const FSceneView * SceneView=nullptr) const
```

AST · строки 115–118

```
117 Возвращает DrawLocalSpaceBoneNames(FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112464"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 121 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshWired(FPrimitiveDrawInterface * PDI) const
```

AST · строки 121–124

```
123 Возвращает DrawPhysMeshWired(FDrawContext(PDI))
```

<a id="sym-112465"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 126 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimMeshWired(FPrimitiveDrawInterface * PDI) const
```

AST · строки 126–129

```
128 Возвращает DrawAnimMeshWired(FDrawContext(PDI))
```

<a id="sym-112466"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 131 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(FPrimitiveDrawInterface * PDI,const FReal Length) const
```

AST · строки 131–134

```
133 Возвращает DrawAnimNormals(FDrawContext(PDI), Length)
```

<a id="sym-112467"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 136 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimVelocities(FPrimitiveDrawInterface * PDI) const
```

AST · строки 136–139

```
138 Возвращает DrawAnimVelocities(FDrawContext(PDI))
```

<a id="sym-112468"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 141 · function

```
void Chaos::FClothVisualizationNoGC::DrawOpenEdges(FPrimitiveDrawInterface * PDI) const
```

AST · строки 141–144

```
143 Возвращает DrawOpenEdges(FDrawContext(PDI))
```

<a id="sym-112469"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 146 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(FPrimitiveDrawInterface * PDI,const FReal Length) const
```

AST · строки 146–149

```
148 Возвращает DrawPointNormals(FDrawContext(PDI), Length)
```

<a id="sym-112470"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 151 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointVelocities(FPrimitiveDrawInterface * PDI) const
```

AST · строки 151–154

```
153 Возвращает DrawPointVelocities(FDrawContext(PDI))
```

<a id="sym-112471"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 156 · function

```
void Chaos::FClothVisualizationNoGC::DrawCollision(FPrimitiveDrawInterface * PDI,bool bWireframe) const
```

AST · строки 156–159

```
158 Возвращает DrawCollision(FDrawContext(PDI), bWireframe)
```

<a id="sym-112472"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 161 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstops(FPrimitiveDrawInterface * PDI) const
```

AST · строки 161–164

```
163 Возвращает DrawBackstops(FDrawContext(PDI))
```

<a id="sym-112473"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 166 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstopDistances(FPrimitiveDrawInterface * PDI) const
```

AST · строки 166–169

```
168 Возвращает DrawBackstopDistances(FDrawContext(PDI))
```

<a id="sym-112474"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 171 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistances(FPrimitiveDrawInterface * PDI) const
```

AST · строки 171–174

```
173 Возвращает DrawMaxDistances(FDrawContext(PDI))
```

<a id="sym-112475"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 176 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimDrive(FPrimitiveDrawInterface * PDI) const
```

AST · строки 176–179

```
178 Возвращает DrawAnimDrive(FDrawContext(PDI))
```

<a id="sym-112476"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 181 · function

```
void Chaos::FClothVisualizationNoGC::DrawEdgeConstraint(FPrimitiveDrawInterface * PDI) const
```

AST · строки 181–184

```
183 Возвращает DrawEdgeConstraint(FDrawContext(PDI))
```

<a id="sym-112477"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 186 · function

```
void Chaos::FClothVisualizationNoGC::DrawBendingConstraint(FPrimitiveDrawInterface * PDI) const
```

AST · строки 186–189

```
188 Возвращает DrawBendingConstraint(FDrawContext(PDI))
```

<a id="sym-112478"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 191 · function

```
void Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint(FPrimitiveDrawInterface * PDI) const
```

AST · строки 191–194

```
193 Возвращает DrawLongRangeConstraint(FDrawContext(PDI))
```

<a id="sym-112479"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 196 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(FPrimitiveDrawInterface * PDI,const FReal LengthScale) const
```

AST · строки 196–199

```
198 Возвращает DrawWindAndPressureForces(FDrawContext(PDI), LengthScale)
```

<a id="sym-112480"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 201 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(FPrimitiveDrawInterface * PDI,const FReal LengthScale) const
```

AST · строки 201–204

```
203 Возвращает DrawWindVelocity(FDrawContext(PDI), LengthScale)
```

<a id="sym-112481"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 206 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(FPrimitiveDrawInterface * PDI,const FReal LengthScale) const
```

AST · строки 206–209

```
208 Возвращает DrawLocalSpace(FDrawContext(PDI), LengthScale)
```

<a id="sym-112482"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 211 · function

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(FPrimitiveDrawInterface * PDI,const FReal LengthScale) const
```

AST · строки 211–214

```
213 Возвращает DrawVelocityScale(FDrawContext(PDI), LengthScale)
```

<a id="sym-112483"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 216 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollision(FPrimitiveDrawInterface * PDI) const
```

AST · строки 216–219

```
218 Возвращает DrawSelfCollision(FDrawContext(PDI))
```

<a id="sym-112484"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 221 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfIntersection(FPrimitiveDrawInterface * PDI) const
```

AST · строки 221–224

```
223 Возвращает DrawSelfIntersection(FDrawContext(PDI))
```

<a id="sym-112485"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 226 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness(FPrimitiveDrawInterface * PDI) const
```

AST · строки 226–229

```
228 Возвращает DrawSelfCollisionThickness(FDrawContext(PDI))
```

<a id="sym-112486"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 231 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired(FPrimitiveDrawInterface * PDI) const
```

AST · строки 231–234

```
233 Возвращает DrawKinematicColliderWired(FDrawContext(PDI))
```

<a id="sym-112487"></a>

## Chaos::FClothVisualizationNoGC::DrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 236 · function

```
void Chaos::FClothVisualizationNoGC::DrawBounds(FPrimitiveDrawInterface * PDI) const
```

AST · строки 236–239

```
238 Возвращает DrawBounds(FDrawContext(PDI))
```

<a id="sym-112488"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 241 · function

```
void Chaos::FClothVisualizationNoGC::DrawGravity(FPrimitiveDrawInterface * PDI) const
```

AST · строки 241–244

```
243 Возвращает DrawGravity(FDrawContext(PDI))
```

<a id="sym-112489"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 246 · function

```
void Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces(FPrimitiveDrawInterface * PDI) const
```

AST · строки 246–249

```
248 Возвращает DrawFictitiousAngularForces(FDrawContext(PDI))
```

<a id="sym-112490"></a>

## Chaos::FClothVisualizationNoGC::DrawMultiResConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 251 · function

```
void Chaos::FClothVisualizationNoGC::DrawMultiResConstraint(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-112491"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 255 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothClothConstraints(FPrimitiveDrawInterface * PDI) const
```

AST · строки 255–258

```
257 Возвращает DrawClothClothConstraints(FDrawContext(PDI))
```

<a id="sym-112492"></a>

## Chaos::FClothVisualizationNoGC::DrawTeleportReset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 260 · function

```
void Chaos::FClothVisualizationNoGC::DrawTeleportReset(FPrimitiveDrawInterface * PDI) const
```

AST · строки 260–263

```
262 Возвращает DrawTeleportReset(FDrawContext(PDI))
```

<a id="sym-112493"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 265 · function

```
void Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges(FPrimitiveDrawInterface * PDI) const
```

AST · строки 265–268

```
267 Возвращает DrawExtremlyDeformedEdges(FDrawContext(PDI))
```

<a id="sym-112494"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 270 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMesh(FPrimitiveDrawInterface * PDI,const FName & AccessoryMeshName=NAME_None) const
```

AST · строки 270–273

```
272 Возвращает DrawAccessoryMesh(FDrawContext(PDI), AccessoryMeshName)
```

<a id="sym-112495"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 275 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals(FPrimitiveDrawInterface * PDI,const FName & AccessoryMeshName=NAME_None,const FReal Length=20.) const
```

AST · строки 275–278

```
277 Возвращает DrawAccessoryMeshNormals(FDrawContext(PDI), AccessoryMeshName, Length)
```

<a id="sym-112496"></a>

## Chaos::FClothVisualizationNoGC::SetSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 281 · function

```
void Chaos::FClothVisualizationNoGC::SetSolver(const::Chaos::FClothingSimulationSolver *)
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-112497"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 282 · function

```
void Chaos::FClothVisualizationNoGC::DrawParticleIndices(const FDrawTextsContext &=FDrawTextsContext ()) const
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-112498"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 283 · function

```
void Chaos::FClothVisualizationNoGC::DrawElementIndices(const FDrawTextsContext &=FDrawTextsContext ()) const
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-112499"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 284 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues(const FDrawTextsContext &=FDrawTextsContext ()) const
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-112500"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 285 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames(const FDrawTextsContext &=FDrawTextsContext ()) const
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-112501"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 286 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshWired(const FDrawContext &=FDrawContext ()) const
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-112502"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 287 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimMeshWired(const FDrawContext &=FDrawContext ()) const
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-112503"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 288 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(const FDrawContext &=FDrawContext (),const FReal=20.) const
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-112504"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 289 · function

```
void Chaos::FClothVisualizationNoGC::DrawOpenEdges(const FDrawContext &=FDrawContext ()) const
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-112505"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 290 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(const FDrawContext &=FDrawContext (),const FReal=20.) const
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-112506"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 291 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointVelocities(const FDrawContext &=FDrawContext ()) const
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-112507"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 292 · function

```
void Chaos::FClothVisualizationNoGC::DrawCollision(const FDrawContext &=FDrawContext (),bool=false) const
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-112508"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 293 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstops(const FDrawContext &=FDrawContext ()) const
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-112509"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 294 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstopDistances(const FDrawContext &=FDrawContext ()) const
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-112510"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 295 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistances(const FDrawContext &=FDrawContext ()) const
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-112511"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 296 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimDrive(const FDrawContext &=FDrawContext ()) const
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-112512"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 297 · function

```
void Chaos::FClothVisualizationNoGC::DrawEdgeConstraint(const FDrawContext &=FDrawContext ()) const
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-112513"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 298 · function

```
void Chaos::FClothVisualizationNoGC::DrawBendingConstraint(const FDrawContext &=FDrawContext ()) const
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-112514"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 299 · function

```
void Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint(const FDrawContext &=FDrawContext ()) const
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-112515"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 300 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(const FDrawContext &=FDrawContext (),const FReal=10.) const
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-112516"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 301 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(const FDrawContext &=FDrawContext (),const FReal=0.1) const
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-112517"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 302 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(const FDrawContext &=FDrawContext (),FReal=1.) const
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-112518"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 303 · function

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(const FDrawContext &=FDrawContext (),const FReal=0.1) const
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-112519"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 304 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollision(const FDrawContext &=FDrawContext ()) const
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-112520"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 305 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfIntersection(const FDrawContext &=FDrawContext ()) const
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-112521"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 306 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness(const FDrawContext &=FDrawContext ()) const
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-112522"></a>

## Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 307 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness(const FDrawContext &=FDrawContext ()) const
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-112523"></a>

## Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 308 · function

```
void Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness(const FDrawContext &=FDrawContext ()) const
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-112524"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 309 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired(const FDrawContext &=FDrawContext ()) const
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-112525"></a>

## Chaos::FClothVisualizationNoGC::DrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 310 · function

```
void Chaos::FClothVisualizationNoGC::DrawBounds(const FDrawContext &=FDrawContext ()) const
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-112526"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 311 · function

```
void Chaos::FClothVisualizationNoGC::DrawGravity(const FDrawContext &=FDrawContext ()) const
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-112527"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 312 · function

```
void Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces(const FDrawContext &=FDrawContext ()) const
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-112528"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 313 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothClothConstraints(const FDrawContext &=FDrawContext ()) const
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-112529"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 314 · function

```
void Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges(const FDrawContext &=FDrawContext ()) const
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-112530"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 315 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMesh(const FDrawContext &=FDrawContext (),const FName &=NAME_None) const
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-112531"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 316 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals(const FDrawContext &=FDrawContext (),const FName &=NAME_None,const FReal=20.) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111739)

<a id="sym-112532"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 319 · function

```
void Chaos::FClothVisualizationNoGC::DrawParticleIndices(FCanvas *,const FSceneView *) const
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-112533"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 321 · function

```
void Chaos::FClothVisualizationNoGC::DrawElementIndices(FCanvas *,const FSceneView *) const
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-112534"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 323 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues(FCanvas *,const FSceneView *) const
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-112535"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 325 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames(FCanvas *,const FSceneView *) const
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-112536"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 327 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshWired(FPrimitiveDrawInterface *) const
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-112537"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 329 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimMeshWired(FPrimitiveDrawInterface *) const
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-112538"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 331 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(FPrimitiveDrawInterface *,const FReal) const
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-112539"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 333 · function

```
void Chaos::FClothVisualizationNoGC::DrawOpenEdges(FPrimitiveDrawInterface *) const
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-112540"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 335 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(FPrimitiveDrawInterface *,const FReal) const
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-112541"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 337 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointVelocities(FPrimitiveDrawInterface *) const
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-112542"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 339 · function

```
void Chaos::FClothVisualizationNoGC::DrawCollision(FPrimitiveDrawInterface *,bool) const
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-112543"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 341 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstops(FPrimitiveDrawInterface *) const
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-112544"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 343 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstopDistances(FPrimitiveDrawInterface *) const
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-112545"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 345 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistances(FPrimitiveDrawInterface *) const
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-112546"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 347 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimDrive(FPrimitiveDrawInterface *) const
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-112547"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 349 · function

```
void Chaos::FClothVisualizationNoGC::DrawEdgeConstraint(FPrimitiveDrawInterface *) const
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-112548"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 351 · function

```
void Chaos::FClothVisualizationNoGC::DrawBendingConstraint(FPrimitiveDrawInterface *) const
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-112549"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 353 · function

```
void Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint(FPrimitiveDrawInterface *) const
```

AST · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-112550"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 355 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(FPrimitiveDrawInterface *,const FReal) const
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-112551"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 357 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(FPrimitiveDrawInterface *,const FReal) const
```

AST · строки 357–357

```
357 Пустое тело функции.
```

<a id="sym-112552"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 359 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(FPrimitiveDrawInterface *,FReal) const
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-112553"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 361 · function

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(FPrimitiveDrawInterface *,const FReal) const
```

AST · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-112554"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 363 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollision(FPrimitiveDrawInterface *) const
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-112555"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 365 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfIntersection(FPrimitiveDrawInterface *) const
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-112556"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 367 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness(FPrimitiveDrawInterface *) const
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-112557"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 369 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired(FPrimitiveDrawInterface *) const
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-112558"></a>

## Chaos::FClothVisualizationNoGC::DrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 371 · function

```
void Chaos::FClothVisualizationNoGC::DrawBounds(FPrimitiveDrawInterface *) const
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-112559"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 373 · function

```
void Chaos::FClothVisualizationNoGC::DrawGravity(FPrimitiveDrawInterface *) const
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-112560"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 375 · function

```
void Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces(FPrimitiveDrawInterface *) const
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-112561"></a>

## Chaos::FClothVisualizationNoGC::DrawMultiResConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 377 · function

```
void Chaos::FClothVisualizationNoGC::DrawMultiResConstraint(FPrimitiveDrawInterface * =nullptr) const
```

Границы Ctags · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-112562"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 379 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothClothConstraints(FPrimitiveDrawInterface *) const
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-112563"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 381 · function

```
void Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges(FPrimitiveDrawInterface *) const
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-112564"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 383 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMesh(FPrimitiveDrawInterface *,const FName &=NAME_None) const
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-112565"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 385 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals(FPrimitiveDrawInterface *,const FName &=NAME_None,const FReal=20.) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112495)

<a id="sym-112566"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 389 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(FPrimitiveDrawInterface * PDI) const
```

AST · строки 389–393

```
391 Объявляет — constexpr FReal DefaultLength = 20.;
392 Возвращает DrawAnimNormals(FDrawContext(PDI), DefaultLength)
```

<a id="sym-112567"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 395 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(FPrimitiveDrawInterface * PDI) const
```

AST · строки 395–399

```
397 Объявляет — constexpr FReal DefaultLength = 20.;
398 Возвращает DrawPointNormals(FDrawContext(PDI), DefaultLength)
```

<a id="sym-112568"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 401 · function

```
void Chaos::FClothVisualizationNoGC::DrawCollision(FPrimitiveDrawInterface * PDI) const
```

AST · строки 401–405

```
403 Объявляет — constexpr bool bDefaultWireframe = false;
404 Возвращает DrawCollision(FDrawContext(PDI), bDefaultWireframe)
```

<a id="sym-112569"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 407 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(FPrimitiveDrawInterface * PDI) const
```

AST · строки 407–411

```
409 Объявляет — constexpr FReal DefaultForceLengthScale = 10.;
410 Возвращает DrawWindAndPressureForces(FDrawContext(PDI), DefaultForceLengthScale)
```

<a id="sym-112570"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 413 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(FPrimitiveDrawInterface * PDI) const
```

AST · строки 413–417

```
415 Объявляет — constexpr FReal DefaultLengthScale = .1;
416 Возвращает DrawWindVelocity(FDrawContext(PDI), DefaultLengthScale)
```

<a id="sym-112571"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 419 · function

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(FPrimitiveDrawInterface * PDI) const
```

AST · строки 419–423

```
421 Объявляет — constexpr FReal DefaultLengthScale = .1;
422 Возвращает DrawVelocityScale(FDrawContext(PDI), DefaultLengthScale)
```

<a id="sym-112572"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 425 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(FPrimitiveDrawInterface * PDI) const
```

AST · строки 425–429

```
427 Объявляет — constexpr FReal DefaultLengthScale = 1.;
428 Возвращает DrawLocalSpace(FDrawContext(PDI), DefaultLengthScale)
```

<a id="sym-112573"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 433 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112590)

Комментарий исходника

```
Editor only functions
```

<a id="sym-112574"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 434 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111701)

<a id="sym-112575"></a>

## Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 435 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111700)

<a id="sym-112576"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 436 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded(const FDrawContext & Context=FDrawContext ()) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112591)

<a id="sym-112577"></a>

## Chaos::FClothVisualizationNoGC::DrawWeightMapWithName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 438 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawWeightMapWithName(const FDrawContext & Context=FDrawContext (),const FString & Name="") const
```

[Разбор связанной реализации](symbols-0112.md#sym-111698)

Комментарий исходника

```
When Name is empty, the string stored by the cvar p.ChaosClothVisualization.WeightMapName is used instead
```

<a id="sym-112578"></a>

## Chaos::FClothVisualizationNoGC::DrawSimMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 440 · prototype

```
void Chaos::FClothVisualizationNoGC::DrawSimMorphTarget(const FDrawContext & Context=FDrawContext (),const FString & Name="") const
```

[Разбор связанной реализации](symbols-0112.md#sym-111837)

Комментарий исходника

```
Will draw current morph target (if any) if no name or an invalid name is specified
```

<a id="sym-112579"></a>

## Chaos::FClothVisualizationNoGC::GetAllWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 441 · prototype

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllWeightMapNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111832)

<a id="sym-112580"></a>

## Chaos::FClothVisualizationNoGC::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 442 · prototype

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllMorphTargetNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111833)

<a id="sym-112581"></a>

## Chaos::FClothVisualizationNoGC::GetAllVertexSetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 443 · prototype

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllVertexSetNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111834)

<a id="sym-112582"></a>

## Chaos::FClothVisualizationNoGC::GetAllAccessoryMeshNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 444 · prototype

```
TArray<FName> Chaos::FClothVisualizationNoGC::GetAllAccessoryMeshNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111835)

<a id="sym-112583"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 448 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded(FPrimitiveDrawInterface * PDI) const
```

AST · строки 448–452

```
450 Объявляет — FDrawContext Context;
451 Возвращает DrawPhysMeshShaded(FDrawContext(PDI))
```

<a id="sym-112584"></a>

## Chaos::FClothVisualizationNoGC::DrawWeightMap

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 454 · function

```
void Chaos::FClothVisualizationNoGC::DrawWeightMap(FPrimitiveDrawInterface * PDI) const
```

AST · строки 454–457

```
456 Возвращает DrawWeightMapWithName(FDrawContext(PDI), FString())
```

<a id="sym-112585"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 459 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers(FPrimitiveDrawInterface * PDI) const
```

AST · строки 459–462

```
461 Возвращает DrawSelfCollisionLayers(FDrawContext(PDI))
```

<a id="sym-112586"></a>

## Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 464 · function

```
void Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched(FPrimitiveDrawInterface * PDI) const
```

AST · строки 464–467

```
466 Возвращает DrawInpaintWeightsMatched(FDrawContext(PDI))
```

<a id="sym-112587"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 469 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded(FPrimitiveDrawInterface * PDI) const
```

AST · строки 469–472

```
471 Возвращает DrawKinematicColliderShaded(FDrawContext(PDI))
```

<a id="sym-112588"></a>

## Chaos::FClothVisualizationNoGC::DrawWeightMapWithName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 474 · function

```
void Chaos::FClothVisualizationNoGC::DrawWeightMapWithName(FPrimitiveDrawInterface * PDI,const FString & Name) const
```

AST · строки 474–477

```
476 Возвращает DrawWeightMapWithName(FDrawContext(PDI), Name)
```

<a id="sym-112589"></a>

## Chaos::FClothVisualizationNoGC::DrawSimMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 480 · function

```
void Chaos::FClothVisualizationNoGC::DrawSimMorphTarget(FPrimitiveDrawInterface * PDI,const FString & Name="") const
```

AST · строки 480–483

```
482 Возвращает DrawSimMorphTarget(FDrawContext(PDI), Name)
```

<a id="sym-112590"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 485 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded(const FDrawContext & Context=FDrawContext ()) const
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-112591"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 486 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded(const FDrawContext & Context=FDrawContext ()) const
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-112592"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 489 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded(FPrimitiveDrawInterface *) const
```

AST · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-112593"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothVisualization.h, строка 491 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded(FPrimitiveDrawInterface *) const
```

AST · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-112594"></a>

## Chaos::FClothingCacheSchema::RecordPostSolve

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingCacheSchema.h, строка 21 · prototype

```
void Chaos::FClothingCacheSchema::RecordPostSolve(const FClothingSimulationSolver & ClothSolver,FPendingFrameWrite & OutFrame,FReal InTime)
```

[Разбор связанной реализации](symbols-0112.md#sym-111860)

Комментарий исходника

```
This should only be called from the ClothSolver as a PostSolve callback (when it is safe to read directly from ClothSolver data)
```

<a id="sym-112595"></a>

## Chaos::FClothingCacheSchema::PlaybackPreSolve

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingCacheSchema.h, строка 23 · prototype

```
void Chaos::FClothingCacheSchema::PlaybackPreSolve(UChaosCache & InCache,FReal InTime,FPlaybackTickRecord & TickRecord,FClothingSimulationSolver & ClothSolver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111861)

Комментарий исходника

```
This should only be called from the ClothSolver as a PreSolve callback (when it is safe to write directly to ClothSolver data)
```

<a id="sym-112596"></a>

## Chaos::FClothingCacheSchema::LoadCacheData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingCacheSchema.h, строка 24 · prototype

```
void Chaos::FClothingCacheSchema::LoadCacheData(UChaosCache * InCache,FReal InTime,FClothingSimulationCacheData & CacheData)
```

Реализация для этой записи пока не установлена.

<a id="sym-112597"></a>

## Chaos::FClothingCacheSchema::CacheIsValidForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingCacheSchema.h, строка 26 · prototype

```
bool Chaos::FClothingCacheSchema::CacheIsValidForPlayback(UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0112.md#sym-111865)

<a id="sym-112598"></a>

## Chaos::FClothingPatternData::FClothingPatternData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingPatternData.h, строка 18 · prototype

```
Chaos::FClothingPatternData::FClothingPatternData(int32 InNumParticles,const TConstArrayView<uint32> & InIndices,const TConstArrayView<FVector2f> & InPatternPositions,const TConstArrayView<uint32> & InPatternIndices,const TConstArrayView<uint32> & InPatternToWeldedIndices)
```

[Разбор связанной реализации](symbols-0112.md#sym-111866)

<a id="sym-112599"></a>

## Chaos::FClothingPatternData::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingPatternData.h, строка 26 · prototype

```
void Chaos::FClothingPatternData::Reset()
```

[Разбор связанной реализации](symbols-0112.md#sym-111868)

<a id="sym-112600"></a>

## Chaos::FClothingPatternData::GenerateDerivedPatternData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingPatternData.h, строка 28 · prototype

```
void Chaos::FClothingPatternData::GenerateDerivedPatternData(int32 InNumParticles,const TConstArrayView<uint32> & InIndices,const TConstArrayView<uint32> & InPatternIndices)
```

[Разбор связанной реализации](symbols-0112.md#sym-111869)

<a id="sym-112601"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::FClothingSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 33 · prototype

```
Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::FClothingSimulation()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается FClothingSimulation(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-112602"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 40 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Initialize()
```

Комментарий исходника

```
~ Begin IClothingSimulationInterface Interface
```

<a id="sym-112603"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Shutdown

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 41 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-112604"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::CreateContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 43 · prototype

```
IClothingSimulationContext * Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::CreateContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-112605"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DestroyContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 44 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DestroyContext(IClothingSimulationContext * InContext)
```

AST · строки 44–44

```
44 Операция — delete InContext
```

<a id="sym-112606"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::CreateActor

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 46 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * InAsset,int32 SimDataIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-112607"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::EndCreateActor

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 47 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::EndCreateActor()
```

Реализация для этой записи пока не установлена.

<a id="sym-112608"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DestroyActors

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 48 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DestroyActors()
```

Реализация для этой записи пока не установлена.

<a id="sym-112609"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::FillContextAndPrepareTick

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 50 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-112610"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ShouldSimulateLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 51 · prototype

```
bool Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-112611"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Simulate_AnyThread

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 52 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::Simulate_AnyThread(const IClothingSimulationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-112612"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ForceClothNextUpdateTeleportAndReset_AnyThread

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 53 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-112613"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::HardResetSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 54 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::HardResetSimulation(const IClothingSimulationContext * InContext)
```

Передаёт управление RefreshClothConfig с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает RefreshClothConfig(InContext)
```

<a id="sym-112614"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::AppendSimulationData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 58 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::AppendSimulationData(TMap<int32,FClothSimulData> & OutData,const USkeletalMeshComponent * InOwnerComponent,const USkinnedMeshComponent * InOverrideComponent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-112615"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 61 · prototype

```
FBoxSphereBounds Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetBounds(const USkeletalMeshComponent * InOwnerComponent) const
```

Комментарий исходника

```
Return bounds in local space (or in world space if InOwnerComponent is null).
```

<a id="sym-112616"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::AddExternalCollisions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 63 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::AddExternalCollisions(const FClothCollisionData & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-112617"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ClearExternalCollisions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 64 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ClearExternalCollisions()
```

Реализация для этой записи пока не установлена.

<a id="sym-112618"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 68 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetGravityOverride(const FVector & InGravityOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-112619"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DisableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 69 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DisableGravityOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-112620"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::RefreshClothConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 72 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::RefreshClothConfig(const IClothingSimulationContext * InContext)
```

Комментарий исходника

```
Function to be called if any of the assets' configuration parameters have changed
```

<a id="sym-112621"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::RefreshPhysicsAsset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 76 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::RefreshPhysicsAsset()
```

Комментарий исходника

```
Function to be called if any of the assets' physics assets changes (colliders)
This seems to only happen when UPhysicsAsset::RefreshPhysicsAssetChange is called with
bFullClothRefresh set to false during changes created using the viewport manipulators.
```

<a id="sym-112622"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumCloths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 79 · function

```
int32 Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumCloths() const
```

AST · строки 79–79

```
79 Возвращает NumCloths
```

<a id="sym-112623"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumKinematicParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 80 · function

```
int32 Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumKinematicParticles() const
```

AST · строки 80–80

```
80 Возвращает NumKinematicParticles
```

<a id="sym-112624"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumDynamicParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 81 · function

```
int32 Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumDynamicParticles() const
```

AST · строки 81–81

```
81 Возвращает NumDynamicParticles
```

<a id="sym-112625"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 82 · function

```
int32 Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumIterations() const
```

AST · строки 82–82

```
82 Возвращает NumIterations
```

<a id="sym-112626"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 83 · function

```
int32 Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumSubsteps() const
```

AST · строки 83–83

```
83 Возвращает NumSubsteps
```

<a id="sym-112627"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetSimulationTime

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 84 · function

```
float Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetSimulationTime() const
```

AST · строки 84–84

```
84 Возвращает SimulationTime
```

<a id="sym-112628"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::IsTeleported

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 85 · function

```
bool Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::IsTeleported() const
```

AST · строки 85–85

```
85 Возвращает bIsTeleported
```

<a id="sym-112629"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 88 · prototype

```
FClothingSimulationCloth * Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetCloth(int32 ClothId)
```

Реализация для этой записи пока не установлена.

<a id="sym-112630"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 90 · function

```
FClothingSimulationSolver * Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetSolver()
```

Возвращает результат Solver.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Solver.Get()
```

<a id="sym-112631"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 95 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPhysMeshShaded(FPrimitiveDrawInterface * PDI) const
```

AST · строки 95–95

```
95 Вызывает Visualization.DrawPhysMeshShaded(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112632"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 101 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawParticleIndices(FCanvas * Canvas=nullptr,const FSceneView * SceneView=nullptr) const
```

AST · строки 101–101

```
101 Вызывает Visualization.DrawParticleIndices(FClothVisualizationNoGC::FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112633"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 103 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawElementIndices(FCanvas * Canvas=nullptr,const FSceneView * SceneView=nullptr) const
```

AST · строки 103–103

```
103 Вызывает Visualization.DrawElementIndices(FClothVisualizationNoGC::FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112634"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 105 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawMaxDistanceValues(FCanvas * Canvas=nullptr,const FSceneView * SceneView=nullptr) const
```

AST · строки 105–105

```
105 Вызывает Visualization.DrawMaxDistanceValues(FClothVisualizationNoGC::FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112635"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 107 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLocalSpaceBoneNames(FCanvas * Canvas=nullptr,const FSceneView * SceneView=nullptr) const
```

AST · строки 107–107

```
107 Вызывает Visualization.DrawLocalSpaceBoneNames(FClothVisualizationNoGC::FDrawTextsContext(Canvas, SceneView))
```

<a id="sym-112636"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 109 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPhysMeshWired(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 109–109

```
109 Вызывает Visualization.DrawPhysMeshWired(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112637"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 111 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimMeshWired(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 111–111

```
111 Вызывает Visualization.DrawAnimMeshWired(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112638"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 113 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimNormals(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 113–113

```
113 Вызывает Visualization.DrawAnimNormals(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112639"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 115 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimVelocities(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 115–115

```
115 Вызывает Visualization.DrawAnimVelocities(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112640"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 117 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPointNormals(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 117–117

```
117 Вызывает Visualization.DrawPointNormals(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112641"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 119 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawPointVelocities(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 119–119

```
119 Вызывает Visualization.DrawPointVelocities(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112642"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 121 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawCollision(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 121–121

```
121 Вызывает Visualization.DrawCollision(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112643"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 123 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBackstops(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 123–123

```
123 Вызывает Visualization.DrawBackstops(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112644"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 125 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBackstopDistances(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 125–125

```
125 Вызывает Visualization.DrawBackstopDistances(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112645"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 127 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawMaxDistances(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 127–127

```
127 Вызывает Visualization.DrawMaxDistances(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112646"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 129 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawAnimDrive(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 129–129

```
129 Вызывает Visualization.DrawAnimDrive(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112647"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 131 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawEdgeConstraint(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 131–131

```
131 Вызывает Visualization.DrawEdgeConstraint(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112648"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 133 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBendingConstraint(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 133–133

```
133 Вызывает Visualization.DrawBendingConstraint(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112649"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 135 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLongRangeConstraint(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 135–135

```
135 Вызывает Visualization.DrawLongRangeConstraint(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112650"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 137 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawWindAndPressureForces(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 137–137

```
137 Вызывает Visualization.DrawWindAndPressureForces(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112651"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 139 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawWindVelocity(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 139–139

```
139 Вызывает Visualization.DrawWindVelocity(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112652"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 141 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawLocalSpace(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 141–141

```
141 Вызывает Visualization.DrawLocalSpace(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112653"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 143 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawSelfCollision(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 143–143

```
143 Вызывает Visualization.DrawSelfCollision(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112654"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 145 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawSelfIntersection(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 145–145

```
145 Вызывает Visualization.DrawSelfIntersection(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112655"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 147 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawBounds(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 147–147

```
147 Вызывает Visualization.DrawBounds(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112656"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 149 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawGravity(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 149–149

```
149 Вызывает Visualization.DrawGravity(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112657"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawTeleportReset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 151 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawTeleportReset(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 151–151

```
151 Вызывает Visualization.DrawTeleportReset(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112658"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 153 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawExtremlyDeformedEdges(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 153–153

```
153 Вызывает Visualization.DrawExtremlyDeformedEdges(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112659"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 155 · function

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::DebugDrawVelocityScale(FPrimitiveDrawInterface * PDI=nullptr) const
```

AST · строки 155–155

```
155 Вызывает Visualization.DrawVelocityScale(FClothVisualizationNoGC::FDrawContext(PDI))
```

<a id="sym-112660"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetClothVisualization

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 159 · function

```
const FClothVisualizationNoGC * Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetClothVisualization() const
```

Применяет унарный оператор & к Visualization и возвращает результат.

AST · строки 159–162

```
161 Возвращает &Visualization
```

<a id="sym-112661"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ResetStats

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 165 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::ResetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-112662"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::UpdateStats

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 166 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::UpdateStats(const FClothingSimulationCloth * Cloth)
```

Реализация для этой записи пока не установлена.

<a id="sym-112663"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::UpdateSimulationFromSharedSimConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 168 · prototype

```
void Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::UpdateSimulationFromSharedSimConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-112664"></a>

## Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetClothingSimulationContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulation.h, строка 170 · prototype

```
const FClothingSimulationContext * Chaos::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetClothingSimulationContext(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-112665"></a>

## Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 22 · prototype

```
UE_API Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh(const FClothingSimulationMesh & InMesh,const FName & InAccessoryMeshName)
```

[Разбор связанной реализации](symbols-0112.md#sym-111907)

<a id="sym-112666"></a>

## Chaos::FClothingSimulationAccessoryMesh::~FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 24 · prototype

```
UE_API Chaos::FClothingSimulationAccessoryMesh::~FClothingSimulationAccessoryMesh()
```

[Разбор связанной реализации](symbols-0112.md#sym-111908)

<a id="sym-112667"></a>

## Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 26 · prototype

```
Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh(const FClothingSimulationAccessoryMesh &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112668"></a>

## Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 27 · prototype

```
Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh(FClothingSimulationAccessoryMesh &&)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112669"></a>

## Chaos::FClothingSimulationAccessoryMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 28 · prototype

```
FClothingSimulationAccessoryMesh & Chaos::FClothingSimulationAccessoryMesh::operator =(const FClothingSimulationAccessoryMesh &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112670"></a>

## Chaos::FClothingSimulationAccessoryMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 29 · prototype

```
FClothingSimulationAccessoryMesh & Chaos::FClothingSimulationAccessoryMesh::operator =(FClothingSimulationAccessoryMesh &&)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112671"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetAccessoryMeshName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 31 · function

```
const FName & Chaos::FClothingSimulationAccessoryMesh::GetAccessoryMeshName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает AccessoryMeshName
```

<a id="sym-112672"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 34 · prototype

```
int32 Chaos::FClothingSimulationAccessoryMesh::GetNumPoints() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112673"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 37 · prototype

```
int32 Chaos::FClothingSimulationAccessoryMesh::GetNumPatternPoints() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112674"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 40 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationAccessoryMesh::GetPositions() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112675"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 43 · prototype

```
TConstArrayView<FVector2f> Chaos::FClothingSimulationAccessoryMesh::GetPatternPositions() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112676"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 46 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationAccessoryMesh::GetNormals() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112677"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 49 · prototype

```
TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationAccessoryMesh::GetBoneData() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112678"></a>

## Chaos::FClothingSimulationAccessoryMesh::FindMorphTargetByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 52 · function

```
int32 Chaos::FClothingSimulationAccessoryMesh::FindMorphTargetByName(const FString & Name) const
```

AST · строки 52–55

```
54 Возвращает INDEX_NONE
```

<a id="sym-112679"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 58 · function

```
TConstArrayView<FString> Chaos::FClothingSimulationAccessoryMesh::GetAllMorphTargetNames() const
```

AST · строки 58–61

```
60 Возвращает TConstArrayView<FString>()
```

<a id="sym-112680"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetPositionDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 64 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetPositionDeltas(int32 MorphTargetIndex) const
```

AST · строки 64–67

```
66 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112681"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 70 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetTangentZDeltas(int32 MorphTargetIndex) const
```

AST · строки 70–73

```
72 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112682"></a>

## Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 76 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationAccessoryMesh::GetMorphTargetIndices(int32 MorphTargetIndex) const
```

AST · строки 76–79

```
78 Возвращает TConstArrayView<int32>()
```

<a id="sym-112683"></a>

## Chaos::FClothingSimulationAccessoryMesh::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 82 · prototype

```
UE_API void Chaos::FClothingSimulationAccessoryMesh::Update(const FClothingSimulationSolver * Solver,const TArrayView<Softs::FSolverVec3> & OutPositions,const TArrayView<Softs::FSolverVec3> & OutNormals,int32 ActiveMorphTargetIndex=INDEX_NONE,float ActiveMorphTargetWeight=0.f) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111912)

Комментарий исходника

```
Update the mesh for the next solver step, doing skinning and matching the shapes during LOD changes.
```

<a id="sym-112684"></a>

## Chaos::FClothingSimulationAccessoryMesh::ApplyMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 89 · prototype

```
UE_API void Chaos::FClothingSimulationAccessoryMesh::ApplyMorphTarget(int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const TArrayView<Softs::FSolverVec3> & InOutPositions,const TArrayView<Softs::FSolverVec3> & InOutNormals) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111909)

<a id="sym-112685"></a>

## Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationAccessoryMesh.h, строка 97 · prototype

```
void Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh(int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const FReal LocalSpaceScale,const FVec3 & LocalSpaceLocation,const TArrayView<Softs::FSolverVec3> & OutPositions,const TArrayView<Softs::FSolverVec3> & OutNormals) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111910)

<a id="sym-112686"></a>

## Chaos::FClothingSimulationCloth::FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 32 · prototype

```
Chaos::FClothingSimulationCloth::FClothingSimulationCloth(FClothingSimulationConfig * InConfig,FClothingSimulationMesh * InMesh,TArray<FClothingSimulationCollider * > && InColliders,uint32 InGroupId)
```

[Разбор связанной реализации](symbols-0112.md#sym-111943)

<a id="sym-112687"></a>

## Chaos::FClothingSimulationCloth::~FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 38 · prototype

```
Chaos::FClothingSimulationCloth::~FClothingSimulationCloth()
```

[Разбор связанной реализации](symbols-0112.md#sym-111944)

<a id="sym-112688"></a>

## Chaos::FClothingSimulationCloth::FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 40 · prototype

```
Chaos::FClothingSimulationCloth::FClothingSimulationCloth(const FClothingSimulationCloth &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112689"></a>

## Chaos::FClothingSimulationCloth::FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 41 · prototype

```
Chaos::FClothingSimulationCloth::FClothingSimulationCloth(FClothingSimulationCloth &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112690"></a>

## Chaos::FClothingSimulationCloth::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 42 · prototype

```
FClothingSimulationCloth & Chaos::FClothingSimulationCloth::operator =(const FClothingSimulationCloth &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112691"></a>

## Chaos::FClothingSimulationCloth::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 43 · prototype

```
FClothingSimulationCloth & Chaos::FClothingSimulationCloth::operator =(FClothingSimulationCloth &&)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112692"></a>

## Chaos::FClothingSimulationCloth::GetGroupId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 45 · function

```
uint32 Chaos::FClothingSimulationCloth::GetGroupId() const
```

AST · строки 45–45

```
45 Возвращает GroupId
```

<a id="sym-112693"></a>

## Chaos::FClothingSimulationCloth::GetLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 46 · function

```
uint32 Chaos::FClothingSimulationCloth::GetLODIndex(const FClothingSimulationSolver * Solver) const
```

Возвращает результат LODIndices.FindChecked с аргументами Solver. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает LODIndices.FindChecked(Solver)
```

<a id="sym-112694"></a>

## Chaos::FClothingSimulationCloth::GetNumActiveKinematicParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 48 · function

```
int32 Chaos::FClothingSimulationCloth::GetNumActiveKinematicParticles() const
```

AST · строки 48–48

```
48 Возвращает NumActiveKinematicParticles
```

<a id="sym-112695"></a>

## Chaos::FClothingSimulationCloth::GetNumActiveDynamicParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 49 · function

```
int32 Chaos::FClothingSimulationCloth::GetNumActiveDynamicParticles() const
```

AST · строки 49–49

```
49 Возвращает NumActiveDynamicParticles
```

<a id="sym-112696"></a>

## Chaos::FClothingSimulationCloth::SetMaxDistancesMultiplier

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 52 · function

```
void Chaos::FClothingSimulationCloth::SetMaxDistancesMultiplier(FRealSingle InMaxDistancesMultiplier)
```

Выполняет присваивание MaxDistancesMultiplier из InMaxDistancesMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в MaxDistancesMultiplier значение InMaxDistancesMultiplier
```

<a id="sym-112697"></a>

## Chaos::FClothingSimulationCloth::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 54 · function

```
void Chaos::FClothingSimulationCloth::Reset()
```

Выполняет присваивание bNeedsReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в bNeedsReset значение true
```

<a id="sym-112698"></a>

## Chaos::FClothingSimulationCloth::Teleport

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 55 · function

```
void Chaos::FClothingSimulationCloth::Teleport()
```

Выполняет присваивание bNeedsTeleport из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в bNeedsTeleport значение true
```

<a id="sym-112699"></a>

## Chaos::FClothingSimulationCloth::ResetRestLengthsWithMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 56 · function

```
void Chaos::FClothingSimulationCloth::ResetRestLengthsWithMorphTarget(const FString & MorphTargetName)
```

AST · строки 56–60

```
58 Записывает в bResetRestLengthsFromMorphTarget значение true
59 Записывает в ResetRestLengthsMorphTargetName значение MorphTargetName
```

<a id="sym-112700"></a>

## Chaos::FClothingSimulationCloth::GetMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 64 · function

```
FClothingSimulationMesh * Chaos::FClothingSimulationCloth::GetMesh() const
```

AST · строки 64–64

```
64 Возвращает Mesh
```

<a id="sym-112701"></a>

## Chaos::FClothingSimulationCloth::SetMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 65 · prototype

```
void Chaos::FClothingSimulationCloth::SetMesh(FClothingSimulationMesh * InMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111945)

<a id="sym-112702"></a>

## Chaos::FClothingSimulationCloth::GetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 67 · function

```
FClothingSimulationConfig * Chaos::FClothingSimulationCloth::GetConfig() const
```

AST · строки 67–67

```
67 Возвращает Config
```

<a id="sym-112703"></a>

## Chaos::FClothingSimulationCloth::SetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 68 · prototype

```
void Chaos::FClothingSimulationCloth::SetConfig(FClothingSimulationConfig * InConfig)
```

[Разбор связанной реализации](symbols-0112.md#sym-111946)

<a id="sym-112704"></a>

## Chaos::FClothingSimulationCloth::GetColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 70 · function

```
const TArray<FClothingSimulationCollider * > & Chaos::FClothingSimulationCloth::GetColliders() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Colliders
```

<a id="sym-112705"></a>

## Chaos::FClothingSimulationCloth::SetColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 71 · prototype

```
void Chaos::FClothingSimulationCloth::SetColliders(TArray<FClothingSimulationCollider * > && InColliders)
```

[Разбор связанной реализации](symbols-0112.md#sym-111947)

<a id="sym-112706"></a>

## Chaos::FClothingSimulationCloth::AddCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 72 · prototype

```
void Chaos::FClothingSimulationCloth::AddCollider(FClothingSimulationCollider * InCollider)
```

[Разбор связанной реализации](symbols-0112.md#sym-111948)

<a id="sym-112707"></a>

## Chaos::FClothingSimulationCloth::RemoveCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 73 · prototype

```
void Chaos::FClothingSimulationCloth::RemoveCollider(FClothingSimulationCollider * InCollider)
```

[Разбор связанной реализации](symbols-0112.md#sym-111949)

<a id="sym-112708"></a>

## Chaos::FClothingSimulationCloth::RemoveColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 74 · prototype

```
void Chaos::FClothingSimulationCloth::RemoveColliders()
```

[Разбор связанной реализации](symbols-0112.md#sym-111950)

<a id="sym-112709"></a>

## Chaos::FClothingSimulationCloth::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 79 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationPositions(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111981)

Комментарий исходника

```
---- Debugging/visualization functions
Return the solver's input positions for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112710"></a>

## Chaos::FClothingSimulationCloth::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 81 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetOldAnimationPositions(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111982)

Комментарий исходника

```
Return the solver's input positions for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112711"></a>

## Chaos::FClothingSimulationCloth::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 83 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationNormals(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111984)

Комментарий исходника

```
Return the solver's input normals for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112712"></a>

## Chaos::FClothingSimulationCloth::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 85 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationVelocities(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111983)

Комментарий исходника

```
Return the solver's input velocities for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112713"></a>

## Chaos::FClothingSimulationCloth::AccessoryMeshExists

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 86 · prototype

```
bool Chaos::FClothingSimulationCloth::AccessoryMeshExists(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111985)

<a id="sym-112714"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 88 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshPositions(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111986)

Комментарий исходника

```
Return the solver's input positions for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112715"></a>

## Chaos::FClothingSimulationCloth::GetOldAccessoryMeshPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 90 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetOldAccessoryMeshPositions(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111987)

Комментарий исходника

```
Return the solver's input positions for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112716"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 92 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshNormals(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111988)

Комментарий исходника

```
Return the solver's input normals for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112717"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 94 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshVelocities(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111989)

Комментарий исходника

```
Return the solver's input velocities for this cloth source current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112718"></a>

## Chaos::FClothingSimulationCloth::GetParticlePositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 96 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticlePositions(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111990)

Комментарий исходника

```
Return the solver's positions for this cloth current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112719"></a>

## Chaos::FClothingSimulationCloth::GetParticleVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 98 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticleVelocities(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111992)

Комментарий исходника

```
Return the solver's velocities for this cloth current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112720"></a>

## Chaos::FClothingSimulationCloth::GetParticleNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 100 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticleNormals(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111991)

Комментарий исходника

```
Return the solver's normals for this cloth current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112721"></a>

## Chaos::FClothingSimulationCloth::GetParticleInvMasses

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 102 · prototype

```
TConstArrayView<Softs::FSolverReal> Chaos::FClothingSimulationCloth::GetParticleInvMasses(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111993)

Комментарий исходника

```
Return the solver's inverse masses for this cloth current LOD, not thread safe, call must be done right after the solver update.
```

<a id="sym-112722"></a>

## Chaos::FClothingSimulationCloth::GetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 105 · prototype

```
TVec3<FRealSingle> Chaos::FClothingSimulationCloth::GetGravity(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111955)

Комментарий исходника

```
Return the current gravity as applied by the solver using the various overrides, not thread safe, call must be done right after the solver update.
Does not have GravityScale applied when using Force-based solver (Get the per-particle value directly from cloth constraints' external forces).
```

<a id="sym-112723"></a>

## Chaos::FClothingSimulationCloth::CalculateBoundingBox

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 107 · prototype

```
FAABB3 Chaos::FClothingSimulationCloth::CalculateBoundingBox(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111956)

Комментарий исходника

```
Return the current bounding box based on a given solver, not thread safe, call must be done right after the solver update.
```

<a id="sym-112724"></a>

## Chaos::FClothingSimulationCloth::GetParticleRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 109 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetParticleRangeId(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111957)

Комментарий исходника

```
Return the current LOD ParticleRangeId, or INDEX_NONE if no LOD is currently selected.
```

<a id="sym-112725"></a>

## Chaos::FClothingSimulationCloth::GetOffset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 111 · function

```
int32 Chaos::FClothingSimulationCloth::GetOffset(const FClothingSimulationSolver * Solver) const
```

Возвращает результат GetParticleRangeId с аргументами Solver. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает GetParticleRangeId(Solver)
```

<a id="sym-112726"></a>

## Chaos::FClothingSimulationCloth::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 113 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetNumParticles(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111958)

Комментарий исходника

```
Return the current LOD num particles, or 0 if no LOD is currently selected.
```

<a id="sym-112727"></a>

## Chaos::FClothingSimulationCloth::GetTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 115 · prototype

```
const FTriangleMesh & Chaos::FClothingSimulationCloth::GetTriangleMesh(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111959)

Комментарий исходника

```
Return the current LOD mesh.
```

<a id="sym-112728"></a>

## Chaos::FClothingSimulationCloth::GetWeightMapByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 117 · prototype

```
TConstArrayView<FRealSingle> Chaos::FClothingSimulationCloth::GetWeightMapByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111960)

Комментарий исходника

```
Return the weight map of the specified name if available on the current LOD, or an empty array view otherwise.
```

<a id="sym-112729"></a>

## Chaos::FClothingSimulationCloth::GetWeightMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 119 · prototype

```
TConstArrayView<FRealSingle> Chaos::FClothingSimulationCloth::GetWeightMapByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111962)

Комментарий исходника

```
Return the weight map of the specified property name if it exists and is available on the current LOD, or an empty array view otherwise.
```

<a id="sym-112730"></a>

## Chaos::FClothingSimulationCloth::GetWeightMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 122 · function

```
TConstArrayView<FRealSingle> Chaos::FClothingSimulationCloth::GetWeightMapByProperty(const FClothingSimulationSolver * Solver,const StringType Property) const
```

AST · строки 122–125

```
124 Возвращает GetWeightMapByProperty(Solver, FName(Property))
```

<a id="sym-112731"></a>

## Chaos::FClothingSimulationCloth::GetAllWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 127 · prototype

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllWeightMapNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111963)

Комментарий исходника

```
Return list of weight map names available across all LODs
```

<a id="sym-112732"></a>

## Chaos::FClothingSimulationCloth::GetFaceIntMapByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 129 · prototype

```
TConstArrayView<int32> Chaos::FClothingSimulationCloth::GetFaceIntMapByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111964)

Комментарий исходника

```
Return the face int map of the specified name if available on the current LOD, or an empty array view otherwise.
```

<a id="sym-112733"></a>

## Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 131 · prototype

```
TConstArrayView<int32> Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111965)

Комментарий исходника

```
Return the face int map of the specified property name if it exists and is available on the current LOD, or an empty array view otherwise.
```

<a id="sym-112734"></a>

## Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 134 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty(const FClothingSimulationSolver * Solver,const StringType Property) const
```

AST · строки 134–137

```
136 Возвращает GetFaceIntMapByProperty(Solver, FName(Property))
```

<a id="sym-112735"></a>

## Chaos::FClothingSimulationCloth::GetAllVertexSetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 138 · prototype

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllVertexSetNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111966)

<a id="sym-112736"></a>

## Chaos::FClothingSimulationCloth::GetVertexSetByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 140 · prototype

```
const TSet<int32> * Chaos::FClothingSimulationCloth::GetVertexSetByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111967)

Комментарий исходника

```
Return the vertex set of the specified name if available on the current LOD.
```

<a id="sym-112737"></a>

## Chaos::FClothingSimulationCloth::GetVertexSetByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 142 · prototype

```
const TSet<int32> * Chaos::FClothingSimulationCloth::GetVertexSetByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111968)

Комментарий исходника

```
Return the vertex set  of the specified property name if it exists and is available on the current LOD.
```

<a id="sym-112738"></a>

## Chaos::FClothingSimulationCloth::GetPropertyString

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 143 · prototype

```
FString Chaos::FClothingSimulationCloth::GetPropertyString(const FClothingSimulationSolver * Solver,const FName & Name) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111961)

<a id="sym-112739"></a>

## Chaos::FClothingSimulationCloth::GetTethers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 145 · prototype

```
const TArray<TConstArrayView<TTuple<int32,int32,float>>> & Chaos::FClothingSimulationCloth::GetTethers(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111969)

Комментарий исходника

```
Return the current LOD tethers.
```

<a id="sym-112740"></a>

## Chaos::FClothingSimulationCloth::GetReferenceBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 147 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetReferenceBoneIndex() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111970)

Комментарий исходника

```
Return the reference bone index for this cloth.
```

<a id="sym-112741"></a>

## Chaos::FClothingSimulationCloth::GetReferenceSpaceTransform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 149 · function

```
const FRigidTransform3 & Chaos::FClothingSimulationCloth::GetReferenceSpaceTransform() const
```

Границы Ctags · строки 149–149

```
149 Возвращает ReferenceSpaceTransform
```

<a id="sym-112742"></a>

## Chaos::FClothingSimulationCloth::GetCurrentMorphTargetIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 150 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetCurrentMorphTargetIndex(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111971)

<a id="sym-112743"></a>

## Chaos::FClothingSimulationCloth::GetCurrentMorphTargetWeight

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 151 · prototype

```
FRealSingle Chaos::FClothingSimulationCloth::GetCurrentMorphTargetWeight(const FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111972)

<a id="sym-112744"></a>

## Chaos::FClothingSimulationCloth::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 152 · prototype

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllMorphTargetNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111973)

<a id="sym-112745"></a>

## Chaos::FClothingSimulationCloth::GetAllAccessoryMeshNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 153 · prototype

```
TSet<FName> Chaos::FClothingSimulationCloth::GetAllAccessoryMeshNames() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111974)

<a id="sym-112746"></a>

## Chaos::FClothingSimulationCloth::GetTimeSinceLastTeleport

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 155 · function

```
FRealSingle Chaos::FClothingSimulationCloth::GetTimeSinceLastTeleport() const
```

AST · строки 155–155

```
155 Возвращает TimeSinceLastTeleport
```

<a id="sym-112747"></a>

## Chaos::FClothingSimulationCloth::GetTimeSinceLastReset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 156 · function

```
FRealSingle Chaos::FClothingSimulationCloth::GetTimeSinceLastReset() const
```

AST · строки 156–156

```
156 Возвращает TimeSinceLastReset
```

<a id="sym-112748"></a>

## Chaos::FClothingSimulationCloth::Add

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 161 · prototype

```
void Chaos::FClothingSimulationCloth::Add(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111951)

Комментарий исходника

```
---- Solver interface ----
```

<a id="sym-112749"></a>

## Chaos::FClothingSimulationCloth::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 162 · prototype

```
void Chaos::FClothingSimulationCloth::Remove(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111952)

<a id="sym-112750"></a>

## Chaos::FClothingSimulationCloth::PreUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 164 · prototype

```
void Chaos::FClothingSimulationCloth::PreUpdate(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111975)

<a id="sym-112751"></a>

## Chaos::FClothingSimulationCloth::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 165 · prototype

```
void Chaos::FClothingSimulationCloth::Update(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111976)

<a id="sym-112752"></a>

## Chaos::FClothingSimulationCloth::PostUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 166 · prototype

```
void Chaos::FClothingSimulationCloth::PostUpdate(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111977)

<a id="sym-112753"></a>

## Chaos::FClothingSimulationCloth::UpdateFromCache

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 168 · prototype

```
void Chaos::FClothingSimulationCloth::UpdateFromCache(const FClothingSimulationCacheData & CacheData)
```

[Разбор связанной реализации](symbols-0112.md#sym-111978)

<a id="sym-112754"></a>

## Chaos::FClothingSimulationCloth::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 170 · prototype

```
void Chaos::FClothingSimulationCloth::ApplyPreSimulationTransforms(FClothingSimulationSolver * Solver,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-0112.md#sym-111979)

<a id="sym-112755"></a>

## Chaos::FClothingSimulationCloth::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 171 · prototype

```
void Chaos::FClothingSimulationCloth::PreSubstep(FClothingSimulationSolver * Solver,const Softs::FSolverReal InterpolationAlpha)
```

[Разбор связанной реализации](symbols-0112.md#sym-111980)

<a id="sym-112756"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 175 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseGeodesicTethers,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112757"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 176 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MassMode,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112758"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 177 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MinPerParticleMass,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112759"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 178 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MassValue,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112760"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 180 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseGravityOverride,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112761"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 181 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(GravityOverride,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112762"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 182 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(GravityScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112763"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 184 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(VelocityScaleSpace,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112764"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 185 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(LinearVelocityScale,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112765"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 186 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(AngularVelocityScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112766"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 187 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxVelocityScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112767"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 188 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxLinearVelocity,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112768"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 189 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxLinearAcceleration,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112769"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 190 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxAngularVelocity,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112770"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 191 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxAngularAcceleration,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112771"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 192 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(FictitiousAngularScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112772"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 193 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(FictitiousForcesModel,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112773"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 195 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UsePointBasedWindModel,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112774"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 197 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DampingCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112775"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 198 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(LocalDampingCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112776"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 200 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(CollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112777"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 201 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(FrictionCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112778"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 202 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseCCD,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112779"></a>

## Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 204 · prototype

```
Chaos::FClothingSimulationCloth::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(KinematicVertices3D,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-112780"></a>

## Chaos::FClothingSimulationCloth::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 207 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetNumParticles(int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111953)

<a id="sym-112781"></a>

## Chaos::FClothingSimulationCloth::GetParticleRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCloth.h, строка 208 · prototype

```
int32 Chaos::FClothingSimulationCloth::GetParticleRangeId(const FClothingSimulationSolver * Solver,int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111954)

<a id="sym-112782"></a>

## Chaos::FLevelSetCollisionData::FLevelSetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 31 · function

```
Chaos::FLevelSetCollisionData::FLevelSetCollisionData(const TSharedPtr<Chaos::FLevelSet,ESPMode::ThreadSafe> & InLevelSet,const FTransform & InTransform,int32 InBoneIndex)
```

AST · строки 31–35

```
32 Инициализирует — : LevelSet(InLevelSet) , Transform(InTransform) , BoneIndex(InBoneIndex)
35 Пустое тело функции.
```

<a id="sym-112783"></a>

## Chaos::FSkinnedLevelSetCollisionData::FSkinnedLevelSetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 44 · function

```
Chaos::FSkinnedLevelSetCollisionData::FSkinnedLevelSetCollisionData(const TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> & InWeightedLevelSet,int32 InBoneIndex,TArray<int32> && InMappedSkinnedBones)
```

AST · строки 44–48

```
45 Инициализирует — : WeightedLevelSet(InWeightedLevelSet) , BoneIndex(InBoneIndex) , MappedSkinnedBones(MoveTemp(InMappedSkinnedBones))
48 Пустое тело функции.
```

<a id="sym-112784"></a>

## Chaos::FMLLevelSetCollisionData::FMLLevelSetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 57 · function

```
Chaos::FMLLevelSetCollisionData::FMLLevelSetCollisionData(const TSharedPtr<Chaos::FMLLevelSet> & InMLLevelSet,int32 InBoneIndex,TArray<int32> && InMappedActiveBoneIndices)
```

AST · строки 57–61

```
58 Инициализирует — : MLLevelSet(InMLLevelSet) , BoneIndex(InBoneIndex) , MappedActiveBoneIndices(MoveTemp(InMappedActiveBoneIndices))
61 Пустое тело функции.
```

<a id="sym-112785"></a>

## Chaos::FSkinnedTriangleMeshCollisionData::FSkinnedTriangleMeshCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 70 · function

```
Chaos::FSkinnedTriangleMeshCollisionData::FSkinnedTriangleMeshCollisionData(const TRefCountPtr<Chaos::FSkinnedTriangleMesh> & InSkinnedTriangleMesh,int32 InBoneIndex,TArray<int32> && InMappedSkinnedBones)
```

AST · строки 70–74

```
71 Инициализирует — : SkinnedTriangleMesh(InSkinnedTriangleMesh) , BoneIndex(InBoneIndex) , MappedSkinnedBones(MoveTemp(InMappedSkinnedBones))
74 Пустое тело функции.
```

<a id="sym-112786"></a>

## Chaos::FClothCollisionDataExtended::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 84 · function

```
void Chaos::FClothCollisionDataExtended::Reset()
```

AST · строки 84–90

```
86 Вызывает LevelSets.Reset()
87 Вызывает SkinnedLevelSets.Reset()
88 Вызывает MLLevelSets.Reset()
89 Вызывает SkinnedTriangleMeshes.Reset()
```

<a id="sym-112787"></a>

## Chaos::FClothingSimulationCollider::FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 105 · prototype

```
Chaos::FClothingSimulationCollider::FClothingSimulationCollider(const UPhysicsAsset * InPhysicsAsset,const FReferenceSkeleton * InReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0113.md#sym-112006)

<a id="sym-112788"></a>

## Chaos::FClothingSimulationCollider::~FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 106 · prototype

```
Chaos::FClothingSimulationCollider::~FClothingSimulationCollider()
```

[Разбор связанной реализации](symbols-0113.md#sym-112007)

<a id="sym-112789"></a>

## Chaos::FClothingSimulationCollider::FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 108 · prototype

```
Chaos::FClothingSimulationCollider::FClothingSimulationCollider(const FClothingSimulationCollider &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112790"></a>

## Chaos::FClothingSimulationCollider::FClothingSimulationCollider

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 109 · prototype

```
Chaos::FClothingSimulationCollider::FClothingSimulationCollider(FClothingSimulationCollider &&)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112791"></a>

## Chaos::FClothingSimulationCollider::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 110 · prototype

```
FClothingSimulationCollider & Chaos::FClothingSimulationCollider::operator =(const FClothingSimulationCollider &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112792"></a>

## Chaos::FClothingSimulationCollider::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 111 · prototype

```
FClothingSimulationCollider & Chaos::FClothingSimulationCollider::operator =(FClothingSimulationCollider &&)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112793"></a>

## Chaos::FClothingSimulationCollider::GetNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 113 · prototype

```
int32 Chaos::FClothingSimulationCollider::GetNumGeometries() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112008)

<a id="sym-112794"></a>

## Chaos::FClothingSimulationCollider::GetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 116 · prototype

```
FClothCollisionData Chaos::FClothingSimulationCollider::GetCollisionData(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112009)

Комментарий исходника

```
Return source (untransformed) collision data for LODless, external and active LODs.
```

<a id="sym-112795"></a>

## Chaos::FClothingSimulationCollider::SetCollisionData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 120 · function

```
void Chaos::FClothingSimulationCollider::SetCollisionData(const FClothCollisionData * InCollisionData)
```

Выполняет присваивание CollisionData из InCollisionData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в CollisionData значение InCollisionData
```

<a id="sym-112796"></a>

## Chaos::FClothingSimulationCollider::Add

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 124 · prototype

```
void Chaos::FClothingSimulationCollider::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112015)

Комментарий исходника

```
---- Cloth interface ----
```

<a id="sym-112797"></a>

## Chaos::FClothingSimulationCollider::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 125 · prototype

```
void Chaos::FClothingSimulationCollider::Remove(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112016)

<a id="sym-112798"></a>

## Chaos::FClothingSimulationCollider::PreUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 127 · prototype

```
void Chaos::FClothingSimulationCollider::PreUpdate(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112017)

<a id="sym-112799"></a>

## Chaos::FClothingSimulationCollider::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 128 · prototype

```
void Chaos::FClothingSimulationCollider::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112018)

<a id="sym-112800"></a>

## Chaos::FClothingSimulationCollider::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 129 · prototype

```
void Chaos::FClothingSimulationCollider::ResetStartPose(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112019)

<a id="sym-112801"></a>

## Chaos::FClothingSimulationCollider::GetCollisionTranslations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 134 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCollider::GetCollisionTranslations(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

Комментарий исходника

```
---- Debugging and visualization functions ----
Return current active LOD collision particles translations, not thread safe, to use after solver update.
```

<a id="sym-112802"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRotations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 137 · prototype

```
TConstArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationCollider::GetCollisionRotations(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112021)

Комментарий исходника

```
Return current active LOD collision particles rotations, not thread safe, to use after solver update.
```

<a id="sym-112803"></a>

## Chaos::FClothingSimulationCollider::GetOldCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 140 · prototype

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationCollider::GetOldCollisionTransforms(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112022)

Комментарий исходника

```
Return current active LOD previous frame collision particles transforms, not thread safe, to use after solver update.
```

<a id="sym-112804"></a>

## Chaos::FClothingSimulationCollider::GetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 143 · prototype

```
TConstArrayView<FImplicitObjectPtr> Chaos::FClothingSimulationCollider::GetCollisionGeometry(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112023)

Комментарий исходника

```
Return current active LOD collision geometries, not thread safe, to use after solver update.
```

<a id="sym-112805"></a>

## Chaos::FClothingSimulationCollider::GetCollisionStatus

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 146 · prototype

```
TConstArrayView<bool> Chaos::FClothingSimulationCollider::GetCollisionStatus(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112024)

Комментарий исходника

```
Return whether the collision has been hit by a particle during CCD.
```

<a id="sym-112806"></a>

## Chaos::FClothingSimulationCollider::ExtractPhysicsAssetCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 150 · prototype

```
void Chaos::FClothingSimulationCollider::ExtractPhysicsAssetCollision(const UPhysicsAsset * PhysicsAsset,const FReferenceSkeleton * ReferenceSkeleton,FClothCollisionData & ClothCollisionData,FClothCollisionDataExtended & ClothCollisionDataExtended,TArray<int32> & UsedBoneIndices,TArray<int32> & UsedSubBoneIndices,bool bUseSphylOnly=false,bool bSkipMissingBones=false)
```

[Разбор связанной реализации](symbols-0113.md#sym-112010)

Комментарий исходника

```
Extract all collisions from the physics asset into a more cloth friendly format
```

<a id="sym-112807"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 161 · prototype

```
int32 Chaos::FClothingSimulationCollider::GetCollisionRangeId(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112013)

Комментарий исходника

```
Return the collision particle range ID for the specified type if valid. If ECollisionDataType::LODs is asked, then the offset returned is for the current LOD.
```

<a id="sym-112808"></a>

## Chaos::FClothingSimulationCollider::GetNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 164 · prototype

```
int32 Chaos::FClothingSimulationCollider::GetNumGeometries(int32 InSlotIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112011)

<a id="sym-112809"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 167 · prototype

```
int32 Chaos::FClothingSimulationCollider::GetCollisionRangeId(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,int32 InSlotIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112012)

Комментарий исходника

```
Return the collision particle range ID for the specified slot being LODLess, external, or any of the LODs collision.
```

<a id="sym-112810"></a>

## Chaos::FClothingSimulationCollider::GetCollisionRangeIdAndNumGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 170 · prototype

```
bool Chaos::FClothingSimulationCollider::GetCollisionRangeIdAndNumGeometries(const FClothingSimulationSolver * Solver,const FClothingSimulationCloth * Cloth,ECollisionDataType CollisionDataType,int32 & OutCollisionRangeId,int32 & OutNumGeometries) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112014)

Комментарий исходника

```
Return the collision particle  range ID and number of geometries for the specified type if valid. If ECollisionDataType::LODs is asked, then the offset returned is for the current LOD.
```

<a id="sym-112811"></a>

## ENUM_RANGE_BY_COUNT

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationCollider.h, строка 192 · prototype

```
ENUM_RANGE_BY_COUNT(Chaos::FClothingSimulationCollider::ECollisionDataType,Chaos::FClothingSimulationCollider::ECollisionDataType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-112812"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 24 · prototype

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig()
```

[Разбор связанной реализации](symbols-0113.md#sym-112025)

<a id="sym-112813"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 25 · prototype

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig(const TArray<TSharedPtr<const FManagedArrayCollection>> & InPropertyCollections)
```

[Разбор связанной реализации](symbols-0113.md#sym-112026)

<a id="sym-112814"></a>

## Chaos::FClothingSimulationConfig::~FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 27 · prototype

```
Chaos::FClothingSimulationConfig::~FClothingSimulationConfig()
```

[Разбор связанной реализации](symbols-0113.md#sym-112027)

<a id="sym-112815"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 29 · prototype

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig(const FClothingSimulationConfig &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112816"></a>

## Chaos::FClothingSimulationConfig::FClothingSimulationConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 30 · prototype

```
Chaos::FClothingSimulationConfig::FClothingSimulationConfig(FClothingSimulationConfig &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112817"></a>

## Chaos::FClothingSimulationConfig::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 31 · prototype

```
FClothingSimulationConfig & Chaos::FClothingSimulationConfig::operator =(const FClothingSimulationConfig &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112818"></a>

## Chaos::FClothingSimulationConfig::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 32 · prototype

```
FClothingSimulationConfig & Chaos::FClothingSimulationConfig::operator =(FClothingSimulationConfig &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112819"></a>

## Chaos::FClothingSimulationConfig::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 40 · prototype

```
void Chaos::FClothingSimulationConfig::Initialize(const UChaosClothConfig * ClothConfig,const UChaosClothSharedSimConfig * ClothSharedConfig,bool bUseLegacyConfig=false)
```

[Разбор связанной реализации](symbols-0113.md#sym-112028)

Комментарий исходника

```
Initialize configuration from cloth config UObjects.
@param ClothConfig The cloth config UObject.
@param ClothSharedConfig The cloth solver shared config UObject.
@param bUseLegacyConfig Whether to make the config a legacy cloth config, so that the constraints disable themselves with missing masks, ...etc.
```

<a id="sym-112820"></a>

## Chaos::FClothingSimulationConfig::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 48 · prototype

```
void Chaos::FClothingSimulationConfig::Initialize(const TArray<TSharedPtr<const FManagedArrayCollection>> & InPropertyCollections,bool bForceDirty=false,int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0113.md#sym-112029)

Комментарий исходника

```
Initialize config from an array of property collections (one per LOD).
@param InPropertyCollections The cloth source property collections to initialize from.
@param bForceDirty Whether to force the initialization even if the source property collections haven't changed.
@param LODIndex The index of the LOD to replace, or INDEX_NONE to replace all LODs.
```

<a id="sym-112821"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 51 · prototype

```
const Softs::FCollectionPropertyConstFacade & Chaos::FClothingSimulationConfig::GetProperties(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112030)

Комментарий исходника

```
Return a property collection facade for reading properties from this configuration.
```

<a id="sym-112822"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 52 · function

```
const Softs::FCollectionPropertyConstFacade & Chaos::FClothingSimulationConfig::GetProperties() const
```

Границы Ctags · строки 52–56

```
54 Вызывает ensureMsgf(bIsLegacySingleLOD, TEXT("LODIndex-less version should only be used with legacy single LOD configs."))
55 Возвращает GetProperties(0)
```

<a id="sym-112823"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 59 · prototype

```
Softs::FCollectionPropertyFacade & Chaos::FClothingSimulationConfig::GetProperties(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0113.md#sym-112031)

Комментарий исходника

```
Return a property collection facade for setting properties for this configuration.
```

<a id="sym-112824"></a>

## Chaos::FClothingSimulationConfig::GetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 60 · function

```
Softs::FCollectionPropertyFacade & Chaos::FClothingSimulationConfig::GetProperties()
```

Границы Ctags · строки 60–64

```
62 Вызывает ensureMsgf(bIsLegacySingleLOD, TEXT("LODIndex-less version should only be used with legacy single LOD configs."))
63 Возвращает GetProperties(0)
```

<a id="sym-112825"></a>

## Chaos::FClothingSimulationConfig::GetPropertyCollection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 67 · function

```
TSharedPtr<const FManagedArrayCollection> Chaos::FClothingSimulationConfig::GetPropertyCollection(int32 LODIndex) const
```

AST · строки 67–71

```
69 Возвращает bIsLegacySingleLOD ? TSharedPtr<const FManagedArrayCollection>(PropertyCollections[0]) : TSharedPtr<const FManagedArrayCollection>(PropertyCollections[LODIndex])
```

<a id="sym-112826"></a>

## Chaos::FClothingSimulationConfig::GetPropertyCollection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 72 · function

```
TSharedPtr<const FManagedArrayCollection> Chaos::FClothingSimulationConfig::GetPropertyCollection() const
```

AST · строки 72–76

```
74 Вызывает ensureMsgf(bIsLegacySingleLOD, TEXT("LODIndex-less version should only be used with legacy single LOD configs."))
75 Возвращает GetPropertyCollection(0)
```

<a id="sym-112827"></a>

## Chaos::FClothingSimulationConfig::IsLegacySingleLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 78 · function

```
bool Chaos::FClothingSimulationConfig::IsLegacySingleLOD() const
```

AST · строки 78–78

```
78 Возвращает bIsLegacySingleLOD
```

<a id="sym-112828"></a>

## Chaos::FClothingSimulationConfig::GetNumLODs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 79 · function

```
int32 Chaos::FClothingSimulationConfig::GetNumLODs() const
```

Возвращает результат PropertyCollections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает PropertyCollections.Num()
```

<a id="sym-112829"></a>

## Chaos::FClothingSimulationConfig::IsValidLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 80 · function

```
bool Chaos::FClothingSimulationConfig::IsValidLOD(int32 LODIndex) const
```

AST · строки 80–83

```
82 Возвращает bIsLegacySingleLOD ? true : Properties.IsValidIndex(LODIndex)
```

<a id="sym-112830"></a>

## Chaos::FClothingSimulationConfig::ForAllProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 86 · function

```
void Chaos::FClothingSimulationConfig::ForAllProperties(FunctionType Func)
```

AST · строки 86–92

```
88 Перебор — for (TUniquePtr<Softs::FCollectionPropertyMutableFacade>& Property : Properties)
90   Вызывает Func((Softs::FCollectionPropertyFacade&)(*Property))
```

<a id="sym-112831"></a>

## Chaos::FClothingSimulationConfig::ForAllProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationConfig.h, строка 95 · function

```
void Chaos::FClothingSimulationConfig::ForAllProperties(FunctionType Func) const
```

AST · строки 95–101

```
97 Перебор — for (const TUniquePtr<Softs::FCollectionPropertyMutableFacade>& Property : Properties)
99   Вызывает Func((Softs::FCollectionPropertyConstFacade&)(*Property))
```

<a id="sym-112832"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::FClothingSimulationDefaultAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 16 · prototype

```
UE_API Chaos::FClothingSimulationDefaultAccessoryMesh::FClothingSimulationDefaultAccessoryMesh(const FClothingSimulationMesh & InMesh,const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0113.md#sym-112032)

<a id="sym-112833"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::~FClothingSimulationDefaultAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 18 · prototype

```
UE_API Chaos::FClothingSimulationDefaultAccessoryMesh::~FClothingSimulationDefaultAccessoryMesh()
```

[Разбор связанной реализации](symbols-0113.md#sym-112033)

<a id="sym-112834"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 20 · function

```
const FClothingSimulationMesh & Chaos::FClothingSimulationDefaultAccessoryMesh::GetMesh() const
```

Границы Ctags · строки 20–23

```
22 Возвращает Mesh
```

<a id="sym-112835"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 25 · function

```
int32 Chaos::FClothingSimulationDefaultAccessoryMesh::GetLODIndex() const
```

AST · строки 25–28

```
27 Возвращает LODIndex
```

<a id="sym-112836"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 31 · prototype

```
UE_API int32 Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112034)

Комментарий исходника

```
Return the number of points.
```

<a id="sym-112837"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 34 · prototype

```
UE_API int32 Chaos::FClothingSimulationDefaultAccessoryMesh::GetNumPatternPoints() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112035)

Комментарий исходника

```
Return the number of pattern points (2d, unwelded).
```

<a id="sym-112838"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 37 · prototype

```
UE_API TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetPositions() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112036)

Комментарий исходника

```
Return the source mesh positions (pre-skinning).
```

<a id="sym-112839"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 40 · prototype

```
UE_API TConstArrayView<FVector2f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetPatternPositions() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112037)

Комментарий исходника

```
Return the source mesh 2d pattern positions.
```

<a id="sym-112840"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 43 · prototype

```
UE_API TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetNormals() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112038)

Комментарий исходника

```
Return the source mesh normals (pre-skinning).
```

<a id="sym-112841"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 46 · prototype

```
UE_API TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationDefaultAccessoryMesh::GetBoneData() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112039)

Комментарий исходника

```
Return the bone data containing bone weights and influences.
```

<a id="sym-112842"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::FindMorphTargetByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 49 · prototype

```
UE_API int32 Chaos::FClothingSimulationDefaultAccessoryMesh::FindMorphTargetByName(const FString & Name) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112040)

Комментарий исходника

```
Return the MorphTargetIndex for a given Morph Target Name, if it exists.
```

<a id="sym-112843"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 52 · prototype

```
UE_API TConstArrayView<FString> Chaos::FClothingSimulationDefaultAccessoryMesh::GetAllMorphTargetNames() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112041)

Комментарий исходника

```
Get a list of all MorphTargets. (Index matches FindMorphTargetByName)
```

<a id="sym-112844"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetPositionDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 55 · prototype

```
UE_API TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetPositionDeltas(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112042)

Комментарий исходника

```
Get all Morph Target position deltas for a given MorphTargetIndex (e.g., index returned by FindMorphTargetByName). Deltas index back to Positions via MorphTargetIndices
```

<a id="sym-112845"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 58 · prototype

```
UE_API TConstArrayView<FVector3f> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetTangentZDeltas(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112043)

Комментарий исходника

```
Get all Morph Target tangent z (normal) deltas for a given MorphTargetIndex (e.g., index returned by FindMorphTargetByName). Deltas index back to Normals via MorphTargetIndices
```

<a id="sym-112846"></a>

## Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationDefaultAccessoryMesh.h, строка 61 · prototype

```
UE_API TConstArrayView<int32> Chaos::FClothingSimulationDefaultAccessoryMesh::GetMorphTargetIndices(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112044)

Комментарий исходника

```
Get all Morph Target indices for a given MorphTargetIndex (e.g., index returned by FindMorphTargetByName). These indices can map MorphTargetDeltas back to Positions.
```

<a id="sym-112847"></a>

## UChaosClothingSimulationFactory::CreateSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 14 · prototype

```
IClothingSimulationInterface * UChaosClothingSimulationFactory::CreateSimulation() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112045)

<a id="sym-112848"></a>

## UChaosClothingSimulationFactory::DestroySimulation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 15 · prototype

```
void UChaosClothingSimulationFactory::DestroySimulation(IClothingSimulationInterface * InSimulation) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112046)

<a id="sym-112849"></a>

## UChaosClothingSimulationFactory::SupportsAsset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 16 · prototype

```
bool UChaosClothingSimulationFactory::SupportsAsset(const UClothingAssetBase * InAsset) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112047)

<a id="sym-112850"></a>

## UChaosClothingSimulationFactory::SupportsRuntimeInteraction

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 18 · prototype

```
bool UChaosClothingSimulationFactory::SupportsRuntimeInteraction() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112048)

<a id="sym-112851"></a>

## UChaosClothingSimulationFactory::CreateInteractor

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 19 · prototype

```
UClothingSimulationInteractor * UChaosClothingSimulationFactory::CreateInteractor()
```

[Разбор связанной реализации](symbols-0113.md#sym-112049)

<a id="sym-112852"></a>

## UChaosClothingSimulationFactory::GetClothConfigClasses

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 21 · prototype

```
TArrayView<const TSubclassOf<UClothConfigBase>> UChaosClothingSimulationFactory::GetClothConfigClasses() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112050)

<a id="sym-112853"></a>

## UChaosClothingSimulationFactory::GetWeightMapTargetEnum

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationFactory.h, строка 22 · prototype

```
const UEnum * UChaosClothingSimulationFactory::GetWeightMapTargetEnum() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112051)

<a id="sym-112854"></a>

## UChaosClothingInteractor::Sync

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 38 · prototype

```
void UChaosClothingInteractor::Sync(IClothingSimulationInterface * Simulation)
```

[Разбор связанной реализации](symbols-0113.md#sym-112052)

<a id="sym-112855"></a>

## UChaosClothingInteractor::SetMaterialLinear

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 41 · prototype

```
void UChaosClothingInteractor::SetMaterialLinear(float EdgeStiffness=1.f,float BendingStiffness=1.f,float AreaStiffness=1.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112053)

<a id="sym-112856"></a>

## UChaosClothingInteractor::SetMaterial

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 44 · prototype

```
void UChaosClothingInteractor::SetMaterial(FVector2D EdgeStiffness=FVector2D (1.f,1.f),FVector2D BendingStiffness=FVector2D (1.f,1.f),FVector2D AreaStiffness=FVector2D (1.f,1.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112055)

<a id="sym-112857"></a>

## UChaosClothingInteractor::SetMaterialBuckling

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 47 · prototype

```
void UChaosClothingInteractor::SetMaterialBuckling(FVector2D BucklingRatio=FVector2D (0.f,0.f),FVector2D BucklingStiffness=FVector2D (1.f,1.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112057)

<a id="sym-112858"></a>

## UChaosClothingInteractor::SetLongRangeAttachmentLinear

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 50 · prototype

```
void UChaosClothingInteractor::SetLongRangeAttachmentLinear(float TetherStiffness=1.f,float TetherScale=1.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112059)

<a id="sym-112859"></a>

## UChaosClothingInteractor::SetLongRangeAttachment

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 53 · prototype

```
void UChaosClothingInteractor::SetLongRangeAttachment(FVector2D TetherStiffness=FVector2D (1.f,1.f),FVector2D TetherScale=FVector2D (1.f,1.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112061)

<a id="sym-112860"></a>

## UChaosClothingInteractor::SetCollision

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 56 · prototype

```
void UChaosClothingInteractor::SetCollision(float CollisionThickness=1.f,float FrictionCoefficient=0.8f,bool bUseCCD=false,float SelfCollisionThickness=2.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112063)

<a id="sym-112861"></a>

## UChaosClothingInteractor::SetBackstop

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 59 · prototype

```
void UChaosClothingInteractor::SetBackstop(bool bEnabled=true)
```

[Разбор связанной реализации](symbols-0113.md#sym-112065)

<a id="sym-112862"></a>

## UChaosClothingInteractor::SetDamping

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 62 · prototype

```
void UChaosClothingInteractor::SetDamping(float DampingCoefficient=0.01f,float LocalDampingCoefficient=0.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112067)

<a id="sym-112863"></a>

## UChaosClothingInteractor::SetAerodynamics

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 66 · prototype

```
void UChaosClothingInteractor::SetAerodynamics(float DragCoefficient=0.07f,float LiftCoefficient=0.035f,FVector WindVelocity=FVector (0.f,0.f,0.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112069)

Комментарий исходника

```
Deprecated. This function cannot set different Low and High values for the Drag and Lift weight maps. Use SetWind instead.
```

<a id="sym-112864"></a>

## UChaosClothingInteractor::SetWind

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 69 · prototype

```
void UChaosClothingInteractor::SetWind(FVector2D Drag=FVector2D (0.07f,0.5f),FVector2D Lift=FVector2D (0.07f,0.5f),float AirDensity=1.225e-6f,FVector WindVelocity=FVector (0.f,0.f,0.f),FVector2D OuterDrag=FVector2D (0.07f,0.5f),FVector2D OuterLift=FVector2D (0.07,0.5f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112071)

<a id="sym-112865"></a>

## UChaosClothingInteractor::SetPressure

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 72 · prototype

```
void UChaosClothingInteractor::SetPressure(FVector2D Pressure=FVector2D (0.f,1.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112073)

<a id="sym-112866"></a>

## UChaosClothingInteractor::SetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 75 · prototype

```
void UChaosClothingInteractor::SetGravity(float GravityScale=1.f,bool bIsGravityOverridden=false,FVector GravityOverride=FVector (0.f,0.f,-981.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112075)

<a id="sym-112867"></a>

## UChaosClothingInteractor::SetAnimDriveLinear

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 78 · prototype

```
void UChaosClothingInteractor::SetAnimDriveLinear(float AnimDriveStiffness=0.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112077)

<a id="sym-112868"></a>

## UChaosClothingInteractor::SetAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 81 · prototype

```
void UChaosClothingInteractor::SetAnimDrive(FVector2D AnimDriveStiffness=FVector2D (0.f,1.f),FVector2D AnimDriveDamping=FVector2D (0.f,1.f))
```

[Разбор связанной реализации](symbols-0113.md#sym-112079)

<a id="sym-112869"></a>

## UChaosClothingInteractor::SetVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 84 · prototype

```
void UChaosClothingInteractor::SetVelocityScale(FVector LinearVelocityScale=FVector (0.75f,0.75f,0.75f),float AngularVelocityScale=0.75f,float FictitiousAngularScale=1.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112081)

<a id="sym-112870"></a>

## UChaosClothingInteractor::SetVelocityClamps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 87 · prototype

```
void UChaosClothingInteractor::SetVelocityClamps(bool bEnableLinearVelocityClamping=false,FVector MaxLinearVelocity=FVector (1000.,1000.,1000.),bool bEnableLinearAccelerationClamping=false,FVector MaxLinearAcceleration=FVector (60000.,60000.,60000.),bool bEnableAngularVelocityClamping=false,float MaxAngularVelocity=200.f,bool bEnableAngularAccelerationClamping=false,float MaxAngularAcceleration=12000.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112083)

<a id="sym-112871"></a>

## UChaosClothingInteractor::ResetAndTeleport

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 93 · prototype

```
void UChaosClothingInteractor::ResetAndTeleport(bool bReset=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-0113.md#sym-112085)

<a id="sym-112872"></a>

## UChaosClothingSimulationInteractor::Sync

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 107 · prototype

```
void UChaosClothingSimulationInteractor::Sync(IClothingSimulationInterface * InSimulation,const IClothingSimulationContext * InContext)
```

[Разбор связанной реализации](symbols-0113.md#sym-112088)

Комментарий исходника

```
UClothingSimulationInteractor interface
```

<a id="sym-112873"></a>

## UChaosClothingSimulationInteractor::PhysicsAssetUpdated

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 109 · prototype

```
void UChaosClothingSimulationInteractor::PhysicsAssetUpdated()
```

[Разбор связанной реализации](symbols-0113.md#sym-112089)

<a id="sym-112874"></a>

## UChaosClothingSimulationInteractor::ClothConfigUpdated

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 110 · prototype

```
void UChaosClothingSimulationInteractor::ClothConfigUpdated()
```

[Разбор связанной реализации](symbols-0113.md#sym-112091)

<a id="sym-112875"></a>

## UChaosClothingSimulationInteractor::SetAnimDriveSpringStiffness

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 111 · prototype

```
void UChaosClothingSimulationInteractor::SetAnimDriveSpringStiffness(float Stiffness)
```

[Разбор связанной реализации](symbols-0113.md#sym-112093)

<a id="sym-112876"></a>

## UChaosClothingSimulationInteractor::EnableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 112 · prototype

```
void UChaosClothingSimulationInteractor::EnableGravityOverride(const FVector & Gravity)
```

[Разбор связанной реализации](symbols-0113.md#sym-112094)

<a id="sym-112877"></a>

## UChaosClothingSimulationInteractor::DisableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 113 · prototype

```
void UChaosClothingSimulationInteractor::DisableGravityOverride()
```

[Разбор связанной реализации](symbols-0113.md#sym-112096)

<a id="sym-112878"></a>

## UChaosClothingSimulationInteractor::SetNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 114 · prototype

```
void UChaosClothingSimulationInteractor::SetNumIterations(int32 NumIterations=1)
```

[Разбор связанной реализации](symbols-0113.md#sym-112098)

<a id="sym-112879"></a>

## UChaosClothingSimulationInteractor::SetMaxNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 115 · prototype

```
void UChaosClothingSimulationInteractor::SetMaxNumIterations(int32 MaxNumIterations=10)
```

[Разбор связанной реализации](symbols-0113.md#sym-112100)

<a id="sym-112880"></a>

## UChaosClothingSimulationInteractor::SetNumSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 116 · prototype

```
void UChaosClothingSimulationInteractor::SetNumSubsteps(int32 NumSubsteps=1)
```

[Разбор связанной реализации](symbols-0113.md#sym-112102)

<a id="sym-112881"></a>

## UChaosClothingSimulationInteractor::CreateClothingInteractor

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationInteractor.h, строка 119 · prototype

```
UClothingInteractor * UChaosClothingSimulationInteractor::CreateClothingInteractor()
```

[Разбор связанной реализации](symbols-0113.md#sym-112104)

<a id="sym-112882"></a>

## Chaos::FClothingSimulationMesh::FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 27 · prototype

```
UE_API Chaos::FClothingSimulationMesh::FClothingSimulationMesh(const FString & InDebugName)
```

[Разбор связанной реализации](symbols-0113.md#sym-112105)

<a id="sym-112883"></a>

## Chaos::FClothingSimulationMesh::~FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 29 · prototype

```
UE_API Chaos::FClothingSimulationMesh::~FClothingSimulationMesh()
```

[Разбор связанной реализации](symbols-0113.md#sym-112106)

<a id="sym-112884"></a>

## Chaos::FClothingSimulationMesh::FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 31 · prototype

```
Chaos::FClothingSimulationMesh::FClothingSimulationMesh(const FClothingSimulationMesh &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112885"></a>

## Chaos::FClothingSimulationMesh::FClothingSimulationMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 32 · prototype

```
Chaos::FClothingSimulationMesh::FClothingSimulationMesh(FClothingSimulationMesh &&)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112886"></a>

## Chaos::FClothingSimulationMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 33 · prototype

```
FClothingSimulationMesh & Chaos::FClothingSimulationMesh::operator =(const FClothingSimulationMesh &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112887"></a>

## Chaos::FClothingSimulationMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 34 · prototype

```
FClothingSimulationMesh & Chaos::FClothingSimulationMesh::operator =(FClothingSimulationMesh &&)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112888"></a>

## Chaos::FClothingSimulationMesh::GetDebugName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 37 · function

```
const FString & Chaos::FClothingSimulationMesh::GetDebugName() const
```

Границы Ctags · строки 37–37

```
37 Возвращает DebugName
```

<a id="sym-112889"></a>

## Chaos::FClothingSimulationMesh::GetDebugName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 39 · function

```
const FString & Chaos::FClothingSimulationMesh::GetDebugName() const
```

Границы Ctags · строки 39–39

```
39 Возвращает FText::GetEmpty().ToString()
```

<a id="sym-112890"></a>

## Chaos::FClothingSimulationMesh::GetReferenceBoneName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 41 · function

```
FName Chaos::FClothingSimulationMesh::GetReferenceBoneName() const
```

AST · строки 41–48

```
43 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
44   Возвращает ReferenceBoneName
45   Ветка препроцессора — #else
46     Возвращает NAME_None
```

<a id="sym-112891"></a>

## Chaos::FClothingSimulationMesh::GetNumLODs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 51 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetNumLODs() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112892"></a>

## Chaos::FClothingSimulationMesh::GetLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 54 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetLODIndex() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112893"></a>

## Chaos::FClothingSimulationMesh::GetLODIndexFromOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 57 · function

```
int32 Chaos::FClothingSimulationMesh::GetLODIndexFromOwnerLODIndex(int32 OwnerLODIndex) const
```

AST · строки 57–62

```
61 Возвращает IsValidLODIndex(OwnerLODIndex) ? OwnerLODIndex : INDEX_NONE
```

<a id="sym-112894"></a>

## Chaos::FClothingSimulationMesh::GetOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 65 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetOwnerLODIndex(int32 LODIndex) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112895"></a>

## Chaos::FClothingSimulationMesh::IsValidLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 68 · prototype

```
bool Chaos::FClothingSimulationMesh::IsValidLODIndex(int32 LODIndex) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112896"></a>

## Chaos::FClothingSimulationMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 71 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetNumPoints(int32 LODIndex) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112897"></a>

## Chaos::FClothingSimulationMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 74 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetNumPatternPoints(int32 LODIndex) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112898"></a>

## Chaos::FClothingSimulationMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 77 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationMesh::GetPositions(int32 LODIndex) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112899"></a>

## Chaos::FClothingSimulationMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 80 · prototype

```
TConstArrayView<FVector2f> Chaos::FClothingSimulationMesh::GetPatternPositions(int32 LODIndex) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112900"></a>

## Chaos::FClothingSimulationMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 83 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationMesh::GetNormals(int32 LODIndex) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112901"></a>

## Chaos::FClothingSimulationMesh::GetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 86 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationMesh::GetIndices(int32 LODIndex) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112902"></a>

## Chaos::FClothingSimulationMesh::GetPatternIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 89 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationMesh::GetPatternIndices(int32 LODIndex) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112903"></a>

## Chaos::FClothingSimulationMesh::GetPatternToWeldedIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 92 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationMesh::GetPatternToWeldedIndices(int32 LODIndex) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112904"></a>

## Chaos::FClothingSimulationMesh::GetWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 95 · prototype

```
TArray<FName> Chaos::FClothingSimulationMesh::GetWeightMapNames(int32 LODIndex) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112905"></a>

## Chaos::FClothingSimulationMesh::GetWeightMapIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 98 · prototype

```
TMap<FString,int32> Chaos::FClothingSimulationMesh::GetWeightMapIndices(int32 LODIndex) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112906"></a>

## Chaos::FClothingSimulationMesh::GetWeightMaps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 101 · prototype

```
TArray<TConstArrayView<FRealSingle>> Chaos::FClothingSimulationMesh::GetWeightMaps(int32 LODIndex) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112907"></a>

## Chaos::FClothingSimulationMesh::GetVertexSets

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 104 · prototype

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationMesh::GetVertexSets(int32 LODIndex) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112908"></a>

## Chaos::FClothingSimulationMesh::GetFaceSets

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 107 · prototype

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationMesh::GetFaceSets(int32 LODIndex) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112909"></a>

## Chaos::FClothingSimulationMesh::GetFaceIntMaps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 110 · prototype

```
TMap<FString,TConstArrayView<int32>> Chaos::FClothingSimulationMesh::GetFaceIntMaps(int32 LODIndex) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112910"></a>

## Chaos::FClothingSimulationMesh::GetTethers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 113 · prototype

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> Chaos::FClothingSimulationMesh::GetTethers(int32 LODIndex,bool bUseGeodesicTethers) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112911"></a>

## Chaos::FClothingSimulationMesh::GetReferenceBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 116 · prototype

```
int32 Chaos::FClothingSimulationMesh::GetReferenceBoneIndex() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112912"></a>

## Chaos::FClothingSimulationMesh::GetReferenceBoneTransform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 119 · prototype

```
FTransform Chaos::FClothingSimulationMesh::GetReferenceBoneTransform() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112913"></a>

## Chaos::FClothingSimulationMesh::GetBoneTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 122 · prototype

```
const TArray<FTransform> & Chaos::FClothingSimulationMesh::GetBoneTransforms() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112914"></a>

## Chaos::FClothingSimulationMesh::GetComponentToWorldTransform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 125 · prototype

```
const FTransform & Chaos::FClothingSimulationMesh::GetComponentToWorldTransform() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112915"></a>

## Chaos::FClothingSimulationMesh::GetRefToLocalMatrices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 128 · prototype

```
const TArray<FMatrix44f> & Chaos::FClothingSimulationMesh::GetRefToLocalMatrices() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112916"></a>

## Chaos::FClothingSimulationMesh::GetBoneMap

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 131 · prototype

```
TConstArrayView<int32> Chaos::FClothingSimulationMesh::GetBoneMap() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112917"></a>

## Chaos::FClothingSimulationMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 134 · prototype

```
TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationMesh::GetBoneData(int32 LODIndex) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112918"></a>

## Chaos::FClothingSimulationMesh::GetTransitionUpSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 137 · prototype

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationMesh::GetTransitionUpSkinData(int32 LODIndex) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112919"></a>

## Chaos::FClothingSimulationMesh::GetTransitionDownSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 140 · prototype

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationMesh::GetTransitionDownSkinData(int32 LODIndex) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-112920"></a>

## Chaos::FClothingSimulationMesh::GetScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 143 · prototype

```
UE_API Softs::FSolverReal Chaos::FClothingSimulationMesh::GetScale() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112107)

Комментарий исходника

```
Return this mesh uniform scale as the maximum of the three axis scale value.
```

<a id="sym-112921"></a>

## Chaos::FClothingSimulationMesh::GetManagedArrayCollection

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 146 · function

```
TSharedPtr<const FManagedArrayCollection> Chaos::FClothingSimulationMesh::GetManagedArrayCollection(int32 LODIndex) const
```

AST · строки 146–149

```
148 Возвращает TSharedPtr<const FManagedArrayCollection>()
```

<a id="sym-112922"></a>

## Chaos::FClothingSimulationMesh::FindMorphTargetByName

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 152 · function

```
int32 Chaos::FClothingSimulationMesh::FindMorphTargetByName(int32 LODIndex,const FString & Name) const
```

AST · строки 152–155

```
154 Возвращает INDEX_NONE
```

<a id="sym-112923"></a>

## Chaos::FClothingSimulationMesh::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 158 · function

```
TConstArrayView<FString> Chaos::FClothingSimulationMesh::GetAllMorphTargetNames(int32 LODIndex) const
```

AST · строки 158–161

```
160 Возвращает TConstArrayView<FString>()
```

<a id="sym-112924"></a>

## Chaos::FClothingSimulationMesh::GetMorphTargetPositionDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 164 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationMesh::GetMorphTargetPositionDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 164–167

```
166 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112925"></a>

## Chaos::FClothingSimulationMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 170 · function

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationMesh::GetMorphTargetTangentZDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 170–173

```
172 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-112926"></a>

## Chaos::FClothingSimulationMesh::GetMorphTargetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 176 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationMesh::GetMorphTargetIndices(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 176–179

```
178 Возвращает TConstArrayView<int32>()
```

<a id="sym-112927"></a>

## Chaos::FClothingSimulationMesh::GetAllAccessoryMeshNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 181 · function

```
TConstArrayView<FName> Chaos::FClothingSimulationMesh::GetAllAccessoryMeshNames(int32 LODIndex) const
```

AST · строки 181–184

```
183 Возвращает TConstArrayView<FName>()
```

<a id="sym-112928"></a>

## Chaos::FClothingSimulationMesh::GetAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 187 · function

```
const FClothingSimulationAccessoryMesh * Chaos::FClothingSimulationMesh::GetAccessoryMesh(int32 LODIndex,const FName & AccessoryMeshName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–190

```
189 Возвращает nullptr
```

<a id="sym-112929"></a>

## Chaos::FClothingSimulationMesh::GetDefaultAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 192 · function

```
FClothingSimulationDefaultAccessoryMesh Chaos::FClothingSimulationMesh::GetDefaultAccessoryMesh(int32 LODIndex) const
```

Возвращает результат FClothingSimulationDefaultAccessoryMesh с аргументами *this, LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FClothingSimulationDefaultAccessoryMesh(*this, LODIndex)
```

<a id="sym-112930"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 198 · prototype

```
UE_API bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const Softs::FSolverVec3 * Normals,const Softs::FSolverVec3 * Positions,Softs::FSolverVec3 * OutPositions) const
```

Комментарий исходника

```
Deform the specified positions to match the shape of the previous LOD.
```

<a id="sym-112931"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 206 · prototype

```
UE_API bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const Softs::FSolverVec3 * Normals,const Softs::FPAndInvM * PositionAndInvMs,const Softs::FSolverVec3 * Velocities,Softs::FPAndInvM * OutPositionAndInvMs0,Softs::FSolverVec3 * OutPositions1,Softs::FSolverVec3 * OutVelocities) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112109)

Комментарий исходника

```
Deform the specified positions and transfer velocities to match the dynamics of the previous LOD.
```

<a id="sym-112932"></a>

## Chaos::FClothingSimulationMesh::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 217 · prototype

```
UE_API void Chaos::FClothingSimulationMesh::Update(FClothingSimulationSolver * Solver,int32 PrevLODIndex,int32 LODIndex,int32 PrevOffset,int32 Offset,int32 ActiveMorphTargetIndex=INDEX_NONE,float ActiveMorphTargetWeight=0.f)
```

[Разбор связанной реализации](symbols-0113.md#sym-112112)

Комментарий исходника

```
Update the mesh for the next solver step, doing skinning and matching the shapes during LOD changes.
```

<a id="sym-112933"></a>

## Chaos::FClothingSimulationMesh::ApplyMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 227 · prototype

```
UE_API void Chaos::FClothingSimulationMesh::ApplyMorphTarget(int32 LODIndex,int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const TArrayView<Softs::FSolverVec3> & InOutPositions,const TArrayView<Softs::FSolverVec3> & InOutNormals) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112111)

Комментарий исходника

```
Apply a Morph Target to a given set of positions
```

<a id="sym-112934"></a>

## Chaos::FClothingSimulationMesh::WrapDeformLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationMesh.h, строка 237 · prototype

```
bool Chaos::FClothingSimulationMesh::WrapDeformLOD(int32 PrevLODIndex,int32 LODIndex,const TConstArrayView<Softs::FSolverVec3> & Positions,const TConstArrayView<Softs::FSolverVec3> & Normals,TArrayView<Softs::FSolverVec3> & OutPositions,TArrayView<Softs::FSolverVec3> & OutNormals) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112110)

<a id="sym-112935"></a>

## Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 14 · prototype

```
Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh(const UClothingAssetCommon * InAsset,const USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0113.md#sym-112113)

<a id="sym-112936"></a>

## Chaos::FClothingSimulationSkeletalMesh::~FClothingSimulationSkeletalMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 15 · prototype

```
Chaos::FClothingSimulationSkeletalMesh::~FClothingSimulationSkeletalMesh()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-112937"></a>

## Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 17 · prototype

```
Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh(const FClothingSimulationSkeletalMesh &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112938"></a>

## Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 18 · prototype

```
Chaos::FClothingSimulationSkeletalMesh::FClothingSimulationSkeletalMesh(FClothingSimulationSkeletalMesh &&)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112939"></a>

## Chaos::FClothingSimulationSkeletalMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 19 · prototype

```
FClothingSimulationSkeletalMesh & Chaos::FClothingSimulationSkeletalMesh::operator =(const FClothingSimulationSkeletalMesh &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112940"></a>

## Chaos::FClothingSimulationSkeletalMesh::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 20 · prototype

```
FClothingSimulationSkeletalMesh & Chaos::FClothingSimulationSkeletalMesh::operator =(FClothingSimulationSkeletalMesh &&)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112941"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetAsset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 22 · function

```
const UClothingAssetCommon * Chaos::FClothingSimulationSkeletalMesh::GetAsset() const
```

AST · строки 22–22

```
22 Возвращает Asset
```

<a id="sym-112942"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetSkeletalMeshComponent

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 23 · function

```
const USkeletalMeshComponent * Chaos::FClothingSimulationSkeletalMesh::GetSkeletalMeshComponent() const
```

AST · строки 23–23

```
23 Возвращает SkeletalMeshComponent
```

<a id="sym-112943"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumLODs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 26 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumLODs() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112114)

Комментарий исходника

```
~ Begin FClothingSimulationMesh Interface
```

<a id="sym-112944"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 27 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetLODIndex() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112115)

<a id="sym-112945"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetLODIndexFromOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 28 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetLODIndexFromOwnerLODIndex(int32 OwnerLODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112116)

<a id="sym-112946"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetOwnerLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 29 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetOwnerLODIndex(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112117)

<a id="sym-112947"></a>

## Chaos::FClothingSimulationSkeletalMesh::IsValidLODIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 30 · prototype

```
bool Chaos::FClothingSimulationSkeletalMesh::IsValidLODIndex(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112118)

<a id="sym-112948"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 31 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumPoints(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112119)

<a id="sym-112949"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNumPatternPoints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 32 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetNumPatternPoints(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112120)

<a id="sym-112950"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 33 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationSkeletalMesh::GetPositions(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112121)

<a id="sym-112951"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 34 · prototype

```
TConstArrayView<FVector2f> Chaos::FClothingSimulationSkeletalMesh::GetPatternPositions(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112122)

<a id="sym-112952"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 35 · prototype

```
TConstArrayView<FVector3f> Chaos::FClothingSimulationSkeletalMesh::GetNormals(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112123)

<a id="sym-112953"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 36 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112124)

<a id="sym-112954"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 37 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetPatternIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112125)

<a id="sym-112955"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetPatternToWeldedIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 38 · prototype

```
TConstArrayView<uint32> Chaos::FClothingSimulationSkeletalMesh::GetPatternToWeldedIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112126)

<a id="sym-112956"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 39 · prototype

```
TArray<FName> Chaos::FClothingSimulationSkeletalMesh::GetWeightMapNames(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112127)

<a id="sym-112957"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMapIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 40 · prototype

```
TMap<FString,int32> Chaos::FClothingSimulationSkeletalMesh::GetWeightMapIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112128)

<a id="sym-112958"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetWeightMaps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 41 · prototype

```
TArray<TConstArrayView<FRealSingle>> Chaos::FClothingSimulationSkeletalMesh::GetWeightMaps(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112129)

<a id="sym-112959"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetVertexSets

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 42 · prototype

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationSkeletalMesh::GetVertexSets(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112130)

<a id="sym-112960"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetFaceSets

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 43 · prototype

```
TMap<FString,const TSet<int32> * > Chaos::FClothingSimulationSkeletalMesh::GetFaceSets(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112131)

<a id="sym-112961"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetFaceIntMaps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 44 · prototype

```
TMap<FString,TConstArrayView<int32>> Chaos::FClothingSimulationSkeletalMesh::GetFaceIntMaps(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112132)

<a id="sym-112962"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTethers

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 45 · prototype

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> Chaos::FClothingSimulationSkeletalMesh::GetTethers(int32 LODIndex,bool bUseGeodesicTethers) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112133)

<a id="sym-112963"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 46 · prototype

```
int32 Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneIndex() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112134)

<a id="sym-112964"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneTransform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 47 · prototype

```
FTransform Chaos::FClothingSimulationSkeletalMesh::GetReferenceBoneTransform() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112135)

<a id="sym-112965"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 48 · prototype

```
const TArray<FTransform> & Chaos::FClothingSimulationSkeletalMesh::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112136)

<a id="sym-112966"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetComponentToWorldTransform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 49 · prototype

```
const FTransform & Chaos::FClothingSimulationSkeletalMesh::GetComponentToWorldTransform() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112137)

<a id="sym-112967"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetRefToLocalMatrices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 50 · prototype

```
const TArray<FMatrix44f> & Chaos::FClothingSimulationSkeletalMesh::GetRefToLocalMatrices() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112138)

<a id="sym-112968"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneMap

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 51 · prototype

```
TConstArrayView<int32> Chaos::FClothingSimulationSkeletalMesh::GetBoneMap() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112139)

<a id="sym-112969"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 52 · prototype

```
TConstArrayView<FClothVertBoneData> Chaos::FClothingSimulationSkeletalMesh::GetBoneData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112140)

<a id="sym-112970"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTransitionUpSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 53 · prototype

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationSkeletalMesh::GetTransitionUpSkinData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112141)

<a id="sym-112971"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetTransitionDownSkinData

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 54 · prototype

```
TConstArrayView<FMeshToMeshVertData> Chaos::FClothingSimulationSkeletalMesh::GetTransitionDownSkinData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112142)

<a id="sym-112972"></a>

## Chaos::FClothingSimulationSkeletalMesh::GetContext

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSkeletalMesh.h, строка 58 · prototype

```
const FClothingSimulationContextCommon * Chaos::FClothingSimulationSkeletalMesh::GetContext() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112143)

<a id="sym-112973"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 57 · prototype

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver(FClothingSimulationConfig * InConfig=nullptr,bool bUseLegacySolver=true)
```

[Разбор связанной реализации](symbols-0113.md#sym-112152)

<a id="sym-112974"></a>

## Chaos::FClothingSimulationSolver::~FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 58 · prototype

```
Chaos::FClothingSimulationSolver::~FClothingSimulationSolver()
```

[Разбор связанной реализации](symbols-0113.md#sym-112157)

<a id="sym-112975"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 60 · prototype

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver(const FClothingSimulationSolver &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112976"></a>

## Chaos::FClothingSimulationSolver::FClothingSimulationSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 61 · prototype

```
Chaos::FClothingSimulationSolver::FClothingSimulationSolver(FClothingSimulationSolver &&)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-112977"></a>

## Chaos::FClothingSimulationSolver::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 62 · prototype

```
FClothingSimulationSolver & Chaos::FClothingSimulationSolver::operator =(const FClothingSimulationSolver &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112978"></a>

## Chaos::FClothingSimulationSolver::operator =

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 63 · prototype

```
FClothingSimulationSolver & Chaos::FClothingSimulationSolver::operator =(FClothingSimulationSolver &&)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-112979"></a>

## Chaos::FClothingSimulationSolver::IsLegacySolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 65 · function

```
bool Chaos::FClothingSimulationSolver::IsLegacySolver() const
```

AST · строки 65–65

```
65 Возвращает !!PBDEvolution
```

<a id="sym-112980"></a>

## Chaos::FClothingSimulationSolver::SetLocalSpaceLocation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 68 · prototype

```
void Chaos::FClothingSimulationSolver::SetLocalSpaceLocation(const FVec3 & InLocalSpaceLocation,bool bReset=false)
```

[Разбор связанной реализации](symbols-0113.md#sym-112158)

Комментарий исходника

```
---- Animatable property setters ----
```

<a id="sym-112981"></a>

## Chaos::FClothingSimulationSolver::GetLocalSpaceLocation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 69 · function

```
const FVec3 & Chaos::FClothingSimulationSolver::GetLocalSpaceLocation() const
```

Границы Ctags · строки 69–69

```
69 Возвращает LocalSpaceLocation
```

<a id="sym-112982"></a>

## Chaos::FClothingSimulationSolver::SetLocalSpaceRotation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 70 · function

```
void Chaos::FClothingSimulationSolver::SetLocalSpaceRotation(const FQuat & InLocalSpaceRotation)
```

Выполняет присваивание LocalSpaceRotation из InLocalSpaceRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в LocalSpaceRotation значение InLocalSpaceRotation
```

<a id="sym-112983"></a>

## Chaos::FClothingSimulationSolver::GetLocalSpaceRotation

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 71 · function

```
const FRotation3 & Chaos::FClothingSimulationSolver::GetLocalSpaceRotation() const
```

Границы Ctags · строки 71–71

```
71 Возвращает LocalSpaceRotation
```

<a id="sym-112984"></a>

## Chaos::FClothingSimulationSolver::SetLocalSpaceScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 72 · prototype

```
void Chaos::FClothingSimulationSolver::SetLocalSpaceScale(FReal InLocalSpaceScale,bool bReset=false)
```

[Разбор связанной реализации](symbols-0113.md#sym-112159)

<a id="sym-112985"></a>

## Chaos::FClothingSimulationSolver::GetLocalSpaceScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 73 · function

```
FReal Chaos::FClothingSimulationSolver::GetLocalSpaceScale() const
```

AST · строки 73–73

```
73 Возвращает LocalSpaceScale
```

<a id="sym-112986"></a>

## Chaos::FClothingSimulationSolver::SetVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 74 · function

```
void Chaos::FClothingSimulationSolver::SetVelocityScale(FReal InVelocityScale)
```

Выполняет присваивание VelocityScale из InVelocityScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в VelocityScale значение InVelocityScale
```

<a id="sym-112987"></a>

## Chaos::FClothingSimulationSolver::GetVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 75 · function

```
FReal Chaos::FClothingSimulationSolver::GetVelocityScale() const
```

AST · строки 75–75

```
75 Возвращает VelocityScale
```

<a id="sym-112988"></a>

## Chaos::FClothingSimulationSolver::EnableClothGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 78 · function

```
void Chaos::FClothingSimulationSolver::EnableClothGravityOverride(bool bInIsClothGravityOverrideEnabled)
```

Выполняет присваивание bIsClothGravityOverrideEnabled из bInIsClothGravityOverrideEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в bIsClothGravityOverrideEnabled значение bInIsClothGravityOverrideEnabled
```

<a id="sym-112989"></a>

## Chaos::FClothingSimulationSolver::IsClothGravityOverrideEnabled

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 79 · function

```
bool Chaos::FClothingSimulationSolver::IsClothGravityOverrideEnabled() const
```

AST · строки 79–79

```
79 Возвращает bIsClothGravityOverrideEnabled
```

<a id="sym-112990"></a>

## Chaos::FClothingSimulationSolver::SetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 80 · function

```
void Chaos::FClothingSimulationSolver::SetGravity(const TVec3<FRealSingle> & InGravity)
```

Выполняет присваивание Gravity из InGravity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в Gravity значение InGravity
```

<a id="sym-112991"></a>

## Chaos::FClothingSimulationSolver::GetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 81 · function

```
const TVec3<FRealSingle> & Chaos::FClothingSimulationSolver::GetGravity() const
```

Границы Ctags · строки 81–81

```
81 Возвращает Gravity
```

<a id="sym-112992"></a>

## Chaos::FClothingSimulationSolver::SetWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 83 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindVelocity(const TVec3<FRealSingle> & InWindVelocity,FRealSingle InLegacyWindAdaption=(FRealSingle)0.)
```

[Разбор связанной реализации](symbols-0113.md#sym-112240)

<a id="sym-112993"></a>

## Chaos::FClothingSimulationSolver::GetWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 84 · function

```
const TVec3<FRealSingle> & Chaos::FClothingSimulationSolver::GetWindVelocity() const
```

Границы Ctags · строки 84–84

```
84 Возвращает WindVelocity
```

<a id="sym-112994"></a>

## Chaos::FClothingSimulationSolver::GetNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 86 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetNumIterations() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112241)

<a id="sym-112995"></a>

## Chaos::FClothingSimulationSolver::GetMaxNumIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 87 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetMaxNumIterations() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112242)

<a id="sym-112996"></a>

## Chaos::FClothingSimulationSolver::GetNumSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 88 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetNumSubsteps() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112243)

<a id="sym-112997"></a>

## Chaos::FClothingSimulationSolver::SetEnableSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 90 · function

```
void Chaos::FClothingSimulationSolver::SetEnableSolver(bool InbEnableSolver)
```

Выполняет присваивание bEnableSolver из InbEnableSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в bEnableSolver значение InbEnableSolver
```

<a id="sym-112998"></a>

## Chaos::FClothingSimulationSolver::GetEnableSolver

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 91 · function

```
bool Chaos::FClothingSimulationSolver::GetEnableSolver() const
```

AST · строки 91–91

```
91 Возвращает bEnableSolver
```

<a id="sym-112999"></a>

## Chaos::FClothingSimulationSolver::SetCloths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 95 · prototype

```
void Chaos::FClothingSimulationSolver::SetCloths(TArray<FClothingSimulationCloth * > && InCloths)
```

[Разбор связанной реализации](symbols-0113.md#sym-112160)

Комментарий исходника

```
---- Object management functions ----
```

<a id="sym-113000"></a>

## Chaos::FClothingSimulationSolver::AddCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 96 · prototype

```
void Chaos::FClothingSimulationSolver::AddCloth(FClothingSimulationCloth * InCloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112161)

