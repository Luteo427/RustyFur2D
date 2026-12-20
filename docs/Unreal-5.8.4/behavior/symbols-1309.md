# Записи 1308001–1309000

[По модулям](README.md) · [Предыдущий том](symbols-1308.md) · [Следующий том](symbols-1310.md)

<a id="sym-1308001"></a>

## FBodyInstance::OverlapTestForBodies

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1614 · function

```
bool FBodyInstance::OverlapTestForBodies(const FVector & Position,const FQuat & Rotation,const TArray<FBodyInstance * > & Bodies,bool bTraceComplex) const
```

Возвращает результат OverlapTestForBodiesImpl с аргументами Position, Rotation, Bodies, bTraceComplex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1614–1617

```
1616 Возвращает OverlapTestForBodiesImpl(Position, Rotation, Bodies, bTraceComplex)
```

<a id="sym-1308002"></a>

## FBodyInstance::OverlapTestForBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1619 · function

```
bool FBodyInstance::OverlapTestForBody(const FVector & Position,const FQuat & Rotation,FBodyInstance * Body,bool bTraceComplex) const
```

AST · строки 1619–1624

```
1621 Объявляет — TArray<FBodyInstance*, TInlineAllocator<1>> InlineArray;
1622 Вызывает InlineArray.Add(Body)
1623 Возвращает OverlapTestForBodiesImpl(Position, Rotation, InlineArray, bTraceComplex)
```

<a id="sym-1308003"></a>

## FBodyInstance::IsInstanceSimulatingPhysics

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1626 · function

```
bool FBodyInstance::IsInstanceSimulatingPhysics() const
```

AST · строки 1626–1629

```
1628 Возвращает ShouldInstanceSimulatingPhysics() && IsValidBodyInstance()
```

<a id="sym-1308004"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAsyncPhysicsCookFinished,bool)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAsyncPhysicsCookFinished,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1308005"></a>

## operator <<

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 63 · function

```
FArchive & operator <<(FArchive & Ar,FBodySetupUVInfo & UVInfo)
```

Границы Ctags · строки 63–70

```
65 Операция — Ar << UVInfo.IndexBuffer
66 Операция — Ar << UVInfo.VertPositions
67 Операция — Ar << UVInfo.VertUVs
69 Возвращает Ar
```

<a id="sym-1308006"></a>

## FBodySetupUVInfo::GetResourceSizeEx

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 73 · prototype

```
void FBodySetupUVInfo::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344092)

Комментарий исходника

```
Get resource size of UV info
```

<a id="sym-1308007"></a>

## FBodySetupUVInfo::FillFromTriMesh

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 75 · prototype

```
void FBodySetupUVInfo::FillFromTriMesh(const FTriMeshCollisionData & TriMeshCollisionData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344100)

<a id="sym-1308008"></a>

## FCookBodySetupInfo::FCookBodySetupInfo

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 81 · prototype

```
FCookBodySetupInfo::FCookBodySetupInfo()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344086)

<a id="sym-1308009"></a>

## UBodySetup::UBodySetup

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 153 · prototype

```
UBodySetup::UBodySetup(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344087)

Комментарий исходника

```
Needs implementation in BodySetup.cpp to compile UniquePtr for forward declared class
```

<a id="sym-1308010"></a>

## UBodySetup::~UBodySetup

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 155 · prototype

```
UBodySetup::~UBodySetup()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344088)

<a id="sym-1308011"></a>

## UBodySetup::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 313 · prototype

```
void UBodySetup::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344121)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1308012"></a>

## UBodySetup::BeginDestroy

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 314 · prototype

```
void UBodySetup::BeginDestroy()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344119)

<a id="sym-1308013"></a>

## UBodySetup::FinishDestroy

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 315 · prototype

```
void UBodySetup::FinishDestroy()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344120)

<a id="sym-1308014"></a>

## UBodySetup::PostLoad

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 316 · prototype

```
void UBodySetup::PostLoad()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344122)

<a id="sym-1308015"></a>

## UBodySetup::PostInitProperties

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 317 · prototype

```
void UBodySetup::PostInitProperties()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344136)

<a id="sym-1308016"></a>

## UBodySetup::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 319 · prototype

```
void UBodySetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344137)

<a id="sym-1308017"></a>

## UBodySetup::PostEditUndo

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 320 · prototype

```
void UBodySetup::PostEditUndo()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344138)

<a id="sym-1308018"></a>

## UBodySetup::IsDataValid

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 321 · prototype

```
EDataValidationResult UBodySetup::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344140)

<a id="sym-1308019"></a>

## UBodySetup::GetResourceSizeEx

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 323 · prototype

```
void UBodySetup::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344141)

<a id="sym-1308020"></a>

## UBodySetup::CopyBodyPropertiesFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 329 · prototype

```
void UBodySetup::CopyBodyPropertiesFrom(const UBodySetup * FromSetup)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344095)

Комментарий исходника

```

~ Begin UBodySetup Interface.
```

<a id="sym-1308021"></a>

## UBodySetup::AddCollisionFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 332 · prototype

```
void UBodySetup::AddCollisionFrom(class UBodySetup * FromSetup)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344101)

Комментарий исходника

```
Add collision shapes from another body setup to this one
```

<a id="sym-1308022"></a>

## UBodySetup::AddCollisionFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 333 · prototype

```
void UBodySetup::AddCollisionFrom(const FKAggregateGeom & FromAggGeom)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344096)

<a id="sym-1308023"></a>

## UBodySetup::AddCollisionElemFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 334 · prototype

```
bool UBodySetup::AddCollisionElemFrom(const FKAggregateGeom & FromAggGeom,const EAggCollisionShape::Type ShapeType,const int32 ElemIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344098)

<a id="sym-1308024"></a>

## UBodySetup::CreatePhysicsMeshes

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 338 · prototype

```
void UBodySetup::CreatePhysicsMeshes()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344104)

Комментарий исходника

```
Release Physics meshes (ConvexMeshes, TriMesh & TriMeshNegX). Must be called before the BodySetup is destroyed
```

<a id="sym-1308025"></a>

## UBodySetup::CreatePhysicsMeshesAsync

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 343 · prototype

```
void UBodySetup::CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished OnAsyncPhysicsCookFinished)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344105)

Комментарий исходника

```
NOTE: You cannot use the body setup until this operation is done. You must create the physics state (call CreatePhysicsState, or InitBody, etc..) , this does not automatically update the BodyInstance state for you
```

<a id="sym-1308026"></a>

## UBodySetup::AbortPhysicsMeshAsyncCreation

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 346 · prototype

```
void UBodySetup::AbortPhysicsMeshAsyncCreation()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344106)

Комментарий исходника

```
Aborts an async cook that hasn't begun. See CreatePhysicsMeshesAsync.  (Useful for cases where frequent updates at runtime would otherwise cause a backlog)
```

<a id="sym-1308027"></a>

## UBodySetup::GetCookedFormatData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 363 · prototype

```
FByteBulkData * UBodySetup::GetCookedFormatData()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344103)

<a id="sym-1308028"></a>

## UBodySetup::GetCookedData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 371 · prototype

```
FByteBulkData * UBodySetup::GetCookedData(FName Format)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344133)

Комментарий исходника

```
Given a format name returns its cooked data.

@param Format Physics format name.
@return Cooked data or NULL of the data was not found.
```

<a id="sym-1308029"></a>

## UBodySetup::TryGetCookedData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 379 · prototype

```
FBodySetupTryCookResult UBodySetup::TryGetCookedData(FName Format)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344134)

Комментарий исходника

```
Attempt to get cooked physics data, with extended information about
potential failure cases during the cooking process
@param Format Physics format name
@return Cooked data, nullptr if no data or failure occured, plus a failure code
```

<a id="sym-1308030"></a>

## UBodySetup::ProcessFormatData_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 383 · prototype

```
bool UBodySetup::ProcessFormatData_Chaos(FByteBulkData * FormatData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344109)

<a id="sym-1308031"></a>

## UBodySetup::ProcessFormatData_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 384 · prototype

```
bool UBodySetup::ProcessFormatData_Chaos(FChaosDerivedDataReader<float,3> & Reader)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344108)

<a id="sym-1308032"></a>

## UBodySetup::RuntimeCookPhysics_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 385 · prototype

```
bool UBodySetup::RuntimeCookPhysics_Chaos()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344110)

<a id="sym-1308033"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 386 · prototype

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(FChaosDerivedDataReader<float,3> & InReader)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344111)

<a id="sym-1308034"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 387 · prototype

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(Chaos::FCookHelper & InHelper)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344112)

<a id="sym-1308035"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 388 · prototype

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(TArray<Chaos::FConvexPtr> & InConvexImplicits,TArray<Chaos::FTriangleMeshImplicitObjectPtr> & InTrimeshImplicits,FBodySetupUVInfo & InUvInfo,TArray<int32> & InFaceRemap)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344113)

<a id="sym-1308036"></a>

## UBodySetup::FinishCreatePhysicsMeshesAsync

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 398 · prototype

```
void UBodySetup::FinishCreatePhysicsMeshesAsync(FAsyncCookHelper * AsyncPhysicsCookHelper,FOnAsyncPhysicsCookFinished OnAsyncPhysicsCookFinished)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344107)

Комментарий исходника

```
Finalize game thread data before calling back user's delegate 
@param AsyncPhysicsCookHelper - The cook helper that has finished async cooking
@param OnAsyncPhysicsCookFinished - User callback to call once we're finished
```

<a id="sym-1308037"></a>

## UBodySetup::GetGeometryDDCKey

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 407 · prototype

```
void UBodySetup::GetGeometryDDCKey(FString & OutString) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344135)

Комментарий исходника

```
Generate a string to uniquely describe the state of the geometry in this setup to populate the DDC

@param OutString The generated string will be place in this FString
```

<a id="sym-1308038"></a>

## UBodySetup::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 411 · prototype

```
float UBodySetup::GetVolume(const FVector & Scale) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344190)

Комментарий исходника

```
Returns the volume of this element
```

<a id="sym-1308039"></a>

## UBodySetup::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 414 · prototype

```
FVector::FReal UBodySetup::GetScaledVolume(const FVector & Scale,EVolumeCalculationMethod InMethod=EVolumeCalculationMethod::AllGeoms) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344191)

Комментарий исходника

```
Returns the volume of this element givent the scale
```

<a id="sym-1308040"></a>

## UBodySetup::ClearPhysicsMeshes

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 417 · prototype

```
void UBodySetup::ClearPhysicsMeshes()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344114)

Комментарий исходника

```
Release Physics meshes (ConvexMeshes, TriMesh & TriMeshNegX)
```

<a id="sym-1308041"></a>

## UBodySetup::CalculateMass

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 420 · prototype

```
float UBodySetup::CalculateMass(const UPrimitiveComponent * Component=nullptr) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344189)

Комментарий исходника

```
Calculates the mass. You can pass in the component where additional information is pulled from ( Scale, PhysMaterialOverride )
```

<a id="sym-1308042"></a>

## UBodySetup::GetPhysMaterial

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 423 · prototype

```
class:UPhysicalMaterial * UBodySetup::GetPhysMaterial() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344188)

Комментарий исходника

```
Returns the physics material used for this body. If none, specified, returns the default engine material.
```

<a id="sym-1308043"></a>

## UBodySetup::RemoveSimpleCollision

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 426 · prototype

```
void UBodySetup::RemoveSimpleCollision()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344116)

Комментарий исходника

```
Clear all simple collision
```

<a id="sym-1308044"></a>

## UBodySetup::RescaleSimpleCollision

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 433 · prototype

```
void UBodySetup::RescaleSimpleCollision(FVector BuildScale)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344117)

Комментарий исходника

```
Rescales simple collision geometry.  Note you must recreate physics meshes after this 

@param BuildScale	The scale to apply to the geometry
```

<a id="sym-1308045"></a>

## UBodySetup::InvalidatePhysicsData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 436 · prototype

```
void UBodySetup::InvalidatePhysicsData()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344118)

Комментарий исходника

```
Invalidate physics data
```

<a id="sym-1308046"></a>

## UBodySetup::CreateFromModel

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 447 · prototype

```
bool UBodySetup::CreateFromModel(class UModel * InModel,bool bRemoveExisting)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345601)

Комментарий исходника

```
Converts a UModel to a set of convex hulls for simplified collision.  Any convex elements already in
this BodySetup will be destroyed.  WARNING: the input model can have no single polygon or
set of coplanar polygons which merge to more than FPoly::MAX_VERTICES vertices.

@param		InModel					The input BSP.
@param		bRemoveExisting			If true, clears any pre-existing collision
@return								true on success, false on failure because of vertex count overflow.
```

<a id="sym-1308047"></a>

## UBodySetup::UpdateTriMeshVertices

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 454 · prototype

```
void UBodySetup::UpdateTriMeshVertices(const TArray<FVector> & NewPositions)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344123)

Комментарий исходника

```
Updates the tri mesh collision with new positions, and refits the BVH to match. 
This is not a full collision cook, and so you can only safely move positions and not change the structure
@param	NewPositions		The new mesh positions to use
```

<a id="sym-1308048"></a>

## UBodySetup::GetShortestDistanceToPoint

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 465 · prototype

```
float UBodySetup::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BodyToWorldTM,bool bUseConvexShapes=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344125)

Комментарий исходника

```
Finds the shortest distance between the body setup and a world position. Input and output are given in world space
@param	WorldPosition	The point we are trying to get close to
@param	BodyToWorldTM	The transform to convert BodySetup into world space
@param	bUseConvexShapes When true also check the convex shapes if any (false by default)
@return					The distance between WorldPosition and the body setup. 0 indicates WorldPosition is inside one of the shapes.

NOTE: This function ignores trimesh data
```

<a id="sym-1308049"></a>

## UBodySetup::GetClosestPointAndNormal

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 478 · prototype

```
float UBodySetup::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BodyToWorldTM,FVector & ClosestWorldPosition,FVector & FeatureNormal,bool bUseConvexShapes=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344126)

Комментарий исходника

```
Finds the closest point in the body setup. Input and outputs are given in world space.
@param	WorldPosition			The point we are trying to get close to
@param	BodyToWorldTM			The transform to convert BodySetup into world space
@param	ClosestWorldPosition	The closest point on the body setup to WorldPosition
@param	FeatureNormal			The normal of the feature associated with ClosestWorldPosition
@param	bUseConvexShapes When true also check the convex shapes if any (false by default)
@return							The distance between WorldPosition and the body setup. 0 indicates WorldPosition is inside one of the shapes.

NOTE: This function ignores trimesh data
```

<a id="sym-1308050"></a>

## UBodySetup::GetCookInfo

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 485 · prototype

```
void UBodySetup::GetCookInfo(FCookBodySetupInfo & OutCookInfo,EPhysXMeshCookFlags InCookFlags) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344099)

Комментарий исходника

```
Generates the information needed for cooking geometry.
@param	OutCookInfo				Info needed during cooking
@param	InCookFlags				Any flags desired for TriMesh cooking
```

<a id="sym-1308051"></a>

## UBodySetup::CalcUVAtLocation

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 491 · prototype

```
bool UBodySetup::CalcUVAtLocation(const FVector & BodySpaceLocation,int32 FaceIndex,int32 UVChannel,FVector2D & UV) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344130)

Комментарий исходника

```
Given a location in body space, and face index, find the UV of the desired UV channel.
Note this ONLY works if 'Support UV From Hit Results' is enabled in Physics Settings.
```

<a id="sym-1308052"></a>

## UBodySetup::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 495 · prototype

```
void UBodySetup::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344127)

<a id="sym-1308053"></a>

## UBodySetup::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 496 · prototype

```
bool UBodySetup::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344128)

<a id="sym-1308054"></a>

## UBodySetup::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 497 · prototype

```
void UBodySetup::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344129)

<a id="sym-1308055"></a>

## UBodySetup::CopyBodySetupProperty

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 504 · prototype

```
void UBodySetup::CopyBodySetupProperty(const UBodySetup * Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344139)

Комментарий исходника

```
Copy all UPROPERTY settings except the collision geometry.
This function is use when we restore the original data after a re-import of a static mesh.
All FProperty should be copy here except the collision geometry (i.e. AggGeom)
```

<a id="sym-1308056"></a>

## UBodySetup::AddShapesToRigidActor_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetup.h, строка 510 · prototype

```
void UBodySetup::AddShapesToRigidActor_AssumesLocked(FBodyInstance * OwningInstance,FVector & Scale3D,UPhysicalMaterial * SimpleMaterial,TArray<UPhysicalMaterial * > & ComplexMaterials,TArray<FPhysicalMaterialMaskParams> & ComplexMaterialMasks,const FBodyCollisionData & BodyCollisionData,const FTransform & RelativeTM=FTransform::Identity,TArray<FPhysicsShapeHandle> * NewShapes=NULL)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344115)

Комментарий исходника

```
Add the shapes defined by this body setup to the supplied PxRigidBody.
```

<a id="sym-1308057"></a>

## FBodySetupObjectTextFactory::FBodySetupObjectTextFactory

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetupObjectTextFactory.h, строка 13 · function

```
FBodySetupObjectTextFactory::FBodySetupObjectTextFactory()
```

AST · строки 13–13

```
13 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
13 Пустое тело функции.
```

<a id="sym-1308058"></a>

## FBodySetupObjectTextFactory::CanCreateClass

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetupObjectTextFactory.h, строка 14 · prototype

```
bool FBodySetupObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344197)

<a id="sym-1308059"></a>

## FBodySetupObjectTextFactory::ProcessConstructedObject

Source/Runtime/Engine/Classes/PhysicsEngine/BodySetupObjectTextFactory.h, строка 15 · prototype

```
void FBodySetupObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344198)

<a id="sym-1308060"></a>

## FKBoxElem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 17 · prototype

```
FKBoxElem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308061"></a>

## FKBoxElem::FKBoxElem

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 47 · function

```
FKBoxElem::FKBoxElem()
```

AST · строки 47–58

```
48 Инициализирует — : FKShapeElem(EAggCollisionShape::Box) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) , Orientation_DEPRECATED( FQuat::Identity ) #endif , Center( FVector::ZeroVector ) , Rotation( FRotator::ZeroRotator ) , X(1), Y(1), Z(1)
56 Пустое тело функции.
```

<a id="sym-1308062"></a>

## FKBoxElem::FKBoxElem

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 60 · function

```
FKBoxElem::FKBoxElem(float s)
```

AST · строки 60–71

```
61 Инициализирует — : FKShapeElem(EAggCollisionShape::Box) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) , Orientation_DEPRECATED( FQuat::Identity ) #endif , Center( FVector::ZeroVector ) , Rotation(FRotator::ZeroRotator) , X(s), Y(s), Z(s)
69 Пустое тело функции.
```

<a id="sym-1308063"></a>

## FKBoxElem::FKBoxElem

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 73 · function

```
FKBoxElem::FKBoxElem(float InX,float InY,float InZ)
```

AST · строки 73–84

```
74 Инициализирует — : FKShapeElem(EAggCollisionShape::Box) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) , Orientation_DEPRECATED( FQuat::Identity ) #endif , Center( FVector::ZeroVector ) , Rotation(FRotator::ZeroRotator) , X(InX), Y(InY), Z(InZ)
82 Пустое тело функции.
```

<a id="sym-1308064"></a>

## FKBoxElem::~FKBoxElem

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 86 · prototype

```
FKBoxElem::~FKBoxElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319401)

<a id="sym-1308065"></a>

## FKBoxElem::FixupDeprecated

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 89 · prototype

```
void FKBoxElem::FixupDeprecated(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344166)

<a id="sym-1308066"></a>

## operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 92 · function

```
bool operator ==(const FKBoxElem & LHS,const FKBoxElem & RHS)
```

AST · строки 92–99

```
94 Возвращает ( LHS.Center == RHS.Center && LHS.Rotation == RHS.Rotation && LHS.X == RHS.X && LHS.Y == RHS.Y && LHS.Z == RHS.Z )
```

<a id="sym-1308067"></a>

## FKBoxElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 102 · function

```
FTransform FKBoxElem::GetTransform() const
```

Возвращает результат FTransform с аргументами  Rotation, Center . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FTransform( Rotation, Center )
```

<a id="sym-1308068"></a>

## FKBoxElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 107 · function

```
void FKBoxElem::SetTransform(const FTransform & InTransform)
```

AST · строки 107–112

```
109 Вызывает ensure(InTransform.IsValid())
110 Записывает в Rotation значение InTransform.Rotator()
111 Записывает в Center значение InTransform.GetLocation()
```

<a id="sym-1308069"></a>

## FKBoxElem::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 115 · function

```
FVector::FReal FKBoxElem::GetVolume(const FVector & Scale3D) const
```

Возвращает результат GetScaledVolume с аргументами Scale3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает GetScaledVolume(Scale3D)
```

<a id="sym-1308070"></a>

## FKBoxElem::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 117 · function

```
FVector::FReal FKBoxElem::GetScaledVolume(const FVector & Scale3D) const
```

Возвращает результат FMath::Abs с аргументами Scale3D.X * Scale3D.Y * Scale3D.Z * X * Y * Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FMath::Abs(Scale3D.X * Scale3D.Y * Scale3D.Z * X * Y * Z)
```

<a id="sym-1308071"></a>

## FKBoxElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 119 · prototype

```
void FKBoxElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345455)

<a id="sym-1308072"></a>

## FKBoxElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 120 · prototype

```
void FKBoxElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345456)

<a id="sym-1308073"></a>

## FKBoxElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 122 · prototype

```
void FKBoxElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345457)

<a id="sym-1308074"></a>

## FKBoxElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 123 · prototype

```
void FKBoxElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345458)

<a id="sym-1308075"></a>

## FKBoxElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 125 · prototype

```
void FKBoxElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345459)

<a id="sym-1308076"></a>

## FKBoxElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 127 · prototype

```
FBox FKBoxElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319402)

<a id="sym-1308077"></a>

## FKBoxElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 129 · prototype

```
void FKBoxElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344167)

<a id="sym-1308078"></a>

## FKBoxElem::GetFinalScaled

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 131 · prototype

```
FKBoxElem FKBoxElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344168)

<a id="sym-1308079"></a>

## FKBoxElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 141 · prototype

```
float FKBoxElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BodyToWorldTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344169)

Комментарий исходника

```
Finds the shortest distance between the element and a world position. Input and output are given in world space
@param	WorldPosition	The point we are trying to get close to
@param	BodyToWorldTM	The transform to convert BodySetup into world space
@return					The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside one of the shapes.
```

<a id="sym-1308080"></a>

## FKBoxElem::GetClosestPointAndNormal

Source/Runtime/Engine/Classes/PhysicsEngine/BoxElem.h, строка 152 · prototype

```
float FKBoxElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BodyToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344170)

Комментарий исходника

```
Finds the closest point on the shape given a world position. Input and output are given in world space
@param	WorldPosition			The point we are trying to get close to
@param	BodyToWorldTM			The transform to convert BodySetup into world space
@param	ClosestWorldPosition	The closest point on the shape in world space
@param	Normal					The normal of the feature associated with ClosestWorldPosition.
@return							The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside the shape.
```

<a id="sym-1308081"></a>

## UChaosBlueprintLibrary::GetEventRelayFromContext

Source/Runtime/Engine/Classes/PhysicsEngine/ChaosBlueprintLibrary.h, строка 16 · prototype

```
const UChaosEventRelay * UChaosBlueprintLibrary::GetEventRelayFromContext(UObject * ContextObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344609)

<a id="sym-1308082"></a>

## AClusterUnionActor::AClusterUnionActor

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionActor.h, строка 18 · prototype

```
AClusterUnionActor::AClusterUnionActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344207)

<a id="sym-1308083"></a>

## AClusterUnionActor::GetClusterUnionComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionActor.h, строка 21 · function

```
UClusterUnionComponent * AClusterUnionActor::GetClusterUnionComponent() const
```

AST · строки 21–21

```
21 Возвращает ClusterUnion
```

<a id="sym-1308084"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogClusterUnion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1308085"></a>

## FClusterUnionBoneData::FClusterUnionBoneData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 40 · prototype

```
FClusterUnionBoneData::FClusterUnionBoneData()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308086"></a>

## FClusterUnionBoneData::FClusterUnionBoneData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 41 · function

```
FClusterUnionBoneData::FClusterUnionBoneData(int32 InBoneId)
```

AST · строки 41–43

```
41 Инициализирует — : ID(InBoneId)
42 Пустое тело функции.
```

<a id="sym-1308087"></a>

## FClusterUnionBoneData::FClusterUnionBoneData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 45 · function

```
FClusterUnionBoneData::FClusterUnionBoneData(int32 InBoneId,Chaos::FUniqueIdx InParticleID)
```

AST · строки 45–47

```
45 Инициализирует — : ID(InBoneId), ParticleID(InParticleID)
46 Пустое тело функции.
```

<a id="sym-1308088"></a>

## FClusterUnionBoneData::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 52 · function

```
bool FClusterUnionBoneData::operator ==(const FClusterUnionBoneData & Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 52–55

```
54 Возвращает ID == Other.ID
```

<a id="sym-1308089"></a>

## FClusterUnionBoneData::operator !=

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 57 · function

```
bool FClusterUnionBoneData::operator !=(const FClusterUnionBoneData & Other) const
```

AST · строки 57–60

```
59 Возвращает !(*this == Other)
```

<a id="sym-1308090"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 62 · function

```
uint32 GetTypeHash(const FClusterUnionBoneData & Data)
```

Возвращает результат GetTypeHash с аргументами Data.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetTypeHash(Data.ID)
```

<a id="sym-1308091"></a>

## FClusteredComponentData::FClusteredComponentData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 73 · prototype

```
FClusteredComponentData::FClusteredComponentData()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308092"></a>

## FClusteredComponentData::FClusteredComponentData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 85 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClusteredComponentData::FClusteredComponentData(const FClusteredComponentData & Other)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308093"></a>

## FClusteredComponentData::FClusteredComponentData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 86 · prototype

```
FClusteredComponentData::FClusteredComponentData(FClusteredComponentData && Other)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308094"></a>

## FClusteredComponentData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 87 · prototype

```
FClusteredComponentData & FClusteredComponentData::operator =(const FClusteredComponentData & Other)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308095"></a>

## FClusteredComponentData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 88 · prototype

```
FClusteredComponentData & FClusteredComponentData::operator =(FClusteredComponentData && Other)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308096"></a>

## FClusterUnionReplicatedData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 132 · prototype

```
FClusterUnionReplicatedData & FClusterUnionReplicatedData::operator =(const FClusterUnionReplicatedData &)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308097"></a>

## FClusterUnionReplicatedData::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 133 · prototype

```
bool FClusterUnionReplicatedData::operator ==(const FClusterUnionReplicatedData &) const
```

Явное объявление · строки 133–133

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308098"></a>

## FClusterUnionReplicatedData::operator !=

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 134 · prototype

```
bool FClusterUnionReplicatedData::operator !=(const FClusterUnionReplicatedData &) const
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308099"></a>

## FClusterUnionPendingAddData::FClusterUnionPendingAddData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 142 · prototype

```
FClusterUnionPendingAddData::FClusterUnionPendingAddData()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308100"></a>

## FClusterUnionPendingAddData::FClusterUnionPendingAddData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 153 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClusterUnionPendingAddData::FClusterUnionPendingAddData(const FClusterUnionPendingAddData & Other)
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308101"></a>

## FClusterUnionPendingAddData::FClusterUnionPendingAddData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 154 · prototype

```
FClusterUnionPendingAddData::FClusterUnionPendingAddData(FClusterUnionPendingAddData && Other)
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308102"></a>

## FClusterUnionPendingAddData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 155 · prototype

```
FClusterUnionPendingAddData & FClusterUnionPendingAddData::operator =(const FClusterUnionPendingAddData & Other)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308103"></a>

## FClusterUnionPendingAddData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 156 · prototype

```
FClusterUnionPendingAddData & FClusterUnionPendingAddData::operator =(FClusterUnionPendingAddData && Other)
```

Явное объявление · строки 156–156

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308104"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 176 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnClusterUnionAddedComponent,UPrimitiveComponent *,Component,const TSet<int32> &,BoneIds,bool,bIsNew)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionAddedComponent,UPrimitiveComponent *,Component,const TSet<int32> &,BoneIds,bool,bIsNew). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1308105"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 177 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnClusterUnionAddedComponentNative,UPrimitiveComponent *,const TArray<FClusterUnionBoneData> &,const TArray<FClusterUnionBoneData> &,bool)
```

Явное объявление · строки 177–177

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionAddedComponentNative,UPrimitiveComponent *,const TArray<FClusterUnionBoneData> &,const TArray<FClusterUnionBoneData> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1308106"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 179 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnClusterUnionRemovedComponent,UPrimitiveComponent *,Component)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionRemovedComponent,UPrimitiveComponent *,Component). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1308107"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 180 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnClusterUnionRemovedComponentNative,UPrimitiveComponent *,const TArray<FClusterUnionBoneData> &)
```

Явное объявление · строки 180–180

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionRemovedComponentNative,UPrimitiveComponent *,const TArray<FClusterUnionBoneData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1308108"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 182 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnClusterUnionBoundsChanged,UClusterUnionComponent *,Component,const FBoxSphereBounds &,Bounds)
```

Явное объявление · строки 182–182

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionBoundsChanged,UClusterUnionComponent *,Component,const FBoxSphereBounds &,Bounds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1308109"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 184 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnClusterUnionPostSyncBodies,const FClusterUnionInitializationData &)
```

Явное объявление · строки 184–184

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterUnionPostSyncBodies,const FClusterUnionInitializationData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1308110"></a>

## UClusterUnionComponent::UClusterUnionComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 217 · prototype

```
UClusterUnionComponent::UClusterUnionComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344212)

<a id="sym-1308111"></a>

## UClusterUnionComponent::~UClusterUnionComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 218 · prototype

```
UClusterUnionComponent::~UClusterUnionComponent()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344213)

<a id="sym-1308112"></a>

## UClusterUnionComponent::AddComponentToCluster

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 221 · prototype

```
void UClusterUnionComponent::AddComponentToCluster(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds,bool bRebuildGeometry=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344215)

<a id="sym-1308113"></a>

## UClusterUnionComponent::RemoveComponentFromCluster

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 224 · prototype

```
void UClusterUnionComponent::RemoveComponentFromCluster(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344218)

<a id="sym-1308114"></a>

## UClusterUnionComponent::RemoveComponentBonesFromCluster

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 227 · prototype

```
void UClusterUnionComponent::RemoveComponentBonesFromCluster(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344219)

<a id="sym-1308115"></a>

## UClusterUnionComponent::GetPrimitiveComponents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 230 · prototype

```
TArray<UPrimitiveComponent * > UClusterUnionComponent::GetPrimitiveComponents()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344224)

<a id="sym-1308116"></a>

## UClusterUnionComponent::GetActors

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 233 · prototype

```
TArray<AActor * > UClusterUnionComponent::GetActors()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344225)

<a id="sym-1308117"></a>

## UClusterUnionComponent::SetIsAnchored

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 237 · prototype

```
void UClusterUnionComponent::SetIsAnchored(bool bIsAnchored)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344226)

<a id="sym-1308118"></a>

## UClusterUnionComponent::IsAnchored

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 239 · prototype

```
bool UClusterUnionComponent::IsAnchored() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344227)

<a id="sym-1308119"></a>

## UClusterUnionComponent::SetEnableDamageFromCollision

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 242 · prototype

```
void UClusterUnionComponent::SetEnableDamageFromCollision(bool bValue)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344228)

<a id="sym-1308120"></a>

## UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 253 · function

```
UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey()
```

AST · строки 253–255

```
253 Инициализирует — : ComponentPtr(nullptr)
254 Пустое тело функции.
```

<a id="sym-1308121"></a>

## UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 257 · function

```
UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey(TObjectKey<UPrimitiveComponent> InComponentKey,UPrimitiveComponent * InComponent)
```

AST · строки 257–261

```
259 Записывает в ComponentKey значение InComponentKey
260 Записывает в ComponentPtr значение InComponent
```

<a id="sym-1308122"></a>

## UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 263 · function

```
UClusterUnionComponent::FMappedComponentKey::FMappedComponentKey(UPrimitiveComponent * InComponent)
```

AST · строки 263–267

```
265 Записывает в ComponentKey значение InComponent
266 Записывает в ComponentPtr значение InComponent
```

<a id="sym-1308123"></a>

## UClusterUnionComponent::FMappedComponentKey::operator <

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 269 · function

```
bool UClusterUnionComponent::FMappedComponentKey::operator <(const FMappedComponentKey & Other) const
```

Результат определяет оператор < для левого операнда ComponentKey и правого операнда Other.ComponentKey.

AST · строки 269–272

```
271 Возвращает ComponentKey < Other.ComponentKey
```

<a id="sym-1308124"></a>

## UClusterUnionComponent::FMappedComponentKey::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 274 · function

```
bool UClusterUnionComponent::FMappedComponentKey::operator ==(const FMappedComponentKey & Other) const
```

Результат определяет оператор == для левого операнда ComponentKey и правого операнда Other.ComponentKey.

AST · строки 274–277

```
276 Возвращает ComponentKey == Other.ComponentKey
```

<a id="sym-1308125"></a>

## UClusterUnionComponent::GetTypeHash

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 279 · function

```
uint32 UClusterUnionComponent::GetTypeHash(const FMappedComponentKey & InMappedComponentKey)
```

Возвращает результат GetTypeHash с аргументами InMappedComponentKey.ComponentKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает GetTypeHash(InMappedComponentKey.ComponentKey)
```

<a id="sym-1308126"></a>

## UClusterUnionComponent::FMappedBoneData::FMappedBoneData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 290 · prototype

```
UClusterUnionComponent::FMappedBoneData::FMappedBoneData()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308127"></a>

## UClusterUnionComponent::FMappedBoneData::FMappedBoneData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 292 · function

```
UClusterUnionComponent::FMappedBoneData::FMappedBoneData(Chaos::FPhysicsObjectHandle PhysicsObjectHande,Chaos::FPBDRigidParticle * RigidParticle,const Chaos::FUniqueIdx & ParticleID,const FTransform & ChildToParentTransform)
```

AST · строки 292–298

```
293 Инициализирует — : PhysicsObjectHandle(PhysicsObjectHande) , RigidParticle(RigidParticle) , ParticleID(ParticleID) , ChildToParentTransform(ChildToParentTransform)
297 Пустое тело функции.
```

<a id="sym-1308128"></a>

## UClusterUnionComponent::SyncClusterUnionFromProxy

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 310 · prototype

```
void UClusterUnionComponent::SyncClusterUnionFromProxy(const FTransform & NewTransform,TArray<TTuple<UPrimitiveComponent *,FTransform>> * OutNewComponents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344244)

Комментарий исходника

```
SyncClusterUnionFromProxy will examine the make up of the cluster union (particles, child to parent, etc.) and do whatever is needed on the GT in terms of bookkeeping.
```

<a id="sym-1308129"></a>

## UClusterUnionComponent::IsComponentAdded

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 313 · function

```
bool UClusterUnionComponent::IsComponentAdded(UPrimitiveComponent * Component)
```

AST · строки 313–313

```
313 Возвращает PerComponentData.Contains(Component) || PendingComponentSync.Contains(Component)
```

<a id="sym-1308130"></a>

## UClusterUnionComponent::WakeAllRigidBodies

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 315 · prototype

```
void UClusterUnionComponent::WakeAllRigidBodies()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344263)

<a id="sym-1308131"></a>

## UClusterUnionComponent::IsAnyRigidBodyAwake

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 316 · prototype

```
bool UClusterUnionComponent::IsAnyRigidBodyAwake()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344264)

<a id="sym-1308132"></a>

## UClusterUnionComponent::SetMassOverrideInKg

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 320 · prototype

```
void UClusterUnionComponent::SetMassOverrideInKg(FName BoneName,float MassInKg,bool bOverrideMass)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344265)

Комментарий исходника

```
Set the cluster union total mass. NOTE: if the cluster breaks the mass will be recalculated from the
remaining components. Use OnComponentAddedEvent and OnComponentRemovedEvent to trap this and re-apply custom masses.
```

<a id="sym-1308133"></a>

## UClusterUnionComponent::LineTraceComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 323 · prototype

```
bool UClusterUnionComponent::LineTraceComponent(TArray<FHitResult> & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344266)

Комментарий исходника

```
Multi-trace/sweep functions that only make sense in the context of a cluster union.
```

<a id="sym-1308134"></a>

## UClusterUnionComponent::SweepComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 324 · prototype

```
bool UClusterUnionComponent::SweepComponent(TArray<FHitResult> & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344268)

<a id="sym-1308135"></a>

## UClusterUnionComponent::VisitAllCurrentChildComponents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 341 · prototype

```
void UClusterUnionComponent::VisitAllCurrentChildComponents(const TFunction<bool (UPrimitiveComponent *)> & Lambda) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344284)

Комментарий исходника

```
Lambda returns whether or not iteration should continue;
```

<a id="sym-1308136"></a>

## UClusterUnionComponent::VisitAllCurrentActors

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 342 · prototype

```
void UClusterUnionComponent::VisitAllCurrentActors(const TFunction<bool (AActor *)> & Lambda) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344285)

<a id="sym-1308137"></a>

## UClusterUnionComponent::NumChildClusterComponents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 344 · prototype

```
int32 UClusterUnionComponent::NumChildClusterComponents() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344290)

<a id="sym-1308138"></a>

## UClusterUnionComponent::ForceRebuildGTParticleGeometry

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 349 · prototype

```
void UClusterUnionComponent::ForceRebuildGTParticleGeometry()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344222)

Комментарий исходника

```
Force a rebuild of the GT geometry. This needs to happen immediately when we add/remove on the GT so that the SQ is up to date
and doesn't need to wait for the next OnSyncBodies.
```

<a id="sym-1308139"></a>

## UClusterUnionComponent::GetSpatialAcceleration

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 351 · prototype

```
const FSpatialAcceleration * UClusterUnionComponent::GetSpatialAcceleration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1308140"></a>

## UClusterUnionComponent::GetAddedBoneIdsForComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 353 · prototype

```
TArray<int32> UClusterUnionComponent::GetAddedBoneIdsForComponent(UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344288)

<a id="sym-1308141"></a>

## UClusterUnionComponent::ChangeIfComponentBonesAreMainParticle

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 354 · prototype

```
void UClusterUnionComponent::ChangeIfComponentBonesAreMainParticle(UPrimitiveComponent * Component,const TArray<int32> & BoneIds,bool bIsMain)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344293)

<a id="sym-1308142"></a>

## UClusterUnionComponent::FindChildPhysicsObjectByShapeIndex

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 359 · prototype

```
Chaos::FPhysicsObjectHandle UClusterUnionComponent::FindChildPhysicsObjectByShapeIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344294)

Комментарий исходника

```
This function will return information from the latest physics sync. Thus adding a new bones
to a cluster union will not allow those indices to be valid for use in this function
until the next time we sync from the PT.
```

<a id="sym-1308143"></a>

## UClusterUnionComponent::ForceSetChildToParent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 366 · prototype

```
void UClusterUnionComponent::ForceSetChildToParent(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds,const TArray<FTransform> & ChildToParent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344253)

Комментарий исходника

```
This should only be called on the client when replication happens.
```

<a id="sym-1308144"></a>

## UClusterUnionComponent::OnChildToParentUpdated

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 368 · function

```
void UClusterUnionComponent::OnChildToParentUpdated(UPrimitiveComponent * ChangedComponent,const FLocalBonesToTransformMap & PerBoneChildToParent,const FTransform & NewTransform,TArray<TTuple<UPrimitiveComponent *,FTransform>> * OutNewComponents)
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1308145"></a>

## UClusterUnionComponent::SetDisabled

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 370 · prototype

```
void UClusterUnionComponent::SetDisabled(const bool Disabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344254)

<a id="sym-1308146"></a>

## UClusterUnionComponent::GetDisabled

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 371 · prototype

```
bool UClusterUnionComponent::GetDisabled() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344255)

<a id="sym-1308147"></a>

## UClusterUnionComponent::SetSleepType

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 373 · prototype

```
void UClusterUnionComponent::SetSleepType(const Chaos::ESleepType SleepType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344258)

<a id="sym-1308148"></a>

## UClusterUnionComponent::GetSleepType

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 374 · prototype

```
Chaos::ESleepType UClusterUnionComponent::GetSleepType() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344259)

<a id="sym-1308149"></a>

## UClusterUnionComponent::SetRigidState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 376 · prototype

```
void UClusterUnionComponent::SetRigidState(const Chaos::EObjectStateType ObjectState)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344260)

<a id="sym-1308150"></a>

## UClusterUnionComponent::GetRigidState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 377 · prototype

```
Chaos::EObjectStateType UClusterUnionComponent::GetRigidState() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344261)

<a id="sym-1308151"></a>

## UClusterUnionComponent::SetGravityEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 379 · prototype

```
void UClusterUnionComponent::SetGravityEnabled(const bool Enabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344256)

<a id="sym-1308152"></a>

## UClusterUnionComponent::GetGravityEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 380 · prototype

```
bool UClusterUnionComponent::GetGravityEnabled() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344257)

<a id="sym-1308153"></a>

## UClusterUnionComponent::BroadcastComponentAddedEvents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 384 · prototype

```
void UClusterUnionComponent::BroadcastComponentAddedEvents(UPrimitiveComponent * ChangedComponent,const TArray<FClusterUnionBoneData> & BoneIds,bool bIsNew,const TArray<FClusterUnionBoneData> & RemovedBoneIDs)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344249)

<a id="sym-1308154"></a>

## UClusterUnionComponent::BroadcastComponentRemovedEvents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 385 · prototype

```
void UClusterUnionComponent::BroadcastComponentRemovedEvents(UPrimitiveComponent * ChangedComponent,const TArray<FClusterUnionBoneData> & InRemovedBonesData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344250)

<a id="sym-1308155"></a>

## UClusterUnionComponent::GetPhysicsProxy

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 387 · function

```
Chaos::FClusterUnionPhysicsProxy * UClusterUnionComponent::GetPhysicsProxy() const
```

AST · строки 387–387

```
387 Возвращает PhysicsProxy
```

<a id="sym-1308156"></a>

## UClusterUnionComponent::GetPhysicsProxy

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 388 · function

```
Chaos::FClusterUnionPhysicsProxy * UClusterUnionComponent::GetPhysicsProxy()
```

AST · строки 388–388

```
388 Возвращает PhysicsProxy
```

<a id="sym-1308157"></a>

## UClusterUnionComponent::IsAuthority

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 399 · prototype

```
bool UClusterUnionComponent::IsAuthority() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344229)

Комментарий исходника

```
Whether or not this code is running on the server.
```

<a id="sym-1308158"></a>

## UClusterUnionComponent::GetReplicatedRigidState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 401 · function

```
const FClusterUnionReplicatedData & UClusterUnionComponent::GetReplicatedRigidState() const
```

Границы Ctags · строки 401–401

```
401 Возвращает ReplicatedRigidState
```

<a id="sym-1308159"></a>

## UClusterUnionComponent::OnRep_RigidState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 447 · prototype

```
void UClusterUnionComponent::OnRep_RigidState()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344251)

Комментарий исходника

```
Handles changes to ReplicatedRigidState. Note that this function does not handle replication of X/R since we make use
of the scene component's default replication for that.
```

<a id="sym-1308160"></a>

## UClusterUnionComponent::GetChaosScene

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 451 · prototype

```
FPhysScene_Chaos * UClusterUnionComponent::GetChaosScene() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344214)

<a id="sym-1308161"></a>

## UClusterUnionComponent::GetBoneIDsFromComponentData

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 463 · function

```
void UClusterUnionComponent::GetBoneIDsFromComponentData(TContainer & OutBoneIDs,const TSourceData & InSourceData) const
```

AST · строки 463–471

```
465 Операция — static_assert(std::is_same_v<TSourceData, FClusterUnionPendingAddData> || std::is_same_v<TSourceData, FClusteredComponentData>, "Only FClusterUnionPendingAddData and FClusteredComponentData are supported");
467 Вызывает OutBoneIDs.Reset()
468 Вызывает OutBoneIDs.Reserve(InSourceData.BonesData.Num())
470 Вызывает Algo::Transform(InSourceData.BonesData, OutBoneIDs, &FClusterUnionBoneData::ID)
```

<a id="sym-1308162"></a>

## UClusterUnionComponent::HandleComponentPhysicsStateChange

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 477 · prototype

```
void UClusterUnionComponent::HandleComponentPhysicsStateChange(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344242)

Комментарий исходника

```
Need to handle the fact that this component may or may not be initialized prior to the components referenced in
ClusteredComponentsReferences. This function lets us listen to OnComponentPhysicsStateChanged on the incoming
primitive component so that once the physics state is properly created we can begin the process of adding it.
```

<a id="sym-1308163"></a>

## UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 481 · prototype

```
void UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344243)

Комментарий исходника

```
Once in the cluster union, if the component's physics state is destroyed, we should remove it from the cluster union.
```

<a id="sym-1308164"></a>

## UClusterUnionComponent::HandleAddOrModifiedClusteredComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 485 · prototype

```
void UClusterUnionComponent::HandleAddOrModifiedClusteredComponent(const FMappedComponentKey & ChangedComponentData,const FLocalBonesToTransformMap & PerBoneChildToParent,const FTransform & NewTransform,TArray<TTuple<UPrimitiveComponent *,FTransform>> * OutNewComponents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344245)

Комментарий исходника

```
These functions only get called when the physics thread syncs to the game thread thereby enforcing a physics thread authoritative view of
what particles are currently contained within the cluster union.
```

<a id="sym-1308165"></a>

## UClusterUnionComponent::HandleRemovedClusteredComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 486 · prototype

```
void UClusterUnionComponent::HandleRemovedClusteredComponent(TObjectKey<UPrimitiveComponent> RemovedComponent,const FClusteredComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344248)

<a id="sym-1308166"></a>

## UClusterUnionComponent::GetAllCurrentChildComponents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 488 · prototype

```
TArray<UPrimitiveComponent * > UClusterUnionComponent::GetAllCurrentChildComponents() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344280)

<a id="sym-1308167"></a>

## UClusterUnionComponent::GetAllCurrentActors

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 489 · prototype

```
TArray<AActor * > UClusterUnionComponent::GetAllCurrentActors() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344282)

<a id="sym-1308168"></a>

## UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 490 · prototype

```
void UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision(ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const TFunction<bool (UPrimitiveComponent *)> & Lambda) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344286)

<a id="sym-1308169"></a>

## UClusterUnionComponent::AddGTParticleGeometry

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 493 · prototype

```
void UClusterUnionComponent::AddGTParticleGeometry(const TArray<Chaos::FPhysicsObjectHandle> & PhysicsObjects)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344220)

Комментарий исходника

```
Merge all the physics objects geometries into the cluster union
```

<a id="sym-1308170"></a>

## UClusterUnionComponent::RemoveGTParticleGeometry

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 496 · prototype

```
void UClusterUnionComponent::RemoveGTParticleGeometry(const TSet<Chaos::FPhysicsObjectHandle> & PhysicsObjects)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344221)

Комментарий исходника

```
Remove all the physics objects geometries from the cluster union
```

<a id="sym-1308171"></a>

## UClusterUnionComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 500 · prototype

```
void UClusterUnionComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344230)

<a id="sym-1308172"></a>

## UClusterUnionComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 501 · prototype

```
void UClusterUnionComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344231)

<a id="sym-1308173"></a>

## UClusterUnionComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 502 · prototype

```
bool UClusterUnionComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344236)

<a id="sym-1308174"></a>

## UClusterUnionComponent::HasValidPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 503 · prototype

```
bool UClusterUnionComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344237)

<a id="sym-1308175"></a>

## UClusterUnionComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 504 · prototype

```
void UClusterUnionComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344252)

<a id="sym-1308176"></a>

## UClusterUnionComponent::GetBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 513 · function

```
FBodyInstance * UClusterUnionComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 513–513

```
513 Возвращает nullptr
```

<a id="sym-1308177"></a>

## UClusterUnionComponent::SetSimulatePhysics

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 514 · prototype

```
void UClusterUnionComponent::SetSimulatePhysics(bool bSimulate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344262)

<a id="sym-1308178"></a>

## UClusterUnionComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 515 · function

```
bool UClusterUnionComponent::CanEditSimulatePhysics()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 515–515

```
515 Возвращает true
```

<a id="sym-1308179"></a>

## UClusterUnionComponent::LineTraceComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 516 · prototype

```
bool UClusterUnionComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344270)

<a id="sym-1308180"></a>

## UClusterUnionComponent::SweepComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 517 · prototype

```
bool UClusterUnionComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344272)

<a id="sym-1308181"></a>

## UClusterUnionComponent::OverlapComponentWithResult

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 518 · prototype

```
bool UClusterUnionComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344274)

<a id="sym-1308182"></a>

## UClusterUnionComponent::ComponentOverlapComponentWithResultImpl

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 519 · prototype

```
bool UClusterUnionComponent::ComponentOverlapComponentWithResultImpl(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344276)

<a id="sym-1308183"></a>

## UClusterUnionComponent::ShouldDispatchWakeEvents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 520 · function

```
bool UClusterUnionComponent::ShouldDispatchWakeEvents(FName BoneName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 520–520

```
520 Возвращает true
```

<a id="sym-1308184"></a>

## UClusterUnionComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 521 · prototype

```
bool UClusterUnionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344291)

<a id="sym-1308185"></a>

## UClusterUnionComponent::OnReceiveReplicatedState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 526 · prototype

```
void UClusterUnionComponent::OnReceiveReplicatedState(const FVector X,const FQuat R,const FVector V,const FVector W)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344232)

<a id="sym-1308186"></a>

## UClusterUnionComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 527 · prototype

```
void UClusterUnionComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344233)

<a id="sym-1308187"></a>

## UClusterUnionComponent::CalcBounds

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 528 · prototype

```
FBoxSphereBounds UClusterUnionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344234)

<a id="sym-1308188"></a>

## UClusterUnionComponent::GetComponentVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 529 · prototype

```
FVector UClusterUnionComponent::GetComponentVelocity() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344235)

<a id="sym-1308189"></a>

## UClusterUnionComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 534 · prototype

```
Chaos::FPhysicsObject * UClusterUnionComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344238)

<a id="sym-1308190"></a>

## UClusterUnionComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 535 · prototype

```
Chaos::FPhysicsObject * UClusterUnionComponent::GetPhysicsObjectByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344239)

<a id="sym-1308191"></a>

## UClusterUnionComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 536 · prototype

```
TArray<Chaos::FPhysicsObject * > UClusterUnionComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344240)

<a id="sym-1308192"></a>

## UClusterUnionComponent::GetIdFromGTParticle

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 537 · prototype

```
Chaos::FPhysicsObjectId UClusterUnionComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344241)

<a id="sym-1308193"></a>

## UClusterUnionComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionComponent.h, строка 542 · prototype

```
void UClusterUnionComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344289)

<a id="sym-1308194"></a>

## UClusterUnionReplicatedProxyComponent::UClusterUnionReplicatedProxyComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 29 · prototype

```
UClusterUnionReplicatedProxyComponent::UClusterUnionReplicatedProxyComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344295)

<a id="sym-1308195"></a>

## UClusterUnionReplicatedProxyComponent::GetParentClusterUnionComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 32 · function

```
UClusterUnionComponent * UClusterUnionReplicatedProxyComponent::GetParentClusterUnionComponent() const
```

Возвращает результат ParentClusterUnion.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ParentClusterUnion.Get()
```

<a id="sym-1308196"></a>

## UClusterUnionReplicatedProxyComponent::SetParentClusterUnion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 35 · prototype

```
void UClusterUnionReplicatedProxyComponent::SetParentClusterUnion(UClusterUnionComponent * InComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344298)

<a id="sym-1308197"></a>

## UClusterUnionReplicatedProxyComponent::GetChildClusteredComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 38 · function

```
UPrimitiveComponent * UClusterUnionReplicatedProxyComponent::GetChildClusteredComponent() const
```

Возвращает результат ChildClusteredComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ChildClusteredComponent.Get()
```

<a id="sym-1308198"></a>

## UClusterUnionReplicatedProxyComponent::SetChildClusteredComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 41 · prototype

```
void UClusterUnionReplicatedProxyComponent::SetChildClusteredComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344299)

<a id="sym-1308199"></a>

## UClusterUnionReplicatedProxyComponent::SetParticleBoneIds

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 44 · prototype

```
void UClusterUnionReplicatedProxyComponent::SetParticleBoneIds(const TArray<int32> & InIds)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344300)

<a id="sym-1308200"></a>

## UClusterUnionReplicatedProxyComponent::GetParticleBoneIds

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 47 · function

```
const TArray<int32> & UClusterUnionReplicatedProxyComponent::GetParticleBoneIds() const
```

Границы Ctags · строки 47–47

```
47 Возвращает ParticleBoneIds
```

<a id="sym-1308201"></a>

## UClusterUnionReplicatedProxyComponent::SetParticleChildToParent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 50 · prototype

```
void UClusterUnionReplicatedProxyComponent::SetParticleChildToParent(int32 BoneId,const FTransform & ChildToParent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344301)

<a id="sym-1308202"></a>

## UClusterUnionReplicatedProxyComponent::MarkPendingDeletion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 53 · function

```
void UClusterUnionReplicatedProxyComponent::MarkPendingDeletion()
```

Выполняет присваивание bIsPendingDeletion из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в bIsPendingDeletion значение true
```

<a id="sym-1308203"></a>

## UClusterUnionReplicatedProxyComponent::IsPendingDeletion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 56 · function

```
bool UClusterUnionReplicatedProxyComponent::IsPendingDeletion() const
```

AST · строки 56–56

```
56 Возвращает bIsPendingDeletion
```

<a id="sym-1308204"></a>

## UClusterUnionReplicatedProxyComponent::ResetTransientState

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 59 · prototype

```
void UClusterUnionReplicatedProxyComponent::ResetTransientState()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344308)

Комментарий исходника

```
reinitialize the internal transient state of the replicated proxy
```

<a id="sym-1308205"></a>

## UClusterUnionReplicatedProxyComponent::GetParticleChildToParents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 61 · function

```
const TArray<FTransform> & UClusterUnionReplicatedProxyComponent::GetParticleChildToParents()
```

Границы Ctags · строки 61–61

```
61 Возвращает ParticleChildToParents
```

<a id="sym-1308206"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParentClusterUnion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 66 · prototype

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParentClusterUnion()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344302)

<a id="sym-1308207"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ChildClusteredComponent

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 69 · prototype

```
void UClusterUnionReplicatedProxyComponent::OnRep_ChildClusteredComponent()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344303)

<a id="sym-1308208"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParticleBoneIds

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 72 · prototype

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParticleBoneIds()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344304)

<a id="sym-1308209"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParticleChildToParents

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 75 · prototype

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParticleChildToParents()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344305)

<a id="sym-1308210"></a>

## UClusterUnionReplicatedProxyComponent::DeferSetChildToParentChildUntilClusteredComponentInParentUnion

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 107 · prototype

```
void UClusterUnionReplicatedProxyComponent::DeferSetChildToParentChildUntilClusteredComponentInParentUnion()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344310)

<a id="sym-1308211"></a>

## UClusterUnionReplicatedProxyComponent::AddComponentToCluster

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 109 · prototype

```
void UClusterUnionReplicatedProxyComponent::AddComponentToCluster()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344309)

<a id="sym-1308212"></a>

## UClusterUnionReplicatedProxyComponent::EndPlay

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 113 · prototype

```
void UClusterUnionReplicatedProxyComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344297)

<a id="sym-1308213"></a>

## UClusterUnionReplicatedProxyComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 114 · prototype

```
void UClusterUnionReplicatedProxyComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344296)

<a id="sym-1308214"></a>

## UClusterUnionReplicatedProxyComponent::PostRepNotifies

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 119 · prototype

```
void UClusterUnionReplicatedProxyComponent::PostRepNotifies()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344306)

<a id="sym-1308215"></a>

## UClusterUnionReplicatedProxyComponent::FlushNetDormancyIfNeeded

Source/Runtime/Engine/Classes/PhysicsEngine/ClusterUnionReplicatedProxyComponent.h, строка 123 · prototype

```
void UClusterUnionReplicatedProxyComponent::FlushNetDormancyIfNeeded()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344307)

<a id="sym-1308216"></a>

## FConstraintDrive::FConstraintDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 66 · prototype

```
FConstraintDrive::FConstraintDrive()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344362)

<a id="sym-1308217"></a>

## FConstraintDrive::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 77 · prototype

```
void FConstraintDrive::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344371)

Комментарий исходника

```
These functions may leave the struct in an invalid state unless calling UpdatePhysX* functions.
They are only meant as helpers for FConstraintInstance
```

<a id="sym-1308218"></a>

## FLinearDriveConstraint::FLinearDriveConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 116 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FLinearDriveConstraint::FLinearDriveConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344363)

<a id="sym-1308219"></a>

## FLinearDriveConstraint::IsPositionDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 118 · function

```
bool FLinearDriveConstraint::IsPositionDriveEnabled() const
```

AST · строки 118–121

```
120 Возвращает XDrive.bEnablePositionDrive || YDrive.bEnablePositionDrive || ZDrive.bEnablePositionDrive
```

<a id="sym-1308220"></a>

## FLinearDriveConstraint::IsVelocityDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 123 · function

```
bool FLinearDriveConstraint::IsVelocityDriveEnabled() const
```

AST · строки 123–126

```
125 Возвращает XDrive.bEnableVelocityDrive || YDrive.bEnableVelocityDrive || ZDrive.bEnableVelocityDrive
```

<a id="sym-1308221"></a>

## FLinearDriveConstraint::SetLinearPositionDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 130 · prototype

```
void FLinearDriveConstraint::SetLinearPositionDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344365)

Комментарий исходника

```
These functions may leave the struct in an invalid state unless calling UpdatePhysX* functions.
They are only meant as helpers for FConstraintInstance
```

<a id="sym-1308222"></a>

## FLinearDriveConstraint::SetLinearVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 131 · prototype

```
void FLinearDriveConstraint::SetLinearVelocityDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344366)

<a id="sym-1308223"></a>

## FLinearDriveConstraint::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 132 · prototype

```
void FLinearDriveConstraint::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344372)

<a id="sym-1308224"></a>

## FLinearDriveConstraint::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 133 · prototype

```
void FLinearDriveConstraint::SetDriveParams(const FVector & InStiffness,const FVector & InDamping,const FVector & InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344373)

<a id="sym-1308225"></a>

## FLinearDriveConstraint::GetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 134 · prototype

```
void FLinearDriveConstraint::GetDriveParams(float & OutStiffness,float & OutDamping,float & OutForceLimit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344374)

<a id="sym-1308226"></a>

## FLinearDriveConstraint::GetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 135 · prototype

```
void FLinearDriveConstraint::GetDriveParams(FVector & OutStiffness,FVector & OutDamping,FVector & OutForceLimit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344375)

<a id="sym-1308227"></a>

## FLinearDriveConstraint::SetAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 136 · prototype

```
void FLinearDriveConstraint::SetAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344376)

<a id="sym-1308228"></a>

## FLinearDriveConstraint::GetAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 137 · prototype

```
bool FLinearDriveConstraint::GetAccelerationMode() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344377)

<a id="sym-1308229"></a>

## FAngularDriveConstraint::FAngularDriveConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 181 · prototype

```
FAngularDriveConstraint::FAngularDriveConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344364)

<a id="sym-1308230"></a>

## FAngularDriveConstraint::IsOrientationDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 183 · function

```
bool FAngularDriveConstraint::IsOrientationDriveEnabled() const
```

AST · строки 183–193

```
185 Если (AngularDriveMode == EAngularDriveMode::TwistAndSwing)
187   Возвращает TwistDrive.bEnablePositionDrive || SwingDrive.bEnablePositionDrive
189 Иначе
191   Возвращает SlerpDrive.bEnablePositionDrive
```

<a id="sym-1308231"></a>

## FAngularDriveConstraint::IsVelocityDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 195 · function

```
bool FAngularDriveConstraint::IsVelocityDriveEnabled() const
```

AST · строки 195–206

```
197 Если (AngularDriveMode == EAngularDriveMode::TwistAndSwing)
199   Возвращает TwistDrive.bEnableVelocityDrive || SwingDrive.bEnableVelocityDrive
201 Иначе
203   Возвращает SlerpDrive.bEnableVelocityDrive
```

<a id="sym-1308232"></a>

## FAngularDriveConstraint::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 213 · prototype

```
void FAngularDriveConstraint::SetOrientationDriveTwistAndSwing(bool InEnableTwistDrive,bool InEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344367)

Комментарий исходника

```
These functions may leave the struct in an invalid state unless calling UpdatePhysX* functions.
They are only meant as helpers for FConstraintInstance
```

<a id="sym-1308233"></a>

## FAngularDriveConstraint::SetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 214 · prototype

```
void FAngularDriveConstraint::SetOrientationDriveSLERP(bool InEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344368)

<a id="sym-1308234"></a>

## FAngularDriveConstraint::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 215 · prototype

```
void FAngularDriveConstraint::SetAngularVelocityDriveTwistAndSwing(bool InEnableTwistDrive,bool InEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344369)

<a id="sym-1308235"></a>

## FAngularDriveConstraint::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 216 · prototype

```
void FAngularDriveConstraint::SetAngularVelocityDriveSLERP(bool InEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344370)

<a id="sym-1308236"></a>

## FAngularDriveConstraint::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 218 · prototype

```
void FAngularDriveConstraint::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344379)

Комментарий исходника

```
Sets the three drive parameters (swing, twist and slerp) to the same value
```

<a id="sym-1308237"></a>

## FAngularDriveConstraint::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 220 · prototype

```
void FAngularDriveConstraint::SetDriveParams(const FVector & InStiffness,const FVector & InDamping,const FVector & InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344380)

Комментарий исходника

```
Sets drive parameters in the order swing, twist, slerp
```

<a id="sym-1308238"></a>

## FAngularDriveConstraint::GetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 222 · prototype

```
void FAngularDriveConstraint::GetDriveParams(float & OutStiffness,float & OutDamping,float & OutForceLimit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344381)

Комментарий исходника

```
Gets just the swing drive parameters - assuming the single-float set function has previously been used
```

<a id="sym-1308239"></a>

## FAngularDriveConstraint::GetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 224 · prototype

```
void FAngularDriveConstraint::GetDriveParams(FVector & OutStiffness,FVector & OutDamping,FVector & OutForceLimit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344382)

Комментарий исходника

```
Gets drive parameters in the order swing, twist, slerp
```

<a id="sym-1308240"></a>

## FAngularDriveConstraint::SetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 225 · prototype

```
void FAngularDriveConstraint::SetAngularDriveMode(EAngularDriveMode::Type DriveMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344378)

<a id="sym-1308241"></a>

## FAngularDriveConstraint::SetAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 226 · prototype

```
void FAngularDriveConstraint::SetAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344383)

<a id="sym-1308242"></a>

## FAngularDriveConstraint::GetAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintDrives.h, строка 227 · prototype

```
bool FAngularDriveConstraint::GetAccelerationMode() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344384)

<a id="sym-1308243"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(EConstraintTransformComponentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1308244"></a>

## CalculateRelativeBoneTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 52 · prototype

```
FTransform CalculateRelativeBoneTransform(const FName ToBoneName,const FName FromBoneName,const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344387)

Комментарий исходника

```
Returns the 'To' bone's transform relative to the 'From' bone.
```

<a id="sym-1308245"></a>

## FConstraintProfileProperties::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 58 · prototype

```
FConstraintProfileProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308246"></a>

## FConstraintProfileProperties::FConstraintProfileProperties

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 186 · prototype

```
FConstraintProfileProperties::FConstraintProfileProperties()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344389)

<a id="sym-1308247"></a>

## FConstraintProfileProperties::Update_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 189 · prototype

```
void FConstraintProfileProperties::Update_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass,float UseScale,bool InInitialize=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344427)

Комментарий исходника

```
Updates physx joint properties from unreal properties (limits, drives, flags, etc...)
```

<a id="sym-1308248"></a>

## FConstraintProfileProperties::UpdateBreakable_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 192 · prototype

```
void FConstraintProfileProperties::UpdateBreakable_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344396)

Комментарий исходника

```
Updates joint breakable properties (threshold, etc...)
```

<a id="sym-1308249"></a>

## FConstraintProfileProperties::UpdatePlasticity_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 195 · prototype

```
void FConstraintProfileProperties::UpdatePlasticity_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344401)

Комментарий исходника

```
Updates joint breakable properties (threshold, etc...)
```

<a id="sym-1308250"></a>

## FConstraintProfileProperties::UpdateContactTransferScale_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 198 · prototype

```
void FConstraintProfileProperties::UpdateContactTransferScale_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344402)

Комментарий исходника

```
Updates joint linear mass scales.
```

<a id="sym-1308251"></a>

## FConstraintProfileProperties::UpdateConstraintFlags_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 201 · prototype

```
void FConstraintProfileProperties::UpdateConstraintFlags_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344420)

Комментарий исходника

```
Updates joint flag based on profile properties
```

<a id="sym-1308252"></a>

## FConstraintProfileProperties::SyncChangedConstraintProperties

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 204 · prototype

```
void FConstraintProfileProperties::SyncChangedConstraintProperties(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344388)

<a id="sym-1308253"></a>

## FConstraintInstanceBase::FConstraintInstanceBase

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 214 · prototype

```
GENERATED_USTRUCT_BODY () FConstraintInstanceBase::FConstraintInstanceBase()
```

Комментарий исходника

```
Constructor *
```

<a id="sym-1308254"></a>

## FConstraintInstanceBase::Reset

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 215 · prototype

```
void FConstraintInstanceBase::Reset()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344409)

<a id="sym-1308255"></a>

## FConstraintInstanceBase::GetPhysicsScene

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 227 · function

```
FPhysScene * FConstraintInstanceBase::GetPhysicsScene()
```

AST · строки 227–227

```
227 Возвращает PhysScene
```

<a id="sym-1308256"></a>

## FConstraintInstanceBase::GetPhysicsScene

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 228 · function

```
const FPhysScene * FConstraintInstanceBase::GetPhysicsScene() const
```

AST · строки 228–228

```
228 Возвращает PhysScene
```

<a id="sym-1308257"></a>

## FConstraintInstanceBase::SetConstraintBrokenDelegate

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 231 · prototype

```
void FConstraintInstanceBase::SetConstraintBrokenDelegate(FOnConstraintBroken InConstraintBrokenDelegate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344410)

Комментарий исходника

```
Set the constraint broken delegate.
```

<a id="sym-1308258"></a>

## FConstraintInstanceBase::SetConstraintViolatedDelegate

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 234 · prototype

```
void FConstraintInstanceBase::SetConstraintViolatedDelegate(FOnConstraintViolated InConstraintViolatedDelegate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344411)

Комментарий исходника

```
Set the constraint violation delegate
```

<a id="sym-1308259"></a>

## FConstraintInstanceBase::SetPlasticDeformationDelegate

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 237 · prototype

```
void FConstraintInstanceBase::SetPlasticDeformationDelegate(FOnPlasticDeformation InPlasticDeformationDelegate)
```

Комментарий исходника

```
Set the plastic deformation delegate.
```

<a id="sym-1308260"></a>

## FConstraintInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 256 · prototype

```
FConstraintInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308261"></a>

## FConstraintInstance::CopyProfilePropertiesFrom

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 329 · prototype

```
void FConstraintInstance::CopyProfilePropertiesFrom(const FConstraintProfileProperties & FromProperties)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344432)

Комментарий исходника

```
Copies behavior properties from the given profile. Automatically updates the physx representation if it's been created
```

<a id="sym-1308262"></a>

## FConstraintInstance::GetPhysicsConstraintRef

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 332 · prototype

```
const FPhysicsConstraintHandle & FConstraintInstance::GetPhysicsConstraintRef() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344434)

Комментарий исходника

```
Get underlying physics engine constraint
```

<a id="sym-1308263"></a>

## FConstraintInstance::SerializeState

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 335 · prototype

```
UE_INTERNAL void FConstraintInstance::SerializeState(Chaos::FSerializedDataBuffer & OutSerializedState,Chaos::ESerializedDataContext DataContext)
```

Комментарий исходника

```
Serialized out the physics thread state of this constraint as an array of bytes
```

<a id="sym-1308264"></a>

## FConstraintInstance::ApplySerializedState

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 338 · prototype

```
UE_INTERNAL void FConstraintInstance::ApplySerializedState(Chaos::FSerializedDataBufferPtr && InSerializedState,Chaos::ESerializedDataContext DataContext)
```

Комментарий исходника

```
Deserializes the provided array of bytes representing a saved physics thread state and applies it to this constraint
```

<a id="sym-1308265"></a>

## FConstraintInstance::FConstraintInstance

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 343 · prototype

```
FConstraintInstance::FConstraintInstance()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344412)

Комментарий исходника

```
Constructor *
```

<a id="sym-1308266"></a>

## FConstraintInstance::GetChildBoneName

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 346 · function

```
const FName & FConstraintInstance::GetChildBoneName() const
```

Границы Ctags · строки 346–346

```
346 Возвращает ConstraintBone1
```

<a id="sym-1308267"></a>

## FConstraintInstance::GetParentBoneName

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 349 · function

```
const FName & FConstraintInstance::GetParentBoneName() const
```

Границы Ctags · строки 349–349

```
349 Возвращает ConstraintBone2
```

<a id="sym-1308268"></a>

## FConstraintInstance::GetLinearLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 352 · function

```
float FConstraintInstance::GetLinearLimit() const
```

AST · строки 352–355

```
354 Возвращает ProfileInstance.LinearLimit.Limit
```

<a id="sym-1308269"></a>

## FConstraintInstance::SetLinearLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 358 · function

```
void FConstraintInstance::SetLinearLimits(ELinearConstraintMotion XConstraintType,ELinearConstraintMotion YConstraintType,ELinearConstraintMotion ZConstraintType,float InLinearLimitSize)
```

AST · строки 358–365

```
360 Записывает в ProfileInstance.LinearLimit.XMotion значение XConstraintType
361 Записывает в ProfileInstance.LinearLimit.YMotion значение YConstraintType
362 Записывает в ProfileInstance.LinearLimit.ZMotion значение ZConstraintType
363 Записывает в ProfileInstance.LinearLimit.Limit значение InLinearLimitSize
364 Вызывает UpdateLinearLimit()
```

<a id="sym-1308270"></a>

## FConstraintInstance::GetLinearXMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 368 · function

```
ELinearConstraintMotion FConstraintInstance::GetLinearXMotion() const
```

AST · строки 368–371

```
370 Возвращает ProfileInstance.LinearLimit.XMotion
```

<a id="sym-1308271"></a>

## FConstraintInstance::SetLinearXMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 374 · function

```
void FConstraintInstance::SetLinearXMotion(ELinearConstraintMotion XConstraintType)
```

AST · строки 374–378

```
376 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
377 Вызывает SetLinearLimits(XConstraintType, prevLimits.YMotion, prevLimits.ZMotion, prevLimits.Limit)
```

<a id="sym-1308272"></a>

## FConstraintInstance::SetLinearXLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 381 · function

```
void FConstraintInstance::SetLinearXLimit(ELinearConstraintMotion XConstraintType,float InLinearLimitSize)
```

AST · строки 381–385

```
383 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
384 Вызывает SetLinearLimits(XConstraintType, prevLimits.YMotion, prevLimits.ZMotion, InLinearLimitSize)
```

<a id="sym-1308273"></a>

## FConstraintInstance::GetLinearYMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 388 · function

```
ELinearConstraintMotion FConstraintInstance::GetLinearYMotion() const
```

AST · строки 388–391

```
390 Возвращает ProfileInstance.LinearLimit.YMotion
```

<a id="sym-1308274"></a>

## FConstraintInstance::SetLinearYMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 394 · function

```
void FConstraintInstance::SetLinearYMotion(ELinearConstraintMotion YConstraintType)
```

AST · строки 394–398

```
396 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
397 Вызывает SetLinearLimits(prevLimits.XMotion, YConstraintType, prevLimits.ZMotion, prevLimits.Limit)
```

<a id="sym-1308275"></a>

## FConstraintInstance::SetLinearYLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 401 · function

```
void FConstraintInstance::SetLinearYLimit(ELinearConstraintMotion YConstraintType,float InLinearLimitSize)
```

AST · строки 401–405

```
403 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
404 Вызывает SetLinearLimits(prevLimits.XMotion, YConstraintType, prevLimits.ZMotion, InLinearLimitSize)
```

<a id="sym-1308276"></a>

## FConstraintInstance::GetLinearZMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 408 · function

```
ELinearConstraintMotion FConstraintInstance::GetLinearZMotion() const
```

AST · строки 408–411

```
410 Возвращает ProfileInstance.LinearLimit.ZMotion
```

<a id="sym-1308277"></a>

## FConstraintInstance::SetLinearZMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 414 · function

```
void FConstraintInstance::SetLinearZMotion(ELinearConstraintMotion ZConstraintType)
```

AST · строки 414–418

```
416 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
417 Вызывает SetLinearLimits(prevLimits.XMotion, prevLimits.YMotion, ZConstraintType, prevLimits.Limit)
```

<a id="sym-1308278"></a>

## FConstraintInstance::SetLinearZLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 421 · function

```
void FConstraintInstance::SetLinearZLimit(ELinearConstraintMotion ZConstraintType,float InLinearLimitSize)
```

AST · строки 421–425

```
423 Объявляет — const FLinearConstraint& prevLimits = ProfileInstance.LinearLimit;
424 Вызывает SetLinearLimits(prevLimits.XMotion, prevLimits.YMotion, ZConstraintType, InLinearLimitSize)
```

<a id="sym-1308279"></a>

## FConstraintInstance::GetAngularSwing1Motion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 428 · function

```
EAngularConstraintMotion FConstraintInstance::GetAngularSwing1Motion() const
```

AST · строки 428–431

```
430 Возвращает ProfileInstance.ConeLimit.Swing1Motion
```

<a id="sym-1308280"></a>

## FConstraintInstance::SetAngularSwing1Motion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 434 · function

```
void FConstraintInstance::SetAngularSwing1Motion(EAngularConstraintMotion MotionType)
```

AST · строки 434–438

```
436 Записывает в ProfileInstance.ConeLimit.Swing1Motion значение MotionType
437 Вызывает UpdateAngularLimit()
```

<a id="sym-1308281"></a>

## FConstraintInstance::GetCurrentSwing1

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 441 · prototype

```
float FConstraintInstance::GetCurrentSwing1() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344481)

Комментарий исходника

```
The current swing1 of the constraint
```

<a id="sym-1308282"></a>

## FConstraintInstance::GetAngularSwing1Limit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 444 · function

```
float FConstraintInstance::GetAngularSwing1Limit() const
```

AST · строки 444–447

```
446 Возвращает ProfileInstance.ConeLimit.Swing1LimitDegrees
```

<a id="sym-1308283"></a>

## FConstraintInstance::SetAngularSwing1Limit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 452 · function

```
void FConstraintInstance::SetAngularSwing1Limit(EAngularConstraintMotion MotionType,float InSwing1LimitAngle)
```

AST · строки 452–457

```
454 Записывает в ProfileInstance.ConeLimit.Swing1Motion значение MotionType
455 Записывает в ProfileInstance.ConeLimit.Swing1LimitDegrees значение InSwing1LimitAngle
456 Вызывает UpdateAngularLimit()
```

<a id="sym-1308284"></a>

## FConstraintInstance::GetAngularSwing2Motion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 460 · function

```
EAngularConstraintMotion FConstraintInstance::GetAngularSwing2Motion() const
```

AST · строки 460–463

```
462 Возвращает ProfileInstance.ConeLimit.Swing2Motion
```

<a id="sym-1308285"></a>

## FConstraintInstance::SetAngularSwing2Motion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 466 · function

```
void FConstraintInstance::SetAngularSwing2Motion(EAngularConstraintMotion MotionType)
```

AST · строки 466–470

```
468 Записывает в ProfileInstance.ConeLimit.Swing2Motion значение MotionType
469 Вызывает UpdateAngularLimit()
```

<a id="sym-1308286"></a>

## FConstraintInstance::GetCurrentSwing2

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 473 · prototype

```
float FConstraintInstance::GetCurrentSwing2() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344482)

Комментарий исходника

```
The current swing2 of the constraint
```

<a id="sym-1308287"></a>

## FConstraintInstance::GetAngularSwing2Limit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 476 · function

```
float FConstraintInstance::GetAngularSwing2Limit() const
```

AST · строки 476–479

```
478 Возвращает ProfileInstance.ConeLimit.Swing2LimitDegrees
```

<a id="sym-1308288"></a>

## FConstraintInstance::SetAngularSwing2Limit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 484 · function

```
void FConstraintInstance::SetAngularSwing2Limit(EAngularConstraintMotion MotionType,float InSwing2LimitAngle)
```

AST · строки 484–489

```
486 Записывает в ProfileInstance.ConeLimit.Swing2Motion значение MotionType
487 Записывает в ProfileInstance.ConeLimit.Swing2LimitDegrees значение InSwing2LimitAngle
488 Вызывает UpdateAngularLimit()
```

<a id="sym-1308289"></a>

## FConstraintInstance::GetAngularTwistMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 492 · function

```
EAngularConstraintMotion FConstraintInstance::GetAngularTwistMotion() const
```

AST · строки 492–495

```
494 Возвращает ProfileInstance.TwistLimit.TwistMotion
```

<a id="sym-1308290"></a>

## FConstraintInstance::SetAngularTwistMotion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 498 · function

```
void FConstraintInstance::SetAngularTwistMotion(EAngularConstraintMotion MotionType)
```

AST · строки 498–502

```
500 Записывает в ProfileInstance.TwistLimit.TwistMotion значение MotionType
501 Вызывает UpdateAngularLimit()
```

<a id="sym-1308291"></a>

## FConstraintInstance::GetCurrentTwist

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 505 · prototype

```
float FConstraintInstance::GetCurrentTwist() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344483)

Комментарий исходника

```
The current twist of the constraint
```

<a id="sym-1308292"></a>

## FConstraintInstance::GetAngularTwistLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 508 · function

```
float FConstraintInstance::GetAngularTwistLimit() const
```

AST · строки 508–511

```
510 Возвращает ProfileInstance.TwistLimit.TwistLimitDegrees
```

<a id="sym-1308293"></a>

## FConstraintInstance::SetAngularTwistLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 516 · function

```
void FConstraintInstance::SetAngularTwistLimit(EAngularConstraintMotion MotionType,float InTwistLimitAngle)
```

AST · строки 516–521

```
518 Записывает в ProfileInstance.TwistLimit.TwistMotion значение MotionType
519 Записывает в ProfileInstance.TwistLimit.TwistLimitDegrees значение InTwistLimitAngle
520 Вызывает UpdateAngularLimit()
```

<a id="sym-1308294"></a>

## FConstraintInstance::GetIsSoftLinearLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 524 · function

```
bool FConstraintInstance::GetIsSoftLinearLimit() const
```

AST · строки 524–524

```
524 Возвращает ProfileInstance.LinearLimit.bSoftConstraint
```

<a id="sym-1308295"></a>

## FConstraintInstance::GetSoftLinearLimitStiffness

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 527 · function

```
float FConstraintInstance::GetSoftLinearLimitStiffness() const
```

AST · строки 527–527

```
527 Возвращает ProfileInstance.LinearLimit.Stiffness
```

<a id="sym-1308296"></a>

## FConstraintInstance::GetSoftLinearLimitDamping

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 530 · function

```
float FConstraintInstance::GetSoftLinearLimitDamping() const
```

AST · строки 530–530

```
530 Возвращает ProfileInstance.LinearLimit.Damping
```

<a id="sym-1308297"></a>

## FConstraintInstance::GetSoftLinearLimitRestitution

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 533 · function

```
float FConstraintInstance::GetSoftLinearLimitRestitution() const
```

AST · строки 533–533

```
533 Возвращает ProfileInstance.LinearLimit.Restitution
```

<a id="sym-1308298"></a>

## FConstraintInstance::GetSoftLinearLimitContactDistance

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 536 · function

```
float FConstraintInstance::GetSoftLinearLimitContactDistance() const
```

AST · строки 536–536

```
536 Возвращает ProfileInstance.LinearLimit.ContactDistance
```

<a id="sym-1308299"></a>

## FConstraintInstance::SetSoftLinearLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 539 · function

```
void FConstraintInstance::SetSoftLinearLimitParams(bool bIsSoftLimit,float Stiffness,float Damping,float Restitution,float ContactDistance)
```

AST · строки 539–547

```
541 Записывает в ProfileInstance.LinearLimit.bSoftConstraint значение bIsSoftLimit
542 Записывает в ProfileInstance.LinearLimit.Stiffness значение Stiffness
543 Записывает в ProfileInstance.LinearLimit.Damping значение Damping
544 Записывает в ProfileInstance.LinearLimit.Restitution значение Restitution
545 Записывает в ProfileInstance.LinearLimit.ContactDistance значение ContactDistance
546 Вызывает UpdateLinearLimit()
```

<a id="sym-1308300"></a>

## FConstraintInstance::GetIsSoftTwistLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 550 · function

```
bool FConstraintInstance::GetIsSoftTwistLimit() const
```

AST · строки 550–550

```
550 Возвращает ProfileInstance.TwistLimit.bSoftConstraint
```

<a id="sym-1308301"></a>

## FConstraintInstance::GetSoftTwistLimitStiffness

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 553 · function

```
float FConstraintInstance::GetSoftTwistLimitStiffness() const
```

AST · строки 553–553

```
553 Возвращает ProfileInstance.TwistLimit.Stiffness
```

<a id="sym-1308302"></a>

## FConstraintInstance::GetSoftTwistLimitDamping

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 556 · function

```
float FConstraintInstance::GetSoftTwistLimitDamping() const
```

AST · строки 556–556

```
556 Возвращает ProfileInstance.TwistLimit.Damping
```

<a id="sym-1308303"></a>

## FConstraintInstance::GetSoftTwistLimitRestitution

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 559 · function

```
float FConstraintInstance::GetSoftTwistLimitRestitution() const
```

AST · строки 559–559

```
559 Возвращает ProfileInstance.TwistLimit.Restitution
```

<a id="sym-1308304"></a>

## FConstraintInstance::GetSoftTwistLimitContactDistance

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 562 · function

```
float FConstraintInstance::GetSoftTwistLimitContactDistance() const
```

AST · строки 562–562

```
562 Возвращает ProfileInstance.TwistLimit.ContactDistance
```

<a id="sym-1308305"></a>

## FConstraintInstance::SetSoftTwistLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 565 · function

```
void FConstraintInstance::SetSoftTwistLimitParams(bool bIsSoftLimit,float Stiffness,float Damping,float Restitution,float ContactDistance)
```

AST · строки 565–573

```
567 Записывает в ProfileInstance.TwistLimit.bSoftConstraint значение bIsSoftLimit
568 Записывает в ProfileInstance.TwistLimit.Stiffness значение Stiffness
569 Записывает в ProfileInstance.TwistLimit.Damping значение Damping
570 Записывает в ProfileInstance.TwistLimit.Restitution значение Restitution
571 Записывает в ProfileInstance.TwistLimit.ContactDistance значение ContactDistance
572 Вызывает UpdateAngularLimit()
```

<a id="sym-1308306"></a>

## FConstraintInstance::GetIsSoftSwingLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 576 · function

```
bool FConstraintInstance::GetIsSoftSwingLimit() const
```

AST · строки 576–576

```
576 Возвращает ProfileInstance.ConeLimit.bSoftConstraint
```

<a id="sym-1308307"></a>

## FConstraintInstance::GetSoftSwingLimitStiffness

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 579 · function

```
float FConstraintInstance::GetSoftSwingLimitStiffness() const
```

AST · строки 579–579

```
579 Возвращает ProfileInstance.ConeLimit.Stiffness
```

<a id="sym-1308308"></a>

## FConstraintInstance::GetSoftSwingLimitDamping

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 582 · function

```
float FConstraintInstance::GetSoftSwingLimitDamping() const
```

AST · строки 582–582

```
582 Возвращает ProfileInstance.ConeLimit.Damping
```

<a id="sym-1308309"></a>

## FConstraintInstance::GetSoftSwingLimitRestitution

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 585 · function

```
float FConstraintInstance::GetSoftSwingLimitRestitution() const
```

AST · строки 585–585

```
585 Возвращает ProfileInstance.ConeLimit.Restitution
```

<a id="sym-1308310"></a>

## FConstraintInstance::GetSoftSwingLimitContactDistance

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 588 · function

```
float FConstraintInstance::GetSoftSwingLimitContactDistance() const
```

AST · строки 588–588

```
588 Возвращает ProfileInstance.ConeLimit.ContactDistance
```

<a id="sym-1308311"></a>

## FConstraintInstance::SetSoftSwingLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 591 · function

```
void FConstraintInstance::SetSoftSwingLimitParams(bool bIsSoftLimit,float Stiffness,float Damping,float Restitution,float ContactDistance)
```

AST · строки 591–599

```
593 Записывает в ProfileInstance.ConeLimit.bSoftConstraint значение bIsSoftLimit
594 Записывает в ProfileInstance.ConeLimit.Stiffness значение Stiffness
595 Записывает в ProfileInstance.ConeLimit.Damping значение Damping
596 Записывает в ProfileInstance.ConeLimit.Restitution значение Restitution
597 Записывает в ProfileInstance.ConeLimit.ContactDistance значение ContactDistance
598 Вызывает UpdateAngularLimit()
```

<a id="sym-1308312"></a>

## FConstraintInstance::SetLinearBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 605 · function

```
void FConstraintInstance::SetLinearBreakable(bool bInLinearBreakable,float InLinearBreakThreshold)
```

AST · строки 605–610

```
607 Записывает в ProfileInstance.bLinearBreakable значение bInLinearBreakable
608 Записывает в ProfileInstance.LinearBreakThreshold значение InLinearBreakThreshold
609 Вызывает UpdateBreakable()
```

<a id="sym-1308313"></a>

## FConstraintInstance::IsLinearBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 613 · function

```
bool FConstraintInstance::IsLinearBreakable() const
```

AST · строки 613–616

```
615 Возвращает ProfileInstance.bLinearBreakable
```

<a id="sym-1308314"></a>

## FConstraintInstance::GetLinearBreakThreshold

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 619 · function

```
float FConstraintInstance::GetLinearBreakThreshold() const
```

AST · строки 619–622

```
621 Возвращает ProfileInstance.LinearBreakThreshold
```

<a id="sym-1308315"></a>

## FConstraintInstance::SetLinearPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 628 · function

```
void FConstraintInstance::SetLinearPlasticity(bool bInLinearPlasticity,float InLinearPlasticityThreshold,EConstraintPlasticityType InLinearPlasticityType)
```

AST · строки 628–634

```
630 Записывает в ProfileInstance.bLinearPlasticity значение bInLinearPlasticity
631 Записывает в ProfileInstance.LinearPlasticityThreshold значение InLinearPlasticityThreshold
632 Записывает в ProfileInstance.LinearPlasticityType значение InLinearPlasticityType
633 Вызывает UpdatePlasticity()
```

<a id="sym-1308316"></a>

## FConstraintInstance::HasLinearPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 637 · function

```
bool FConstraintInstance::HasLinearPlasticity() const
```

AST · строки 637–640

```
639 Возвращает ProfileInstance.bLinearPlasticity
```

<a id="sym-1308317"></a>

## FConstraintInstance::GetLinearPlasticityThreshold

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 643 · function

```
float FConstraintInstance::GetLinearPlasticityThreshold() const
```

AST · строки 643–646

```
645 Возвращает ProfileInstance.LinearPlasticityThreshold
```

<a id="sym-1308318"></a>

## FConstraintInstance::GetLinearPlasticityType

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 649 · function

```
TEnumAsByte<enum EConstraintPlasticityType> FConstraintInstance::GetLinearPlasticityType() const
```

AST · строки 649–652

```
651 Возвращает ProfileInstance.LinearPlasticityType
```

<a id="sym-1308319"></a>

## FConstraintInstance::SetContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 657 · function

```
void FConstraintInstance::SetContactTransferScale(float InContactTransferScale)
```

AST · строки 657–661

```
659 Записывает в ProfileInstance.ContactTransferScale значение InContactTransferScale
660 Вызывает UpdateContactTransferScale()
```

<a id="sym-1308320"></a>

## FConstraintInstance::GetContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 664 · function

```
float FConstraintInstance::GetContactTransferScale() const
```

AST · строки 664–667

```
666 Возвращает ProfileInstance.ContactTransferScale
```

<a id="sym-1308321"></a>

## FConstraintInstance::SetAngularBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 673 · function

```
void FConstraintInstance::SetAngularBreakable(bool bInAngularBreakable,float InAngularBreakThreshold)
```

AST · строки 673–678

```
675 Записывает в ProfileInstance.bAngularBreakable значение bInAngularBreakable
676 Записывает в ProfileInstance.AngularBreakThreshold значение InAngularBreakThreshold
677 Вызывает UpdateBreakable()
```

<a id="sym-1308322"></a>

## FConstraintInstance::IsAngularBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 681 · function

```
bool FConstraintInstance::IsAngularBreakable() const
```

AST · строки 681–684

```
683 Возвращает ProfileInstance.bAngularBreakable
```

<a id="sym-1308323"></a>

## FConstraintInstance::GetAngularBreakThreshold

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 687 · function

```
float FConstraintInstance::GetAngularBreakThreshold() const
```

AST · строки 687–690

```
689 Возвращает ProfileInstance.AngularBreakThreshold
```

<a id="sym-1308324"></a>

## FConstraintInstance::SetAngularPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 696 · function

```
void FConstraintInstance::SetAngularPlasticity(bool bInAngularPlasticity,float InAngularPlasticityThreshold)
```

AST · строки 696–701

```
698 Записывает в ProfileInstance.bAngularPlasticity значение bInAngularPlasticity
699 Записывает в ProfileInstance.AngularPlasticityThreshold значение InAngularPlasticityThreshold
700 Вызывает UpdatePlasticity()
```

<a id="sym-1308325"></a>

## FConstraintInstance::HasAngularPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 704 · function

```
bool FConstraintInstance::HasAngularPlasticity() const
```

AST · строки 704–707

```
706 Возвращает ProfileInstance.bAngularPlasticity
```

<a id="sym-1308326"></a>

## FConstraintInstance::GetAngularPlasticityThreshold

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 710 · function

```
float FConstraintInstance::GetAngularPlasticityThreshold() const
```

AST · строки 710–713

```
712 Возвращает ProfileInstance.AngularPlasticityThreshold
```

<a id="sym-1308327"></a>

## FConstraintInstance::ClampDriveTargetToLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 722 · prototype

```
FQuat FConstraintInstance::ClampDriveTargetToLimits(const FQuat & TargetRelRot,bool bExactSwingClamp) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344519)

Комментарий исходника

```
Projects TargetRelRot (child frame expressed in parent-bone-local space) onto the joint's
angular limits so the drive target is always feasible. Returns the clamped rotation in the
same space. If bExactSwingClamp is true, uses the exact Chaos 4*atan2 swing convention to
match what the physics solver enforces; otherwise a linear axis-projection approximation is
used, which is cheaper but may leave a small residual at the boundary.
```

<a id="sym-1308328"></a>

## FConstraintInstance::WidenLimitsForDriveTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 732 · prototype

```
bool FConstraintInstance::WidenLimitsForDriveTarget(const FQuat & TargetRelRot,const FConstraintInstance & DefaultConstraint,float WidenMarginDegrees=0.5f)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344520)

Комментарий исходника

```
Widens this constraint's angular limits so that TargetRelRot sits inside them without
clipping. DefaultConstraint provides the authored minimum values; limits are never narrowed
below those defaults. WidenMarginDegrees is added when the target exceeds a default so the
drive target sits clearly inside the constraint boundary.
Returns true if any axis was left wider than its authored default (i.e. widening was needed),
false if all axes are at their defaults or the axis is locked/free.
```

<a id="sym-1308329"></a>

## FConstraintInstance::RestoreAngularLimitsToDefault

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 742 · prototype

```
void FConstraintInstance::RestoreAngularLimitsToDefault(const FConstraintInstance & DefaultConstraint)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344521)

Комментарий исходника

```
Restores this constraint's angular limits to the authored values stored in DefaultConstraint.
Only touches axes whose motion type is ACM_Limited in DefaultConstraint; does nothing when
the live value already matches the default.
```

<a id="sym-1308330"></a>

## FConstraintInstance::CopyConstraintGeometryFrom

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 745 · prototype

```
void FConstraintInstance::CopyConstraintGeometryFrom(const FConstraintInstance * FromInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344439)

Комментарий исходника

```
@todo document
```

<a id="sym-1308331"></a>

## FConstraintInstance::CopyConstraintParamsFrom

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 748 · prototype

```
void FConstraintInstance::CopyConstraintParamsFrom(const FConstraintInstance * FromInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344440)

Комментарий исходника

```
@todo document
```

<a id="sym-1308332"></a>

## FConstraintInstance::CopyConstraintPhysicalPropertiesFrom

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 751 · prototype

```
void FConstraintInstance::CopyConstraintPhysicalPropertiesFrom(const FConstraintInstance * FromInstance,bool bKeepPosition,bool bKeepRotation)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344441)

Комментарий исходника

```
Copies non-identifying properties from another constraint instance
```

<a id="sym-1308333"></a>

## FConstraintInstance::GetConstraintForce

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 754 · prototype

```
void FConstraintInstance::GetConstraintForce(FVector & OutLinearForce,FVector & OutAngularForce)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344450)

Комментарий исходника

```
Retrieve the constraint force most recently applied to maintain this constraint. Returns 0 forces if the constraint is not initialized or broken.
```

<a id="sym-1308334"></a>

## FConstraintInstance::IsBroken

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 757 · prototype

```
bool FConstraintInstance::IsBroken()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344451)

Комментарий исходника

```
Retrieve the status of constraint being broken.
```

<a id="sym-1308335"></a>

## FConstraintInstance::SetLinearPositionDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 760 · prototype

```
void FConstraintInstance::SetLinearPositionDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344452)

Комментарий исходника

```
Set which linear position drives are enabled
```

<a id="sym-1308336"></a>

## FConstraintInstance::IsLinearPositionDriveXEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 763 · function

```
bool FConstraintInstance::IsLinearPositionDriveXEnabled() const
```

AST · строки 763–766

```
765 Возвращает ProfileInstance.LinearDrive.XDrive.bEnablePositionDrive
```

<a id="sym-1308337"></a>

## FConstraintInstance::IsLinearPositionDriveYEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 769 · function

```
bool FConstraintInstance::IsLinearPositionDriveYEnabled() const
```

AST · строки 769–772

```
771 Возвращает ProfileInstance.LinearDrive.YDrive.bEnablePositionDrive
```

<a id="sym-1308338"></a>

## FConstraintInstance::IsLinearPositionDriveZEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 775 · function

```
bool FConstraintInstance::IsLinearPositionDriveZEnabled() const
```

AST · строки 775–778

```
777 Возвращает ProfileInstance.LinearDrive.ZDrive.bEnablePositionDrive
```

<a id="sym-1308339"></a>

## FConstraintInstance::IsLinearPositionDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 781 · function

```
bool FConstraintInstance::IsLinearPositionDriveEnabled() const
```

Возвращает результат ProfileInstance.LinearDrive.IsPositionDriveEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–784

```
783 Возвращает ProfileInstance.LinearDrive.IsPositionDriveEnabled()
```

<a id="sym-1308340"></a>

## FConstraintInstance::SetLinearPositionTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 787 · prototype

```
void FConstraintInstance::SetLinearPositionTarget(const FVector & InPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344468)

Комментарий исходника

```
Set the linear drive's target position position
```

<a id="sym-1308341"></a>

## FConstraintInstance::GetLinearPositionTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 790 · function

```
const FVector & FConstraintInstance::GetLinearPositionTarget()
```

Границы Ctags · строки 790–793

```
792 Возвращает ProfileInstance.LinearDrive.PositionTarget
```

<a id="sym-1308342"></a>

## FConstraintInstance::SetLinearVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 796 · prototype

```
void FConstraintInstance::SetLinearVelocityDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344454)

Комментарий исходника

```
Set which linear velocity drives are enabled
```

<a id="sym-1308343"></a>

## FConstraintInstance::IsLinearVelocityDriveXEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 799 · function

```
bool FConstraintInstance::IsLinearVelocityDriveXEnabled() const
```

AST · строки 799–802

```
801 Возвращает ProfileInstance.LinearDrive.XDrive.bEnableVelocityDrive
```

<a id="sym-1308344"></a>

## FConstraintInstance::IsLinearVelocityDriveYEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 805 · function

```
bool FConstraintInstance::IsLinearVelocityDriveYEnabled() const
```

AST · строки 805–808

```
807 Возвращает ProfileInstance.LinearDrive.YDrive.bEnableVelocityDrive
```

<a id="sym-1308345"></a>

## FConstraintInstance::IsLinearVelocityDriveZEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 811 · function

```
bool FConstraintInstance::IsLinearVelocityDriveZEnabled() const
```

AST · строки 811–814

```
813 Возвращает ProfileInstance.LinearDrive.ZDrive.bEnableVelocityDrive
```

<a id="sym-1308346"></a>

## FConstraintInstance::IsLinearVelocityDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 817 · function

```
bool FConstraintInstance::IsLinearVelocityDriveEnabled() const
```

Возвращает результат ProfileInstance.LinearDrive.IsVelocityDriveEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает ProfileInstance.LinearDrive.IsVelocityDriveEnabled()
```

<a id="sym-1308347"></a>

## FConstraintInstance::SetLinearVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 823 · prototype

```
void FConstraintInstance::SetLinearVelocityTarget(const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344469)

Комментарий исходника

```
Set the linear drive's target velocity
```

<a id="sym-1308348"></a>

## FConstraintInstance::GetLinearVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 826 · function

```
const FVector & FConstraintInstance::GetLinearVelocityTarget()
```

Границы Ctags · строки 826–829

```
828 Возвращает ProfileInstance.LinearDrive.VelocityTarget
```

<a id="sym-1308349"></a>

## FConstraintInstance::SetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 832 · prototype

```
void FConstraintInstance::SetLinearDriveParams(float InPositionStrength,float InVelocityStrength,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344470)

Комментарий исходника

```
Set the linear drive's strength parameters
```

<a id="sym-1308350"></a>

## FConstraintInstance::SetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 835 · prototype

```
void FConstraintInstance::SetLinearDriveParams(const FVector & InPositionStrength,const FVector & InVelocityStrength,const FVector & InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344472)

Комментарий исходника

```
Set the linear drive's strength parameters per-axis
```

<a id="sym-1308351"></a>

## FConstraintInstance::SetLinearDriveAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 838 · prototype

```
void FConstraintInstance::SetLinearDriveAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344474)

Комментарий исходника

```
Set the linear drive force-mode
```

<a id="sym-1308352"></a>

## FConstraintInstance::GetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 841 · prototype

```
void FConstraintInstance::GetLinearDriveParams(float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344476)

Комментарий исходника

```
Get the linear drive's strength parameters. Assumes all axes are the same so only returns the X values
```

<a id="sym-1308353"></a>

## FConstraintInstance::GetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 844 · prototype

```
void FConstraintInstance::GetLinearDriveParams(FVector & OutPositionStrength,FVector & OutVelocityStrength,FVector & OutForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344477)

Комментарий исходника

```
Get the linear drive's strength parameters.
```

<a id="sym-1308354"></a>

## FConstraintInstance::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 847 · prototype

```
void FConstraintInstance::SetOrientationDriveTwistAndSwing(bool bInEnableTwistDrive,bool bInEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344456)

Комментарий исходника

```
Set which twist and swing orientation drives are enabled. Only applicable when Twist And Swing drive mode is used
```

<a id="sym-1308355"></a>

## FConstraintInstance::GetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 850 · prototype

```
void FConstraintInstance::GetOrientationDriveTwistAndSwing(bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344458)

Комментарий исходника

```
Get which twist and swing orientation drives are enabled. Only applicable when Twist And Swing drive mode is used
```

<a id="sym-1308356"></a>

## FConstraintInstance::SetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 853 · prototype

```
void FConstraintInstance::SetOrientationDriveSLERP(bool bInEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344459)

Комментарий исходника

```
Set whether the SLERP angular position drive is enabled. Only applicable when SLERP drive mode is used
```

<a id="sym-1308357"></a>

## FConstraintInstance::GetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 856 · function

```
bool FConstraintInstance::GetOrientationDriveSLERP()
```

AST · строки 856–859

```
858 Возвращает ProfileInstance.AngularDrive.SlerpDrive.bEnablePositionDrive
```

<a id="sym-1308358"></a>

## FConstraintInstance::IsAngularOrientationDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 862 · function

```
bool FConstraintInstance::IsAngularOrientationDriveEnabled() const
```

Возвращает результат ProfileInstance.AngularDrive.IsOrientationDriveEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает ProfileInstance.AngularDrive.IsOrientationDriveEnabled()
```

<a id="sym-1308359"></a>

## FConstraintInstance::SetAngularOrientationTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 868 · prototype

```
void FConstraintInstance::SetAngularOrientationTarget(const FQuat & InPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344478)

Комментарий исходника

```
Set the angular drive's orientation target
```

<a id="sym-1308360"></a>

## FConstraintInstance::GetAngularOrientationTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 871 · function

```
const FRotator & FConstraintInstance::GetAngularOrientationTarget() const
```

Границы Ctags · строки 871–874

```
873 Возвращает ProfileInstance.AngularDrive.OrientationTarget
```

<a id="sym-1308361"></a>

## FConstraintInstance::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 877 · prototype

```
void FConstraintInstance::SetAngularVelocityDriveTwistAndSwing(bool bInEnableTwistDrive,bool bInEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344461)

Комментарий исходника

```
Set which twist and swing angular velocity drives are enabled. Only applicable when Twist And Swing drive mode is used
```

<a id="sym-1308362"></a>

## FConstraintInstance::GetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 880 · prototype

```
void FConstraintInstance::GetAngularVelocityDriveTwistAndSwing(bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344463)

Комментарий исходника

```
Get which twist and swing angular velocity drives are enabled. Only applicable when Twist And Swing drive mode is used
```

<a id="sym-1308363"></a>

## FConstraintInstance::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 883 · prototype

```
void FConstraintInstance::SetAngularVelocityDriveSLERP(bool bInEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344464)

Комментарий исходника

```
Set whether the SLERP angular velocity drive is enabled. Only applicable when SLERP drive mode is used
```

<a id="sym-1308364"></a>

## FConstraintInstance::GetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 886 · function

```
bool FConstraintInstance::GetAngularVelocityDriveSLERP()
```

AST · строки 886–889

```
888 Возвращает ProfileInstance.AngularDrive.SlerpDrive.bEnableVelocityDrive
```

<a id="sym-1308365"></a>

## FConstraintInstance::IsAngularVelocityDriveEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 892 · function

```
bool FConstraintInstance::IsAngularVelocityDriveEnabled() const
```

Возвращает результат ProfileInstance.AngularDrive.IsVelocityDriveEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает ProfileInstance.AngularDrive.IsVelocityDriveEnabled()
```

<a id="sym-1308366"></a>

## FConstraintInstance::SetAngularVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 898 · prototype

```
void FConstraintInstance::SetAngularVelocityTarget(const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344484)

Комментарий исходника

```
Set the angular drive's angular velocity target (in revolutions per second)
```

<a id="sym-1308367"></a>

## FConstraintInstance::GetAngularVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 901 · function

```
const FVector & FConstraintInstance::GetAngularVelocityTarget() const
```

Границы Ctags · строки 901–904

```
903 Возвращает ProfileInstance.AngularDrive.AngularVelocityTarget
```

<a id="sym-1308368"></a>

## FConstraintInstance::SetAngularDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 907 · prototype

```
void FConstraintInstance::SetAngularDriveParams(float InSpring,float InDamping,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344485)

Комментарий исходника

```
Set the angular drive's strength parameters
```

<a id="sym-1308369"></a>

## FConstraintInstance::GetAngularDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 910 · prototype

```
void FConstraintInstance::GetAngularDriveParams(float & OutSpring,float & OutDamping,float & OutForceLimit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344489)

Комментарий исходника

```
Get the angular drive's strength parameters
```

<a id="sym-1308370"></a>

## FConstraintInstance::SetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 913 · prototype

```
void FConstraintInstance::SetAngularDriveMode(EAngularDriveMode::Type DriveMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344466)

Комментарий исходника

```
Set the angular drive mode
```

<a id="sym-1308371"></a>

## FConstraintInstance::SetAngularDriveAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 916 · prototype

```
void FConstraintInstance::SetAngularDriveAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344487)

Комментарий исходника

```
Set the angular drive force-mode
```

<a id="sym-1308372"></a>

## FConstraintInstance::GetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 919 · function

```
EAngularDriveMode::Type FConstraintInstance::GetAngularDriveMode()
```

AST · строки 919–922

```
921 Возвращает ProfileInstance.AngularDrive.AngularDriveMode
```

<a id="sym-1308373"></a>

## FConstraintInstance::SetDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 931 · prototype

```
void FConstraintInstance::SetDriveParams(const FVector & InPositionStrength,const FVector & InVelocityStrength,const FVector & InForceLimit,const FVector & InAngularSpring,const FVector & InAngularDamping,const FVector & InTorqueLimit,EAngularDriveMode::Type InAngularDriveMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344479)

Комментарий исходника

```
This allows the most common drive parameters to be set in one call, avoiding lock overheads etc.
Note that the individual drive elements will be enabled/disabled depending on the strength/damping
values passed in.

Angular values are passed in as (swing, twist, slerp)
```

<a id="sym-1308374"></a>

## FConstraintInstance::UpdateLinearLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 937 · prototype

```
void FConstraintInstance::UpdateLinearLimit()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344390)

Комментарий исходника

```
Refreshes the physics engine joint's linear limits. Only applicable if the joint has been created already.
```

<a id="sym-1308375"></a>

## FConstraintInstance::UpdateAngularLimit

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 940 · prototype

```
void FConstraintInstance::UpdateAngularLimit()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344392)

Комментарий исходника

```
Refreshes the physics engine joint's angular limits. Only applicable if the joint has been created already.
```

<a id="sym-1308376"></a>

## FConstraintInstance::SetAngularDOFLimitScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 943 · prototype

```
void FConstraintInstance::SetAngularDOFLimitScale(float InSwing1LimitScale,float InSwing2LimitScale,float InTwistLimitScale)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344490)

Комментарий исходника

```
Scale Angular Limit Constraints (as defined in RB_ConstraintSetup). This only affects the physics engine and does not update the unreal side so you can do things like a LERP of the scale values.
```

<a id="sym-1308377"></a>

## FConstraintInstance::SetLinearLimitSize

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 946 · prototype

```
void FConstraintInstance::SetLinearLimitSize(float NewLimitSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344492)

Комментарий исходника

```
Allows you to dynamically change the size of the linear limit 'sphere'.
```

<a id="sym-1308378"></a>

## FConstraintInstance::InitConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 949 · prototype

```
void FConstraintInstance::InitConstraint(FBodyInstance * Body1,FBodyInstance * Body2,float Scale,UObject * DebugOwner,FOnConstraintBroken InConstraintBrokenDelegate=FOnConstraintBroken (),FOnPlasticDeformation InPlasticDeformationDelegate=FOnPlasticDeformation ())
```

[Разбор связанной реализации](symbols-1345.md#sym-1344422)

Комментарий исходника

```
Create physics engine constraint.
```

<a id="sym-1308379"></a>

## FConstraintInstance::InitConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 950 · prototype

```
void FConstraintInstance::InitConstraint(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,float Scale,UObject * DebugOwner,FOnConstraintBroken InConstraintBrokenDelegate=FOnConstraintBroken (),FOnPlasticDeformation InPlasticDeformationDelegate=FOnPlasticDeformation ())
```

[Разбор связанной реализации](symbols-1345.md#sym-1344423)

<a id="sym-1308380"></a>

## FConstraintInstance::InitConstraint_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 953 · prototype

```
void FConstraintInstance::InitConstraint_AssumesLocked(const FPhysicsActorHandle & ActorRef1,const FPhysicsActorHandle & ActorRef2,float InScale,FOnConstraintBroken InConstraintBrokenDelegate=FOnConstraintBroken (),FOnPlasticDeformation InPlasticDeformationDelegate=FOnPlasticDeformation ())
```

[Разбор связанной реализации](symbols-1345.md#sym-1344425)

Комментарий исходника

```
Create physics engine constraint using physx actors.
```

<a id="sym-1308381"></a>

## FConstraintInstance::InitConstraint_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 954 · prototype

```
void FConstraintInstance::InitConstraint_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,float InScale,FOnConstraintBroken InConstraintBrokenDelegate=FOnConstraintBroken (),FOnPlasticDeformation InPlasticDeformationDelegate=FOnPlasticDeformation ())
```

[Разбор связанной реализации](symbols-1345.md#sym-1344426)

<a id="sym-1308382"></a>

## FConstraintInstance::TermConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 957 · prototype

```
void FConstraintInstance::TermConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344428)

Комментарий исходника

```
Terminate physics engine constraint
```

<a id="sym-1308383"></a>

## FConstraintInstance::IsTerminated

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 960 · prototype

```
bool FConstraintInstance::IsTerminated() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344430)

Комментарий исходника

```
Whether the physics engine constraint has been terminated
```

<a id="sym-1308384"></a>

## FConstraintInstance::IsValidConstraintInstance

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 963 · prototype

```
bool FConstraintInstance::IsValidConstraintInstance() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344431)

Комментарий исходника

```
See if this constraint is valid.
```

<a id="sym-1308385"></a>

## FConstraintInstance::GetRefFrame

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 966 · prototype

```
FTransform FConstraintInstance::GetRefFrame(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344442)

Комментарий исходника

```
Get component ref frame
```

<a id="sym-1308386"></a>

## FConstraintInstance::SetRefFrame

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 969 · prototype

```
void FConstraintInstance::SetRefFrame(EConstraintFrame::Type Frame,const FTransform & RefFrame)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344443)

Комментарий исходника

```
Pass in reference frame in. If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308387"></a>

## FConstraintInstance::GetConstraintLocation

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 972 · prototype

```
FVector FConstraintInstance::GetConstraintLocation()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344449)

Комментарий исходника

```
Get the position of this constraint in world space.
```

<a id="sym-1308388"></a>

## FConstraintInstance::SetRefPosition

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 975 · prototype

```
void FConstraintInstance::SetRefPosition(EConstraintFrame::Type Frame,const FVector & RefPosition)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344445)

Комментарий исходника

```
Pass in reference position in (maintains reference orientation). If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308389"></a>

## FConstraintInstance::SetRefOrientation

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 978 · prototype

```
void FConstraintInstance::SetRefOrientation(EConstraintFrame::Type Frame,const FVector & PriAxis,const FVector & SecAxis)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344447)

Комментарий исходника

```
Pass in reference orientation in (maintains reference position). If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308390"></a>

## FConstraintInstance::IsCollisionDisabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 981 · function

```
bool FConstraintInstance::IsCollisionDisabled() const
```

AST · строки 981–984

```
983 Возвращает ProfileInstance.bDisableCollision
```

<a id="sym-1308391"></a>

## FConstraintInstance::SetDisableCollision

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 987 · prototype

```
void FConstraintInstance::SetDisableCollision(bool InDisableCollision)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344413)

Комментарий исходника

```
Set whether jointed actors can collide with each other
```

<a id="sym-1308392"></a>

## FConstraintInstance::DrawConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 990 · function

```
void FConstraintInstance::DrawConstraint(int32 ViewIndex,class FMeshElementCollector & Collector,float Scale,float LimitDrawScale,bool bDrawLimits,bool bDrawSelected,const FTransform & Con1Frame,const FTransform & Con2Frame,bool bDrawAsPoint,bool bDrawViolatedLimits) const
```

AST · строки 990–995

```
994 Вызывает DrawConstraintImp(FPDIOrCollector(ViewIndex, Collector), Scale, LimitDrawScale, bDrawLimits, bDrawSelected, Con1Frame, Con2Frame, bDrawAsPoint, bDrawViolatedLimits)
```

<a id="sym-1308393"></a>

## FConstraintInstance::DrawConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 997 · function

```
void FConstraintInstance::DrawConstraint(FPrimitiveDrawInterface * PDI,float Scale,float LimitDrawScale,bool bDrawLimits,bool bDrawSelected,const FTransform & Con1Frame,const FTransform & Con2Frame,bool bDrawAsPoint,bool bDrawViolatedLimits) const
```

AST · строки 997–1002

```
1001 Вызывает DrawConstraintImp(FPDIOrCollector(PDI), Scale, LimitDrawScale, bDrawLimits, bDrawSelected, Con1Frame, Con2Frame, bDrawAsPoint, bDrawViolatedLimits)
```

<a id="sym-1308394"></a>

## FConstraintInstance::GetUsedMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1004 · prototype

```
void FConstraintInstance::GetUsedMaterials(TArray<UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345510)

<a id="sym-1308395"></a>

## FConstraintInstance::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1006 · prototype

```
bool FConstraintInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344494)

<a id="sym-1308396"></a>

## FConstraintInstance::PostSerialize

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1008 · prototype

```
void FConstraintInstance::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344495)

<a id="sym-1308397"></a>

## FConstraintInstance::IsProjectionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1012 · function

```
bool FConstraintInstance::IsProjectionEnabled() const
```

AST · строки 1012–1015

```
1014 Возвращает ProfileInstance.bEnableProjection
```

<a id="sym-1308398"></a>

## FConstraintInstance::EnableProjection

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1018 · prototype

```
void FConstraintInstance::EnableProjection()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344504)

Комментарий исходника

```
Turn on linear and angular projection
```

<a id="sym-1308399"></a>

## FConstraintInstance::DisableProjection

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1021 · prototype

```
void FConstraintInstance::DisableProjection()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344505)

Комментарий исходника

```
Turn off linear and angular projection
```

<a id="sym-1308400"></a>

## FConstraintInstance::SetProjectionParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1024 · prototype

```
void FConstraintInstance::SetProjectionParams(bool bEnableProjection,float ProjectionLinearAlpha,float ProjectionAngularAlpha,float ProjectionLinearTolerance,float ProjectionAngularTolerance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344499)

Комментарий исходника

```
Set projection parameters
```

<a id="sym-1308401"></a>

## FConstraintInstance::GetProjectionParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1027 · prototype

```
void FConstraintInstance::GetProjectionParams(float & ProjectionLinearAlpha,float & ProjectionAngularAlpha,float & ProjectionLinearTolerance,float & ProjectionAngularTolerance) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344498)

Комментарий исходника

```
Get projection parameters
```

<a id="sym-1308402"></a>

## FConstraintInstance::SetShockPropagationParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1030 · prototype

```
void FConstraintInstance::SetShockPropagationParams(bool bEnableShockPropagation,float ShockPropagationAlpha)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344502)

Комментарий исходника

```
Set the shock propagation amount [0, 1]
```

<a id="sym-1308403"></a>

## FConstraintInstance::GetShockPropagationAlpha

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1033 · prototype

```
float FConstraintInstance::GetShockPropagationAlpha() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344501)

Комментарий исходника

```
Get the shock propagation amount [0, 1]
```

<a id="sym-1308404"></a>

## FConstraintInstance::IsParentDominatesEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1036 · function

```
bool FConstraintInstance::IsParentDominatesEnabled() const
```

AST · строки 1036–1039

```
1038 Возвращает ProfileInstance.bParentDominates
```

<a id="sym-1308405"></a>

## FConstraintInstance::EnableParentDominates

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1042 · prototype

```
void FConstraintInstance::EnableParentDominates()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344506)

Комментарий исходника

```
Enable/Disable parent dominates (meaning the parent body cannot be be affected at all by a child)
```

<a id="sym-1308406"></a>

## FConstraintInstance::DisableParentDominates

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1043 · prototype

```
void FConstraintInstance::DisableParentDominates()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344507)

<a id="sym-1308407"></a>

## FConstraintInstance::SetParentDominates

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1044 · prototype

```
void FConstraintInstance::SetParentDominates(bool bParentDominates)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344508)

<a id="sym-1308408"></a>

## FConstraintInstance::IsMassConditioningEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1047 · function

```
bool FConstraintInstance::IsMassConditioningEnabled() const
```

AST · строки 1047–1050

```
1049 Возвращает ProfileInstance.bEnableMassConditioning
```

<a id="sym-1308409"></a>

## FConstraintInstance::EnableMassConditioning

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1055 · prototype

```
void FConstraintInstance::EnableMassConditioning()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344510)

Комментарий исходника

```
Enable maxx conditioning. @see FConstraintProfileProperties::bEnableMassConditioning
```

<a id="sym-1308410"></a>

## FConstraintInstance::DisableMassConditioning

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1060 · prototype

```
void FConstraintInstance::DisableMassConditioning()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344512)

Комментарий исходника

```
Disable maxx conditioning. @see FConstraintProfileProperties::bEnableMassConditioning
```

<a id="sym-1308411"></a>

## FConstraintInstance::GetLastKnownScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1062 · function

```
float FConstraintInstance::GetLastKnownScale() const
```

AST · строки 1062–1062

```
1062 Возвращает LastKnownScale
```

<a id="sym-1308412"></a>

## FConstraintInstance::Free

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1065 · prototype

```
void FConstraintInstance::Free(FConstraintInstance * Ptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344496)

Комментарий исходника

```
Hacks to easily get zeroed memory for special case when we don't use GC
```

<a id="sym-1308413"></a>

## FConstraintInstance::Alloc

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1066 · prototype

```
FConstraintInstance * FConstraintInstance::Alloc()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344497)

<a id="sym-1308414"></a>

## FConstraintInstance::CreateJoint_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1070 · prototype

```
bool FConstraintInstance::CreateJoint_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344419)

<a id="sym-1308415"></a>

## FConstraintInstance::UpdateAverageMass_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1071 · prototype

```
void FConstraintInstance::UpdateAverageMass_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344421)

<a id="sym-1308416"></a>

## FConstraintInstance::FPDIOrCollector::FPDIOrCollector

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1079 · function

```
FConstraintInstance::FPDIOrCollector::FPDIOrCollector(FPrimitiveDrawInterface * InPDI)
```

AST · строки 1079–1084

```
1080 Инициализирует — : PDI(InPDI) , Collector(nullptr) , ViewIndex(INDEX_NONE)
1083 Пустое тело функции.
```

<a id="sym-1308417"></a>

## FConstraintInstance::FPDIOrCollector::FPDIOrCollector

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1086 · function

```
FConstraintInstance::FPDIOrCollector::FPDIOrCollector(int32 InViewIndex,FMeshElementCollector & InCollector)
```

AST · строки 1086–1091

```
1087 Инициализирует — : PDI(nullptr) , Collector(&InCollector) , ViewIndex(InViewIndex)
1090 Пустое тело функции.
```

<a id="sym-1308418"></a>

## FConstraintInstance::FPDIOrCollector::HasCollector

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1093 · function

```
bool FConstraintInstance::FPDIOrCollector::HasCollector() const
```

Результат определяет оператор != для левого операнда Collector и правого операнда nullptr.

AST · строки 1093–1096

```
1095 Возвращает Collector != nullptr
```

<a id="sym-1308419"></a>

## FConstraintInstance::FPDIOrCollector::GetPDI

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1098 · prototype

```
FPrimitiveDrawInterface * FConstraintInstance::FPDIOrCollector::GetPDI() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345506)

<a id="sym-1308420"></a>

## FConstraintInstance::FPDIOrCollector::DrawCylinder

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1100 · prototype

```
void FConstraintInstance::FPDIOrCollector::DrawCylinder(const FVector & Start,const FVector & End,const float Thickness,const FMaterialRenderProxy * const MaterialProxy,const ESceneDepthPriorityGroup DepthPriority) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345507)

<a id="sym-1308421"></a>

## FConstraintInstance::FPDIOrCollector::DrawCone

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1101 · prototype

```
void FConstraintInstance::FPDIOrCollector::DrawCone(const FMatrix & ConeTransform,const float AngleWidth,const float AngleHeight,const uint32 NumSides,const FColor & PDIColor,const FMaterialRenderProxy * const MaterialRenderProxy,const ESceneDepthPriorityGroup DepthPriority) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1708](symbols-1346.md#sym-1345509)

<a id="sym-1308422"></a>

## FConstraintInstance::FPDIOrCollector::DrawArrow

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1102 · prototype

```
void FConstraintInstance::FPDIOrCollector::DrawArrow(const FMatrix & ArrowTransform,const float Length,const float Thickness,const uint32 NumSides,const FColor & PDIColor,const FMaterialRenderProxy * const MaterialRenderProxy,const ESceneDepthPriorityGroup DepthPriority) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1308423"></a>

## FConstraintInstance::DrawConstraintImp

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1106 · prototype

```
void FConstraintInstance::DrawConstraintImp(const FPDIOrCollector & PDIOrCollector,float Scale,float LimitDrawScale,bool bDrawLimits,bool bDrawSelected,const FTransform & Con1Frame,const FTransform & Con2Frame,bool bDrawAsPoint,bool bDrawViolatedLimits=false) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345511)

<a id="sym-1308424"></a>

## FConstraintInstance::UpdateBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1110 · prototype

```
void FConstraintInstance::UpdateBreakable()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344394)

<a id="sym-1308425"></a>

## FConstraintInstance::UpdatePlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1111 · prototype

```
void FConstraintInstance::UpdatePlasticity()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344397)

<a id="sym-1308426"></a>

## FConstraintInstance::UpdateContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1112 · prototype

```
void FConstraintInstance::UpdateContactTransferScale()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344399)

<a id="sym-1308427"></a>

## FConstraintInstance::UpdateDriveTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1113 · prototype

```
void FConstraintInstance::UpdateDriveTarget()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344403)

<a id="sym-1308428"></a>

## FConstraintInstance::CalculateDefaultParentTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1120 · prototype

```
FTransform FConstraintInstance::CalculateDefaultParentTransform(const UPhysicsAsset * const PhysicsAsset) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344405)

Комментарий исходника

```
Returns this constraint's default transform relative to its parent bone.
```

<a id="sym-1308429"></a>

## FConstraintInstance::CalculateDefaultChildTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1123 · prototype

```
FTransform FConstraintInstance::CalculateDefaultChildTransform() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344406)

Комментарий исходника

```
Returns this constraint's default transform relative to its child bone.
```

<a id="sym-1308430"></a>

## FConstraintInstance::SnapTransformsToDefault

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1126 · prototype

```
void FConstraintInstance::SnapTransformsToDefault(const EConstraintTransformComponentFlags SnapFlags,const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344407)

Комментарий исходника

```
Set the constraint transform components specified by the SnapFlags to their default values (derived from the parent and child bone transforms).
```

<a id="sym-1308431"></a>

## FConstraintInstanceAccessor::FConstraintInstanceAccessor

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1271 · function

```
FConstraintInstanceAccessor::FConstraintInstanceAccessor()
```

AST · строки 1271–1274

```
1272 Инициализирует — : Owner(nullptr) , Index(0)
1274 Пустое тело функции.
```

<a id="sym-1308432"></a>

## FConstraintInstanceAccessor::FConstraintInstanceAccessor

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1276 · function

```
FConstraintInstanceAccessor::FConstraintInstanceAccessor(const TWeakObjectPtr<UObject> & Owner,uint32 Index=0,TFunction<void (void)> InOnRelease=TFunction<void (void)> ())
```

AST · строки 1276–1282

```
1277 Инициализирует — : Owner(Owner) , Index(Index) #if WITH_EDITOR , OnRelease(InOnRelease)
1282 Пустое тело функции.
```

<a id="sym-1308433"></a>

## FConstraintInstanceAccessor::~FConstraintInstanceAccessor

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1285 · function

```
FConstraintInstanceAccessor::~FConstraintInstanceAccessor()
```

AST · строки 1285–1291

```
1287 Если (OnRelease)
1289   Вызывает OnRelease()
```

<a id="sym-1308434"></a>

## FConstraintInstanceAccessor::Get

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1294 · prototype

```
FConstraintInstance * FConstraintInstanceAccessor::Get() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344514)

<a id="sym-1308435"></a>

## FConstraintInstanceAccessor::Modify

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstance.h, строка 1297 · prototype

```
void FConstraintInstanceAccessor::Modify()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344515)

Комментарий исходника

```
Calls modify on the owner object to make sure the constraint is dirtied
```

<a id="sym-1308436"></a>

## UConstraintInstanceBlueprintLibrary::GetAttachedBodyNames

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 29 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAttachedBodyNames(FConstraintInstanceAccessor & Accessor,FName & ParentBody,FName & ChildBody)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344522)

Комментарий исходника

```
Gets Attached body names 
@param Accessor		Constraint accessor to query
@param ParentBody	Parent body name of the constraint
@param ChildBody	Child body name of the constraint
```

<a id="sym-1308437"></a>

## UConstraintInstanceBlueprintLibrary::SetDisableCollision

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 46 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetDisableCollision(FConstraintInstanceAccessor & Accessor,bool bDisableCollision)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344523)

Комментарий исходника

```
Sets whether bodies attched to the constraint can collide or not
@param Accessor				Constraint accessor to change
@param bDisableCollision	true to disable collision between constrained bodies
```

<a id="sym-1308438"></a>

## UConstraintInstanceBlueprintLibrary::GetDisableCollsion

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 55 · prototype

```
bool UConstraintInstanceBlueprintLibrary::GetDisableCollsion(FConstraintInstanceAccessor & Accessor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344524)

Комментарий исходника

```
Gets whether bodies attched to the constraint can collide or not
@param Accessor		Constraint accessor to query
```

<a id="sym-1308439"></a>

## UConstraintInstanceBlueprintLibrary::SetProjectionParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 64 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetProjectionParams(FConstraintInstanceAccessor & Accessor,bool bEnableProjection,float ProjectionLinearAlpha,float ProjectionAngularAlpha)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344525)

Комментарий исходника

```
Sets projection parameters of the constraint
@param Accessor					Constraint accessor to change
@param bEnableProjection		true to enable projection
@param ProjectionLinearAlpha	how much linear projection to apply in [0,1] range
@param ProjectionAngularAlpha	how much angular projection to apply in [0,1] range
```

<a id="sym-1308440"></a>

## UConstraintInstanceBlueprintLibrary::GetProjectionParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 78 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetProjectionParams(FConstraintInstanceAccessor & Accessor,bool & bEnableProjection,float & ProjectionLinearAlpha,float & ProjectionAngularAlpha)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344526)

Комментарий исходника

```
Gets projection parameters of the constraint
@param Accessor					Constraint accessor to query
@param bEnableProjection		true to enable projection
@param ProjectionLinearAlpha	how much linear projection to apply in [0,1] range
@param ProjectionAngularAlpha	how much angular projection to apply in [0,1] range
```

<a id="sym-1308441"></a>

## UConstraintInstanceBlueprintLibrary::SetParentDominates

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 90 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetParentDominates(FConstraintInstanceAccessor & Accessor,bool bParentDominates)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344527)

Комментарий исходника

```
Sets whether the parent body is not affected by it's child motion 
@param Accessor				Constraint accessor to change
@param bParentDominates		true to avoid the parent being affected by its child motion
```

<a id="sym-1308442"></a>

## UConstraintInstanceBlueprintLibrary::GetParentDominates

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 99 · prototype

```
bool UConstraintInstanceBlueprintLibrary::GetParentDominates(FConstraintInstanceAccessor & Accessor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344528)

Комментарий исходника

```
Gets whether the parent body is not affected by it's child motion
@param Accessor Constraint accessor to query
```

<a id="sym-1308443"></a>

## UConstraintInstanceBlueprintLibrary::SetMassConditioningEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 105 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetMassConditioningEnabled(FConstraintInstanceAccessor & Accessor,bool bEnableMassConditioning)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344529)

Комментарий исходника

```
@brief Enable or disable mass conditioning for the constraint.
```

<a id="sym-1308444"></a>

## UConstraintInstanceBlueprintLibrary::GetMassConditioningEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 113 · prototype

```
bool UConstraintInstanceBlueprintLibrary::GetMassConditioningEnabled(FConstraintInstanceAccessor & Accessor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344530)

Комментарий исходника

```
@brief Gets whether mass conditioning is enabled for the constraint.
```

<a id="sym-1308445"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 130 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<ELinearConstraintMotion> XMotion,TEnumAsByte<ELinearConstraintMotion> YMotion,TEnumAsByte<ELinearConstraintMotion> ZMotion,float Limit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344531)

Комментарий исходника

```
Sets Constraint Linear Motion Ranges
@param Accessor	Constraint accessor to change
@param XMotion	Type of motion along the X axis
@param YMotion	Type of motion along the Y axis
@param ZMotion	Type of motion along the Z axis
@param Limit	linear limit to apply to all axis
```

<a id="sym-1308446"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 146 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<ELinearConstraintMotion> & XMotion,TEnumAsByte<ELinearConstraintMotion> & YMotion,TEnumAsByte<ELinearConstraintMotion> & ZMotion,float & Limit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344532)

Комментарий исходника

```
Gets Constraint Linear Motion Ranges
@param Accessor	Constraint accessor to query
@param XMotion	Type of motion along the X axis
@param YMotion	Type of motion along the Y axis
@param ZMotion	Type of motion along the Z axis
@param Limit	linear limit applied to all axis
```

<a id="sym-1308447"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearSoftLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 163 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearSoftLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftLinearLimit,float LinearLimitStiffness,float LinearLimitDamping,float LinearLimitRestitution,float LinearLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344533)

Комментарий исходника

```
Sets Constraint Linear Soft Limit parameters
@param Accessor						Constraint accessor to change
*	@param bSoftLinearLimit				True is the linear limit is soft
@param LinearLimitStiffness			Stiffness of the soft linear limit. Only used when Soft limit is on ( positive value )
@param LinearLimitDamping			Damping of the soft linear limit. Only used when Soft limit is on ( positive value )
  @param LinearLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param LinearLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308448"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearSoftLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 181 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearSoftLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftLinearLimit,float & LinearLimitStiffness,float & LinearLimitDamping,float & LinearLimitRestitution,float & LinearLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344534)

Комментарий исходника

```
Gets Constraint Linear Soft Limit parameters
@param Accessor						Constraint accessor to query
*	@param bSoftLinearLimit				True is the Linear limit is soft
@param LinearLimitStiffness			Stiffness of the soft Linear limit. Only used when Soft limit is on ( positive value )
@param LinearLimitDamping			Damping of the soft Linear limit. Only used when Soft limit is on ( positive value )
  @param LinearLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param LinearLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308449"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 196 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearBreakable(FConstraintInstanceAccessor & Accessor,bool bLinearBreakable,float LinearBreakThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344535)

Комментарий исходника

```
Sets the Linear Breakable properties
@param Accessor				Constraint accessor to change
@param bLinearBreakable		Whether it is possible to break the joint with linear force
@param LinearBreakThreshold	Force needed to break the joint
```

<a id="sym-1308450"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 208 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearBreakable(FConstraintInstanceAccessor & Accessor,bool & bLinearBreakable,float & LinearBreakThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344536)

Комментарий исходника

```
Gets Constraint Linear Breakable properties
@param Accessor				Constraint accessor to query
@param bLinearBreakable		Whether it is possible to break the joint with linear force
@param LinearBreakThreshold	Force needed to break the joint
```

<a id="sym-1308451"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 221 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearPlasticity(FConstraintInstanceAccessor & Accessor,bool bLinearPlasticity,float LinearPlasticityThreshold,TEnumAsByte<EConstraintPlasticityType> PlasticityType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344537)

Комментарий исходника

```
Sets Constraint Linear Plasticity properties
@param Accessor						Constraint accessor to change
@param bLinearPlasticity			Whether it is possible to reset the target position from the linear displacement
@param LinearPlasticityThreshold	Delta from target needed to reset the target joint
```

<a id="sym-1308452"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 234 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearPlasticity(FConstraintInstanceAccessor & Accessor,bool & bLinearPlasticity,float & LinearPlasticityThreshold,TEnumAsByte<EConstraintPlasticityType> & PlasticityType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344538)

Комментарий исходника

```
Gets Constraint Linear Plasticity properties
@param Accessor						Constraint accessor to query
@param bAngularPlasticity			Whether it is possible to reset the target position from the linear displacement
@param AngularPlasticityThreshold	Delta from target needed to reset the target joint
```

<a id="sym-1308453"></a>

## UConstraintInstanceBlueprintLibrary::GetContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 252 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetContactTransferScale(FConstraintInstanceAccessor & Accessor,float & ContactTransferScale)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344540)

Комментарий исходника

```
Gets Constraint Contact Transfer Scale properties
@param Accessor						Constraint accessor to query
@param ContactTransferScale			Scale for transfer of child energy to parent.
```

<a id="sym-1308454"></a>

## UConstraintInstanceBlueprintLibrary::SetContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 262 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetContactTransferScale(FConstraintInstanceAccessor & Accessor,float ContactTransferScale)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344539)

Комментарий исходника

```
Set Contact Transfer Scale
@param Accessor						Constraint accessor to change
@param ContactTransferScale			Set Contact Transfer Scale onto joints parent
```

<a id="sym-1308455"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 283 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularConstraintMotion> Swing1MotionType,float Swing1LimitAngle,TEnumAsByte<EAngularConstraintMotion> Swing2MotionType,float Swing2LimitAngle,TEnumAsByte<EAngularConstraintMotion> TwistMotionType,float TwistLimitAngle)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344541)

Комментарий исходника

```
Sets COnstraint Angular Motion Ranges
@param Accessor				Constraint accessor to change
@param Swing1MotionType		Type of swing motion ( first axis )
@param Swing1LimitAngle		Size of limit in degrees in [0, 180] range
  @param Swing2MotionType		Type of swing motion ( second axis )
@param Swing2LimitAngle		Size of limit in degrees in [0, 180] range
  @param TwistMotionType		Type of twist motion
@param TwistLimitAngle		Size of limit in degrees in [0, 180] range
```

<a id="sym-1308456"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularLimits

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 303 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularConstraintMotion> & Swing1MotionType,float & Swing1LimitAngle,TEnumAsByte<EAngularConstraintMotion> & Swing2MotionType,float & Swing2LimitAngle,TEnumAsByte<EAngularConstraintMotion> & TwistMotionType,float & TwistLimitAngle)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344542)

Комментарий исходника

```
Gets Constraint Angular Motion Ranges
@param Accessor				Constraint accessor to query
@param Swing1MotionType		Type of swing motion ( first axis )
@param Swing1LimitAngle		Size of limit in degrees in [0, 180] range
  @param Swing2MotionType		Type of swing motion ( second axis )
@param Swing2LimitAngle		Size of limit in degrees in [0, 180] range
  @param TwistMotionType		Type of twist motion
@param TwistLimitAngle		Size of limit in degrees in [0, 180] range
```

<a id="sym-1308457"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularSoftSwingLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 322 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularSoftSwingLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftSwingLimit,float SwingLimitStiffness,float SwingLimitDamping,float SwingLimitRestitution,float SwingLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344543)

Комментарий исходника

```
Sets Constraint Angular Soft Swing Limit parameters
@param Accessor						Constraint accessor to change
*	@param bSoftSwingLimit				True is the swing limit is soft
@param SwingLimitStiffness			Stiffness of the soft swing limit. Only used when Soft limit is on ( positive value )
@param SwingLimitDamping			Damping of the soft swing limit. Only used when Soft limit is on ( positive value )
  @param SwingLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param SwingLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308458"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularSoftSwingLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 340 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularSoftSwingLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftSwingLimit,float & SwingLimitStiffness,float & SwingLimitDamping,float & SwingLimitRestitution,float & SwingLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344544)

Комментарий исходника

```
Gets Constraint Angular Soft Swing Limit parameters
@param Accessor						Constraint accessor to query
*	@param bSoftSwingLimit				True is the swing limit is soft
@param SwingLimitStiffness			Stiffness of the soft swing limit. Only used when Soft limit is on ( positive value )
@param SwingLimitDamping			Damping of the soft swing limit. Only used when Soft limit is on ( positive value )
  @param SwingLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param SwingLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308459"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularSoftTwistLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 358 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularSoftTwistLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftTwistLimit,float TwistLimitStiffness,float TwistLimitDamping,float TwistLimitRestitution,float TwistLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344545)

Комментарий исходника

```
Sets Constraint Angular Soft Twist Limit parameters
@param Accessor						Constraint accessor to change
*	@param bSoftTwistLimit				True is the twist limit is soft
@param TwistLimitStiffness			Stiffness of the soft Twist limit. Only used when Soft limit is on ( positive value )
@param TwistLimitDamping			Damping of the soft Twist limit. Only used when Soft limit is on ( positive value )
  @param TwistLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param TwistLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308460"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularSoftTwistLimitParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 376 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularSoftTwistLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftTwistLimit,float & TwistLimitStiffness,float & TwistLimitDamping,float & TwistLimitRestitution,float & TwistLimitContactDistance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344546)

Комментарий исходника

```
Gets Constraint Angular Soft Twist Limit parameters
@param Accessor						Constraint accessor to query
*	@param bSoftTwistLimit				True is the Twist limit is soft
@param TwistLimitStiffness			Stiffness of the soft Twist limit. Only used when Soft limit is on ( positive value )
@param TwistLimitDamping			Damping of the soft Twist limit. Only used when Soft limit is on ( positive value )
  @param TwistLimitRestitution		Controls the amount of bounce when the constraint is violated. A restitution value of 1 will bounce back with the same velocity the limit was hit. A value of 0 will stop dead.
@param TwistLimitContactDistance	Determines how close to the limit we have to get before turning the joint on. Larger value will be more expensive, but will do a better job not violating constraints. A smaller value will be more efficient, but easier to violate.
```

<a id="sym-1308461"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 391 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularBreakable(FConstraintInstanceAccessor & Accessor,bool bAngularBreakable,float AngularBreakThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344547)

Комментарий исходника

```
Sets Constraint Angular Breakable properties
@param Accessor					Constraint accessor to change
@param bAngularBreakable		Whether it is possible to break the joint with angular force
@param AngularBreakThreshold	Torque needed to break the joint
```

<a id="sym-1308462"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 403 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularBreakable(FConstraintInstanceAccessor & Accessor,bool & bAngularBreakable,float & AngularBreakThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344548)

Комментарий исходника

```
Gets Constraint Angular Breakable properties
@param Accessor					Constraint accessor to query
@param bAngularBreakable		Whether it is possible to break the joint with angular force
@param AngularBreakThreshold	Torque needed to break the joint
```

<a id="sym-1308463"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 415 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularPlasticity(FConstraintInstanceAccessor & Accessor,bool bAngularPlasticity,float AngularPlasticityThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344549)

Комментарий исходника

```
Sets Constraint Angular Plasticity properties
@param Accessor						Constraint accessor to change
@param bAngularPlasticity			Whether it is possible to reset the target angle from the angular displacement
@param AngularPlasticityThreshold	Degrees needed to reset the rest state of the joint
```

<a id="sym-1308464"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 427 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularPlasticity(FConstraintInstanceAccessor & Accessor,bool & bAngularPlasticity,float & AngularPlasticityThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344550)

Комментарий исходника

```
Sets Constraint Angular Plasticity properties
@param Accessor						Constraint accessor to query
@param bAngularPlasticity			Whether it is possible to reset the target angle from the angular displacement
@param AngularPlasticityThreshold	Degrees needed to reset the rest state of the joint
```

<a id="sym-1308465"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPositionDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 446 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearPositionDrive(FConstraintInstanceAccessor & Accessor,bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344551)

Комментарий исходника

```
Enables/Disables linear position drive
@param Accessor				Constraint accessor to change
@param bEnableDriveX		Indicates whether the drive for the X-Axis should be enabled
@param bEnableDriveY		Indicates whether the drive for the Y-Axis should be enabled
@param bEnableDriveZ		Indicates whether the drive for the Z-Axis should be enabled
```

<a id="sym-1308466"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPositionDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 460 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearPositionDrive(FConstraintInstanceAccessor & Accessor,bool & bOutEnableDriveX,bool & bOutEnableDriveY,bool & bOutEnableDriveZ)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344552)

Комментарий исходника

```
Gets whether linear position drive is enabled or not
@param Accessor				Constraint accessor to query
@param bOutEnableDriveX		Indicates whether the drive for the X-Axis is enabled
@param bOutEnableDriveY		Indicates whether the drive for the Y-Axis is enabled
@param bOutEnableDriveZ		Indicates whether the drive for the Z-Axis is enabled
```

<a id="sym-1308467"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 474 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearVelocityDrive(FConstraintInstanceAccessor & Accessor,bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344553)

Комментарий исходника

```
Enables/Disables linear velocity drive
@param Accessor				Constraint accessor to change
@param bEnableDriveX		Indicates whether the drive for the X-Axis should be enabled
@param bEnableDriveY		Indicates whether the drive for the Y-Axis should be enabled
@param bEnableDriveZ		Indicates whether the drive for the Z-Axis should be enabled
```

<a id="sym-1308468"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 488 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearVelocityDrive(FConstraintInstanceAccessor & Accessor,bool & bOutEnableDriveX,bool & bOutEnableDriveY,bool & bOutEnableDriveZ)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344554)

Комментарий исходника

```
Gets whether linear velocity drive is enabled or not
@param Accessor				Constraint accessor to query
@param bOutEnableDriveX		Indicates whether the drive for the X-Axis is enabled
@param bOutEnableDriveY		Indicates whether the drive for the Y-Axis is enabled
@param bOutEnableDriveZ		Indicates whether the drive for the Z-Axis is enabled
```

<a id="sym-1308469"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPositionTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 500 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearPositionTarget(FConstraintInstanceAccessor & Accessor,const FVector & InPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344555)

Комментарий исходника

```
Sets the target position for the linear drive.
@param Accessor				Constraint accessor to change
@param InPosTarget			Target position
```

<a id="sym-1308470"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPositionTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 510 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearPositionTarget(FConstraintInstanceAccessor & Accessor,FVector & OutPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344556)

Комментарий исходника

```
Gets the target position for the linear drive.
@param Accessor				Constraint accessor to query
@param OutPosTarget			Target position
```

<a id="sym-1308471"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 520 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearVelocityTarget(FConstraintInstanceAccessor & Accessor,const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344557)

Комментарий исходника

```
Sets the target velocity for the linear drive.
@param Accessor				Constraint accessor to change
@param InVelTarget			Target velocity
```

<a id="sym-1308472"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 530 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearVelocityTarget(FConstraintInstanceAccessor & Accessor,FVector & OutVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344558)

Комментарий исходника

```
Gets the target velocity for the linear drive.
@param Accessor				Constraint accessor to query
@param OutVelTarget			Target velocity
```

<a id="sym-1308473"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 542 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetLinearDriveParams(FConstraintInstanceAccessor & Accessor,float PositionStrength,float VelocityStrength,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344559)

Комментарий исходника

```
Sets the drive params for the linear drive.
@param Accessor				Constraint accessor to change
@param PositionStrength		Positional strength for the drive (stiffness)
@param VelocityStrength		Velocity strength of the drive (damping)
@param InForceLimit			Max force applied by the drive
```

<a id="sym-1308474"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 556 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetLinearDriveParams(FConstraintInstanceAccessor & Accessor,float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344560)

Комментарий исходника

```
Gets the drive params for the linear drive.
@param Accessor				Constraint accessor to query
@param OutPositionStrength	Positional strength for the drive (stiffness)
@param OutVelocityStrength	Velocity strength of the drive (damping)
@param OutForceLimit		Max force applied by the drive
```

<a id="sym-1308475"></a>

## UConstraintInstanceBlueprintLibrary::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 575 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetOrientationDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool bEnableTwistDrive,bool bEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344561)

Комментарий исходника

```
Enables/Disables angular orientation drive. Only relevant if the AngularDriveMode is set to Twist and Swing
@param Accessor				Constraint accessor to change
@param bEnableSwingDrive	Indicates whether the drive for the swing axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param bEnableTwistDrive	Indicates whether the drive for the twist axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308476"></a>

## UConstraintInstanceBlueprintLibrary::GetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 587 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetOrientationDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344562)

Комментарий исходника

```
Gets whether angular orientation drive are enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param Accessor				Constraint accessor to query
@param bOutEnableTwistDrive	Indicates whether the drive for the twist axis is enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param bOutEnableSwingDrive	Indicates whether the drive for the swing axis is enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308477"></a>

## UConstraintInstanceBlueprintLibrary::SetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 598 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetOrientationDriveSLERP(FConstraintInstanceAccessor & Accessor,bool bEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344563)

Комментарий исходника

```
Enables/Disables the angular orientation slerp drive. Only relevant if the AngularDriveMode is set to SLERP
@param Accessor				Constraint accessor to change
@param bEnableSLERP			Indicates whether the SLERP drive should be enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308478"></a>

## UConstraintInstanceBlueprintLibrary::GetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 608 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetOrientationDriveSLERP(FConstraintInstanceAccessor & Accessor,bool & bOutEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344564)

Комментарий исходника

```
Gets whether the angular orientation slerp drive is enabled or not. Only relevant if the AngularDriveMode is set to SLERP
@param Accessor				Constraint accessor to query
@param bOutEnableSLERP		Indicates whether the SLERP drive should be enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308479"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 619 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool bEnableTwistDrive,bool bEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344565)

Комментарий исходника

```
Enables/Disables angular velocity twist and swing drive. Only relevant if the AngularDriveMode is set to Twist and Swing
@param Accessor				Constraint accessor to change
@param bEnableTwistDrive	Indicates whether the drive for the twist axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param bEnableSwingDrive	Indicates whether the drive for the swing axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308480"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 631 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344566)

Комментарий исходника

```
Gets whether angular velocity twist and swing drive is enabled or not. Only relevant if the AngularDriveMode is set to Twist and Swing
@param Accessor				Constraint accessor to query
@param bOutEnableTwistDrive	Indicates whether the drive for the twist axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
  @param bOutEnableSwingDrive	Indicates whether the drive for the swing axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308481"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 642 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveSLERP(FConstraintInstanceAccessor & Accessor,bool bEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344567)

Комментарий исходника

```
Enables/Disables the angular velocity slerp drive. Only relevant if the AngularDriveMode is set to SLERP
@param Accessor				Constraint accessor to change
@param bEnableSLERP			Indicates whether the SLERP drive should be enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308482"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 652 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveSLERP(FConstraintInstanceAccessor & Accessor,bool & bOutEnableSLERP)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344568)

Комментарий исходника

```
Gets whether the angular velocity slerp drive is enabled or not. Only relevant if the AngularDriveMode is set to SLERP
@param Accessor				Constraint accessor to query
@param bOutEnableSLERP		Indicates whether the SLERP drive is enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308483"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 662 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularDriveMode(FConstraintInstanceAccessor & Accessor,EAngularDriveMode::Type DriveMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344569)

Комментарий исходника

```
Switches the angular drive mode between SLERP and Twist And Swing
@param Accessor		Constraint accessor to change
@param DriveMode	The angular drive mode to use. SLERP uses shortest spherical path, but will not work if any angular constraints are locked. Twist and Swing decomposes the path into the different angular degrees of freedom but may experience gimbal lock
```

<a id="sym-1308484"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 672 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularDriveMode(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularDriveMode::Type> & OutDriveMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344570)

Комментарий исходника

```
Gets the angular drive mode ( SLERP or Twist And Swing)
@param Accessor		Constraint accessor to query
@param OutDriveMode	The angular drive mode to use. SLERP uses shortest spherical path, but will not work if any angular constraints are locked. Twist and Swing decomposes the path into the different angular degrees of freedom but may experience gimbal lock
```

<a id="sym-1308485"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularOrientationTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 682 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularOrientationTarget(FConstraintInstanceAccessor & Accessor,const FRotator & InPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344571)

Комментарий исходника

```
Sets the target orientation for the angular drive.
@param Accessor				Constraint accessor to change
@param InPosTarget			Target orientation
```

<a id="sym-1308486"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularOrientationTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 692 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularOrientationTarget(FConstraintInstanceAccessor & Accessor,FRotator & OutPosTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344572)

Комментарий исходника

```
Gets the target orientation for the angular drive.
@param Accessor				Constraint accessor to query
@param OutPosTarget			Target orientation
```

<a id="sym-1308487"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 702 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityTarget(FConstraintInstanceAccessor & Accessor,const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344573)

Комментарий исходника

```
Sets the target velocity for the angular drive.
@param Accessor				Constraint accessor to change
@param InVelTarget			Target velocity
```

<a id="sym-1308488"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 712 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityTarget(FConstraintInstanceAccessor & Accessor,FVector & OutVelTarget)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344574)

Комментарий исходника

```
Gets the target velocity for the angular drive.
@param Accessor				Constraint accessor to query
@param OutVelTarget			Target velocity
```

<a id="sym-1308489"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 724 · prototype

```
void UConstraintInstanceBlueprintLibrary::SetAngularDriveParams(FConstraintInstanceAccessor & Accessor,float PositionStrength,float VelocityStrength,float InForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344575)

Комментарий исходника

```
Sets the drive params for the angular drive.
@param Accessor				Constraint accessor to change
@param PositionStrength		Positional strength for the drive (stiffness)
@param VelocityStrength 	Velocity strength of the drive (damping)
@param InForceLimit			Max force applied by the drive
```

<a id="sym-1308490"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 738 · prototype

```
void UConstraintInstanceBlueprintLibrary::GetAngularDriveParams(FConstraintInstanceAccessor & Accessor,float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344576)

Комментарий исходника

```
Gets the drive params for the angular drive.
@param Accessor				Constraint accessor to query
@param OutPositionStrength	Positional strength for the drive (stiffness)
@param OutVelocityStrength 	Velocity strength of the drive (damping)
@param OutForceLimit		Max force applied by the drive
```

<a id="sym-1308491"></a>

## UConstraintInstanceBlueprintLibrary::CopyParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintInstanceBlueprintLibrary.h, строка 752 · prototype

```
void UConstraintInstanceBlueprintLibrary::CopyParams(FConstraintInstanceAccessor & Accessor,FConstraintInstanceAccessor & SourceAccessor,bool bKeepPosition=true,bool bKeepRotation=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344577)

Комментарий исходника

```
Copies all properties from one constraint to another
@param Accessor	Constraint accessor to write to
@param SourceAccessor Constraint accessor to read from
@param bKeepPosition	Whether to keep original constraint positions
@param bKeepRotation	Whether to keep original constraint rotations
```

<a id="sym-1308492"></a>

## FConstraintBaseParams::FConstraintBaseParams

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 37 · prototype

```
FConstraintBaseParams::FConstraintBaseParams()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344579)

<a id="sym-1308493"></a>

## FLinearConstraint::FLinearConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 62 · prototype

```
FLinearConstraint::FLinearConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344580)

<a id="sym-1308494"></a>

## FLinearConstraint::UpdateLinearLimit_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 65 · prototype

```
void FLinearConstraint::UpdateLinearLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass,float Scale) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344584)

Комментарий исходника

```
Updates physx linear constraint from unreal data.
```

<a id="sym-1308495"></a>

## FConeConstraint::FConeConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 91 · prototype

```
FConeConstraint::FConeConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344581)

<a id="sym-1308496"></a>

## FConeConstraint::UpdateConeLimit_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 94 · prototype

```
void FConeConstraint::UpdateConeLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344585)

Комментарий исходника

```
Updates cone limit from unreal data.
```

<a id="sym-1308497"></a>

## FTwistConstraint::FTwistConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 111 · prototype

```
FTwistConstraint::FTwistConstraint()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344582)

<a id="sym-1308498"></a>

## FTwistConstraint::UpdateTwistLimit_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintTypes.h, строка 114 · prototype

```
void FTwistConstraint::UpdateTwistLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344586)

Комментарий исходника

```
Updates twist limit from unreal data.
```

<a id="sym-1308499"></a>

## ConstraintUtils::ConfigureAsHinge

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 10 · prototype

```
void ConstraintUtils::ConfigureAsHinge(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344587)

<a id="sym-1308500"></a>

## ConstraintUtils::IsHinge

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 11 · prototype

```
bool ConstraintUtils::IsHinge(const FConstraintInstance & ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344591)

<a id="sym-1308501"></a>

## ConstraintUtils::ConfigureAsPrismatic

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 13 · prototype

```
void ConstraintUtils::ConfigureAsPrismatic(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344588)

<a id="sym-1308502"></a>

## ConstraintUtils::IsPrismatic

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 14 · prototype

```
bool ConstraintUtils::IsPrismatic(const FConstraintInstance & ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344592)

<a id="sym-1308503"></a>

## ConstraintUtils::ConfigureAsSkelJoint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 16 · prototype

```
void ConstraintUtils::ConfigureAsSkelJoint(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344589)

<a id="sym-1308504"></a>

## ConstraintUtils::IsSkelJoint

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 17 · prototype

```
bool ConstraintUtils::IsSkelJoint(const FConstraintInstance & ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344593)

<a id="sym-1308505"></a>

## ConstraintUtils::ConfigureAsBallAndSocket

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 19 · prototype

```
void ConstraintUtils::ConfigureAsBallAndSocket(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344590)

<a id="sym-1308506"></a>

## ConstraintUtils::IsBallAndSocket

Source/Runtime/Engine/Classes/PhysicsEngine/ConstraintUtils.h, строка 20 · prototype

```
bool ConstraintUtils::IsBallAndSocket(const FConstraintInstance & ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344594)

<a id="sym-1308507"></a>

## FKConvexElem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 33 · prototype

```
FKConvexElem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308508"></a>

## FKConvexElem::FKConvexElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 64 · prototype

```
FKConvexElem::FKConvexElem()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344148)

<a id="sym-1308509"></a>

## FKConvexElem::FKConvexElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 65 · prototype

```
FKConvexElem::FKConvexElem(const FKConvexElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344149)

<a id="sym-1308510"></a>

## FKConvexElem::~FKConvexElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 66 · prototype

```
FKConvexElem::~FKConvexElem()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344150)

<a id="sym-1308511"></a>

## FKConvexElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 68 · prototype

```
const FKConvexElem & FKConvexElem::operator =(const FKConvexElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344151)

<a id="sym-1308512"></a>

## FKConvexElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 70 · prototype

```
void FKConvexElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345475)

<a id="sym-1308513"></a>

## FKConvexElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 71 · prototype

```
void FKConvexElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345476)

<a id="sym-1308514"></a>

## FKConvexElem::AddCachedSolidConvexGeom

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 73 · prototype

```
void FKConvexElem::AddCachedSolidConvexGeom(TArray<FDynamicMeshVertex> & VertexBuffer,TArray<uint32> & IndexBuffer,const FColor VertexColor) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345477)

<a id="sym-1308515"></a>

## FKConvexElem::Reset

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 76 · prototype

```
void FKConvexElem::Reset()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319405)

Комментарий исходника

```
Reset the hull to empty all arrays
```

<a id="sym-1308516"></a>

## FKConvexElem::UpdateElemBox

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 79 · prototype

```
void FKConvexElem::UpdateElemBox()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319436)

Комментарий исходника

```
Updates internal ElemBox based on current value of VertexData
```

<a id="sym-1308517"></a>

## FKConvexElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 82 · prototype

```
FBox FKConvexElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319406)

Комментарий исходника

```
Calculate a bounding box for this convex element with the specified transform and scale
```

<a id="sym-1308518"></a>

## FKConvexElem::GetPlanes

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 85 · prototype

```
void FKConvexElem::GetPlanes(TArray<FPlane> & Planes) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319407)

Комментарий исходника

```
Get set of planes that define this convex hull
```

<a id="sym-1308519"></a>

## FKConvexElem::HullFromPlanes

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 88 · prototype

```
bool FKConvexElem::HullFromPlanes(const TArray<FPlane> & InPlanes,const TArray<FVector> & SnapVerts,float InSnapDistance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319437)

Комментарий исходника

```
Utility for creating a convex hull from a set of planes. Will reset current state of this elem.
```

<a id="sym-1308520"></a>

## FKConvexElem::ConvexFromBoxElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 91 · prototype

```
void FKConvexElem::ConvexFromBoxElem(const FKBoxElem & InBox)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319438)

Комментарий исходника

```
Utility for setting this convex element to match a supplied box element. Also copies transform.
```

<a id="sym-1308521"></a>

## FKConvexElem::BakeTransformToVerts

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 94 · prototype

```
void FKConvexElem::BakeTransformToVerts()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319439)

Комментарий исходника

```
Apply current element transform to verts, and reset transform to identity
```

<a id="sym-1308522"></a>

## FKConvexElem::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 98 · prototype

```
FVector::FReal FKConvexElem::GetVolume(const FVector & Scale) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344155)

Комментарий исходника

```
Returns the volume of this element
```

<a id="sym-1308523"></a>

## FKConvexElem::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 101 · prototype

```
FVector::FReal FKConvexElem::GetScaledVolume(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344156)

Комментарий исходника

```
Returns the volume of this element
```

<a id="sym-1308524"></a>

## FKConvexElem::GetChaosConvexMesh

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 103 · function

```
const auto & FKConvexElem::GetChaosConvexMesh() const
```

Границы Ctags · строки 103–106

```
105 Возвращает ChaosConvex
```

<a id="sym-1308525"></a>

## FKConvexElem::SetChaosConvexMesh

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 116 · function

```
void FKConvexElem::SetChaosConvexMesh(TSharedPtr<Chaos::FConvex,ESPMode::ThreadSafe> && InChaosConvex,EConvexDataUpdateMethod ConvexDataUpdateMethod=EConvexDataUpdateMethod::AlwaysUpdateConvexData)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает check(false)
```

<a id="sym-1308526"></a>

## FKConvexElem::SetConvexMeshObject

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 118 · prototype

```
void FKConvexElem::SetConvexMeshObject(Chaos::FConvexPtr && InChaosConvex,EConvexDataUpdateMethod ConvexDataUpdateMethod=EConvexDataUpdateMethod::AlwaysUpdateConvexData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344157)

<a id="sym-1308527"></a>

## FKConvexElem::ResetChaosConvexMesh

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 120 · prototype

```
void FKConvexElem::ResetChaosConvexMesh()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344158)

<a id="sym-1308528"></a>

## FKConvexElem::ComputeChaosConvexIndices

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 122 · prototype

```
void FKConvexElem::ComputeChaosConvexIndices(bool bForceCompute=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344159)

<a id="sym-1308529"></a>

## FKConvexElem::GetChaosConvexIndices

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 124 · prototype

```
TArray<int32> FKConvexElem::GetChaosConvexIndices() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344160)

<a id="sym-1308530"></a>

## FKConvexElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 127 · function

```
FTransform FKConvexElem::GetTransform() const
```

AST · строки 127–130

```
129 Возвращает Transform
```

<a id="sym-1308531"></a>

## FKConvexElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 136 · function

```
void FKConvexElem::SetTransform(const FTransform & InTransform)
```

AST · строки 136–140

```
138 Вызывает ensure(InTransform.IsValid())
139 Записывает в Transform значение InTransform
```

<a id="sym-1308532"></a>

## FKConvexElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 144 · prototype

```
void FKConvexElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344153)

<a id="sym-1308533"></a>

## FKConvexElem::GetClosestPointAndNormal

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 154 · prototype

```
float FKConvexElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BodyToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344186)

Комментарий исходника

```
Finds the closest point on the shape given a world position. Input and output are given in world space
@param	WorldPosition			The point we are trying to get close to
@param	BodyToWorldTM			The transform to convert BodySetup into world space
@param	ClosestWorldPosition	The closest point on the shape in world space
@param	Normal					The normal of the feature associated with ClosestWorldPosition.
@return							The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside the shape.
```

<a id="sym-1308534"></a>

## FKConvexElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 162 · prototype

```
float FKConvexElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BodyToWorldTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344187)

Комментарий исходника

```
Finds the shortest distance between the element and a world position. Input and output are given in world space
@param	WorldPosition	The point we are trying to get close to
@param	BodyToWorldTM	The transform to convert BodySetup into world space
@return					The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside one of the shapes.
```

<a id="sym-1308535"></a>

## FKConvexElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/ConvexElem.h, строка 168 · prototype

```
void FKConvexElem::CloneElem(const FKConvexElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344152)

Комментарий исходника

```
Helper function to safely copy instances of this shape
```

<a id="sym-1308536"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment

Source/Runtime/Engine/Classes/PhysicsEngine/EnvironmentalCollisions.h, строка 10 · prototype

```
void FEnvironmentalCollisions::AppendCollisionDataFromEnvironment(const USceneComponent * SceneComponent,FClothCollisionData & CollisionData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344602)

<a id="sym-1308537"></a>

## FExternalSpatialAccelerationPayload::FExternalSpatialAccelerationPayload

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 29 · prototype

```
FExternalSpatialAccelerationPayload::FExternalSpatialAccelerationPayload()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344945)

<a id="sym-1308538"></a>

## FExternalSpatialAccelerationPayload::Initialize

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 31 · prototype

```
void FExternalSpatialAccelerationPayload::Initialize(TObjectKey<UPrimitiveComponent> InComponent,int32 InBoneId)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344946)

<a id="sym-1308539"></a>

## FExternalSpatialAccelerationPayload::Initialize

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 32 · prototype

```
void FExternalSpatialAccelerationPayload::Initialize(TObjectKey<UPrimitiveComponent> InComponent,int32 InBoneId,const Chaos::FUniqueIdx & UniqueIdx)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344947)

<a id="sym-1308540"></a>

## FExternalSpatialAccelerationPayload::GetExternalGeometryParticle_ExternalThread

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 34 · prototype

```
Chaos::FGeometryParticle * FExternalSpatialAccelerationPayload::GetExternalGeometryParticle_ExternalThread() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344948)

<a id="sym-1308541"></a>

## FExternalSpatialAccelerationPayload::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 35 · prototype

```
bool FExternalSpatialAccelerationPayload::operator ==(const FExternalSpatialAccelerationPayload & Other) const
```

[Разбор связанной реализации](symbols-1309.md#sym-1308550)

<a id="sym-1308542"></a>

## FExternalSpatialAccelerationPayload::operator !=

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 36 · prototype

```
bool FExternalSpatialAccelerationPayload::operator !=(const FExternalSpatialAccelerationPayload & Other) const
```

[Разбор связанной реализации](symbols-1309.md#sym-1308551)

<a id="sym-1308543"></a>

## FExternalSpatialAccelerationPayload::UniqueIdx

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 37 · prototype

```
Chaos::FUniqueIdx FExternalSpatialAccelerationPayload::UniqueIdx() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344949)

<a id="sym-1308544"></a>

## FExternalSpatialAccelerationPayload::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 38 · prototype

```
void FExternalSpatialAccelerationPayload::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344950)

<a id="sym-1308545"></a>

## FExternalSpatialAccelerationPayload::PrePreQueryFilter

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 40 · function

```
bool FExternalSpatialAccelerationPayload::PrePreQueryFilter(const void * QueryData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1308546"></a>

## FExternalSpatialAccelerationPayload::PrePreSimFilter

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 42 · function

```
bool FExternalSpatialAccelerationPayload::PrePreSimFilter(const void * SimData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1308547"></a>

## FExternalSpatialAccelerationPayload::PrePreFilter

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 44 · function

```
bool FExternalSpatialAccelerationPayload::PrePreFilter(const FilterDataType &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1308548"></a>

## FExternalSpatialAccelerationPayload::IsValid

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 45 · function

```
bool FExternalSpatialAccelerationPayload::IsValid() const
```

Возвращает результат CachedUniqueIdx.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает CachedUniqueIdx.IsValid()
```

<a id="sym-1308549"></a>

## FExternalSpatialAccelerationPayload::DebugDraw

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 58 · prototype

```
void FExternalSpatialAccelerationPayload::DebugDraw(const bool bExternal,const bool bHit) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344951)

<a id="sym-1308550"></a>

## FExternalSpatialAccelerationPayload::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 64 · function

```
bool FExternalSpatialAccelerationPayload::operator ==(const FExternalSpatialAccelerationPayload & Other) const
```

AST · строки 64–67

```
66 Возвращает (Component == Other.Component) && (BoneId == Other.BoneId)
```

<a id="sym-1308551"></a>

## FExternalSpatialAccelerationPayload::operator !=

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 69 · function

```
bool FExternalSpatialAccelerationPayload::operator !=(const FExternalSpatialAccelerationPayload & Other) const
```

AST · строки 69–72

```
71 Возвращает !(*this == Other)
```

<a id="sym-1308552"></a>

## operator <<

Source/Runtime/Engine/Classes/PhysicsEngine/ExternalSpatialAccelerationPayload.h, строка 74 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FExternalSpatialAccelerationPayload & AccelerationHandle)
```

Границы Ctags · строки 74–78

```
76 Вызывает AccelerationHandle.Serialize(Ar)
77 Возвращает Ar
```

<a id="sym-1308553"></a>

## FKLevelSetElem::FKLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 20 · function

```
GENERATED_USTRUCT_BODY () FKLevelSetElem::FKLevelSetElem()
```

AST · строки 20–22

```
20 Инициализирует — : FKShapeElem(EAggCollisionShape::LevelSet)
22 Пустое тело функции.
```

<a id="sym-1308554"></a>

## FKLevelSetElem::FKLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 24 · function

```
FKLevelSetElem::FKLevelSetElem(const FKLevelSetElem & Other)
```

Передаёт управление CloneElem с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CloneElem(Other)
```

<a id="sym-1308555"></a>

## FKLevelSetElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 29 · function

```
const FKLevelSetElem & FKLevelSetElem::operator =(const FKLevelSetElem & Other)
```

Границы Ctags · строки 29–33

```
31 Вызывает CloneElem(Other)
32 Возвращает *this
```

<a id="sym-1308556"></a>

## FKLevelSetElem::BuildLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 35 · prototype

```
void FKLevelSetElem::BuildLevelSet(const FTransform & GridTransform,const TArray<double> & GridValues,const FIntVector & GridDims,float GridCellSize)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319416)

<a id="sym-1308557"></a>

## FKLevelSetElem::GetLevelSetData

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 37 · prototype

```
void FKLevelSetElem::GetLevelSetData(FTransform & OutGridTransform,TArray<double> & OutGridValues,FIntVector & OutGridDims,float & OutGridCellSize) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319417)

<a id="sym-1308558"></a>

## FKLevelSetElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 39 · function

```
FTransform FKLevelSetElem::GetTransform() const
```

AST · строки 39–42

```
41 Возвращает Transform
```

<a id="sym-1308559"></a>

## FKLevelSetElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 44 · function

```
void FKLevelSetElem::SetTransform(const FTransform & InTransform)
```

AST · строки 44–48

```
46 Вызывает ensure(InTransform.IsValid())
47 Записывает в Transform значение InTransform
```

<a id="sym-1308560"></a>

## FKLevelSetElem::GetCenteredTransform

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 51 · function

```
FTransform FKLevelSetElem::GetCenteredTransform() const
```

AST · строки 51–57

```
53 Возвращает FTransform( Transform.GetRotation(), Transform.GetLocation() + Transform.TransformVector(UntransformedAABB().GetCenter()), Transform.GetScale3D())
```

<a id="sym-1308561"></a>

## FKLevelSetElem::SetCenteredTransform

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 60 · function

```
void FKLevelSetElem::SetCenteredTransform(const FTransform & CenteredTransform)
```

AST · строки 60–67

```
62 Вызывает ensure(CenteredTransform.IsValid())
63 Записывает в Transform значение FTransform( CenteredTransform.GetRotation(), CenteredTransform.GetLocation() - CenteredTransform.TransformVector(UntransformedAABB().GetCenter()), CenteredTransform.GetScale3D())
```

<a id="sym-1308562"></a>

## FKLevelSetElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 69 · prototype

```
void FKLevelSetElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344193)

<a id="sym-1308563"></a>

## FKLevelSetElem::GetInteriorGridCells

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 74 · prototype

```
void FKLevelSetElem::GetInteriorGridCells(TArray<FBox> & CellBoxes,double InteriorThreshold=0.0) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319418)

Комментарий исходника

```
Get geometry of all cells where the level set function is less than or equal to InteriorThreshold
```

<a id="sym-1308564"></a>

## FKLevelSetElem::GetZeroIsosurfaceGridCellFaces

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 77 · prototype

```
void FKLevelSetElem::GetZeroIsosurfaceGridCellFaces(TArray<FVector3f> & Vertices,TArray<FIntVector> & Tris) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319419)

Комментарий исходника

```
Get geometry of all cell faces where level set function changes sign
```

<a id="sym-1308565"></a>

## FKLevelSetElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 80 · prototype

```
void FKLevelSetElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345478)

Комментарий исходника

```
Draw functions
```

<a id="sym-1308566"></a>

## FKLevelSetElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 81 · prototype

```
void FKLevelSetElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345479)

<a id="sym-1308567"></a>

## FKLevelSetElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 82 · prototype

```
void FKLevelSetElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345480)

<a id="sym-1308568"></a>

## FKLevelSetElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 84 · prototype

```
FBox FKLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319413)

<a id="sym-1308569"></a>

## FKLevelSetElem::UntransformedAABB

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 85 · prototype

```
FBox FKLevelSetElem::UntransformedAABB() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319414)

<a id="sym-1308570"></a>

## FKLevelSetElem::GridResolution

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 86 · prototype

```
FIntVector3 FKLevelSetElem::GridResolution() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319415)

<a id="sym-1308571"></a>

## FKLevelSetElem::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 88 · prototype

```
bool FKLevelSetElem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319441)

<a id="sym-1308572"></a>

## FKLevelSetElem::GetLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 90 · function

```
const TSharedPtr<Chaos::FLevelSet,ESPMode::ThreadSafe> FKLevelSetElem::GetLevelSet() const
```

AST · строки 90–93

```
92 Возвращает LevelSet
```

<a id="sym-1308573"></a>

## FKLevelSetElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/LevelSetElem.h, строка 104 · prototype

```
void FKLevelSetElem::CloneElem(const FKLevelSetElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344192)

Комментарий исходника

```
Helper function to safely copy instances of this shape
```

<a id="sym-1308574"></a>

## FKMLLevelSetElem::FKMLLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 20 · function

```
FKMLLevelSetElem::FKMLLevelSetElem()
```

AST · строки 20–22

```
20 Инициализирует — : FKShapeElem(EAggCollisionShape::MLLevelSet)
22 Пустое тело функции.
```

<a id="sym-1308575"></a>

## FKMLLevelSetElem::FKMLLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 24 · function

```
FKMLLevelSetElem::FKMLLevelSetElem(const FKMLLevelSetElem & Other)
```

Передаёт управление CloneElem с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CloneElem(Other)
```

<a id="sym-1308576"></a>

## FKMLLevelSetElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 29 · function

```
const FKMLLevelSetElem & FKMLLevelSetElem::operator =(const FKMLLevelSetElem & Other)
```

Границы Ctags · строки 29–33

```
31 Вызывает CloneElem(Other)
32 Возвращает *this
```

<a id="sym-1308577"></a>

## FKMLLevelSetElem::BuildMLLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 35 · prototype

```
void FKMLLevelSetElem::BuildMLLevelSet(Chaos::FMLLevelSetImportData && MLLevelSetImportData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319427)

<a id="sym-1308578"></a>

## FKMLLevelSetElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 37 · function

```
FTransform FKMLLevelSetElem::GetTransform() const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FTransform()
```

<a id="sym-1308579"></a>

## FKMLLevelSetElem::GetInteriorGridCells

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 44 · prototype

```
void FKMLLevelSetElem::GetInteriorGridCells(TArray<FBox> & CellBoxes,double InteriorThreshold=0.0) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319428)

Комментарий исходника

```
Get geometry of all cells where the level set function is less than or equal to InteriorThreshold
```

<a id="sym-1308580"></a>

## FKMLLevelSetElem::GetZeroIsosurfaceGridCellFaces

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 47 · prototype

```
void FKMLLevelSetElem::GetZeroIsosurfaceGridCellFaces(TArray<FVector3f> & Vertices,TArray<FIntVector> & Tris) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319429)

Комментарий исходника

```
Get geometry of all cell faces where level set function changes sign
```

<a id="sym-1308581"></a>

## FKMLLevelSetElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 50 · prototype

```
void FKMLLevelSetElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345486)

Комментарий исходника

```
Draw functions
```

<a id="sym-1308582"></a>

## FKMLLevelSetElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 51 · prototype

```
void FKMLLevelSetElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345487)

<a id="sym-1308583"></a>

## FKMLLevelSetElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 52 · prototype

```
void FKMLLevelSetElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345488)

<a id="sym-1308584"></a>

## FKMLLevelSetElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 54 · prototype

```
FBox FKMLLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319424)

<a id="sym-1308585"></a>

## FKMLLevelSetElem::UntransformedAABB

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 55 · prototype

```
FBox FKMLLevelSetElem::UntransformedAABB() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319425)

<a id="sym-1308586"></a>

## FKMLLevelSetElem::GridResolution

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 56 · prototype

```
FIntVector3 FKMLLevelSetElem::GridResolution() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319426)

<a id="sym-1308587"></a>

## FKMLLevelSetElem::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 58 · prototype

```
bool FKMLLevelSetElem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319443)

<a id="sym-1308588"></a>

## FKMLLevelSetElem::GetMLLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 60 · function

```
const TSharedPtr<Chaos::FMLLevelSet,ESPMode::ThreadSafe> FKMLLevelSetElem::GetMLLevelSet() const
```

AST · строки 60–63

```
62 Возвращает MLLevelSet
```

<a id="sym-1308589"></a>

## FKMLLevelSetElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/MLLevelSetElem.h, строка 75 · prototype

```
void FKMLLevelSetElem::CloneElem(const FKMLLevelSetElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344195)

Комментарий исходника

```
Helper function to safely copy instances of this shape
```

<a id="sym-1308590"></a>

## FPhysicalAnimationData::FPhysicalAnimationData

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 21 · function

```
FPhysicalAnimationData::FPhysicalAnimationData()
```

AST · строки 21–31

```
22 Инициализирует — : BodyName(NAME_None) , bIsLocalSimulation(true) , OrientationStrength(0.f) , AngularVelocityStrength(0.f) , PositionStrength(0.f) , VelocityStrength(0.f) , MaxLinearForce(0.f) , MaxAngularForce(0.f)
30 Пустое тело функции.
```

<a id="sym-1308591"></a>

## UPhysicalAnimationComponent::SetSkeletalMeshComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 74 · prototype

```
void UPhysicalAnimationComponent::SetSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345635)

Комментарий исходника

```
Sets the skeletal mesh we are driving through physical animation. Will erase any existing physical animation data.
```

<a id="sym-1308592"></a>

## UPhysicalAnimationComponent::ApplyPhysicalAnimationSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 78 · prototype

```
void UPhysicalAnimationComponent::ApplyPhysicalAnimationSettings(FName BodyName,const FPhysicalAnimationData & PhysicalAnimationData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345638)

Комментарий исходника

```
Applies the physical animation settings to the body given.
```

<a id="sym-1308593"></a>

## UPhysicalAnimationComponent::ApplyPhysicalAnimationSettingsBelow

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 82 · prototype

```
void UPhysicalAnimationComponent::ApplyPhysicalAnimationSettingsBelow(FName BodyName,const FPhysicalAnimationData & PhysicalAnimationData,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345639)

Комментарий исходника

```
Applies the physical animation settings to the body given and all bodies below.
```

<a id="sym-1308594"></a>

## UPhysicalAnimationComponent::SetStrengthMultiplyer

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 86 · prototype

```
void UPhysicalAnimationComponent::SetStrengthMultiplyer(float InStrengthMultiplyer)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345655)

Комментарий исходника

```
Updates strength multiplyer and any active motors
```

<a id="sym-1308595"></a>

## UPhysicalAnimationComponent::ApplyPhysicalAnimationProfileBelow

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 100 · prototype

```
void UPhysicalAnimationComponent::ApplyPhysicalAnimationProfileBelow(FName BodyName,FName ProfileName,bool bIncludeSelf=true,bool bClearNotFound=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345641)

Комментарий исходника

```
Applies the physical animation profile to the body given and all bodies below.
 @param  BodyName			The body from which we'd like to start applying the physical animation profile. Finds all bodies below in the skeleton hierarchy. None implies all bodies
 @param  ProfileName		The physical animation profile we'd like to apply. For each body in the physics asset we search for physical animation settings with this name.
 @param  bIncludeSelf		Whether to include the provided body name in the list of bodies we act on (useful to ignore for cases where a root has multiple children)
 @param  bClearNotFound	If true, bodies without the given profile name will have any existing physical animation settings cleared. If false, bodies without the given profile name are left untouched.
```

<a id="sym-1308596"></a>

## UPhysicalAnimationComponent::GetBodyTargetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 106 · prototype

```
FTransform UPhysicalAnimationComponent::GetBodyTargetTransform(FName BodyName) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345643)

Комментарий исходника

```
Returns the target transform for the given body. If physical animation component is not controlling this body, returns its current transform.
```

<a id="sym-1308597"></a>

## UPhysicalAnimationComponent::InitializeComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 108 · prototype

```
void UPhysicalAnimationComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345632)

<a id="sym-1308598"></a>

## UPhysicalAnimationComponent::BeginDestroy

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 109 · prototype

```
void UPhysicalAnimationComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345634)

<a id="sym-1308599"></a>

## UPhysicalAnimationComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 110 · prototype

```
void UPhysicalAnimationComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345650)

<a id="sym-1308600"></a>

## UPhysicalAnimationComponent::DebugDraw

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 113 · prototype

```
void UPhysicalAnimationComponent::DebugDraw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345658)

<a id="sym-1308601"></a>

## UPhysicalAnimationComponent::GetSkeletalMesh

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 116 · function

```
USkeletalMeshComponent * UPhysicalAnimationComponent::GetSkeletalMesh() const
```

AST · строки 116–116

```
116 Возвращает SkeletalMeshComponent
```

<a id="sym-1308602"></a>

## UPhysicalAnimationComponent::UpdatePhysicsEngine

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 134 · prototype

```
void UPhysicalAnimationComponent::UpdatePhysicsEngine()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345652)

<a id="sym-1308603"></a>

## UPhysicalAnimationComponent::UpdatePhysicsEngineImp

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 135 · prototype

```
void UPhysicalAnimationComponent::UpdatePhysicsEngineImp()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345653)

<a id="sym-1308604"></a>

## UPhysicalAnimationComponent::ReleasePhysicsEngine

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 136 · prototype

```
void UPhysicalAnimationComponent::ReleasePhysicsEngine()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345657)

<a id="sym-1308605"></a>

## UPhysicalAnimationComponent::InitComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 137 · prototype

```
void UPhysicalAnimationComponent::InitComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345633)

<a id="sym-1308606"></a>

## UPhysicalAnimationComponent::OnTeleport

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 139 · prototype

```
void UPhysicalAnimationComponent::OnTeleport()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345649)

<a id="sym-1308607"></a>

## UPhysicalAnimationComponent::UpdateTargetActors

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicalAnimationComponent.h, строка 140 · prototype

```
void UPhysicalAnimationComponent::UpdateTargetActors(ETeleportType TeleportType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345647)

<a id="sym-1308608"></a>

## FPhysicsAssetSolverSettings::FPhysicsAssetSolverSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 34 · prototype

```
GENERATED_USTRUCT_BODY () FPhysicsAssetSolverSettings::FPhysicsAssetSolverSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1308609"></a>

## FSolverIterations::FSolverIterations

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 110 · prototype

```
GENERATED_USTRUCT_BODY () FSolverIterations::FSolverIterations()
```

Реализация для этой записи пока не установлена.

<a id="sym-1308610"></a>

## UPhysicsAsset::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 268 · prototype

```
void UPhysicsAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345686)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1308611"></a>

## UPhysicsAsset::PostLoad

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 269 · prototype

```
void UPhysicsAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345684)

<a id="sym-1308612"></a>

## UPhysicsAsset::DeclareConstructClasses

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 271 · prototype

```
void UPhysicsAsset::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345685)

<a id="sym-1308613"></a>

## UPhysicsAsset::GetDesc

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 273 · prototype

```
FString UPhysicsAsset::GetDesc()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345720)

<a id="sym-1308614"></a>

## UPhysicsAsset::GetAssetRegistryTags

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 274 · prototype

```
void UPhysicsAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345722)

<a id="sym-1308615"></a>

## UPhysicsAsset::GetAssetRegistryTags

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 276 · prototype

```
void UPhysicsAsset::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345721)

<a id="sym-1308616"></a>

## UPhysicsAsset::GetResourceSizeEx

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 277 · prototype

```
void UPhysicsAsset::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345735)

<a id="sym-1308617"></a>

## UPhysicsAsset::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 279 · prototype

```
void UPhysicsAsset::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345723)

<a id="sym-1308618"></a>

## UPhysicsAsset::PostEditUndo

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 280 · prototype

```
void UPhysicsAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345709)

<a id="sym-1308619"></a>

## UPhysicsAsset::GetPhysicalAnimationProfileNames

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 282 · function

```
const TArray<FName> & UPhysicsAsset::GetPhysicalAnimationProfileNames() const
```

Границы Ctags · строки 282–285

```
284 Возвращает PhysicalAnimationProfiles
```

<a id="sym-1308620"></a>

## UPhysicsAsset::GetConstraintProfileNames

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 287 · function

```
const TArray<FName> & UPhysicsAsset::GetConstraintProfileNames() const
```

Границы Ctags · строки 287–290

```
289 Возвращает ConstraintProfiles
```

<a id="sym-1308621"></a>

## UPhysicsAsset::PreEditChange

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 292 · prototype

```
void UPhysicsAsset::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345710)

<a id="sym-1308622"></a>

## UPhysicsAsset::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 293 · prototype

```
void UPhysicsAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345712)

<a id="sym-1308623"></a>

## UPhysicsAsset::IsDataValid

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 294 · prototype

```
EDataValidationResult UPhysicsAsset::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345719)

<a id="sym-1308624"></a>

## UPhysicsAsset::FindControllingBodyIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 299 · prototype

```
int32 UPhysicsAsset::FindControllingBodyIndex(const class USkeletalMesh * skelMesh,int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345696)

Комментарий исходника

```
Find the index of the physics bone that is controlling this graphics bone.
```

<a id="sym-1308625"></a>

## UPhysicsAsset::FindParentBodyIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 300 · prototype

```
int32 UPhysicsAsset::FindParentBodyIndex(const class USkeletalMesh * skelMesh,int32 StartBoneIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345697)

<a id="sym-1308626"></a>

## UPhysicsAsset::FindParentBodyIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 301 · prototype

```
int32 UPhysicsAsset::FindParentBodyIndex(const FReferenceSkeleton & RefSkeleton,const int32 StartBoneIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345698)

<a id="sym-1308627"></a>

## UPhysicsAsset::FindConstraintIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 302 · prototype

```
int32 UPhysicsAsset::FindConstraintIndex(FName ConstraintName) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345700)

<a id="sym-1308628"></a>

## UPhysicsAsset::FindConstraintIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 303 · prototype

```
int32 UPhysicsAsset::FindConstraintIndex(FName Bone1Name,FName Bone2Name) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345701)

<a id="sym-1308629"></a>

## UPhysicsAsset::FindConstraintBoneName

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 304 · prototype

```
FName UPhysicsAsset::FindConstraintBoneName(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345702)

<a id="sym-1308630"></a>

## UPhysicsAsset::FindMirroredBone

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 305 · prototype

```
int32 UPhysicsAsset::FindMirroredBone(const class USkeletalMesh * skelMesh,int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345703)

<a id="sym-1308631"></a>

## UPhysicsAsset::GetBodyIndicesBelow

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 308 · prototype

```
void UPhysicsAsset::GetBodyIndicesBelow(TArray<int32> & OutBodyIndices,FName InBoneName,const USkeletalMesh * InSkelMesh,bool bIncludeParent=true) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345704)

Комментарий исходника

```
Utility for getting indices of all bodies below (and including) the one with the supplied name.
```

<a id="sym-1308632"></a>

## UPhysicsAsset::GetBodyIndicesBelow

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 309 · prototype

```
void UPhysicsAsset::GetBodyIndicesBelow(TArray<int32> & OutBodyIndices,const FName InBoneName,const FReferenceSkeleton & RefSkeleton,const bool bIncludeParent=true) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345705)

<a id="sym-1308633"></a>

## UPhysicsAsset::GetNearestBodyIndicesBelow

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 311 · prototype

```
void UPhysicsAsset::GetNearestBodyIndicesBelow(TArray<int32> & OutBodyIndices,FName InBoneName,const USkeletalMesh * InSkelMesh) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345706)

<a id="sym-1308634"></a>

## UPhysicsAsset::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 313 · prototype

```
FBox UPhysicsAsset::CalcAABB(const class USkinnedMeshComponent * MeshComponent,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345694)

<a id="sym-1308635"></a>

## UPhysicsAsset::ClearAllPhysicsMeshes

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 316 · prototype

```
void UPhysicsAsset::ClearAllPhysicsMeshes()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345707)

Комментарий исходника

```
Clears physics meshes from all bodies
```

<a id="sym-1308636"></a>

## UPhysicsAsset::CanCalculateValidAABB

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 323 · prototype

```
bool UPhysicsAsset::CanCalculateValidAABB(const class USkinnedMeshComponent * MeshComponent,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345695)

Комментарий исходника

```
Check if the Bounds can be calculate for the specified MeshComponent.
return true if the skeleton match with the physic asset and the bounds can be calculated, otherwise it will return false.
```

<a id="sym-1308637"></a>

## UPhysicsAsset::InvalidateAllPhysicsMeshes

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 326 · prototype

```
void UPhysicsAsset::InvalidateAllPhysicsMeshes()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345708)

Комментарий исходника

```
Invalidates physics meshes from all bodies. Data will be rebuilt completely.
```

<a id="sym-1308638"></a>

## UPhysicsAsset::GetCollisionMesh

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 330 · prototype

```
void UPhysicsAsset::GetCollisionMesh(int32 ViewIndex,FMeshElementCollector & Collector,const FReferenceSkeleton & RefSkeleton,const TArray<FTransform> & SpaceBases,const FTransform & LocalToWorld,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345501)

Комментарий исходника

```
@todo document
```

<a id="sym-1308639"></a>

## UPhysicsAsset::DrawConstraints

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 333 · prototype

```
void UPhysicsAsset::DrawConstraints(int32 ViewIndex,FMeshElementCollector & Collector,const FReferenceSkeleton & RefSkeleton,const TArray<FTransform> & SpaceBases,const FTransform & LocalToWorld,float Scale) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345503)

Комментарий исходника

```
@todo document
```

<a id="sym-1308640"></a>

## UPhysicsAsset::GetUsedMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 335 · prototype

```
void UPhysicsAsset::GetUsedMaterials(TArray<UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345502)

<a id="sym-1308641"></a>

## UPhysicsAsset::DisableCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 338 · prototype

```
void UPhysicsAsset::DisableCollision(int32 BodyIndexA,int32 BodyIndexB)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345688)

Комментарий исходника

```
Disable collsion between the bodies specified by index
```

<a id="sym-1308642"></a>

## UPhysicsAsset::EnableCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 341 · prototype

```
void UPhysicsAsset::EnableCollision(int32 BodyIndexA,int32 BodyIndexB)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345687)

Комментарий исходника

```
Enable collsion between the bodies specified by index
```

<a id="sym-1308643"></a>

## UPhysicsAsset::IsCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 344 · prototype

```
bool UPhysicsAsset::IsCollisionEnabled(int32 BodyIndexA,int32 BodyIndexB) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345689)

Комментарий исходника

```
Check whether the two bodies specified are enabled for collision
```

<a id="sym-1308644"></a>

## UPhysicsAsset::SetPrimitiveCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 347 · prototype

```
void UPhysicsAsset::SetPrimitiveCollision(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex,ECollisionEnabled::Type CollisionEnabled)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345690)

Комментарий исходника

```
Get the per-primitive collision filtering mode for a body
```

<a id="sym-1308645"></a>

## UPhysicsAsset::GetPrimitiveCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 350 · prototype

```
ECollisionEnabled::Type UPhysicsAsset::GetPrimitiveCollision(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345691)

Комментарий исходника

```
Get the per-primitive collision filtering mode for a body
```

<a id="sym-1308646"></a>

## UPhysicsAsset::SetPrimitiveContributeToMass

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 353 · prototype

```
void UPhysicsAsset::SetPrimitiveContributeToMass(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex,bool bContributesToMass)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345692)

Комментарий исходника

```
Set whether or not a primitive volume contributes to the mass of the object
```

<a id="sym-1308647"></a>

## UPhysicsAsset::GetPrimitiveContributeToMass

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 356 · prototype

```
bool UPhysicsAsset::GetPrimitiveContributeToMass(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345693)

Комментарий исходника

```
Get whether or not a primitive volume contributes to the mass of the object
```

<a id="sym-1308648"></a>

## UPhysicsAsset::UpdateBoundsBodiesArray

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 359 · prototype

```
void UPhysicsAsset::UpdateBoundsBodiesArray()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345682)

Комментарий исходника

```
Update the BoundsBodies array and cache the indices of bodies marked with bConsiderForBounds to BoundsBodies array.
```

<a id="sym-1308649"></a>

## UPhysicsAsset::UpdateBodySetupIndexMap

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 362 · prototype

```
void UPhysicsAsset::UpdateBodySetupIndexMap()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345683)

Комментарий исходника

```
Update the BodySetup Array Index Map.
```

<a id="sym-1308650"></a>

## UPhysicsAsset::FindBodyIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 366 · prototype

```
int32 UPhysicsAsset::FindBodyIndex(FName BodyName) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345699)

Комментарий исходника

```
@todo document
```

<a id="sym-1308651"></a>

## UPhysicsAsset::BodyFindConstraints

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 373 · prototype

```
void UPhysicsAsset::BodyFindConstraints(int32 BodyIndex,TArray<int32> & Constraints)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345724)

Комментарий исходника

```
Find all the constraints that are connected to a particular body.

@param	BodyIndex		The index of the body to find the constraints for
@param	Constraints		Returns the found constraints
```

<a id="sym-1308652"></a>

## UPhysicsAsset::RefreshPhysicsAssetChange

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 377 · prototype

```
void UPhysicsAsset::RefreshPhysicsAssetChange() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345725)

Комментарий исходника

```
Update skeletal meshes when physics asset changes
```

<a id="sym-1308653"></a>

## UPhysicsAsset::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 381 · prototype

```
UPhysicsAsset::DECLARE_MULTICAST_DELEGATE_OneParam(FRefreshPhysicsAssetChangeDelegate,const UPhysicsAsset *)
```

Явное объявление · строки 381–381

```
Объявляет многоадресный делегат. Аргументы объявления — (FRefreshPhysicsAssetChangeDelegate,const UPhysicsAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1308654"></a>

## UPhysicsAsset::SetPreviewMesh

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 384 · prototype

```
void UPhysicsAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345734)

Комментарий исходника

```
IPreviewMeshProviderInterface interface
```

<a id="sym-1308655"></a>

## UPhysicsAsset::GetPreviewMesh

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 385 · prototype

```
USkeletalMesh * UPhysicsAsset::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345726)

<a id="sym-1308656"></a>

## UPhysicsAsset::GetConstraintByName

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 393 · prototype

```
FConstraintInstanceAccessor UPhysicsAsset::GetConstraintByName(FName ConstraintName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345729)

Комментарий исходника

```
Gets a constraint by its joint name
@param ConstraintName name of the constraint
@return ConstraintInstance accessor to the constraint data
```

<a id="sym-1308657"></a>

## UPhysicsAsset::GetConstraintByBoneNames

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 401 · prototype

```
FConstraintInstanceAccessor UPhysicsAsset::GetConstraintByBoneNames(FName Bone1Name,FName Bone2Name)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345730)

Комментарий исходника

```
Gets a constraint by its joint name
@param Bone1Name name of the first bone in the joint
@param Bone2Name name of the second bone in the joint
@return ConstraintInstance accessor to the constraint data
```

<a id="sym-1308658"></a>

## UPhysicsAsset::GetConstraints

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 408 · prototype

```
void UPhysicsAsset::GetConstraints(bool bIncludesTerminated,TArray<FConstraintInstanceAccessor> & OutConstraints)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345731)

Комментарий исходника

```
Gets all constraints
@param IncludesTerminated whether or not to return terminated constraints
@param OutConstraints returned list of constraints matching the parameters
```

<a id="sym-1308659"></a>

## UPhysicsAsset::GetConstraintInstanceAccessorByIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 410 · prototype

```
FConstraintInstanceAccessor UPhysicsAsset::GetConstraintInstanceAccessorByIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345727)

<a id="sym-1308660"></a>

## UPhysicsAsset::GetConstraintInstanceByIndex

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 411 · prototype

```
FConstraintInstance * UPhysicsAsset::GetConstraintInstanceByIndex(uint32 Index)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345733)

<a id="sym-1308661"></a>

## UPhysicsAsset::AddAssetUserData

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 428 · prototype

```
void UPhysicsAsset::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345736)

<a id="sym-1308662"></a>

## UPhysicsAsset::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 429 · prototype

```
void UPhysicsAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345739)

<a id="sym-1308663"></a>

## UPhysicsAsset::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 430 · prototype

```
UAssetUserData * UPhysicsAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345737)

<a id="sym-1308664"></a>

## UPhysicsAsset::GetAssetUserDataArray

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsAsset.h, строка 431 · prototype

```
const TArray<UAssetUserData * > * UPhysicsAsset::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345741)

<a id="sym-1308665"></a>

## IPhysicsBodyInstanceOwnerResolver::ResolvePhysicsBodyInstanceOwner

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 34 · prototype

```
IPhysicsBodyInstanceOwner * IPhysicsBodyInstanceOwnerResolver::ResolvePhysicsBodyInstanceOwner(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308666"></a>

## IPhysicsBodyInstanceOwner::~IPhysicsBodyInstanceOwner

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 41 · prototype

```
IPhysicsBodyInstanceOwner::~IPhysicsBodyInstanceOwner()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308667"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromHitResult

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 47 · prototype

```
const IPhysicsBodyInstanceOwner * IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromHitResult(const FHitResult & HiResult,bool bPreferComponent=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345742)

Комментарий исходника

```
Returns the IPhysicsBodyInstanceOwner based on a given hit result. 
@param HiResult Hit result
@param bPreferComponent Whether to prioritize the hit result component (if valid) when resolving the IPhysicsBodyInstanceOwner.
```

<a id="sym-1308668"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromOverlapResult

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 53 · prototype

```
const IPhysicsBodyInstanceOwner * IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromOverlapResult(const FOverlapResult & OverlapResult,bool bPreferComponent=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345743)

Комментарий исходника

```
Returns the IPhysicsBodyInstanceOwner based on a given overlap result.
@param OverlapResult Overlap result
@param bPreferComponent Whether to prioritize the overlap result component (if valid) when resolving the IPhysicsBodyInstanceOwner.
```

<a id="sym-1308669"></a>

## IPhysicsBodyInstanceOwner::IsStaticPhysics

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 56 · prototype

```
bool IPhysicsBodyInstanceOwner::IsStaticPhysics() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308670"></a>

## IPhysicsBodyInstanceOwner::IsMultiBodyOverlap

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 63 · prototype

```
bool IPhysicsBodyInstanceOwner::IsMultiBodyOverlap() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308671"></a>

## IPhysicsBodyInstanceOwner::GetSourceObject

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 66 · prototype

```
UObject * IPhysicsBodyInstanceOwner::GetSourceObject() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308672"></a>

## IPhysicsBodyInstanceOwner::GetSourceObjectOwner

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 69 · prototype

```
UObject * IPhysicsBodyInstanceOwner::GetSourceObjectOwner() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308673"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 72 · prototype

```
FTransform IPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308674"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 77 · prototype

```
FTransform IPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform(FName InSocketName) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308675"></a>

## IPhysicsBodyInstanceOwner::GetCollisionObjectType

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 80 · prototype

```
ECollisionChannel IPhysicsBodyInstanceOwner::GetCollisionObjectType() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308676"></a>

## IPhysicsBodyInstanceOwner::GetCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 83 · prototype

```
ECollisionEnabled::Type IPhysicsBodyInstanceOwner::GetCollisionEnabled() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308677"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsBodySetup

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 86 · prototype

```
UBodySetup * IPhysicsBodyInstanceOwner::GetPhysicsBodySetup() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308678"></a>

## IPhysicsBodyInstanceOwner::GetCollisionResponseToChannel

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 89 · prototype

```
ECollisionResponse IPhysicsBodyInstanceOwner::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308679"></a>

## IPhysicsBodyInstanceOwner::GetWalkableSlopeOverride

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 92 · prototype

```
const struct FWalkableSlopeOverride & IPhysicsBodyInstanceOwner::GetWalkableSlopeOverride() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308680"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsObjectById

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 95 · prototype

```
Chaos::FPhysicsObject * IPhysicsBodyInstanceOwner::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308681"></a>

## IPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 98 · prototype

```
bool IPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308682"></a>

## IPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 101 · prototype

```
bool IPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308683"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 104 · prototype

```
FVector IPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308684"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 107 · prototype

```
UObject * IPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308685"></a>

## IPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 110 · prototype

```
bool IPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308686"></a>

## IPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 113 · prototype

```
bool IPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner(FName InSocketName) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308687"></a>

## IPhysicsBodyInstanceOwner::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 116 · prototype

```
TArray<Chaos::FPhysicsObject * > IPhysicsBodyInstanceOwner::GetAllPhysicsObjects() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308688"></a>

## IPhysicsBodyInstanceOwner::GetBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 127 · prototype

```
FBodyInstance * IPhysicsBodyInstanceOwner::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308689"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 130 · prototype

```
UPhysicalMaterial * IPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308690"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsMaterialBase

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 133 · prototype

```
UMaterialInterface * IPhysicsBodyInstanceOwner::GetPhysicsMaterialBase() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308691"></a>

## IPhysicsBodyInstanceOwner::GetNumMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 136 · prototype

```
int32 IPhysicsBodyInstanceOwner::GetNumMaterials() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308692"></a>

## IPhysicsBodyInstanceOwner::GetMaterial

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 139 · prototype

```
UMaterialInterface * IPhysicsBodyInstanceOwner::GetMaterial(int32 Index) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1308693"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsBodyInstandeOwnerFromHitResult

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 144 · function

```
IPhysicsBodyInstanceOwner * IPhysicsBodyInstanceOwner::GetPhysicsBodyInstandeOwnerFromHitResult(const FHitResult & Result)
```

AST · строки 144–147

```
146 Возвращает const_cast<IPhysicsBodyInstanceOwner*>(GetPhysicsBodyInstanceOwnerFromHitResult(Result))
```

<a id="sym-1308694"></a>

## IPhysicsBodyInstanceOwner::GetPhysicsBodyInstandeOwnerFromOverlapResult

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 150 · function

```
IPhysicsBodyInstanceOwner * IPhysicsBodyInstanceOwner::GetPhysicsBodyInstandeOwnerFromOverlapResult(const FOverlapResult & OverlapResult)
```

AST · строки 150–153

```
152 Возвращает const_cast<IPhysicsBodyInstanceOwner*>(GetPhysicsBodyInstanceOwnerFromOverlapResult(OverlapResult))
```

<a id="sym-1308695"></a>

## IPhysicsBodyInstanceOwner::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsBodyInstanceOwnerInterface.h, строка 155 · function

```
void IPhysicsBodyInstanceOwner::GetComplexPhysicalMaterials(TArray<UPhysicalMaterial * > & OutPhysMaterials,TArray<FPhysicalMaterialMaskParams> * OutPhysMaterialMasks) const
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1308696"></a>

## UPhysicsCollisionHandler::GetWorld

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsCollisionHandler.h, строка 38 · function

```
UWorld * UPhysicsCollisionHandler::GetWorld() const
```

AST · строки 38–41

```
40 Возвращает !HasAnyFlags(RF_ClassDefaultObject) ? CastChecked<UWorld>(GetOuter()) : nullptr
```

<a id="sym-1308697"></a>

## UPhysicsCollisionHandler::HandlePhysicsCollisions_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsCollisionHandler.h, строка 44 · prototype

```
void UPhysicsCollisionHandler::HandlePhysicsCollisions_AssumesLocked(TArray<FCollisionNotifyInfo> & PendingCollisionNotifies)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345746)

Комментарий исходника

```
Gives game-specific ability to handle and filter all physics collisions in one place. This is a good place to play sounds and spawn effects, as it does not require special object-specific code.
```

<a id="sym-1308698"></a>

## UPhysicsCollisionHandler::DefaultHandleCollision_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsCollisionHandler.h, строка 47 · prototype

```
void UPhysicsCollisionHandler::DefaultHandleCollision_AssumesLocked(const FRigidBodyCollisionInfo & MyInfo,const FRigidBodyCollisionInfo & OtherInfo,const FCollisionImpactData & RigidCollisionData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345745)

Комментарий исходника

```
Handle a single
```

<a id="sym-1308699"></a>

## UPhysicsCollisionHandler::InitCollisionHandler

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsCollisionHandler.h, строка 50 · function

```
void UPhysicsCollisionHandler::InitCollisionHandler()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1308700"></a>

## APhysicsConstraintActor::PostLoad

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintActor.h, строка 32 · prototype

```
void APhysicsConstraintActor::PostLoad()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345749)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1308701"></a>

## APhysicsConstraintActor::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintActor.h, строка 34 · prototype

```
void APhysicsConstraintActor::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345750)

<a id="sym-1308702"></a>

## APhysicsConstraintActor::GetConstraintComp

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintActor.h, строка 40 · function

```
class:UPhysicsConstraintComponent * APhysicsConstraintActor::GetConstraintComp() const
```

AST · строки 40–40

```
40 Возвращает ConstraintComp
```

<a id="sym-1308703"></a>

## UPhysicsConstraintComponent::BeginDestroy

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 76 · prototype

```
void UPhysicsConstraintComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345777)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1308704"></a>

## UPhysicsConstraintComponent::PostLoad

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 77 · prototype

```
void UPhysicsConstraintComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345778)

<a id="sym-1308705"></a>

## UPhysicsConstraintComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 79 · prototype

```
void UPhysicsConstraintComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345779)

<a id="sym-1308706"></a>

## UPhysicsConstraintComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 80 · prototype

```
void UPhysicsConstraintComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345780)

<a id="sym-1308707"></a>

## UPhysicsConstraintComponent::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 83 · prototype

```
void UPhysicsConstraintComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345795)

<a id="sym-1308708"></a>

## UPhysicsConstraintComponent::CheckForErrors

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 89 · prototype

```
void UPhysicsConstraintComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345782)

<a id="sym-1308709"></a>

## UPhysicsConstraintComponent::OnRegister

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 90 · prototype

```
void UPhysicsConstraintComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345774)

<a id="sym-1308710"></a>

## UPhysicsConstraintComponent::EndPlay

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 92 · prototype

```
void UPhysicsConstraintComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345775)

<a id="sym-1308711"></a>

## UPhysicsConstraintComponent::OnUnregister

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 93 · prototype

```
void UPhysicsConstraintComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345776)

<a id="sym-1308712"></a>

## UPhysicsConstraintComponent::InitializeComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 94 · prototype

```
void UPhysicsConstraintComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345773)

<a id="sym-1308713"></a>

## UPhysicsConstraintComponent::PostMigrate

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 98 · prototype

```
void UPhysicsConstraintComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345800)

<a id="sym-1308714"></a>

## UPhysicsConstraintComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 99 · prototype

```
void UPhysicsConstraintComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData=nullptr)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345803)

<a id="sym-1308715"></a>

## UPhysicsConstraintComponent::HasValidPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 100 · prototype

```
bool UPhysicsConstraintComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345805)

<a id="sym-1308716"></a>

## UPhysicsConstraintComponent::GetConstrainedBodyIds

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 101 · prototype

```
void UPhysicsConstraintComponent::GetConstrainedBodyIds(TPair<FRemoteServerId,FRemoteServerId> & OwnerServerIds,TPair<FRemoteObjectId,FRemoteObjectId> & ObjectIds) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345809)

<a id="sym-1308717"></a>

## UPhysicsConstraintComponent::AreConstrainedComponentsInSameActor

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 102 · prototype

```
bool UPhysicsConstraintComponent::AreConstrainedComponentsInSameActor() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345797)

<a id="sym-1308718"></a>

## UPhysicsConstraintComponent::AddReInitDelegatesToComponents

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 103 · prototype

```
void UPhysicsConstraintComponent::AddReInitDelegatesToComponents()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345802)

<a id="sym-1308719"></a>

## UPhysicsConstraintComponent::InitComponentConstraintWithoutUpdatingFrames

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 104 · prototype

```
void UPhysicsConstraintComponent::InitComponentConstraintWithoutUpdatingFrames()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345765)

<a id="sym-1308720"></a>

## UPhysicsConstraintComponent::CheckAndUpdateConstraintPT

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 105 · prototype

```
void UPhysicsConstraintComponent::CheckAndUpdateConstraintPT()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345798)

<a id="sym-1308721"></a>

## UPhysicsConstraintComponent::GetIsBrokenLocal

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 106 · function

```
bool UPhysicsConstraintComponent::GetIsBrokenLocal() const
```

AST · строки 106–106

```
106 Возвращает bIsBrokenLocal
```

<a id="sym-1308722"></a>

## UPhysicsConstraintComponent::ReInitConstraintAndApplyPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 110 · prototype

```
void UPhysicsConstraintComponent::ReInitConstraintAndApplyPhysicsState(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345810)

<a id="sym-1308723"></a>

## UPhysicsConstraintComponent::ReInitConstraintAndApplyPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 112 · prototype

```
void UPhysicsConstraintComponent::ReInitConstraintAndApplyPhysicsState(FPhysScene * PhysScene,float DeltaTime)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345801)

<a id="sym-1308724"></a>

## UPhysicsConstraintComponent::PostEditComponentMove

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 116 · prototype

```
void UPhysicsConstraintComponent::PostEditComponentMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345781)

<a id="sym-1308725"></a>

## UPhysicsConstraintComponent::GetBodyTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 121 · prototype

```
FTransform UPhysicsConstraintComponent::GetBodyTransform(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345758)

Комментарий исходника

```
Get the body frame. Works without constraint being created
```

<a id="sym-1308726"></a>

## UPhysicsConstraintComponent::GetBodyBox

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 124 · prototype

```
FBox UPhysicsConstraintComponent::GetBodyBox(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345759)

Комментарий исходника

```
Get body bounding box. Works without constraint being created
```

<a id="sym-1308727"></a>

## UPhysicsConstraintComponent::InitComponentConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 127 · prototype

```
void UPhysicsConstraintComponent::InitComponentConstraint()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345764)

Комментарий исходника

```
Initialize the frames and creates constraint
```

<a id="sym-1308728"></a>

## UPhysicsConstraintComponent::TermComponentConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 130 · prototype

```
void UPhysicsConstraintComponent::TermComponentConstraint()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345766)

Комментарий исходника

```
Break the constraint
```

<a id="sym-1308729"></a>

## UPhysicsConstraintComponent::SetConstrainedComponents

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 134 · prototype

```
void UPhysicsConstraintComponent::SetConstrainedComponents(UPrimitiveComponent * Component1,FName BoneName1,UPrimitiveComponent * Component2,FName BoneName2)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345771)

Комментарий исходника

```
Directly specify component to connect. Will update frames based on current position.
```

<a id="sym-1308730"></a>

## UPhysicsConstraintComponent::GetConstrainedComponents

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 138 · prototype

```
void UPhysicsConstraintComponent::GetConstrainedComponents(UPrimitiveComponent * & OutComponent1,FName & OutBoneName1,UPrimitiveComponent * & OutComponent2,FName & OutBoneName2)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345770)

Комментарий исходника

```
Get connected components and potential related attachement bones
```

<a id="sym-1308731"></a>

## UPhysicsConstraintComponent::BreakConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 142 · prototype

```
void UPhysicsConstraintComponent::BreakConstraint()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345772)

Комментарий исходника

```
Break this constraint
```

<a id="sym-1308732"></a>

## UPhysicsConstraintComponent::SetLinearPositionDrive

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 151 · prototype

```
void UPhysicsConstraintComponent::SetLinearPositionDrive(bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345811)

Комментарий исходника

```
Enables/Disables linear position drive 

@param bEnableDriveX	Indicates whether the drive for the X-Axis should be enabled
@param bEnableDriveY	Indicates whether the drive for the Y-Axis should be enabled
@param bEnableDriveZ	Indicates whether the drive for the Z-Axis should be enabled
```

<a id="sym-1308733"></a>

## UPhysicsConstraintComponent::SetLinearVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 160 · prototype

```
void UPhysicsConstraintComponent::SetLinearVelocityDrive(bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345812)

Комментарий исходника

```
Enables/Disables linear position drive 

@param bEnableDriveX	Indicates whether the drive for the X-Axis should be enabled
@param bEnableDriveY	Indicates whether the drive for the Y-Axis should be enabled
@param bEnableDriveZ	Indicates whether the drive for the Z-Axis should be enabled
```

<a id="sym-1308734"></a>

## UPhysicsConstraintComponent::SetAngularOrientationDrive

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 168 · function

```
void UPhysicsConstraintComponent::SetAngularOrientationDrive(bool bEnableSwingDrive,bool bEnableTwistDrive)
```

Передаёт управление SetOrientationDriveTwistAndSwing с аргументами bEnableTwistDrive, bEnableSwingDrive. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает SetOrientationDriveTwistAndSwing(bEnableTwistDrive, bEnableSwingDrive)
```

<a id="sym-1308735"></a>

## UPhysicsConstraintComponent::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 178 · prototype

```
void UPhysicsConstraintComponent::SetOrientationDriveTwistAndSwing(bool bEnableTwistDrive,bool bEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345813)

Комментарий исходника

```
Enables/Disables angular orientation drive. Only relevant if the AngularDriveMode is set to Twist and Swing

@param bEnableSwingDrive	Indicates whether the drive for the swing axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param bEnableTwistDrive	Indicates whether the drive for the twist axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308736"></a>

## UPhysicsConstraintComponent::SetOrientationDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 185 · prototype

```
void UPhysicsConstraintComponent::SetOrientationDriveSLERP(bool bEnableSLERP)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345814)

Комментарий исходника

```
Enables/Disables the angular orientation slerp drive. Only relevant if the AngularDriveMode is set to SLERP

@param bEnableSLERP     	Indicates whether the SLERP drive should be enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308737"></a>

## UPhysicsConstraintComponent::SetAngularVelocityDrive

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 188 · function

```
void UPhysicsConstraintComponent::SetAngularVelocityDrive(bool bEnableSwingDrive,bool bEnableTwistDrive)
```

Передаёт управление SetAngularVelocityDriveTwistAndSwing с аргументами bEnableTwistDrive, bEnableSwingDrive. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает SetAngularVelocityDriveTwistAndSwing(bEnableTwistDrive, bEnableSwingDrive)
```

<a id="sym-1308738"></a>

## UPhysicsConstraintComponent::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 199 · prototype

```
void UPhysicsConstraintComponent::SetAngularVelocityDriveTwistAndSwing(bool bEnableTwistDrive,bool bEnableSwingDrive)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345817)

Комментарий исходника

```
Enables/Disables angular velocity twist and swing drive. Only relevant if the AngularDriveMode is set to Twist and Swing

@param bEnableSwingDrive	Indicates whether the drive for the swing axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
@param bEnableTwistDrive	Indicates whether the drive for the twist axis should be enabled. Only relevant if the AngularDriveMode is set to Twist and Swing
```

<a id="sym-1308739"></a>

## UPhysicsConstraintComponent::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 206 · prototype

```
void UPhysicsConstraintComponent::SetAngularVelocityDriveSLERP(bool bEnableSLERP)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345818)

Комментарий исходника

```
Enables/Disables the angular velocity slerp drive. Only relevant if the AngularDriveMode is set to SLERP

@param bEnableSLERP     	Indicates whether the SLERP drive should be enabled. Only relevant if the AngularDriveMode is set to SLERP
```

<a id="sym-1308740"></a>

## UPhysicsConstraintComponent::SetAngularDriveMode

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 213 · prototype

```
void UPhysicsConstraintComponent::SetAngularDriveMode(EAngularDriveMode::Type DriveMode)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345815)

Комментарий исходника

```
Switches the angular drive mode between SLERP and Twist And Swing

@param DriveMode	The angular drive mode to use. SLERP uses shortest spherical path, but will not work if any angular constraints are locked. Twist and Swing decomposes the path into the different angular degrees of freedom but may experience gimbal lock
```

<a id="sym-1308741"></a>

## UPhysicsConstraintComponent::SetAngularDriveAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 217 · prototype

```
void UPhysicsConstraintComponent::SetAngularDriveAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345816)

Комментарий исходника

```
Toggles the angular drive acceleration mode. When enabled, the acceleration of the angular drive is not affected by the inertia of the constrained objects around the drive axis.
```

<a id="sym-1308742"></a>

## UPhysicsConstraintComponent::SetLinearPositionTarget

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 223 · prototype

```
void UPhysicsConstraintComponent::SetLinearPositionTarget(const FVector & InPosTarget)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345819)

Комментарий исходника

```
Sets the target position for the linear drive. 
@param InPosTarget		Target position
```

<a id="sym-1308743"></a>

## UPhysicsConstraintComponent::SetLinearVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 229 · prototype

```
void UPhysicsConstraintComponent::SetLinearVelocityTarget(const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345820)

Комментарий исходника

```
Sets the target velocity for the linear drive. 
@param InVelTarget		Target velocity
```

<a id="sym-1308744"></a>

## UPhysicsConstraintComponent::SetLinearDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 237 · prototype

```
void UPhysicsConstraintComponent::SetLinearDriveParams(float PositionStrength,float VelocityStrength,float InForceLimit)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345821)

Комментарий исходника

```
Sets the drive params for the linear drive. 
@param PositionStrength		Positional strength for the drive (stiffness)
@param VelocityStrength 	Velocity strength of the drive (damping)
@param InForceLimit	Max force applied by the drive
```

<a id="sym-1308745"></a>

## UPhysicsConstraintComponent::SetLinearDriveAccelerationMode

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 241 · prototype

```
void UPhysicsConstraintComponent::SetLinearDriveAccelerationMode(bool bAccelerationMode)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345822)

Комментарий исходника

```
Toggles the linear drive acceleration mode. When enabled, the acceleration of the angular drive is not affected by the inertia of the constrained objects along the drive axis.
```

<a id="sym-1308746"></a>

## UPhysicsConstraintComponent::SetAngularOrientationTarget

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 247 · prototype

```
void UPhysicsConstraintComponent::SetAngularOrientationTarget(const FRotator & InPosTarget)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345823)

Комментарий исходника

```
Sets the target orientation for the angular drive. 
@param InPosTarget		Target orientation
```

<a id="sym-1308747"></a>

## UPhysicsConstraintComponent::SetAngularVelocityTarget

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 254 · prototype

```
void UPhysicsConstraintComponent::SetAngularVelocityTarget(const FVector & InVelTarget)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345824)

Комментарий исходника

```
Sets the target velocity for the angular drive. 
@param InVelTarget		Target velocity
```

<a id="sym-1308748"></a>

## UPhysicsConstraintComponent::SetAngularDriveParams

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 262 · prototype

```
void UPhysicsConstraintComponent::SetAngularDriveParams(float PositionStrength,float VelocityStrength,float InForceLimit)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345825)

Комментарий исходника

```
Sets the drive params for the angular drive. 
@param PositionStrength		Positional strength for the drive (stiffness)
@param VelocityStrength 	Velocity strength of the drive (damping)
@param InForceLimit	Max force applied by the drive
```

<a id="sym-1308749"></a>

## UPhysicsConstraintComponent::SetLinearXLimit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 270 · prototype

```
void UPhysicsConstraintComponent::SetLinearXLimit(ELinearConstraintMotion ConstraintType,float LimitSize)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345826)

Комментарий исходника

```
Sets the LinearX Motion Type
@param ConstraintType	New Constraint Type
@param LimitSize		Size of limit
```

<a id="sym-1308750"></a>

## UPhysicsConstraintComponent::SetLinearYLimit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 277 · prototype

```
void UPhysicsConstraintComponent::SetLinearYLimit(ELinearConstraintMotion ConstraintType,float LimitSize)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345827)

Комментарий исходника

```
Sets the LinearY Motion Type
@param ConstraintType	New Constraint Type
@param LimitSize		Size of limit
```

<a id="sym-1308751"></a>

## UPhysicsConstraintComponent::SetLinearZLimit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 284 · prototype

```
void UPhysicsConstraintComponent::SetLinearZLimit(ELinearConstraintMotion ConstraintType,float LimitSize)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345828)

Комментарий исходника

```
Sets the LinearZ Motion Type
@param ConstraintType	New Constraint Type
@param LimitSize		Size of limit
```

<a id="sym-1308752"></a>

## UPhysicsConstraintComponent::SetAngularSwing1Limit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 291 · prototype

```
void UPhysicsConstraintComponent::SetAngularSwing1Limit(EAngularConstraintMotion MotionType,float Swing1LimitAngle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345829)

Комментарий исходника

```
Sets the Angular Swing1 Motion Type
@param ConstraintType	New Constraint Type
@param Swing1LimitAngle	Size of limit in degrees
```

<a id="sym-1308753"></a>

## UPhysicsConstraintComponent::SetAngularSwing2Limit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 298 · prototype

```
void UPhysicsConstraintComponent::SetAngularSwing2Limit(EAngularConstraintMotion MotionType,float Swing2LimitAngle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345830)

Комментарий исходника

```
Sets the Angular Swing2 Motion Type
@param ConstraintType	New Constraint Type
@param Swing2LimitAngle	Size of limit in degrees
```

<a id="sym-1308754"></a>

## UPhysicsConstraintComponent::SetAngularTwistLimit

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 305 · prototype

```
void UPhysicsConstraintComponent::SetAngularTwistLimit(EAngularConstraintMotion ConstraintType,float TwistLimitAngle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345831)

Комментарий исходника

```
Sets the Angular Twist Motion Type
@param ConstraintType	New Constraint Type
@param TwistLimitAngle	Size of limit in degrees
```

<a id="sym-1308755"></a>

## UPhysicsConstraintComponent::SetLinearBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 312 · prototype

```
void UPhysicsConstraintComponent::SetLinearBreakable(bool bLinearBreakable,float LinearBreakThreshold)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345832)

Комментарий исходника

```
Sets the Linear Breakable properties
@param bLinearBreakable		Whether it is possible to break the joint with linear force
@param LinearBreakThreshold	Force needed to break the joint
```

<a id="sym-1308756"></a>

## UPhysicsConstraintComponent::SetLinearPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 319 · prototype

```
void UPhysicsConstraintComponent::SetLinearPlasticity(bool bLinearPlasticity,float LinearPlasticityThreshold,EConstraintPlasticityType PlasticityType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345833)

Комментарий исходника

```
Sets the Linear Plasticity properties
@param bLinearPlasticity		    Whether it is possible to reset the target angle from the Linear displacement
@param LinearPlasticityThreshold	Percent deformation needed to reset the rest length of the joint
```

<a id="sym-1308757"></a>

## UPhysicsConstraintComponent::SetAngularBreakable

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 326 · prototype

```
void UPhysicsConstraintComponent::SetAngularBreakable(bool bAngularBreakable,float AngularBreakThreshold)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345834)

Комментарий исходника

```
Sets the Angular Breakable properties
@param bAngularBreakable		Whether it is possible to break the joint with angular force
@param AngularBreakThreshold	Torque needed to break the joint
```

<a id="sym-1308758"></a>

## UPhysicsConstraintComponent::SetAngularPlasticity

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 333 · prototype

```
void UPhysicsConstraintComponent::SetAngularPlasticity(bool bAngularPlasticity,float AngularPlasticityThreshold)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345835)

Комментарий исходника

```
Sets the Angular Plasticity properties
@param bAngularPlasticity		Whether it is possible to reset the target angle from the angular displacement
@param AngularPlasticityThreshold	Degrees needed to reset the rest state of the joint
```

<a id="sym-1308759"></a>

## UPhysicsConstraintComponent::SetContactTransferScale

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 339 · prototype

```
void UPhysicsConstraintComponent::SetContactTransferScale(float ContactTransferScale)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345836)

Комментарий исходника

```
Sets the contact transfer scale properties
@param ContactTransferScale		   Set the contact transfer scale for the parent of the joint
```

<a id="sym-1308760"></a>

## UPhysicsConstraintComponent::GetCurrentTwist

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 343 · prototype

```
float UPhysicsConstraintComponent::GetCurrentTwist() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345837)

Комментарий исходника

```
Gets the current Angular Twist of the constraint
```

<a id="sym-1308761"></a>

## UPhysicsConstraintComponent::GetCurrentSwing1

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 347 · prototype

```
float UPhysicsConstraintComponent::GetCurrentSwing1() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345838)

Комментарий исходника

```
Gets the current Swing1 of the constraint
```

<a id="sym-1308762"></a>

## UPhysicsConstraintComponent::GetCurrentSwing2

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 351 · prototype

```
float UPhysicsConstraintComponent::GetCurrentSwing2() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345839)

Комментарий исходника

```
Gets the current Swing2 of the constraint
```

<a id="sym-1308763"></a>

## UPhysicsConstraintComponent::UpdateConstraintFrames

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 358 · prototype

```
void UPhysicsConstraintComponent::UpdateConstraintFrames()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345783)

Комментарий исходника

```
Update the reference frames held inside the constraint that indicate the joint location in the reference frame 
of the two connected bodies. You should call this whenever the constraint or either Component moves, or if you change
the connected Components. This function does nothing though once the joint has been initialized.
```

<a id="sym-1308764"></a>

## UPhysicsConstraintComponent::SetConstraintReferenceFrame

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 362 · prototype

```
void UPhysicsConstraintComponent::SetConstraintReferenceFrame(EConstraintFrame::Type Frame,const FTransform & RefFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345784)

Комментарий исходника

```
Pass in reference frame in. If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308765"></a>

## UPhysicsConstraintComponent::SetConstraintReferencePosition

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 366 · prototype

```
void UPhysicsConstraintComponent::SetConstraintReferencePosition(EConstraintFrame::Type Frame,const FVector & RefPosition)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345785)

Комментарий исходника

```
Pass in reference position in (maintains reference orientation). If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308766"></a>

## UPhysicsConstraintComponent::SetConstraintReferenceOrientation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 370 · prototype

```
void UPhysicsConstraintComponent::SetConstraintReferenceOrientation(EConstraintFrame::Type Frame,const FVector & PriAxis,const FVector & SecAxis)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345786)

Комментарий исходника

```
Pass in reference orientation in (maintains reference position). If the constraint is currently active, this will set its active local pose. Otherwise the change will take affect in InitConstraint.
```

<a id="sym-1308767"></a>

## UPhysicsConstraintComponent::SetDisableCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 374 · prototype

```
void UPhysicsConstraintComponent::SetDisableCollision(bool bDisableCollision)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345789)

Комментарий исходника

```
If true, the collision between the two rigid bodies of the constraint will be disabled.
```

<a id="sym-1308768"></a>

## UPhysicsConstraintComponent::SetProjectionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 378 · prototype

```
void UPhysicsConstraintComponent::SetProjectionEnabled(bool bProjectionEnabled)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345791)

Комментарий исходника

```
If true, joint projection is enabled. Projection is a semi-physics post-solve correction for fixing small errors, and a teleport for fixing larger errors. See SetProjectionParams
```

<a id="sym-1308769"></a>

## UPhysicsConstraintComponent::IsProjectionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 382 · prototype

```
bool UPhysicsConstraintComponent::IsProjectionEnabled() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345790)

Комментарий исходника

```
Is projection enabled. See SetProjectionEnabled
```

<a id="sym-1308770"></a>

## UPhysicsConstraintComponent::SetProjectionParams

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 395 · prototype

```
void UPhysicsConstraintComponent::SetProjectionParams(float ProjectionLinearAlpha,float ProjectionAngularAlpha,float ProjectionLinearTolerance,float ProjectionAngularTolerance)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345792)

Комментарий исходника

```
Set the projection settings for use when projection is enabled. See SetProjectionEnabled.
For ragdolls you usually require that ProjectionLinearAlpha and ProjectionAngularAlpha be zero. They are most useful for cosmetic chains etc. ProjectionLinearTolerance and ProjectionAngularTolerance
are emergency error recovery settings and should only rarely affect the simulation. If the simulation is significantly affected by the Tolerance settings, it likely indicates a setup stability issue.

@param ProjectionLinearAlpha Controls the semi-physical correction of linear error remaining after the joint solve. Will add energy into the system. Best for joint chains connected to a kinematic.
@param ProjectionAngularAlpha Controls the semi-physical correction of angular error remaining after the joint solve. Will add energy into the system. Best for joint chains connected to a kinematic.
@param ProjectionLinearTolerance Linear errors above this will be corrected with a non-physical teleport.
@param ProjectionAngularTolerance Angular errors above this will be corrected with a non-physical teleport.
```

<a id="sym-1308771"></a>

## UPhysicsConstraintComponent::GetConstraintForce

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 399 · prototype

```
void UPhysicsConstraintComponent::GetConstraintForce(FVector & OutLinearForce,FVector & OutAngularForce)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345787)

Комментарий исходника

```
Retrieve the constraint force most recently applied to maintain this constraint. Returns 0 forces if the constraint is not initialized or broken.
```

<a id="sym-1308772"></a>

## UPhysicsConstraintComponent::IsBroken

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 403 · prototype

```
bool UPhysicsConstraintComponent::IsBroken()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345788)

Комментарий исходника

```
Retrieve the status of constraint being broken.
```

<a id="sym-1308773"></a>

## UPhysicsConstraintComponent::GetConstraint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 407 · prototype

```
FConstraintInstanceAccessor UPhysicsConstraintComponent::GetConstraint()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345793)

Комментарий исходника

```
Gets the constraint object
```

<a id="sym-1308774"></a>

## UPhysicsConstraintComponent::UpdateSpriteTexture

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 410 · prototype

```
void UPhysicsConstraintComponent::UpdateSpriteTexture()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345794)

<a id="sym-1308775"></a>

## UPhysicsConstraintComponent::GetBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 418 · prototype

```
FBodyInstance * UPhysicsConstraintComponent::GetBodyInstance(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345760)

Комментарий исходника

```
Get the body instance that we want to constrain to
```

<a id="sym-1308776"></a>

## UPhysicsConstraintComponent::GetPhysicsObject

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 421 · prototype

```
Chaos::FPhysicsObject * UPhysicsConstraintComponent::GetPhysicsObject(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345761)

Комментарий исходника

```
Get the physics object that we want to constrain to.
```

<a id="sym-1308777"></a>

## UPhysicsConstraintComponent::GetBodyTransformInternal

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 424 · prototype

```
FTransform UPhysicsConstraintComponent::GetBodyTransformInternal(EConstraintFrame::Type Frame,FName InBoneName) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345756)

Комментарий исходника

```
Internal util to get body transform from actor/component name/bone name information
```

<a id="sym-1308778"></a>

## UPhysicsConstraintComponent::GetBodyBoxInternal

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 426 · prototype

```
FBox UPhysicsConstraintComponent::GetBodyBoxInternal(EConstraintFrame::Type Frame,FName InBoneName) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345757)

Комментарий исходника

```
Internal util to get body box from actor/component name/bone name information
```

<a id="sym-1308779"></a>

## UPhysicsConstraintComponent::GetComponentInternal

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 428 · prototype

```
UPrimitiveComponent * UPhysicsConstraintComponent::GetComponentInternal(EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345754)

Комментарий исходника

```
Internal util to get component from actor/component name
```

<a id="sym-1308780"></a>

## UPhysicsConstraintComponent::OnConstraintBrokenHandler

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 431 · prototype

```
void UPhysicsConstraintComponent::OnConstraintBrokenHandler(FConstraintInstance * BrokenConstraint)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345767)

Комментарий исходника

```
Routes the FConstraint callback to the dynamic delegate
```

<a id="sym-1308781"></a>

## UPhysicsConstraintComponent::OnPlasticDeformationHandler

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 434 · prototype

```
void UPhysicsConstraintComponent::OnPlasticDeformationHandler(FConstraintInstance * Constraint)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345768)

Комментарий исходника

```
Routes the FConstraint callback to the dynamic delegate
```

<a id="sym-1308782"></a>

## UPhysicsConstraintComponent::GetConstraintScale

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 437 · prototype

```
float UPhysicsConstraintComponent::GetConstraintScale() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345769)

Комментарий исходника

```
Returns the scale of the constraint as it will be passed into the ConstraintInstance
```

<a id="sym-1308783"></a>

## UPhysicsConstraintComponent::OnConstraintBrokenWrapper

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 444 · prototype

```
void UPhysicsConstraintComponent::OnConstraintBrokenWrapper(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345762)

Комментарий исходника

```
Wrapper that calls our constraint broken delegate
```

<a id="sym-1308784"></a>

## UPhysicsConstraintComponent::OnPlasticDeformationWrapper

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 447 · prototype

```
void UPhysicsConstraintComponent::OnPlasticDeformationWrapper(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345763)

Комментарий исходника

```
Wrapper that calls our constraint plasticity delegate
```

<a id="sym-1308785"></a>

## UPhysicsConstraintComponent::CanReInitConstraintAndApplyPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 449 · prototype

```
bool UPhysicsConstraintComponent::CanReInitConstraintAndApplyPhysicsState() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345799)

<a id="sym-1308786"></a>

## UPhysicsConstraintComponent::MigratePhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 451 · prototype

```
void UPhysicsConstraintComponent::MigratePhysicsState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345796)

<a id="sym-1308787"></a>

## UPhysicsConstraintComponent::CanSendMigratedPhysicsState

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 453 · prototype

```
bool UPhysicsConstraintComponent::CanSendMigratedPhysicsState(const struct FUObjectMigrationContext * MigrationContext,EObjectMigrationSendType ObjMigrationSendType) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345804)

<a id="sym-1308788"></a>

## UPhysicsConstraintComponent::CheckAndUnbindPhysicsStateDelegates

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 455 · prototype

```
void UPhysicsConstraintComponent::CheckAndUnbindPhysicsStateDelegates(bool bCheckIfBound=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345806)

<a id="sym-1308789"></a>

## UPhysicsConstraintComponent::UnBindPreTickDelegate

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintComponent.h, строка 457 · prototype

```
void UPhysicsConstraintComponent::UnBindPreTickDelegate()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345808)

<a id="sym-1308790"></a>

## UPhysicsConstraintTemplate::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 44 · prototype

```
void UPhysicsConstraintTemplate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345841)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1308791"></a>

## UPhysicsConstraintTemplate::ContainsConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 48 · function

```
bool UPhysicsConstraintTemplate::ContainsConstraintProfile(FName ProfileName) const
```

AST · строки 48–52

```
50 Объявляет — const FPhysicsConstraintProfileHandle* FoundHandle = ProfileHandles.FindByPredicate([ProfileName](const FPhysicsConstraintProfileHandle& ProfileHandle) { return ProfileHandle.ProfileName == ProfileName; });
51 Возвращает FoundHandle != nullptr
```

<a id="sym-1308792"></a>

## UPhysicsConstraintTemplate::ContainsConstraintProfile::__anona24a425c0102

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 50 · function

```
UPhysicsConstraintTemplate::ContainsConstraintProfile::__anona24a425c0102(const FPhysicsConstraintProfileHandle& ProfileHandle)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [ProfileName]
50 Возвращает ProfileHandle.ProfileName == ProfileName
```

<a id="sym-1308793"></a>

## UPhysicsConstraintTemplate::AddConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 55 · function

```
void UPhysicsConstraintTemplate::AddConstraintProfile(FName ProfileName)
```

AST · строки 55–60

```
57 Объявляет — FPhysicsConstraintProfileHandle& NewHandle = ProfileHandles.AddDefaulted_GetRef();
58 Записывает в NewHandle.ProfileName значение ProfileName
59 Записывает в NewHandle.ProfileProperties значение DefaultInstance.ProfileInstance
```

<a id="sym-1308794"></a>

## UPhysicsConstraintTemplate::RemoveConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 62 · function

```
void UPhysicsConstraintTemplate::RemoveConstraintProfile(FName ProfileName)
```

AST · строки 62–71

```
64 Цикл — for(int32 HandleIdx = ProfileHandles.Num() - 1; HandleIdx >= 0; --HandleIdx)
66   Если (ProfileHandles[HandleIdx].ProfileName == ProfileName)
68     Вызывает ProfileHandles.RemoveAtSwap(HandleIdx)
```

<a id="sym-1308795"></a>

## UPhysicsConstraintTemplate::ApplyConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 75 · function

```
void UPhysicsConstraintTemplate::ApplyConstraintProfile(FName ProfileName,FConstraintInstance & CI,bool bDefaultIfNotFound) const
```

AST · строки 75–100

```
77 Объявляет — bool bFound = false;
78 Если (ProfileName == NAME_None)
80   Вызывает CI.CopyProfilePropertiesFrom(DefaultProfile)
81   Записывает в bFound значение true
83 Иначе
85   Перебор — for(const FPhysicsConstraintProfileHandle& Handle : ProfileHandles)
87     Если (Handle.ProfileName == ProfileName)
89       Вызывает CI.CopyProfilePropertiesFrom(Handle.ProfileProperties)
90       Записывает в bFound значение true
91       Выходит из ближайшего цикла или switch — break;
96 Если (!bFound && bDefaultIfNotFound)
98   Вызывает CI.CopyProfilePropertiesFrom(DefaultProfile)
```

<a id="sym-1308796"></a>

## UPhysicsConstraintTemplate::GetConstraintProfilePropertiesOrDefault

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 106 · function

```
const FConstraintProfileProperties & UPhysicsConstraintTemplate::GetConstraintProfilePropertiesOrDefault(FName ProfileName) const
```

Границы Ctags · строки 106–119

```
108 Если (ProfileName != NAME_None)
110   Перебор — for (const FPhysicsConstraintProfileHandle& Handle : ProfileHandles)
112     Если (Handle.ProfileName == ProfileName)
114       Возвращает Handle.ProfileProperties
118 Возвращает DefaultProfile
```

<a id="sym-1308797"></a>

## UPhysicsConstraintTemplate::SetDefaultProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 123 · function

```
void UPhysicsConstraintTemplate::SetDefaultProfile(FConstraintInstance & CI)
```

Выполняет присваивание DefaultProfile из CI.ProfileInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в DefaultProfile значение CI.ProfileInstance
```

<a id="sym-1308798"></a>

## UPhysicsConstraintTemplate::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 129 · prototype

```
void UPhysicsConstraintTemplate::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345842)

<a id="sym-1308799"></a>

## UPhysicsConstraintTemplate::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 130 · prototype

```
void UPhysicsConstraintTemplate::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345843)

<a id="sym-1308800"></a>

## UPhysicsConstraintTemplate::UpdateProfileInstance

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 133 · prototype

```
void UPhysicsConstraintTemplate::UpdateProfileInstance()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345844)

Комментарий исходника

```
Update the profile instance if anything changes
```

<a id="sym-1308801"></a>

## UPhysicsConstraintTemplate::GetCurrentConstraintProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 135 · prototype

```
FName UPhysicsConstraintTemplate::GetCurrentConstraintProfileName() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345848)

<a id="sym-1308802"></a>

## UPhysicsConstraintTemplate::UpdateConstraintProfiles

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 136 · prototype

```
void UPhysicsConstraintTemplate::UpdateConstraintProfiles(const TArray<FName> & Profiles)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345845)

<a id="sym-1308803"></a>

## UPhysicsConstraintTemplate::DuplicateConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 137 · prototype

```
void UPhysicsConstraintTemplate::DuplicateConstraintProfile(FName DuplicateFromName,FName DuplicateToName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345847)

<a id="sym-1308804"></a>

## UPhysicsConstraintTemplate::RenameConstraintProfile

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 138 · prototype

```
void UPhysicsConstraintTemplate::RenameConstraintProfile(FName CurrentName,FName NewName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345846)

<a id="sym-1308805"></a>

## UPhysicsConstraintTemplate::CopySetupPropsToInstance

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsConstraintTemplate.h, строка 144 · prototype

```
void UPhysicsConstraintTemplate::CopySetupPropsToInstance(FConstraintInstance * Instance)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345849)

Комментарий исходника

```
Only needed for old content! Pre VER_UE4_ALL_PROPS_TO_CONSTRAINTINSTANCE
```

<a id="sym-1308806"></a>

## UPhysicsHandleComponent::OnUnregister

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 79 · prototype

```
void UPhysicsHandleComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345866)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1308807"></a>

## UPhysicsHandleComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 80 · prototype

```
void UPhysicsHandleComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345881)

<a id="sym-1308808"></a>

## UPhysicsHandleComponent::GrabComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 88 · prototype

```
void UPhysicsHandleComponent::GrabComponent(class UPrimitiveComponent * Component,FName InBoneName,FVector GrabLocation,bool bConstrainRotation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345867)

Комментарий исходника

```
Grab the specified component
```

<a id="sym-1308809"></a>

## UPhysicsHandleComponent::GrabComponentAtLocation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 92 · prototype

```
void UPhysicsHandleComponent::GrabComponentAtLocation(class UPrimitiveComponent * Component,FName InBoneName,FVector GrabLocation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345869)

Комментарий исходника

```
Grab the specified component at a given location. Does NOT constraint rotation which means the handle will pivot about GrabLocation.
```

<a id="sym-1308810"></a>

## UPhysicsHandleComponent::GrabComponentAtLocationWithRotation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 96 · prototype

```
void UPhysicsHandleComponent::GrabComponentAtLocationWithRotation(class UPrimitiveComponent * Component,FName InBoneName,FVector Location,FRotator Rotation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345870)

Комментарий исходника

```
Grab the specified component at a given location and rotation. Constrains rotation.
```

<a id="sym-1308811"></a>

## UPhysicsHandleComponent::ReleaseComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 100 · prototype

```
void UPhysicsHandleComponent::ReleaseComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345874)

Комментарий исходника

```
Release the currently held component
```

<a id="sym-1308812"></a>

## UPhysicsHandleComponent::GetGrabbedComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 104 · prototype

```
class:UPrimitiveComponent * UPhysicsHandleComponent::GetGrabbedComponent() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345875)

Комментарий исходника

```
Returns the currently grabbed component, or null if nothing is grabbed.
```

<a id="sym-1308813"></a>

## UPhysicsHandleComponent::SetTargetLocation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 108 · prototype

```
void UPhysicsHandleComponent::SetTargetLocation(FVector NewLocation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345876)

Комментарий исходника

```
Set the target location
```

<a id="sym-1308814"></a>

## UPhysicsHandleComponent::SetTargetRotation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 112 · prototype

```
void UPhysicsHandleComponent::SetTargetRotation(FRotator NewRotation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345877)

Комментарий исходника

```
Set the target rotation
```

<a id="sym-1308815"></a>

## UPhysicsHandleComponent::SetTargetLocationAndRotation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 116 · prototype

```
void UPhysicsHandleComponent::SetTargetLocationAndRotation(FVector NewLocation,FRotator NewRotation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345878)

Комментарий исходника

```
Set target location and rotation
```

<a id="sym-1308816"></a>

## UPhysicsHandleComponent::GetTargetLocationAndRotation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 120 · prototype

```
void UPhysicsHandleComponent::GetTargetLocationAndRotation(FVector & TargetLocation,FRotator & TargetRotation) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345882)

Комментарий исходника

```
Get the current location and rotation
```

<a id="sym-1308817"></a>

## UPhysicsHandleComponent::SetLinearDamping

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 124 · prototype

```
void UPhysicsHandleComponent::SetLinearDamping(float NewLinearDamping)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345883)

Комментарий исходника

```
Set linear damping
```

<a id="sym-1308818"></a>

## UPhysicsHandleComponent::SetLinearStiffness

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 128 · prototype

```
void UPhysicsHandleComponent::SetLinearStiffness(float NewLinearStiffness)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345884)

Комментарий исходника

```
Set linear stiffness
```

<a id="sym-1308819"></a>

## UPhysicsHandleComponent::SetAngularDamping

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 132 · prototype

```
void UPhysicsHandleComponent::SetAngularDamping(float NewAngularDamping)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345885)

Комментарий исходника

```
Set angular damping
```

<a id="sym-1308820"></a>

## UPhysicsHandleComponent::SetAngularStiffness

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 136 · prototype

```
void UPhysicsHandleComponent::SetAngularStiffness(float NewAngularStiffness)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345886)

Комментарий исходника

```
Set angular stiffness
```

<a id="sym-1308821"></a>

## UPhysicsHandleComponent::SetInterpolationSpeed

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 140 · prototype

```
void UPhysicsHandleComponent::SetInterpolationSpeed(float NewInterpolationSpeed)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345887)

Комментарий исходника

```
Set interpolation speed
```

<a id="sym-1308822"></a>

## UPhysicsHandleComponent::UpdateHandleTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 144 · prototype

```
void UPhysicsHandleComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345879)

Комментарий исходника

```
Move the kinematic handle to the specified
```

<a id="sym-1308823"></a>

## UPhysicsHandleComponent::UpdateDriveSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 147 · prototype

```
void UPhysicsHandleComponent::UpdateDriveSettings()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345872)

Комментарий исходника

```
Update the underlying constraint drive settings from the params in this component
```

<a id="sym-1308824"></a>

## UPhysicsHandleComponent::GrabComponentImp

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsHandleComponent.h, строка 149 · prototype

```
void UPhysicsHandleComponent::GrabComponentImp(class UPrimitiveComponent * Component,FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345871)

<a id="sym-1308825"></a>

## PhysicsLogUtil::MakeComponentNetIDString

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsLogUtil.h, строка 13 · prototype

```
FString PhysicsLogUtil::MakeComponentNetIDString(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345891)

<a id="sym-1308826"></a>

## PhysicsLogUtil::MakeComponentNameString

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsLogUtil.h, строка 14 · prototype

```
FString PhysicsLogUtil::MakeComponentNameString(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345894)

<a id="sym-1308827"></a>

## PhysicsLogUtil::MakeActorNameString

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsLogUtil.h, строка 15 · prototype

```
FString PhysicsLogUtil::MakeActorNameString(const UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345893)

<a id="sym-1308828"></a>

## PhysicsLogUtil::MakeActorNameString

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsLogUtil.h, строка 16 · prototype

```
FString PhysicsLogUtil::MakeActorNameString(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345892)

<a id="sym-1308829"></a>

## UPhysicsObjectBlueprintLibrary::GetClosestPhysicsObjectFromWorldLocation

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectBlueprintLibrary.h, строка 17 · prototype

```
FClosestPhysicsObjectResult UPhysicsObjectBlueprintLibrary::GetClosestPhysicsObjectFromWorldLocation(UPrimitiveComponent * Component,const FVector & WorldLocation)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345895)

<a id="sym-1308830"></a>

## UPhysicsObjectBlueprintLibrary::ExtractClosestPhysicsObjectResults

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectBlueprintLibrary.h, строка 20 · prototype

```
bool UPhysicsObjectBlueprintLibrary::ExtractClosestPhysicsObjectResults(const FClosestPhysicsObjectResult & Result,FName & OutName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345897)

<a id="sym-1308831"></a>

## UPhysicsObjectBlueprintLibrary::GetPhysicsObjectWorldTransform

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectBlueprintLibrary.h, строка 23 · prototype

```
FTransform UPhysicsObjectBlueprintLibrary::GetPhysicsObjectWorldTransform(UPrimitiveComponent * Component,FName BoneName)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345898)

<a id="sym-1308832"></a>

## UPhysicsObjectBlueprintLibrary::ApplyRadialImpulse

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectBlueprintLibrary.h, строка 40 · prototype

```
void UPhysicsObjectBlueprintLibrary::ApplyRadialImpulse(UPrimitiveComponent * Component,FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bApplyStrain,float Strain,bool bVelChange=false,float MinValue=0.f,float MaxValue=1.f)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345899)

Комментарий исходника

```
Apply a physics radial impulse with an optional strain on a specific component
Effect is applied within a sphere. When using linear falloff the effect will be minimum at the outer edge of the sphere and maximum at its center
@param Component		Primitive component to apply the impulse / strain on
@param Origin			Positition of the origin of the radial effect in world space
@param Radius			Radius of the radial effect ( beyond the radius, impulse will not be applied )
@param Strength		Strength of the impulse to apply ( Unit : (Kg * m / s) or ( m /s ) if bVelChange is true
@param FallOff		Type of falloff to use ( constant, linear )
@param bApplyStrain	Whether or not to apply strain on top of the impulse ( for destructible objects )
@param Strain			If bApplyStrain is true, Strain to apply to the physics particles ( for destructible objects )
@param bVelChange		If true, impulse Strength parameter is interpretation as a change of velocity
@param MinValue		When using linear falloff, this define the falloff value at the outer edge of the sphere
@param MaxValue		When using linear falloff, this define the falloff value at the center of the sphere
```

<a id="sym-1308833"></a>

## FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 18 · function

```
FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface(FChaosScene * Scene,InterfaceType && InInterface)
```

AST · строки 18–22

```
19 Инициализирует — : Lock(Scene, LockType) , Interface(InInterface)
21 Пустое тело функции.
```

<a id="sym-1308834"></a>

## FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 24 · prototype

```
FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface(FLockedPhysicsObjectExternalInterface & Other)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1308835"></a>

## FLockedPhysicsObjectExternalInterface::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 25 · prototype

```
FLockedPhysicsObjectExternalInterface & FLockedPhysicsObjectExternalInterface::operator =(FLockedPhysicsObjectExternalInterface & Other)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1308836"></a>

## FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 27 · prototype

```
FLockedPhysicsObjectExternalInterface::FLockedPhysicsObjectExternalInterface(FLockedPhysicsObjectExternalInterface && Other)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1308837"></a>

## FLockedPhysicsObjectExternalInterface::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 28 · prototype

```
FLockedPhysicsObjectExternalInterface & FLockedPhysicsObjectExternalInterface::operator =(FLockedPhysicsObjectExternalInterface && Other)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1308838"></a>

## FLockedPhysicsObjectExternalInterface::GetInterface

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 30 · function

```
InterfaceType & FLockedPhysicsObjectExternalInterface::GetInterface()
```

Границы Ctags · строки 30–30

```
30 Возвращает Interface
```

<a id="sym-1308839"></a>

## FLockedPhysicsObjectExternalInterface::operator ->

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 31 · function

```
InterfaceType * FLockedPhysicsObjectExternalInterface::operator ->()
```

Применяет унарный оператор & к Interface и возвращает результат.

AST · строки 31–31

```
31 Возвращает &Interface
```

<a id="sym-1308840"></a>

## FLockedPhysicsObjectExternalInterface::Release

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 34 · function

```
void FLockedPhysicsObjectExternalInterface::Release()
```

Передаёт управление Lock.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Lock.Release()
```

<a id="sym-1308841"></a>

## FPhysicsObjectExternalInterface::LockRead

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 50 · prototype

```
FLockedReadPhysicsObjectExternalInterface FPhysicsObjectExternalInterface::LockRead(FChaosScene * Scene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345900)

<a id="sym-1308842"></a>

## FPhysicsObjectExternalInterface::LockRead

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 51 · prototype

```
FLockedReadPhysicsObjectExternalInterface FPhysicsObjectExternalInterface::LockRead(Chaos::FConstPhysicsObjectHandle InObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345901)

<a id="sym-1308843"></a>

## FPhysicsObjectExternalInterface::LockRead

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 52 · prototype

```
FLockedReadPhysicsObjectExternalInterface FPhysicsObjectExternalInterface::LockRead(TArrayView<const Chaos::FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345902)

<a id="sym-1308844"></a>

## FPhysicsObjectExternalInterface::LockWrite

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 53 · prototype

```
FLockedWritePhysicsObjectExternalInterface FPhysicsObjectExternalInterface::LockWrite(FChaosScene * Scene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345903)

<a id="sym-1308845"></a>

## FPhysicsObjectExternalInterface::LockWrite

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 54 · prototype

```
FLockedWritePhysicsObjectExternalInterface FPhysicsObjectExternalInterface::LockWrite(TArrayView<const Chaos::FPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345904)

<a id="sym-1308846"></a>

## FPhysicsObjectExternalInterface::GetRead_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 56 · prototype

```
Chaos::FReadPhysicsObjectInterface_External FPhysicsObjectExternalInterface::GetRead_AssumesLocked()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345905)

<a id="sym-1308847"></a>

## FPhysicsObjectExternalInterface::GetWrite_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 57 · prototype

```
Chaos::FWritePhysicsObjectInterface_External FPhysicsObjectExternalInterface::GetWrite_AssumesLocked()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345906)

<a id="sym-1308848"></a>

## FPhysicsObjectExternalInterface::GetComponentFromPhysicsObject

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsObjectExternalInterface.h, строка 59 · prototype

```
UPrimitiveComponent * FPhysicsObjectExternalInterface::GetComponentFromPhysicsObject(UWorld * World,Chaos::FPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345907)

<a id="sym-1308849"></a>

## FPhysicalSurfaceName::FPhysicalSurfaceName

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 37 · function

```
FPhysicalSurfaceName::FPhysicalSurfaceName()
```

AST · строки 37–39

```
38 Инициализирует — : Type(SurfaceType_Max)
39 Пустое тело функции.
```

<a id="sym-1308850"></a>

## FPhysicalSurfaceName::FPhysicalSurfaceName

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 40 · function

```
FPhysicalSurfaceName::FPhysicalSurfaceName(EPhysicalSurface InType,const FName & InName)
```

AST · строки 40–43

```
41 Инициализирует — : Type(InType) , Name(InName)
43 Пустое тело функции.
```

<a id="sym-1308851"></a>

## FChaosPhysicsSettings::FChaosPhysicsSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 55 · prototype

```
FChaosPhysicsSettings::FChaosPhysicsSettings()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346053)

<a id="sym-1308852"></a>

## FChaosPhysicsSettings::OnSettingsUpdated

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 69 · prototype

```
void FChaosPhysicsSettings::OnSettingsUpdated()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346054)

<a id="sym-1308853"></a>

## FPhysicsReplicationResimulationSettings::FPhysicsReplicationResimulationSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 126 · function

```
FPhysicsReplicationResimulationSettings::FPhysicsReplicationResimulationSettings()
```

AST · строки 126–135

```
127 Инициализирует — : bEnableResimulationErrorPositionThreshold(true) , ResimulationErrorPositionThreshold(10.0f) , bEnableResimulationErrorRotationThreshold(true) , ResimulationErrorRotationThreshold(4.0f) , bEnableResimulationErrorLinearVelocityThreshold(false) , ResimulationErrorLinearVelocityThreshold(5.0f) , bEnableResimulationErrorAngularVelocityThreshold(false) , ResimulationErrorAngularVelocityThreshold(2.0f)
135 Пустое тело функции.
```

<a id="sym-1308854"></a>

## FPhysicsReplicationLODSettings::FPhysicsReplicationLODSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 181 · function

```
FPhysicsReplicationLODSettings::FPhysicsReplicationLODSettings()
```

AST · строки 181–188

```
182 Инициализирует — : bEnablePhysicsReplicationLOD(false) , MinimumBaseDistance(200.0f) , BaseDistanceRadiusMultiplier(0.75f) , BaseDistancesForResimulationMode(0.25f) , BaseDistancesForFullPrediction(0.8f) , TimeOverDistance(0.15f)
188 Пустое тело функции.
```

<a id="sym-1308855"></a>

## FPhysicsPredictionSettings::FPhysicsPredictionSettings

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 230 · function

```
FPhysicsPredictionSettings::FPhysicsPredictionSettings()
```

AST · строки 230–236

```
231 Инициализирует — : bEnablePhysicsResimulation_DEPRECATED(false) , ResimulationErrorThreshold_DEPRECATED(10.0f) , bEnablePhysicsPrediction(false) , bEnablePhysicsHistoryCapture(false) , MaxSupportedLatencyPrediction(1000)
236 Пустое тело функции.
```

<a id="sym-1308856"></a>

## UPhysicsSettings::Get

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 419 · function

```
UPhysicsSettings * UPhysicsSettings::Get()
```

AST · строки 419–422

```
421 Возвращает GetMutableDefault<UPhysicsSettings>()
```

<a id="sym-1308857"></a>

## UPhysicsSettings::GetPhysicsHistoryCount

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 425 · function

```
int32 UPhysicsSettings::GetPhysicsHistoryCount() const
```

AST · строки 425–428

```
427 Возвращает FMath::Max<int32>(1, FMath::CeilToInt(0.001f * PhysicsPrediction.MaxSupportedLatencyPrediction / AsyncFixedTimeStepSize))
```

<a id="sym-1308858"></a>

## UPhysicsSettings::PostInitProperties

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 430 · prototype

```
void UPhysicsSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346049)

<a id="sym-1308859"></a>

## UPhysicsSettings::CanEditChange

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 433 · prototype

```
bool UPhysicsSettings::CanEditChange(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346050)

<a id="sym-1308860"></a>

## UPhysicsSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 434 · prototype

```
void UPhysicsSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346051)

<a id="sym-1308861"></a>

## UPhysicsSettings::LoadSurfaceType

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSettings.h, строка 438 · prototype

```
void UPhysicsSettings::LoadSurfaceType()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346052)

Комментарий исходника

```
this changes displayname meta data. That means we won't need it outside of editor
```

<a id="sym-1308862"></a>

## UPhysicsSpringComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 52 · prototype

```
void UPhysicsSpringComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346064)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1308863"></a>

## UPhysicsSpringComponent::GetNormalizedCompressionScalar

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 59 · prototype

```
float UPhysicsSpringComponent::GetNormalizedCompressionScalar() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346058)

Комментарий исходника

```
Returns the spring compression as a normalized scalar along spring direction.
 0 implies spring is at rest
 1 implies fully compressed
```

<a id="sym-1308864"></a>

## UPhysicsSpringComponent::GetSpringRestingPoint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 63 · prototype

```
FVector UPhysicsSpringComponent::GetSpringRestingPoint() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346060)

Комментарий исходника

```
Returns the spring resting point in world space.
```

<a id="sym-1308865"></a>

## UPhysicsSpringComponent::GetSpringCurrentEndPoint

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 67 · prototype

```
FVector UPhysicsSpringComponent::GetSpringCurrentEndPoint() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346059)

Комментарий исходника

```
Returns the spring current end point in world space.
```

<a id="sym-1308866"></a>

## UPhysicsSpringComponent::GetSpringDirection

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 71 · prototype

```
FVector UPhysicsSpringComponent::GetSpringDirection() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346057)

Комментарий исходника

```
Returns the spring direction from start to resting point
```

<a id="sym-1308867"></a>

## UPhysicsSpringComponent::GetSpringCollision

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 76 · prototype

```
UPrimitiveComponent * UPhysicsSpringComponent::GetSpringCollision(const FVector & Start,const FVector & End,float & CollisionTime) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346061)

Комментарий исходника

```
Sweeps along spring direction to see if spring needs to compress. Returned Collision time is independent of spring radius
```

<a id="sym-1308868"></a>

## UPhysicsSpringComponent::ComputeNewSpringCompressionAndForce

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 79 · prototype

```
FVector UPhysicsSpringComponent::ComputeNewSpringCompressionAndForce(const FVector & End,const float DeltaTime,float & NewSpringCompression) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346062)

Комментарий исходника

```
Computes new spring compression and force
```

<a id="sym-1308869"></a>

## UPhysicsSpringComponent::UpdateAttachedPosition

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 82 · prototype

```
void UPhysicsSpringComponent::UpdateAttachedPosition() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346063)

Комментарий исходника

```
We want to automatically set relative position of attached children
```

<a id="sym-1308870"></a>

## UPhysicsSpringComponent::SpringPositionFromLength

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsSpringComponent.h, строка 85 · prototype

```
FVector UPhysicsSpringComponent::SpringPositionFromLength(float Length) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346056)

Комментарий исходника

```
Given a length, returns the point along the spring that is Length units away from the spring start
```

<a id="sym-1308871"></a>

## APhysicsThruster::GetThrusterComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsThruster.h, строка 33 · function

```
class:UPhysicsThrusterComponent * APhysicsThruster::GetThrusterComponent() const
```

AST · строки 33–33

```
33 Возвращает ThrusterComponent
```

<a id="sym-1308872"></a>

## APhysicsThruster::GetArrowComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsThruster.h, строка 36 · function

```
class:UArrowComponent * APhysicsThruster::GetArrowComponent() const
```

AST · строки 36–36

```
36 Возвращает ArrowComponent
```

<a id="sym-1308873"></a>

## UPhysicsThrusterComponent::OnRegister

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsThrusterComponent.h, строка 26 · prototype

```
void UPhysicsThrusterComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346066)

<a id="sym-1308874"></a>

## UPhysicsThrusterComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsEngine/PhysicsThrusterComponent.h, строка 28 · prototype

```
void UPhysicsThrusterComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346067)

<a id="sym-1308875"></a>

## ARadialForceActor::FireImpulse

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 31 · prototype

```
void ARadialForceActor::FireImpulse()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346082)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1308876"></a>

## ARadialForceActor::EnableForce

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 33 · prototype

```
void ARadialForceActor::EnableForce()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346083)

<a id="sym-1308877"></a>

## ARadialForceActor::DisableForce

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 35 · prototype

```
void ARadialForceActor::DisableForce()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346084)

<a id="sym-1308878"></a>

## ARadialForceActor::ToggleForce

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 37 · prototype

```
void ARadialForceActor::ToggleForce()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346085)

<a id="sym-1308879"></a>

## ARadialForceActor::EditorApplyScale

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 43 · prototype

```
void ARadialForceActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346081)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1308880"></a>

## ARadialForceActor::GetForceComponent

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 49 · function

```
class:URadialForceComponent * ARadialForceActor::GetForceComponent() const
```

AST · строки 49–49

```
49 Возвращает ForceComponent
```

<a id="sym-1308881"></a>

## ARadialForceActor::GetSpriteComponent

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceActor.h, строка 52 · function

```
UBillboardComponent * ARadialForceActor::GetSpriteComponent() const
```

AST · строки 52–52

```
52 Возвращает SpriteComponent
```

<a id="sym-1308882"></a>

## URadialForceComponent::FireImpulse

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 50 · prototype

```
void URadialForceComponent::FireImpulse()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346073)

Комментарий исходника

```
Fire a single impulse
```

<a id="sym-1308883"></a>

## URadialForceComponent::AddObjectTypeToAffect

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 54 · prototype

```
void URadialForceComponent::AddObjectTypeToAffect(TEnumAsByte<enum EObjectTypeQuery> ObjectType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346075)

Комментарий исходника

```
Add an object type for this radial force to affect
```

<a id="sym-1308884"></a>

## URadialForceComponent::RemoveObjectTypeToAffect

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 58 · prototype

```
void URadialForceComponent::RemoveObjectTypeToAffect(TEnumAsByte<enum EObjectTypeQuery> ObjectType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346076)

Комментарий исходника

```
Remove an object type that is affected by this radial force
```

<a id="sym-1308885"></a>

## URadialForceComponent::AddCollisionChannelToAffect

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 61 · prototype

```
void URadialForceComponent::AddCollisionChannelToAffect(enum ECollisionChannel CollisionChannel)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346074)

Комментарий исходника

```
Add a collision channel for this radial force to affect
```

<a id="sym-1308886"></a>

## URadialForceComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 73 · prototype

```
void URadialForceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346070)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1308887"></a>

## URadialForceComponent::BeginPlay

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 75 · prototype

```
void URadialForceComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346071)

<a id="sym-1308888"></a>

## URadialForceComponent::PostLoad

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 79 · prototype

```
void URadialForceComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346072)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1308889"></a>

## URadialForceComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 81 · prototype

```
void URadialForceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346077)

<a id="sym-1308890"></a>

## URadialForceComponent::UpdateCollisionObjectQueryParams

Source/Runtime/Engine/Classes/PhysicsEngine/RadialForceComponent.h, строка 86 · prototype

```
void URadialForceComponent::UpdateCollisionObjectQueryParams()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346078)

Комментарий исходника

```
Update CollisionObjectQueryParams from ObjectTypesToAffect
```

<a id="sym-1308891"></a>

## FRigidBodyIndexPair::FRigidBodyIndexPair

Source/Runtime/Engine/Classes/PhysicsEngine/RigidBodyIndexPair.h, строка 16 · function

```
FRigidBodyIndexPair::FRigidBodyIndexPair()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1308892"></a>

## FRigidBodyIndexPair::FRigidBodyIndexPair

Source/Runtime/Engine/Classes/PhysicsEngine/RigidBodyIndexPair.h, строка 25 · function

```
FRigidBodyIndexPair::FRigidBodyIndexPair(int32 Index1,int32 Index2)
```

AST · строки 25–29

```
27 Записывает в Indices[0] значение FMath::Min( Index1, Index2 )
28 Записывает в Indices[1] значение FMath::Max( Index1, Index2 )
```

<a id="sym-1308893"></a>

## FRigidBodyIndexPair::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/RigidBodyIndexPair.h, строка 37 · function

```
bool FRigidBodyIndexPair::operator ==(const FRigidBodyIndexPair & Other) const
```

AST · строки 37–40

```
39 Возвращает (Indices[0] == Other.Indices[0]) && (Indices[1] == Other.Indices[1])
```

<a id="sym-1308894"></a>

## operator <<

Source/Runtime/Engine/Classes/PhysicsEngine/RigidBodyIndexPair.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FRigidBodyIndexPair & Pair)
```

Границы Ctags · строки 49–53

```
51 Операция — Ar << Pair.Indices[0] << Pair.Indices[1]
52 Возвращает Ar
```

<a id="sym-1308895"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/PhysicsEngine/RigidBodyIndexPair.h, строка 64 · function

```
uint32 GetTypeHash(const FRigidBodyIndexPair Pair)
```

AST · строки 64–67

```
66 Возвращает Pair.Indices[0] + (Pair.Indices[1] * 23)
```

<a id="sym-1308896"></a>

## FSafePhysicsObjectHandle::Get

Source/Runtime/Engine/Classes/PhysicsEngine/SafePhysicsObjectHandle.h, строка 14 · function

```
Chaos::FPhysicsObjectHandle FSafePhysicsObjectHandle::Get() const
```

AST · строки 14–22

```
16 Если (IPhysicsComponent* ComponentPtr = Component.Get())
18   Возвращает ComponentPtr->GetPhysicsObjectById(BoneId)
21 Возвращает nullptr
```

<a id="sym-1308897"></a>

## FKShapeElem::FKShapeElem

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 38 · function

```
GENERATED_USTRUCT_BODY () FKShapeElem::FKShapeElem()
```

AST · строки 38–47

```
39 Инициализирует — : RestOffset(0.f) #if WITH_EDITORONLY_DATA , bIsGenerated(false) #endif , ShapeType(EAggCollisionShape::Unknown) , bContributeToMass(true) , CollisionEnabled(ECollisionEnabled::QueryAndPhysics) , UserData(this)
47 Пустое тело функции.
```

<a id="sym-1308898"></a>

## FKShapeElem::FKShapeElem

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 49 · function

```
FKShapeElem::FKShapeElem(EAggCollisionShape::Type InShapeType)
```

AST · строки 49–58

```
50 Инициализирует — : RestOffset(0.f) #if WITH_EDITORONLY_DATA , bIsGenerated(false) #endif , ShapeType(InShapeType) , bContributeToMass(true) , CollisionEnabled(ECollisionEnabled::QueryAndPhysics) , UserData(this)
58 Пустое тело функции.
```

<a id="sym-1308899"></a>

## FKShapeElem::FKShapeElem

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 60 · function

```
FKShapeElem::FKShapeElem(const FKShapeElem & Copy)
```

AST · строки 60–71

```
61 Инициализирует — : RestOffset(Copy.RestOffset) #if WITH_EDITORONLY_DATA , bIsGenerated(Copy.bIsGenerated) #endif , Name(Copy.Name) , ShapeType(Copy.ShapeType) , bContributeToMass(Copy.bContributeToMass) , CollisionEnabled(Copy.CollisionEnabled) , UserData(this)
70 Пустое тело функции.
```

<a id="sym-1308900"></a>

## FKShapeElem::~FKShapeElem

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 73 · prototype

```
FKShapeElem::~FKShapeElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319398)

<a id="sym-1308901"></a>

## FKShapeElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 75 · function

```
const FKShapeElem & FKShapeElem::operator =(const FKShapeElem & Other)
```

Границы Ctags · строки 75–79

```
77 Вызывает CloneElem(Other)
78 Возвращает *this
```

<a id="sym-1308902"></a>

## FKShapeElem::GetShapeCheck

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 82 · function

```
T * FKShapeElem::GetShapeCheck()
```

AST · строки 82–86

```
84 Вызывает check(T::StaticShapeType == ShapeType)
85 Возвращает (T*)this
```

<a id="sym-1308903"></a>

## FKShapeElem::GetUserData

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 88 · function

```
const FUserData * FKShapeElem::GetUserData() const
```

AST · строки 88–88

```
88 Вызывает FUserData::Set<FKShapeElem>((void*)&UserData, const_cast<FKShapeElem*>(this))
88 Возвращает &UserData
```

<a id="sym-1308904"></a>

## FKShapeElem::GetName

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 93 · function

```
const FName & FKShapeElem::GetName() const
```

Границы Ctags · строки 93–93

```
93 Возвращает Name
```

<a id="sym-1308905"></a>

## FKShapeElem::SetName

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 96 · function

```
void FKShapeElem::SetName(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в Name значение InName
```

<a id="sym-1308906"></a>

## FKShapeElem::GetShapeType

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 99 · function

```
EAggCollisionShape::Type FKShapeElem::GetShapeType() const
```

AST · строки 99–99

```
99 Возвращает ShapeType
```

<a id="sym-1308907"></a>

## FKShapeElem::GetContributeToMass

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 102 · function

```
bool FKShapeElem::GetContributeToMass() const
```

AST · строки 102–102

```
102 Возвращает bContributeToMass
```

<a id="sym-1308908"></a>

## FKShapeElem::SetContributeToMass

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 105 · function

```
void FKShapeElem::SetContributeToMass(bool bInContributeToMass)
```

Выполняет присваивание bContributeToMass из bInContributeToMass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в bContributeToMass значение bInContributeToMass
```

<a id="sym-1308909"></a>

## FKShapeElem::SetCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 108 · function

```
void FKShapeElem::SetCollisionEnabled(ECollisionEnabled::Type InCollisionEnabled)
```

Выполняет присваивание CollisionEnabled из InCollisionEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в CollisionEnabled значение InCollisionEnabled
```

<a id="sym-1308910"></a>

## FKShapeElem::GetCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 111 · function

```
ECollisionEnabled::Type FKShapeElem::GetCollisionEnabled() const
```

AST · строки 111–111

```
111 Возвращает CollisionEnabled
```

<a id="sym-1308911"></a>

## FKShapeElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 113 · function

```
FTransform FKShapeElem::GetTransform() const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FTransform()
```

<a id="sym-1308912"></a>

## FKShapeElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 118 · function

```
void FKShapeElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1308913"></a>

## FKShapeElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 119 · function

```
void FKShapeElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const class FMaterialRenderProxy * MaterialRenderProxy) const
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1308914"></a>

## FKShapeElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/ShapeElem.h, строка 135 · function

```
void FKShapeElem::CloneElem(const FKShapeElem & Other)
```

AST · строки 135–145

```
137 Записывает в RestOffset значение Other.RestOffset
138 Записывает в ShapeType значение Other.ShapeType
139 Записывает в Name значение Other.Name
140 Записывает в bContributeToMass значение Other.bContributeToMass
141 Записывает в CollisionEnabled значение Other.CollisionEnabled
142 Ветка препроцессора — #if WITH_EDITORONLY_DATA
143   Записывает в bIsGenerated значение Other.bIsGenerated
```

<a id="sym-1308915"></a>

## USkeletalBodySetup::FindPhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 29 · function

```
const FPhysicalAnimationProfile * USkeletalBodySetup::FindPhysicalAnimationProfile(const FName ProfileName) const
```

AST · строки 29–32

```
31 Возвращает PhysicalAnimationData.FindByPredicate([ProfileName](const FPhysicalAnimationProfile& Profile){ return ProfileName == Profile.ProfileName; })
```

<a id="sym-1308916"></a>

## USkeletalBodySetup::FindPhysicalAnimationProfile::__anond4fd3bec0102

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 31 · function

```
USkeletalBodySetup::FindPhysicalAnimationProfile::__anond4fd3bec0102(const FPhysicalAnimationProfile& Profile)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [ProfileName]
31 Возвращает ProfileName == Profile.ProfileName
```

<a id="sym-1308917"></a>

## USkeletalBodySetup::FindPhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 34 · function

```
FPhysicalAnimationProfile * USkeletalBodySetup::FindPhysicalAnimationProfile(const FName ProfileName)
```

AST · строки 34–37

```
36 Возвращает PhysicalAnimationData.FindByPredicate([ProfileName](const FPhysicalAnimationProfile& Profile) { return ProfileName == Profile.ProfileName; })
```

<a id="sym-1308918"></a>

## USkeletalBodySetup::FindPhysicalAnimationProfile::__anond4fd3bec0202

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 36 · function

```
USkeletalBodySetup::FindPhysicalAnimationProfile::__anond4fd3bec0202(const FPhysicalAnimationProfile& Profile)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [ProfileName]
36 Возвращает ProfileName == Profile.ProfileName
```

<a id="sym-1308919"></a>

## USkeletalBodySetup::GetPhysicalAnimationProfiles

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 39 · function

```
const TArray<FPhysicalAnimationProfile> & USkeletalBodySetup::GetPhysicalAnimationProfiles() const
```

Границы Ctags · строки 39–42

```
41 Возвращает PhysicalAnimationData
```

<a id="sym-1308920"></a>

## USkeletalBodySetup::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 45 · prototype

```
void USkeletalBodySetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346117)

<a id="sym-1308921"></a>

## USkeletalBodySetup::GetCurrentPhysicalAnimationProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 46 · prototype

```
FName USkeletalBodySetup::GetCurrentPhysicalAnimationProfileName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346118)

<a id="sym-1308922"></a>

## USkeletalBodySetup::AddPhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 49 · prototype

```
void USkeletalBodySetup::AddPhysicalAnimationProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346119)

Комментарий исходника

```
Creates a new physical animation profile entry
```

<a id="sym-1308923"></a>

## USkeletalBodySetup::RemovePhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 52 · prototype

```
void USkeletalBodySetup::RemovePhysicalAnimationProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346120)

Комментарий исходника

```
Removes physical animation profile
```

<a id="sym-1308924"></a>

## USkeletalBodySetup::UpdatePhysicalAnimationProfiles

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 54 · prototype

```
void USkeletalBodySetup::UpdatePhysicalAnimationProfiles(const TArray<FName> & Profiles)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346121)

<a id="sym-1308925"></a>

## USkeletalBodySetup::DuplicatePhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 56 · prototype

```
void USkeletalBodySetup::DuplicatePhysicalAnimationProfile(FName DuplicateFromName,FName DuplicateToName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346122)

<a id="sym-1308926"></a>

## USkeletalBodySetup::RenamePhysicalAnimationProfile

Source/Runtime/Engine/Classes/PhysicsEngine/SkeletalBodySetup.h, строка 58 · prototype

```
void USkeletalBodySetup::RenamePhysicalAnimationProfile(FName CurrentName,FName NewName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346123)

<a id="sym-1308927"></a>

## FKSkinnedLevelSetElem::FKSkinnedLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 16 · function

```
GENERATED_USTRUCT_BODY () FKSkinnedLevelSetElem::FKSkinnedLevelSetElem()
```

AST · строки 16–18

```
16 Инициализирует — : FKShapeElem(EAggCollisionShape::SkinnedLevelSet)
18 Пустое тело функции.
```

<a id="sym-1308928"></a>

## FKSkinnedLevelSetElem::FKSkinnedLevelSetElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 20 · function

```
FKSkinnedLevelSetElem::FKSkinnedLevelSetElem(const FKSkinnedLevelSetElem & Other)
```

Передаёт управление CloneElem с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает CloneElem(Other)
```

<a id="sym-1308929"></a>

## FKSkinnedLevelSetElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 25 · function

```
const FKSkinnedLevelSetElem & FKSkinnedLevelSetElem::operator =(const FKSkinnedLevelSetElem & Other)
```

Границы Ctags · строки 25–29

```
27 Вызывает CloneElem(Other)
28 Возвращает *this
```

<a id="sym-1308930"></a>

## FKSkinnedLevelSetElem::SetWeightedLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 31 · prototype

```
void FKSkinnedLevelSetElem::SetWeightedLevelSet(TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> && InWeightedLevelSet)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319423)

<a id="sym-1308931"></a>

## FKSkinnedLevelSetElem::SetWeightedLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 34 · function

```
void FKSkinnedLevelSetElem::SetWeightedLevelSet(TUniquePtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> && InWeightedLevelSet)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает check(false)
```

<a id="sym-1308932"></a>

## FKSkinnedLevelSetElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 36 · function

```
FTransform FKSkinnedLevelSetElem::GetTransform() const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FTransform()
```

<a id="sym-1308933"></a>

## FKSkinnedLevelSetElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 42 · prototype

```
void FKSkinnedLevelSetElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345483)

Комментарий исходника

```
Draw functions
```

<a id="sym-1308934"></a>

## FKSkinnedLevelSetElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 43 · prototype

```
void FKSkinnedLevelSetElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345484)

<a id="sym-1308935"></a>

## FKSkinnedLevelSetElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 44 · prototype

```
void FKSkinnedLevelSetElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345485)

<a id="sym-1308936"></a>

## FKSkinnedLevelSetElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 46 · prototype

```
FBox FKSkinnedLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319420)

<a id="sym-1308937"></a>

## FKSkinnedLevelSetElem::LevelSetGridResolution

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 47 · prototype

```
FIntVector3 FKSkinnedLevelSetElem::LevelSetGridResolution() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319421)

<a id="sym-1308938"></a>

## FKSkinnedLevelSetElem::LatticeGridResolution

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 48 · prototype

```
FIntVector3 FKSkinnedLevelSetElem::LatticeGridResolution() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319422)

<a id="sym-1308939"></a>

## FKSkinnedLevelSetElem::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 50 · prototype

```
bool FKSkinnedLevelSetElem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319442)

<a id="sym-1308940"></a>

## FKSkinnedLevelSetElem::WeightedLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 52 · function

```
const TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> & FKSkinnedLevelSetElem::WeightedLevelSet() const
```

Границы Ctags · строки 52–55

```
54 Возвращает WeightedLatticeLevelSet
```

<a id="sym-1308941"></a>

## FKSkinnedLevelSetElem::GetWeightedLevelSet

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 58 · function

```
const TSharedPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> & FKSkinnedLevelSetElem::GetWeightedLevelSet() const
```

Границы Ctags · строки 58–62

```
60 Объявляет — static TSharedPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> DummyPtr;
61 Возвращает DummyPtr
```

<a id="sym-1308942"></a>

## FKSkinnedLevelSetElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedLevelSetElem.h, строка 69 · prototype

```
void FKSkinnedLevelSetElem::CloneElem(const FKSkinnedLevelSetElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344194)

Комментарий исходника

```
Helper function to safely copy instances of this shape
```

<a id="sym-1308943"></a>

## FKSkinnedTriangleMeshElem::FKSkinnedTriangleMeshElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 15 · function

```
FKSkinnedTriangleMeshElem::FKSkinnedTriangleMeshElem()
```

AST · строки 15–17

```
15 Инициализирует — : FKShapeElem(EAggCollisionShape::SkinnedTriangleMesh)
17 Пустое тело функции.
```

<a id="sym-1308944"></a>

## FKSkinnedTriangleMeshElem::FKSkinnedTriangleMeshElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 19 · function

```
FKSkinnedTriangleMeshElem::FKSkinnedTriangleMeshElem(const FKSkinnedTriangleMeshElem & Other)
```

Передаёт управление CloneElem с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает CloneElem(Other)
```

<a id="sym-1308945"></a>

## FKSkinnedTriangleMeshElem::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 24 · function

```
const FKSkinnedTriangleMeshElem & FKSkinnedTriangleMeshElem::operator =(const FKSkinnedTriangleMeshElem & Other)
```

Границы Ctags · строки 24–28

```
26 Вызывает CloneElem(Other)
27 Возвращает *this
```

<a id="sym-1308946"></a>

## FKSkinnedTriangleMeshElem::SetSkinnedTriangleMesh

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 30 · prototype

```
void FKSkinnedTriangleMeshElem::SetSkinnedTriangleMesh(TRefCountPtr<Chaos::FSkinnedTriangleMesh> && InSkinnedTriangleMesh)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319431)

<a id="sym-1308947"></a>

## FKSkinnedTriangleMeshElem::GetSkinnedTriangleMesh

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 31 · prototype

```
const TRefCountPtr<Chaos::FSkinnedTriangleMesh> & FKSkinnedTriangleMeshElem::GetSkinnedTriangleMesh() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319432)

<a id="sym-1308948"></a>

## FKSkinnedTriangleMeshElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 33 · function

```
FTransform FKSkinnedTriangleMeshElem::GetTransform() const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FTransform()
```

<a id="sym-1308949"></a>

## FKSkinnedTriangleMeshElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 39 · prototype

```
void FKSkinnedTriangleMeshElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345489)

Комментарий исходника

```
Draw functions
```

<a id="sym-1308950"></a>

## FKSkinnedTriangleMeshElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 40 · prototype

```
void FKSkinnedTriangleMeshElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345490)

<a id="sym-1308951"></a>

## FKSkinnedTriangleMeshElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 41 · prototype

```
void FKSkinnedTriangleMeshElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345491)

<a id="sym-1308952"></a>

## FKSkinnedTriangleMeshElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 43 · prototype

```
FBox FKSkinnedTriangleMeshElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319430)

<a id="sym-1308953"></a>

## FKSkinnedTriangleMeshElem::Serialize

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 45 · prototype

```
bool FKSkinnedTriangleMeshElem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319444)

<a id="sym-1308954"></a>

## FKSkinnedTriangleMeshElem::CloneElem

Source/Runtime/Engine/Classes/PhysicsEngine/SkinnedTriangleMeshElem.h, строка 52 · prototype

```
void FKSkinnedTriangleMeshElem::CloneElem(const FKSkinnedTriangleMeshElem & Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344196)

Комментарий исходника

```
Helper function to safely copy instances of this shape
```

<a id="sym-1308955"></a>

## FKSphereElem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 16 · prototype

```
FKSphereElem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308956"></a>

## FKSphereElem::FKSphereElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 31 · function

```
FKSphereElem::FKSphereElem()
```

AST · строки 31–40

```
32 Инициализирует — : FKShapeElem(EAggCollisionShape::Sphere) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) #endif , Center( FVector::ZeroVector ) , Radius(1)
38 Пустое тело функции.
```

<a id="sym-1308957"></a>

## FKSphereElem::FKSphereElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 42 · function

```
FKSphereElem::FKSphereElem(float r)
```

AST · строки 42–51

```
43 Инициализирует — : FKShapeElem(EAggCollisionShape::Sphere) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) #endif , Center( FVector::ZeroVector ) , Radius(r)
49 Пустое тело функции.
```

<a id="sym-1308958"></a>

## FKSphereElem::~FKSphereElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 53 · prototype

```
FKSphereElem::~FKSphereElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319399)

<a id="sym-1308959"></a>

## FKSphereElem::FixupDeprecated

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 56 · prototype

```
void FKSphereElem::FixupDeprecated(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344161)

<a id="sym-1308960"></a>

## operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 59 · function

```
bool operator ==(const FKSphereElem & LHS,const FKSphereElem & RHS)
```

AST · строки 59–63

```
61 Возвращает ( LHS.Center == RHS.Center && LHS.Radius == RHS.Radius )
```

<a id="sym-1308961"></a>

## FKSphereElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 66 · function

```
FTransform FKSphereElem::GetTransform() const
```

Возвращает результат FTransform с аргументами  Center . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FTransform( Center )
```

<a id="sym-1308962"></a>

## FKSphereElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 71 · function

```
void FKSphereElem::SetTransform(const FTransform & InTransform)
```

AST · строки 71–75

```
73 Вызывает ensure(InTransform.IsValid())
74 Записывает в Center значение InTransform.GetLocation()
```

<a id="sym-1308963"></a>

## FKSphereElem::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 78 · function

```
FVector::FReal FKSphereElem::GetVolume(const FVector & Scale) const
```

Возвращает результат GetScaledVolume с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает GetScaledVolume(Scale)
```

<a id="sym-1308964"></a>

## FKSphereElem::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 80 · function

```
FVector::FReal FKSphereElem::GetScaledVolume(const FVector & Scale) const
```

AST · строки 80–80

```
80 Возвращает 1.3333f * UE_PI * FMath::Pow(Radius * Scale.GetAbsMin(), 3)
```

<a id="sym-1308965"></a>

## FKSphereElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 82 · prototype

```
void FKSphereElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345450)

<a id="sym-1308966"></a>

## FKSphereElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 83 · prototype

```
void FKSphereElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345451)

<a id="sym-1308967"></a>

## FKSphereElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 85 · prototype

```
void FKSphereElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345452)

<a id="sym-1308968"></a>

## FKSphereElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 86 · prototype

```
void FKSphereElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345453)

<a id="sym-1308969"></a>

## FKSphereElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 88 · prototype

```
void FKSphereElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345454)

<a id="sym-1308970"></a>

## FKSphereElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 89 · prototype

```
FBox FKSphereElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319400)

<a id="sym-1308971"></a>

## FKSphereElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 91 · prototype

```
void FKSphereElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344164)

<a id="sym-1308972"></a>

## FKSphereElem::GetFinalScaled

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 95 · prototype

```
FKSphereElem FKSphereElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344165)

<a id="sym-1308973"></a>

## FKSphereElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 103 · prototype

```
float FKSphereElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BodyToWorldTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344162)

Комментарий исходника

```
Finds the shortest distance between the element and a world position. Input and output are given in world space
@param	WorldPosition	The point we are trying to get close to
@param	BodyToWorldTM	The transform to convert BodySetup into world space
@return					The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside the shape.
```

<a id="sym-1308974"></a>

## FKSphereElem::GetClosestPointAndNormal

Source/Runtime/Engine/Classes/PhysicsEngine/SphereElem.h, строка 113 · prototype

```
float FKSphereElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BodyToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344163)

Комментарий исходника

```
Finds the closest point on the shape given a world position. Input and output are given in world space
@param	WorldPosition			The point we are trying to get close to
@param	BodyToWorldTM			The transform to convert BodySetup into world space
@param	ClosestWorldPosition	The closest point on the shape in world space
@param	Normal					The normal of the feature associated with ClosestWorldPosition.
@return							The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside the shape.
```

<a id="sym-1308975"></a>

## FKSphylElem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 17 · prototype

```
FKSphylElem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308976"></a>

## FKSphylElem::FKSphylElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 42 · function

```
FKSphylElem::FKSphylElem()
```

AST · строки 42–53

```
43 Инициализирует — : FKShapeElem(EAggCollisionShape::Sphyl) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) , Orientation_DEPRECATED( FQuat::Identity ) #endif , Center( FVector::ZeroVector ) , Rotation(FRotator::ZeroRotator) , Radius(1), Length(1)
51 Пустое тело функции.
```

<a id="sym-1308977"></a>

## FKSphylElem::FKSphylElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 55 · function

```
FKSphylElem::FKSphylElem(float InRadius,float InLength)
```

AST · строки 55–66

```
56 Инициализирует — : FKShapeElem(EAggCollisionShape::Sphyl) #if WITH_EDITORONLY_DATA , TM_DEPRECATED(ForceInitToZero) , Orientation_DEPRECATED( FQuat::Identity ) #endif , Center( FVector::ZeroVector ) , Rotation(FRotator::ZeroRotator) , Radius(InRadius), Length(InLength)
64 Пустое тело функции.
```

<a id="sym-1308978"></a>

## FKSphylElem::~FKSphylElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 68 · prototype

```
FKSphylElem::~FKSphylElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319403)

<a id="sym-1308979"></a>

## FKSphylElem::FixupDeprecated

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 71 · prototype

```
void FKSphylElem::FixupDeprecated(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344171)

<a id="sym-1308980"></a>

## operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 74 · function

```
bool operator ==(const FKSphylElem & LHS,const FKSphylElem & RHS)
```

AST · строки 74–80

```
76 Возвращает ( LHS.Center == RHS.Center && LHS.Rotation == RHS.Rotation && LHS.Radius == RHS.Radius && LHS.Length == RHS.Length )
```

<a id="sym-1308981"></a>

## FKSphylElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 83 · function

```
FTransform FKSphylElem::GetTransform() const
```

Возвращает результат FTransform с аргументами Rotation, Center . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FTransform(Rotation, Center )
```

<a id="sym-1308982"></a>

## FKSphylElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 88 · function

```
void FKSphylElem::SetTransform(const FTransform & InTransform)
```

AST · строки 88–93

```
90 Вызывает ensure(InTransform.IsValid())
91 Записывает в Rotation значение InTransform.Rotator()
92 Записывает в Center значение InTransform.GetLocation()
```

<a id="sym-1308983"></a>

## FKSphylElem::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 96 · function

```
FVector::FReal FKSphylElem::GetVolume(const FVector & Scale) const
```

Возвращает результат GetScaledVolume с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает GetScaledVolume(Scale)
```

<a id="sym-1308984"></a>

## FKSphylElem::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 98 · function

```
FVector::FReal FKSphylElem::GetScaledVolume(const FVector & Scale3D) const
```

AST · строки 98–103

```
100 Объявляет — FVector::FReal ScaledRadius = GetScaledRadius(Scale3D);
101 Объявляет — FVector::FReal ScaledLength = GetScaledCylinderLength(Scale3D);
102 Возвращает UE_PI * FMath::Square(ScaledRadius) * (1.3333f * ScaledRadius + ScaledLength)
```

<a id="sym-1308985"></a>

## FKSphylElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 105 · prototype

```
void FKSphylElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345461)

<a id="sym-1308986"></a>

## FKSphylElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 106 · prototype

```
void FKSphylElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345462)

<a id="sym-1308987"></a>

## FKSphylElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 108 · prototype

```
void FKSphylElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345463)

<a id="sym-1308988"></a>

## FKSphylElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 109 · prototype

```
void FKSphylElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345465)

<a id="sym-1308989"></a>

## FKSphylElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 111 · prototype

```
void FKSphylElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345464)

<a id="sym-1308990"></a>

## FKSphylElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 112 · prototype

```
FBox FKSphylElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319404)

<a id="sym-1308991"></a>

## FKSphylElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 114 · prototype

```
void FKSphylElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344172)

<a id="sym-1308992"></a>

## FKSphylElem::GetFinalScaled

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 116 · prototype

```
FKSphylElem FKSphylElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344173)

<a id="sym-1308993"></a>

## FKSphylElem::GetScaledRadius

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 119 · prototype

```
float FKSphylElem::GetScaledRadius(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344174)

Комментарий исходника

```
Returns the scaled radius for this Sphyl, which is determined by the Max scale on X/Y and clamped by half the total length
```

<a id="sym-1308994"></a>

## FKSphylElem::GetScaledCylinderLength

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 121 · prototype

```
float FKSphylElem::GetScaledCylinderLength(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344175)

Комментарий исходника

```
Returns the scaled length of the cylinder part of the Sphyl *
```

<a id="sym-1308995"></a>

## FKSphylElem::GetScaledHalfLength

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 123 · prototype

```
float FKSphylElem::GetScaledHalfLength(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344176)

Комментарий исходника

```
Returns half of the total scaled length of the Sphyl, which includes the scaled top and bottom caps
```

<a id="sym-1308996"></a>

## FKSphylElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 132 · prototype

```
float FKSphylElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BodyToWorldTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344177)

<a id="sym-1308997"></a>

## FKSphylElem::GetClosestPointAndNormal

Source/Runtime/Engine/Classes/PhysicsEngine/SphylElem.h, строка 142 · prototype

```
float FKSphylElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BodyToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344178)

Комментарий исходника

```
Finds the closest point on the shape given a world position. Input and output are given in world space
@param	WorldPosition			The point we are trying to get close to
@param	BodyToWorldTM			The transform to convert BodySetup into world space
@param	ClosestWorldPosition	The closest point on the shape in world space
@param	Normal					The normal of the feature associated with ClosestWorldPosition.
@return							The distance between WorldPosition and the shape. 0 indicates WorldPosition is inside the shape.
```

<a id="sym-1308998"></a>

## FKTaperedCapsuleElem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 17 · prototype

```
FKTaperedCapsuleElem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1308999"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 47 · prototype

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319408)

<a id="sym-1309000"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 48 · prototype

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem(float InRadius0,float InRadius1,float InLength)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319409)

