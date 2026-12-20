# Записи 1186001–1187000

[По модулям](README.md) · [Предыдущий том](symbols-1186.md) · [Следующий том](symbols-1188.md)

<a id="sym-1186001"></a>

## UClothConfigCommon::NeedsNumInfluences

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 57 · function

```
bool UClothConfigCommon::NeedsNumInfluences() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1186002"></a>

## UClothConfigCommon::NeedsTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 60 · function

```
bool UClothConfigCommon::NeedsTethers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1186003"></a>

## UClothConfigCommon::GetSelfCollisionRadius

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 63 · function

```
float UClothConfigCommon::GetSelfCollisionRadius() const
```

AST · строки 63–63

```
63 Возвращает 0.f
```

<a id="sym-1186004"></a>

## UClothConfigCommon::TethersUseGeodesicDistance

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 66 · function

```
bool UClothConfigCommon::TethersUseGeodesicDistance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1186005"></a>

## UClothSharedConfigCommon::UClothSharedConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 76 · prototype

```
UClothSharedConfigCommon::UClothSharedConfigCommon()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185832)

<a id="sym-1186006"></a>

## FClothConstraintSetup_Legacy::FClothConstraintSetup_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig_Legacy.h, строка 36 · function

```
FClothConstraintSetup_Legacy::FClothConstraintSetup_Legacy()
```

AST · строки 36–41

```
37 Инициализирует — : Stiffness(1.0f) , StiffnessMultiplier(1.0f) , StretchLimit(1.0f) , CompressionLimit(1.0f)
41 Пустое тело функции.
```

<a id="sym-1186007"></a>

## FClothConfig_Legacy::FClothConfig_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig_Legacy.h, строка 70 · function

```
FClothConfig_Legacy::FClothConfig_Legacy()
```

AST · строки 70–94

```
71 Инициализирует — : WindMethod(EClothingWindMethod_Legacy::Legacy) , SelfCollisionRadius(0.0f) , SelfCollisionStiffness(0.0f) , SelfCollisionCullScale(1.0f) , Damping(0.4f) , Friction(0.1f) , WindDragCoefficient(0.02f/100.0f) , WindLiftCoefficient(0.02f/100.0f) , LinearDrag(0.2f) , AngularDrag(0.2f) , LinearInertiaScale(1.0f) , AngularInertiaScale(1.0f) , CentrifugalInertiaScale(1.0f) , SolverFrequency(120.0f) , StiffnessFrequency(100.0f) , GravityScale(1.0f) , GravityOverride(FVector::ZeroVector) , bUseGravityOverride(false) , TetherStiffness(1.0f) , TetherLimit(1.0f) , CollisionThickness(1.0f) , AnimDriveSpringStiffness(1.0f) , AnimDriveDamperStiffness(1.0f)
94 Пустое тело функции.
```

<a id="sym-1186008"></a>

## FClothLODDataCommon::FClothLODDataCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 15 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothLODDataCommon::FClothLODDataCommon()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186009"></a>

## FClothLODDataCommon::FClothLODDataCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 16 · prototype

```
FClothLODDataCommon::FClothLODDataCommon(const FClothLODDataCommon &)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186010"></a>

## FClothLODDataCommon::FClothLODDataCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 17 · prototype

```
FClothLODDataCommon::FClothLODDataCommon(FClothLODDataCommon &&)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186011"></a>

## FClothLODDataCommon::~FClothLODDataCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 18 · prototype

```
FClothLODDataCommon::~FClothLODDataCommon()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186012"></a>

## FClothLODDataCommon::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 19 · prototype

```
FClothLODDataCommon & FClothLODDataCommon::operator =(const FClothLODDataCommon &)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186013"></a>

## FClothLODDataCommon::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 20 · prototype

```
FClothLODDataCommon & FClothLODDataCommon::operator =(FClothLODDataCommon &&)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186014"></a>

## FClothLODDataCommon::GetParameterMasksForTarget

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 53 · prototype

```
void FClothLODDataCommon::GetParameterMasksForTarget(const uint8 InTarget,TArray<FPointWeightMap * > & OutMasks)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185834)

Комментарий исходника

```
Get all available parameter masks for the specified target
```

<a id="sym-1186015"></a>

## FClothLODDataCommon::PushWeightsToMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 57 · prototype

```
void FClothLODDataCommon::PushWeightsToMesh()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185836)

Комментарий исходника

```
Copy \c ParameterMasks to corresponding targets in \c ClothPhysicalMeshData.
```

<a id="sym-1186016"></a>

## FClothLODDataCommon::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData.h, строка 67 · prototype

```
bool FClothLODDataCommon::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185835)

Комментарий исходника

```
Custom serialize for transition
```

<a id="sym-1186017"></a>

## FClothParameterMask_Legacy::FClothParameterMask_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 24 · prototype

```
FClothParameterMask_Legacy::FClothParameterMask_Legacy()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185837)

<a id="sym-1186018"></a>

## FClothParameterMask_Legacy::MigrateTo

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 26 · prototype

```
void FClothParameterMask_Legacy::MigrateTo(FPointWeightMap & Weights)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185838)

<a id="sym-1186019"></a>

## UClothLODDataCommon_Legacy::UClothLODDataCommon_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 62 · prototype

```
UClothLODDataCommon_Legacy::UClothLODDataCommon_Legacy(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185839)

<a id="sym-1186020"></a>

## UClothLODDataCommon_Legacy::~UClothLODDataCommon_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 63 · prototype

```
UClothLODDataCommon_Legacy::~UClothLODDataCommon_Legacy()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185840)

<a id="sym-1186021"></a>

## UClothLODDataCommon_Legacy::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 90 · prototype

```
void UClothLODDataCommon_Legacy::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185841)

Комментарий исходника

```
Custom serialize for transition
```

<a id="sym-1186022"></a>

## UClothLODDataCommon_Legacy::PostLoad

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 93 · prototype

```
void UClothLODDataCommon_Legacy::PostLoad()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185842)

Комментарий исходника

```
Migrate deprecated properties
```

<a id="sym-1186023"></a>

## UClothLODDataCommon_Legacy::MigrateTo

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothLODData_Legacy.h, строка 96 · prototype

```
void UClothLODDataCommon_Legacy::MigrateTo(struct FClothLODDataCommon & LodData)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185843)

Комментарий исходника

```
Migrate this deprecated UObject class to the structure format (called by UClothingAssetCommon::PostLoad())
```

<a id="sym-1186024"></a>

## FClothPhysicalMeshData::FClothPhysicalMeshData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 30 · prototype

```
FClothPhysicalMeshData::FClothPhysicalMeshData()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185844)

Комментарий исходника

```
Construct an empty cloth physical mesh with default common targets.
```

<a id="sym-1186025"></a>

## FClothPhysicalMeshData::~FClothPhysicalMeshData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 32 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothPhysicalMeshData::~FClothPhysicalMeshData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186026"></a>

## FClothPhysicalMeshData::FClothPhysicalMeshData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 33 · prototype

```
FClothPhysicalMeshData::FClothPhysicalMeshData(const FClothPhysicalMeshData &)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186027"></a>

## FClothPhysicalMeshData::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 34 · prototype

```
FClothPhysicalMeshData & FClothPhysicalMeshData::operator =(const FClothPhysicalMeshData &)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186028"></a>

## FClothPhysicalMeshData::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 38 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FClothPhysicalMeshData::MigrateFrom(FClothPhysicalMeshData & ClothPhysicalMeshData)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185845)

Комментарий исходника

```
Migrate from same, used to migrate LOD data from the UClothLODDataCommon_Legacy.
```

<a id="sym-1186029"></a>

## FClothPhysicalMeshData::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 41 · prototype

```
void FClothPhysicalMeshData::MigrateFrom(UClothPhysicalMeshDataBase_Legacy * ClothPhysicalMeshDataBase)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185846)

Комментарий исходника

```
Migrate from the legacy physical mesh data class, used to migrate LOD data from the UClothLODDataCommon_Legacy.
```

<a id="sym-1186030"></a>

## FClothPhysicalMeshData::Reset

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 44 · prototype

```
void FClothPhysicalMeshData::Reset(const int32 InNumVerts,const int32 InNumIndices)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185847)

Комментарий исходника

```
Reset the default common targets for this cloth physical mesh.
```

<a id="sym-1186031"></a>

## FClothPhysicalMeshData::ClearWeightMaps

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 47 · prototype

```
void FClothPhysicalMeshData::ClearWeightMaps()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185848)

Комментарий исходника

```
Clear out any default weight maps and delete any other ones.
```

<a id="sym-1186032"></a>

## FClothPhysicalMeshData::BuildSelfCollisionData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 50 · prototype

```
void FClothPhysicalMeshData::BuildSelfCollisionData(float SelfCollisionRadius)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185849)

Комментарий исходника

```
Build the self collision indices with the specified radius.
```

<a id="sym-1186033"></a>

## FClothPhysicalMeshData::CalculateInverseMasses

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 53 · prototype

```
void FClothPhysicalMeshData::CalculateInverseMasses()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185850)

Комментарий исходника

```
Recalculate the node inverse masses.
```

<a id="sym-1186034"></a>

## FClothPhysicalMeshData::CalculateNumInfluences

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 56 · prototype

```
void FClothPhysicalMeshData::CalculateNumInfluences()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185853)

Комментарий исходника

```
Recalculate the number of influences for the bone data.
```

<a id="sym-1186035"></a>

## FClothPhysicalMeshData::CalculateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 59 · prototype

```
void FClothPhysicalMeshData::CalculateTethers(bool bUseEuclideanDistance,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185854)

Комментарий исходника

```
Recalculate the long range attachment tethers.
```

<a id="sym-1186036"></a>

## FClothPhysicalMeshData::HasWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 63 · function

```
bool FClothPhysicalMeshData::HasWeightMap(const T Target) const
```

AST · строки 63–63

```
63 Возвращает WeightMaps.Contains((uint32)Target)
```

<a id="sym-1186037"></a>

## FClothPhysicalMeshData::FindWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 67 · function

```
const FPointWeightMap * FClothPhysicalMeshData::FindWeightMap(const T Target) const
```

AST · строки 67–67

```
67 Возвращает WeightMaps.Find((uint32)Target)
```

<a id="sym-1186038"></a>

## FClothPhysicalMeshData::FindWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 71 · function

```
FPointWeightMap * FClothPhysicalMeshData::FindWeightMap(const T Target)
```

AST · строки 71–71

```
71 Возвращает WeightMaps.Find((uint32)Target)
```

<a id="sym-1186039"></a>

## FClothPhysicalMeshData::AddWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 75 · function

```
FPointWeightMap & FClothPhysicalMeshData::AddWeightMap(const T Target)
```

Границы Ctags · строки 75–75

```
75 Возвращает WeightMaps.Add((uint32)Target)
```

<a id="sym-1186040"></a>

## FClothPhysicalMeshData::FindOrAddWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 79 · function

```
FPointWeightMap & FClothPhysicalMeshData::FindOrAddWeightMap(const T Target)
```

Границы Ctags · строки 79–79

```
79 Возвращает WeightMaps.FindOrAdd((uint32)Target)
```

<a id="sym-1186041"></a>

## FClothPhysicalMeshData::GetWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 83 · function

```
const FPointWeightMap & FClothPhysicalMeshData::GetWeightMap(const T Target) const
```

Границы Ctags · строки 83–83

```
83 Возвращает WeightMaps[(uint32)Target]
```

<a id="sym-1186042"></a>

## FClothPhysicalMeshData::GetWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothPhysicalMeshData.h, строка 87 · function

```
FPointWeightMap & FClothPhysicalMeshData::GetWeightMap(const T Target)
```

Границы Ctags · строки 87–87

```
87 Возвращает WeightMaps[(uint32)Target]
```

<a id="sym-1186043"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 41 · prototype

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TConstArrayView<float> & MaxDistances,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185862)

Комментарий исходника

```
Generate the tethers by following the triangle mesh network from the closest kinematic to each dynamic point.
Inside array items can be processed concurrently, but the outside array must be iterated on sequentially.
```

<a id="sym-1186044"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 51 · prototype

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TConstArrayView<float> & MaxDistances,const TConstArrayView<float> & TetherEnds,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185866)

Комментарий исходника

```
Generate the tethers by following the triangle mesh network from the closest kinematic tether end to each dynamic point.
Inside array items can be processed concurrently, but the outside array must be iterated on sequentially.
```

<a id="sym-1186045"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 62 · prototype

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TSet<int32> & KinematicNodes,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185870)

Комментарий исходника

```
Generate the tethers by following the triangle mesh network from the closest kinematic to each dynamic point.
Inside array items can be processed concurrently, but the outside array must be iterated on sequentially.
```

<a id="sym-1186046"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 72 · prototype

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TSet<int32> & KinematicNodes,const TSet<int32> & FixedEndNodes,const TSet<int32> & DynamicEndNodes,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185874)

Комментарий исходника

```
Generate the tethers by following the triangle mesh network from the closest kinematic to each dynamic point.
Inside array items can be processed concurrently, but the outside array must be iterated on sequentially.
```

<a id="sym-1186047"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 84 · prototype

```
void FClothTetherData::GenerateTethers(TArray<TArray<TPair<float,int32>>> && PerDynamicNodeTethers)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185878)

Комментарий исходника

```
Generate the tether batches from existing tether data.
PerDynamicNodeTethers is an array where Index = DynamicIndex, and Value is an array of TPair<float, int32>  = {Distance, KinematicIndex}
```

<a id="sym-1186048"></a>

## FClothTetherData::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothTetherData.h, строка 88 · prototype

```
bool FClothTetherData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185879)

Комментарий исходника

```
Custom serializer, since neiher an array of array nor a tuple can be set as a UPROPERTY.
```

<a id="sym-1186049"></a>

## ClothingAssetUtils::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 43 · prototype

```
UE_API void ClothingAssetUtils::UnbindFromSkeletalMesh(const UClothingAssetBase & Asset,USkeletalMesh & SkeletalMesh,const int32 MeshLodIndex=INDEX_NONE,const int32 SectionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185893)

Комментарий исходника

```
Unbind Clothing Data from the specified Skeletal Mesh LOD sections.
If MeshLodIndex is INDEX_NONE, the Clothing Data will get unbound from all LODs and all sections (ignoring SectionIndex in this case).
If SectionIndex is INDEX_NONE, the Clothing Data will get unbound from all sections of the specified LOD.
@param Asset The clothing data to unbind.
@param SkeletalMesh The Skeletal Mesh to unbind the Clothing Data from.
@param MeshLodIndex Mesh LOD to remove this asset from (could still be bound to other LODs), or INDEX_NONE to unbind all LODs.
@param SectionIndex The Skeletal Mesh section to unbind, or INDEX_NONE to unbind all sections.
```

<a id="sym-1186050"></a>

## ClothingAssetUtils::HasAnyMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 50 · prototype

```
UE_API bool ClothingAssetUtils::HasAnyMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185894)

Комментарий исходника

```
Return whether there are any cloth bindings whithin the skeletal mesh model.
Uses the cloth mapping data as the source predicate to match the behavior of GetAllMeshClothingAssetBindings().
@param SkeletalMesh The skeletal mesh to check the cloth binding from.
```

<a id="sym-1186051"></a>

## ClothingAssetUtils::HasAnyLodMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 58 · prototype

```
UE_API bool ClothingAssetUtils::HasAnyLodMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,const int32 LodIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185895)

Комментарий исходника

```
Return whether there are any cloth bindings whithin the skeletal mesh model LOD.
Uses the cloth mapping data as the source predicate to match the behavior of GetAllLodMeshClothingAssetBindings().
@param SkeletalMesh The skeletal mesh to check the cloth binding from.
@param LodIndex The specified LOD.
```

<a id="sym-1186052"></a>

## ClothingAssetUtils::GetAllMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 65 · prototype

```
UE_API void ClothingAssetUtils::GetAllMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,TArray<FClothingAssetMeshBinding> & OutBindings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185896)

Комментарий исходника

```
Given a skeletal mesh model, find all of the currently bound clothing assets and their binding information.
@param SkeletalMesh The skeletal mesh to extract binding from.
@param OutBindings The list of bindings to write to.
```

<a id="sym-1186053"></a>

## ClothingAssetUtils::GetAllLodMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 73 · prototype

```
UE_API void ClothingAssetUtils::GetAllLodMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,TArray<FClothingAssetMeshBinding> & OutBindings,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185897)

Комментарий исходника

```
Given a skeletal mesh model, find all of the currently bound clothing assets and their binding information.
@param SkeletalMesh The skeletal mesh to extract binding from.
@param OutBindings The list of bindings to write to.
@param LodIndex The specified LOD.
```

<a id="sym-1186054"></a>

## ClothingAssetUtils::ClearLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 84 · prototype

```
UE_API void ClothingAssetUtils::ClearLODBiasMappings(USkeletalMesh & SkeletalMesh,const int32 UpdatedLodIndex,const int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185902)

Комментарий исходника

```
Clear all deformer section that relies on the specified cloth sim data bound to a LOD section.
@param SkeletalMesh The skeletal mesh to clear.
@param UpdatedLodIndex The recently updated Skeletal Mesh LOD index from which the bias mapping needs to be cleared.
@param SectionIndex The section to clear.
```

<a id="sym-1186055"></a>

## ClothingAssetUtils::UpdateLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 96 · prototype

```
UE_API void ClothingAssetUtils::UpdateLODBiasMappings(const UClothingAssetBase & Asset,const USkeletalMesh * SkeletalMesh,const int32 UpdatedLODIndex,const int32 SectionIndex,const bool bSmoothTransition=true,const bool bUseMultipleInfluences=false,const float SkinningKernelRadius=20.f)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185898)

Комментарий исходника

```
Add extra cloth deformer mappings to cope with a different raytracing LOD than the one currently rendered.
@param Asset The Clothing Asset to use to generate the mapping of the section for all LODs above the updated LOD up to the max LOD.
@param SkeletalMesh The Skeletal Mesh for which to calculate the render deformer mapping
@param UpdatedLODIndex The Skeletal Mesh LOD that has just been updated. Only LOD from above this one will receive new bias mapping if they exist.
@param SectionIndex The Skeletal Mesh section index to update.
@param bSmoothTransition Whether to create a smooth transition area between skinned render vertices and deformed render vertices using the vertex mapping blend weight.
@param bUseMultipleInfluences Whether to use multiple simulation mesh triangles to set the deformer influences of the render vertices. 
@param SkinningKernelRadius The radius from which to search for the closest simulation mesh triangles.
```

<a id="sym-1186056"></a>

## ClothingAssetUtils::ClearSectionClothingData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 106 · prototype

```
UE_API void ClothingAssetUtils::ClearSectionClothingData(FSkelMeshSection & Section)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185901)

<a id="sym-1186057"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 132 · prototype

```
ENUM_CLASS_FLAGS(EClothingCachedDataFlagsCommon)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1186058"></a>

## UClothingAssetCommon::UClothingAssetCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 148 · prototype

```
UE_API UClothingAssetCommon::UClothingAssetCommon(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185903)

<a id="sym-1186059"></a>

## UClothingAssetCommon::BindToSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 156 · prototype

```
UE_API bool UClothingAssetCommon::BindToSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex,const int32 InAssetLodIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185904)

Комментарий исходника

```
Create weights for skinning the render mesh to our simulation mesh, and 
weights to drive our sim mesh from the skeleton.
```

<a id="sym-1186060"></a>

## UClothingAssetCommon::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 166 · prototype

```
UE_API void UClothingAssetCommon::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185907)

Комментарий исходника

```
Unbind Clothing Data from the specified Skeletal Mesh LOD sections.
If MeshLodIndex is INDEX_NONE, the Clothing Data will get unbound from all LODs and all sections (ignoring SectionIndex in this case).
If SectionIndex is INDEX_NONE, the Clothing Data will get unbound from all sections of the specified LOD.
@param InSkelMesh The Skeletal Mesh to unbind the Clothing Data from.
@param InMeshLodIndex Mesh LOD to remove this asset from (could still be bound to other LODs), or INDEX_NONE to unbind all LODs.
@param InSectionIndex The Skeletal Mesh section to unbind, or INDEX_NONE to unbind all sections.
```

<a id="sym-1186061"></a>

## UClothingAssetCommon::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 169 · function

```
void UClothingAssetCommon::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh)
```

Передаёт управление UnbindFromSkeletalMesh с аргументами InSkelMesh, INDEX_NONE, INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает UnbindFromSkeletalMesh(InSkelMesh, INDEX_NONE, INDEX_NONE)
```

<a id="sym-1186062"></a>

## UClothingAssetCommon::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 175 · function

```
void UClothingAssetCommon::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex)
```

Передаёт управление UnbindFromSkeletalMesh с аргументами InSkelMesh, InMeshLodIndex, INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UnbindFromSkeletalMesh(InSkelMesh, InMeshLodIndex, INDEX_NONE)
```

<a id="sym-1186063"></a>

## UClothingAssetCommon::UpdateAllLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 184 · prototype

```
UE_API void UClothingAssetCommon::UpdateAllLODBiasMappings(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185905)

Комментарий исходника

```
Update all extra LOD deformer mappings.
This should be called whenever the raytracing LOD bias has changed.
```

<a id="sym-1186064"></a>

## UClothingAssetCommon::GetSimulationMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 193 · prototype

```
UE_API void UClothingAssetCommon::GetSimulationMesh(const int32 InMeshLodIndex,TArray<FVector3f> & OutPositions,TArray<uint32> & OutIndices,TArray<float> & OutMaxDistances) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185906)

Комментарий исходника

```
Return the simulation mesh.
Used to calculate the LOD bias deformer mappings.
@param OutPositions The simulation mesh positions.
@param OutIndices The simulation mesh triangle indices.
@param OutMaxDistances The simulation mesh max distance attributes (0 for kinematic, >0 for dynamic). must match the number of positions.
```

<a id="sym-1186065"></a>

## UClothingAssetCommon::ApplyParameterMasks

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 200 · prototype

```
UE_API void UClothingAssetCommon::ApplyParameterMasks(bool bUpdateFixedVertData=false,bool bInvalidateDerivedDataCache=true)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185910)

Комментарий исходника

```
Callback envoked after weights have been edited.
Calls \c PushWeightsToMesh() on each \c ClothLodData, and invalidates cached data. 
Optionaly recalculate the owner's sections fixed vertex data based on this asset masks, and invalidate the DDC for this asset.
```

<a id="sym-1186066"></a>

## UClothingAssetCommon::BuildLodTransitionData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 207 · prototype

```
UE_API void UClothingAssetCommon::BuildLodTransitionData()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185911)

Комментарий исходника

```
Builds the LOD transition data.
When we transition between LODs we skin the incoming mesh to the outgoing mesh
in exactly the same way the render mesh is skinned to create a smooth swap
```

<a id="sym-1186067"></a>

## UClothingAssetCommon::PreEditUndo

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 213 · prototype

```
UE_API void UClothingAssetCommon::PreEditUndo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185912)

Комментарий исходника

```
Stop any simulation from using this asset.
```

<a id="sym-1186068"></a>

## UClothingAssetCommon::PostEditUndo

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 218 · prototype

```
UE_API void UClothingAssetCommon::PostEditUndo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185913)

Комментарий исходника

```
Restart simulation using this asset after undo change.
```

<a id="sym-1186069"></a>

## UClothingAssetCommon::RefreshBoneMapping

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 226 · prototype

```
UE_API void UClothingAssetCommon::RefreshBoneMapping(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185915)

Комментарий исходника

```
Rebuilds the \c UsedBoneIndices array from looking up the entries in the
\c UsedBoneNames array, in the \p InSkelMesh's reference skeleton.
```

<a id="sym-1186070"></a>

## UClothingAssetCommon::CalculateReferenceBoneIndex

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 229 · prototype

```
UE_API void UClothingAssetCommon::CalculateReferenceBoneIndex()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185916)

Комментарий исходника

```
Calculates the preferred root bone for the simulation.
```

<a id="sym-1186071"></a>

## UClothingAssetCommon::IsValidLod

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 232 · prototype

```
UE_API bool UClothingAssetCommon::IsValidLod(int32 InLodIndex) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185917)

Комментарий исходника

```
Returns \c true if \p InLodIndex is a valid LOD id (index into \c ClothLodData).
```

<a id="sym-1186072"></a>

## UClothingAssetCommon::GetNumLods

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 235 · prototype

```
UE_API int32 UClothingAssetCommon::GetNumLods() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185918)

Комментарий исходника

```
Returns the number of valid LOD's (length of the \c ClothLodData array).
```

<a id="sym-1186073"></a>

## UClothingAssetCommon::InvalidateAllCachedData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 242 · function

```
void UClothingAssetCommon::InvalidateAllCachedData()
```

Передаёт управление InvalidateFlaggedCachedData с аргументами EClothingCachedDataFlagsCommon::All. Сам вызов записан как отдельная инструкция.

AST · строки 242–242

```
242 Вызывает InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon::All)
```

<a id="sym-1186074"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 248 · prototype

```
UE_API void UClothingAssetCommon::InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon Flags)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185925)

Комментарий исходника

```
Called on the clothing asset when the base data (physical mesh, config etc.)
has changed, so any intermediate generated data can be regenerated.
```

<a id="sym-1186075"></a>

## UClothingAssetCommon::AddNewLod

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 253 · prototype

```
UE_API int32 UClothingAssetCommon::AddNewLod()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185931)

Комментарий исходника

```
Add a new LOD class instance.
```

<a id="sym-1186076"></a>

## UClothingAssetCommon::RemoveLastLod

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 256 · prototype

```
UE_API void UClothingAssetCommon::RemoveLastLod()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185932)

Комментарий исходника

```
Remove the last clothing LOD (and unbind it).
```

<a id="sym-1186077"></a>

## UClothingAssetCommon::PostEditChangeChainProperty

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 259 · prototype

```
UE_API void UClothingAssetCommon::PostEditChangeChainProperty(FPropertyChangedChainEvent & ChainEvent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185933)

Комментарий исходника

```
Called after changes in any of the asset properties.
```

<a id="sym-1186078"></a>

## UClothingAssetCommon::GetClothConfig

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 264 · function

```
const ClothConfigType * UClothingAssetCommon::GetClothConfig() const
```

AST · строки 264–268

```
266 Объявляет — auto const* const ClothConfig = ClothConfigs.Find(ClothConfigType::StaticClass()->GetFName());
267 Возвращает ClothConfig ? ExactCast<ClothConfigType>(*ClothConfig) : nullptr
```

<a id="sym-1186079"></a>

## UClothingAssetCommon::GetClothConfig

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 272 · function

```
ClothConfigType * UClothingAssetCommon::GetClothConfig()
```

AST · строки 272–276

```
274 Объявляет — auto const* const ClothConfig = ClothConfigs.Find(ClothConfigType::StaticClass()->GetFName());
275 Возвращает ClothConfig ? ExactCast<ClothConfigType>(*ClothConfig) : nullptr
```

<a id="sym-1186080"></a>

## UClothingAssetCommon::PostLoad

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 279 · prototype

```
UE_API void UClothingAssetCommon::PostLoad()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185919)

Комментарий исходника

```
Migrate deprecated objects.
```

<a id="sym-1186081"></a>

## UClothingAssetCommon::DeclareConstructClasses

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 281 · prototype

```
UE_API void UClothingAssetCommon::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185920)

<a id="sym-1186082"></a>

## UClothingAssetCommon::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 285 · prototype

```
UE_API void UClothingAssetCommon::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185921)

Комментарий исходника

```
Serialize deprecated objects.
```

<a id="sym-1186083"></a>

## UClothingAssetCommon::PostUpdateAllAssets

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 288 · prototype

```
UE_API void UClothingAssetCommon::PostUpdateAllAssets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185924)

Комментарий исходника

```
Propagate the shared simulation configs between assets. Called after all cloth assets sharing the same simulation are loaded.
```

<a id="sym-1186084"></a>

## UClothingAssetCommon::SetClothConfig

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 356 · function

```
void UClothingAssetCommon::SetClothConfig(ClothConfigType * ClothConfig)
```

AST · строки 356–360

```
358 Вызывает check(ClothConfig)
359 Вызывает ClothConfigs.Add(ClothConfig->GetClass()->GetFName(), static_cast<UClothConfigBase*>(ClothConfig))
```

<a id="sym-1186085"></a>

## UClothingAssetCommon::AddClothConfigs

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 366 · prototype

```
bool UClothingAssetCommon::AddClothConfigs()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185922)

Комментарий исходника

```
Create and add any missing cloth configs.
If a config from a different factory exists already, the newly
created config will attempt to initialize its parameters from it.
Return true when at least one config has been added, false otherwise.
```

<a id="sym-1186086"></a>

## UClothingAssetCommon::PropagateSharedConfigs

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 371 · prototype

```
void UClothingAssetCommon::PropagateSharedConfigs(bool bMigrateSharedConfigToConfig=false)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185923)

Комментарий исходника

```
Propagate the shared simulation configs between assets.
Also migrate all deprecated shared parameters which have been moved to the per cloth configs if required.
Called after a cloth asset is created or loaded.
```

<a id="sym-1186087"></a>

## UClothingAssetCommon::AnyOfClothConfigs

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 376 · function

```
bool UClothingAssetCommon::AnyOfClothConfigs(PredicateType Predicate) const
```

AST · строки 376–382

```
378 Возвращает Algo::AnyOf(ClothConfigs, [&Predicate](const TPair<FName, TObjectPtr<UClothConfigBase>>& ClothConfig) { return Predicate(*ClothConfig.Value); })
```

<a id="sym-1186088"></a>

## UClothingAssetCommon::AnyOfClothConfigs::__anon48ccd84d0102

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 379 · function

```
UClothingAssetCommon::AnyOfClothConfigs::__anon48ccd84d0102(const TPair<FName, TObjectPtr<UClothConfigBase>>& ClothConfig)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&Predicate]
380 Возвращает Predicate(*ClothConfig.Value)
```

<a id="sym-1186089"></a>

## UClothingAssetCommon::GetStats

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 386 · prototype

```
TArray<TPair<FText,FText>> UClothingAssetCommon::GetStats() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185914)

Комментарий исходника

```
Return all LODs' stats.
```

<a id="sym-1186090"></a>

## UClothingAssetCommon::ReregisterComponentsUsingClothing

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 389 · prototype

```
void UClothingAssetCommon::ReregisterComponentsUsingClothing()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185908)

Комментарий исходника

```
Helper functions used in PostPropertyChangeCb
```

<a id="sym-1186091"></a>

## UClothingAssetCommon::ForEachInteractorUsingClothing

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingAsset.h, строка 390 · prototype

```
void UClothingAssetCommon::ForEachInteractorUsingClothing(TFunction<void (UClothingSimulationInteractor *)> Func)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185909)

<a id="sym-1186092"></a>

## FClothingSimulationContextCommon::FClothingSimulationContextCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 25 · prototype

```
UE_API FClothingSimulationContextCommon::FClothingSimulationContextCommon()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185941)

<a id="sym-1186093"></a>

## FClothingSimulationContextCommon::FClothingSimulationContextCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 26 · prototype

```
FClothingSimulationContextCommon::FClothingSimulationContextCommon(const FClothingSimulationContextCommon &)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186094"></a>

## FClothingSimulationContextCommon::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 27 · prototype

```
FClothingSimulationContextCommon & FClothingSimulationContextCommon::operator =(const FClothingSimulationContextCommon &)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186095"></a>

## FClothingSimulationContextCommon::~FClothingSimulationContextCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 29 · prototype

```
UE_API FClothingSimulationContextCommon::~FClothingSimulationContextCommon()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185942)

<a id="sym-1186096"></a>

## FClothingSimulationContextCommon::Fill

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 32 · prototype

```
UE_API void FClothingSimulationContextCommon::Fill(const USkeletalMeshComponent * InComponent,float InDeltaSeconds,float InMaxPhysicsDelta,bool bIsInitialization)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185943)

Комментарий исходника

```
Fill this context using the given skeletal mesh component
```

<a id="sym-1186097"></a>

## FClothingSimulationContextCommon::FillBoneTransforms

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 36 · prototype

```
UE_API void FClothingSimulationContextCommon::FillBoneTransforms(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185944)

Комментарий исходника

```
Default fill behavior as expected to be used by every simulation
```

<a id="sym-1186098"></a>

## FClothingSimulationContextCommon::FillRefToLocals

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 37 · prototype

```
UE_API void FClothingSimulationContextCommon::FillRefToLocals(const USkeletalMeshComponent * InComponent,bool bIsInitialization)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185945)

<a id="sym-1186099"></a>

## FClothingSimulationContextCommon::FillComponentToWorld

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 38 · prototype

```
UE_API void FClothingSimulationContextCommon::FillComponentToWorld(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185946)

<a id="sym-1186100"></a>

## FClothingSimulationContextCommon::FillWorldGravity

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 39 · prototype

```
UE_API void FClothingSimulationContextCommon::FillWorldGravity(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185947)

<a id="sym-1186101"></a>

## FClothingSimulationContextCommon::FillWindVelocity

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 40 · prototype

```
UE_API void FClothingSimulationContextCommon::FillWindVelocity(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185948)

<a id="sym-1186102"></a>

## FClothingSimulationContextCommon::FillDeltaSeconds

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 41 · prototype

```
UE_API void FClothingSimulationContextCommon::FillDeltaSeconds(float InDeltaSeconds,float InMaxPhysicsDelta)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185949)

<a id="sym-1186103"></a>

## FClothingSimulationContextCommon::FillTeleportMode

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 42 · prototype

```
UE_API void FClothingSimulationContextCommon::FillTeleportMode(const USkeletalMeshComponent * InComponent,float InDeltaSeconds,float InMaxPhysicsDelta)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185950)

<a id="sym-1186104"></a>

## FClothingSimulationContextCommon::FillMaxDistanceScale

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 43 · prototype

```
UE_API void FClothingSimulationContextCommon::FillMaxDistanceScale(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185951)

<a id="sym-1186105"></a>

## FClothingSimulationContextCommon::FillSolverGeometryScale

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 44 · prototype

```
UE_API void FClothingSimulationContextCommon::FillSolverGeometryScale(const USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185952)

<a id="sym-1186106"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::FClothingSimulationCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 95 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS::FClothingSimulationCommon()
```

Реализация для этой записи пока не установлена.

<a id="sym-1186107"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::~FClothingSimulationCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 96 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS::~FClothingSimulationCommon()
```

Реализация для этой записи пока не установлена.

<a id="sym-1186108"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulation.h, строка 100 · prototype

```
UE_API void PRAGMA_DISABLE_DEPRECATION_WARNINGS::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

Комментарий исходника

```
Fills in the base data for a clothing simulation
```

<a id="sym-1186109"></a>

## FClothingSimulationCacheData::FClothingSimulationCacheData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 23 · prototype

```
FClothingSimulationCacheData::FClothingSimulationCacheData()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186110"></a>

## FClothingSimulationCacheData::FClothingSimulationCacheData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 24 · prototype

```
FClothingSimulationCacheData::FClothingSimulationCacheData(const FClothingSimulationCacheData & Other)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186111"></a>

## FClothingSimulationCacheData::FClothingSimulationCacheData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 25 · function

```
FClothingSimulationCacheData::FClothingSimulationCacheData(FClothingSimulationCacheData && Other)
```

AST · строки 25–30

```
26 Инициализирует — : CachedPositions(MoveTemp(Other.CachedPositions)) , CachedVelocities(MoveTemp(Other.CachedVelocities)) , CacheIndices(MoveTemp(Other.CacheIndices)) , CachedReferenceSpaceTransforms(MoveTemp(Other.CachedReferenceSpaceTransforms))
30 Пустое тело функции.
```

<a id="sym-1186112"></a>

## FClothingSimulationCacheData::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 32 · prototype

```
FClothingSimulationCacheData & FClothingSimulationCacheData::operator =(const FClothingSimulationCacheData & Other)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186113"></a>

## FClothingSimulationCacheData::operator =

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 33 · function

```
FClothingSimulationCacheData & FClothingSimulationCacheData::operator =(FClothingSimulationCacheData && Other)
```

Границы Ctags · строки 33–40

```
35 Записывает в CachedPositions значение MoveTemp(Other.CachedPositions)
36 Записывает в CachedVelocities значение MoveTemp(Other.CachedVelocities)
37 Записывает в CacheIndices значение MoveTemp(Other.CacheIndices)
38 Записывает в CachedReferenceSpaceTransforms значение MoveTemp(Other.CachedReferenceSpaceTransforms)
39 Возвращает *this
```

<a id="sym-1186114"></a>

## FClothingSimulationCacheData::Reset

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 42 · function

```
void FClothingSimulationCacheData::Reset()
```

AST · строки 42–48

```
44 Вызывает CachedPositions.Reset()
45 Вызывает CachedVelocities.Reset()
46 Вызывает CacheIndices.Reset()
47 Вызывает CachedReferenceSpaceTransforms.Reset()
```

<a id="sym-1186115"></a>

## FClothingSimulationCacheData::HasData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSimulationCacheData.h, строка 50 · function

```
bool FClothingSimulationCacheData::HasData() const
```

AST · строки 50–54

```
52 Вызывает checkSlow(CachedPositions.Num() == CacheIndices.Num())
53 Возвращает CacheIndices.Num() > 0
```

<a id="sym-1186116"></a>

## FClothingSystemRuntimeCommonModule::FClothingSystemRuntimeCommonModule

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSystemRuntimeCommonModule.h, строка 12 · prototype

```
FClothingSystemRuntimeCommonModule::FClothingSystemRuntimeCommonModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185957)

<a id="sym-1186117"></a>

## FClothingSystemRuntimeCommonModule::StartupModule

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSystemRuntimeCommonModule.h, строка 14 · prototype

```
void FClothingSystemRuntimeCommonModule::StartupModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185958)

<a id="sym-1186118"></a>

## FClothingSystemRuntimeCommonModule::ShutdownModule

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothingSystemRuntimeCommonModule.h, строка 15 · prototype

```
void FClothingSystemRuntimeCommonModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185959)

<a id="sym-1186119"></a>

## FPointWeightMap::FPointWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 36 · function

```
FPointWeightMap::FPointWeightMap()
```

Границы Ctags · строки 36–42

```
42 Пустое тело функции.
```

<a id="sym-1186120"></a>

## FPointWeightMap::FPointWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 44 · function

```
FPointWeightMap::FPointWeightMap(int32 NumPoints,float Value=0.f)
```

AST · строки 44–52

```
46 Инициализирует — : Name(NAME_None) , CurrentTarget((uint8)EWeightMapTargetCommon::None) , bEnabled(false)
51 Вызывает Values.Init(Value, NumPoints)
```

<a id="sym-1186121"></a>

## FPointWeightMap::FPointWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 54 · function

```
FPointWeightMap::FPointWeightMap(const TConstArrayView<float> & InValues)
```

AST · строки 54–61

```
55 Инициализирует — : Values(InValues) #if WITH_EDITORONLY_DATA , Name(NAME_None) , CurrentTarget((uint8)EWeightMapTargetCommon::None) , bEnabled(false)
61 Пустое тело функции.
```

<a id="sym-1186122"></a>

## FPointWeightMap::FPointWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 63 · function

```
FPointWeightMap::FPointWeightMap(const TConstArrayView<float> & InValues,float Offset,float Scale)
```

Границы Ctags · строки 63–76

```
70 Объявляет — const int32 NumPoints = InValues.Num();
71 Вызывает Values.SetNumUninitialized(NumPoints)
72 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
74   Записывает в Values[Index] значение Offset + Scale * InValues[Index]
```

<a id="sym-1186123"></a>

## FPointWeightMap::~FPointWeightMap

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 78 · prototype

```
FPointWeightMap::~FPointWeightMap()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186124"></a>

## FPointWeightMap::Initialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 84 · function

```
void FPointWeightMap::Initialize(const int32 NumPoints)
```

AST · строки 84–91

```
86 Вызывает Values.Init(0.f, NumPoints)
87 Ветка препроцессора — #if WITH_EDITORONLY_DATA
88   Записывает в CurrentTarget значение (uint8)EWeightMapTargetCommon::None
89   Записывает в bEnabled значение false
```

<a id="sym-1186125"></a>

## FPointWeightMap::Initialize

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 101 · function

```
void FPointWeightMap::Initialize(const FPointWeightMap & Source,T Target)
```

AST · строки 101–108

```
103 Записывает в Values значение Source.Values
104 Ветка препроцессора — #if WITH_EDITORONLY_DATA
105   Записывает в CurrentTarget значение (uint8)Target
106   Записывает в bEnabled значение true
```

<a id="sym-1186126"></a>

## FPointWeightMap::Empty

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 111 · function

```
void FPointWeightMap::Empty()
```

Передаёт управление Values.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–112

```
112 Вызывает Values.Empty()
```

<a id="sym-1186127"></a>

## FPointWeightMap::Num

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 115 · function

```
int32 FPointWeightMap::Num() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–116

```
116 Возвращает Values.Num()
```

<a id="sym-1186128"></a>

## FPointWeightMap::operator []

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 122 · function

```
const float & FPointWeightMap::operator [](int32 Index) const
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 122–123

```
123 Возвращает Values[Index]
```

<a id="sym-1186129"></a>

## FPointWeightMap::operator []

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 129 · function

```
float & FPointWeightMap::operator [](int32 Index)
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 129–130

```
130 Возвращает Values[Index]
```

<a id="sym-1186130"></a>

## FPointWeightMap::GetValue

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 136 · function

```
float FPointWeightMap::GetValue(int32 Index) const
```

AST · строки 136–137

```
137 Возвращает Values.IsValidIndex(Index) ? Values[Index] : 0.f
```

<a id="sym-1186131"></a>

## FPointWeightMap::SetValue

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 144 · function

```
void FPointWeightMap::SetValue(int32 Index,float Value)
```

AST · строки 144–145

```
145 Если (Values.IsValidIndex(Index))
145   Записывает в Values[Index] значение Value
```

<a id="sym-1186132"></a>

## FPointWeightMap::IsBelowThreshold

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 152 · function

```
bool FPointWeightMap::IsBelowThreshold(const int32 Index,const float Threshold=0.1f) const
```

AST · строки 152–153

```
153 Возвращает Values.IsValidIndex(Index) && Values[Index] <= Threshold
```

<a id="sym-1186133"></a>

## FPointWeightMap::AreAnyBelowThreshold

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 156 · function

```
bool FPointWeightMap::AreAnyBelowThreshold(const int32 Index0,const int32 Index1,const int32 Index2,const float Threshold=0.1f) const
```

AST · строки 156–157

```
157 Возвращает IsBelowThreshold(Index0, Threshold) || IsBelowThreshold(Index1, Threshold) || IsBelowThreshold(Index2, Threshold)
```

<a id="sym-1186134"></a>

## FPointWeightMap::AreAllBelowThreshold

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 160 · function

```
bool FPointWeightMap::AreAllBelowThreshold(const int32 Index0,const int32 Index1,const int32 Index2,const float Threshold=0.1f) const
```

AST · строки 160–161

```
161 Возвращает IsBelowThreshold(Index0, Threshold) && IsBelowThreshold(Index1, Threshold) && IsBelowThreshold(Index2, Threshold)
```

<a id="sym-1186135"></a>

## FPointWeightMap::IsZeroed

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 164 · function

```
bool FPointWeightMap::IsZeroed() const
```

AST · строки 164–165

```
165 Возвращает !Values.FindByPredicate([](const float& Value) { return Value != 0.f; })
```

<a id="sym-1186136"></a>

## FPointWeightMap::IsZeroed::__anon1e516ec50102

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 165 · function

```
FPointWeightMap::IsZeroed::__anon1e516ec50102(const float& Value)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает Value != 0.f
```

<a id="sym-1186137"></a>

## FPointWeightMap::CalcRanges

Source/Runtime/ClothingSystemRuntimeCommon/Public/PointWeightMap.h, строка 168 · function

```
void FPointWeightMap::CalcRanges(float & MinValue,float & MaxValue)
```

AST · строки 168–169

```
169 Записывает в MinValue значение FMath::Min(Values)
169 Записывает в MaxValue значение FMath::Max(Values)
```

<a id="sym-1186138"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogClothingMeshUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1186139"></a>

## ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 24 · function

```
ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc(TConstArrayView<FVector3f> InPositions,TConstArrayView<FVector3f> InNormals,TConstArrayView<uint32> InIndices)
```

AST · строки 24–30

```
25 Инициализирует — : Positions(InPositions) , Normals(InNormals) , Indices(InIndices) , bHasValidBVH(false)
29 Пустое тело функции.
```

<a id="sym-1186140"></a>

## ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 32 · function

```
ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc(TConstArrayView<FVector3f> InPositions,TConstArrayView<FVector3f> InNormals,TConstArrayView<FVector3f> InTangents,TConstArrayView<uint32> InIndices)
```

AST · строки 32–39

```
33 Инициализирует — : Positions(InPositions) , Normals(InNormals) , Tangents(InTangents) , Indices(InIndices) , bHasValidBVH(false)
38 Пустое тело функции.
```

<a id="sym-1186141"></a>

## ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 42 · function

```
ClothingMeshUtils::ClothMeshDesc::ClothMeshDesc(TConstArrayView<FVector3f> InPositions,TConstArrayView<uint32> InIndices)
```

AST · строки 42–49

```
43 Инициализирует — : Positions(InPositions) , Indices(InIndices) , bHasValidBVH(false)
47 Вызывает ComputeAveragedNormals()
48 Записывает в Normals значение TConstArrayView<FVector3f>(AveragedNormals)
```

<a id="sym-1186142"></a>

## ClothingMeshUtils::ClothMeshDesc::GetPositions

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 51 · function

```
const TConstArrayView<FVector3f> & ClothingMeshUtils::ClothMeshDesc::GetPositions() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Positions
```

<a id="sym-1186143"></a>

## ClothingMeshUtils::ClothMeshDesc::GetNormals

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 52 · function

```
const TConstArrayView<FVector3f> & ClothingMeshUtils::ClothMeshDesc::GetNormals() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Normals
```

<a id="sym-1186144"></a>

## ClothingMeshUtils::ClothMeshDesc::GetTangents

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 53 · function

```
const TConstArrayView<FVector3f> & ClothingMeshUtils::ClothMeshDesc::GetTangents() const
```

Границы Ctags · строки 53–53

```
53 Возвращает Tangents
```

<a id="sym-1186145"></a>

## ClothingMeshUtils::ClothMeshDesc::GetIndices

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 54 · function

```
const TConstArrayView<uint32> & ClothingMeshUtils::ClothMeshDesc::GetIndices() const
```

Границы Ctags · строки 54–54

```
54 Возвращает Indices
```

<a id="sym-1186146"></a>

## ClothingMeshUtils::ClothMeshDesc::HasValidMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 57 · function

```
bool ClothingMeshUtils::ClothMeshDesc::HasValidMesh() const
```

AST · строки 57–57

```
57 Возвращает Positions.Num() == Normals.Num() && Indices.Num() % 3 == 0
```

<a id="sym-1186147"></a>

## ClothingMeshUtils::ClothMeshDesc::HasTangents

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 60 · function

```
bool ClothingMeshUtils::ClothMeshDesc::HasTangents() const
```

AST · строки 60–60

```
60 Возвращает Positions.Num() == Tangents.Num()
```

<a id="sym-1186148"></a>

## ClothingMeshUtils::ClothMeshDesc::HasAveragedNormals

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 63 · function

```
bool ClothingMeshUtils::ClothMeshDesc::HasAveragedNormals() const
```

AST · строки 63–63

```
63 Возвращает Normals.Num() == AveragedNormals.Num()
```

<a id="sym-1186149"></a>

## ClothingMeshUtils::ClothMeshDesc::DistanceToTriangle

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 66 · prototype

```
float ClothingMeshUtils::ClothMeshDesc::DistanceToTriangle(const FVector & Position,int32 TriangleBaseIndex) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185964)

Комментарий исходника

```
Find the distance to the specified triangle from a point.
```

<a id="sym-1186150"></a>

## ClothingMeshUtils::ClothMeshDesc::GetFilteredTriangles

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 69 · function

```
TArray<int32> & ClothingMeshUtils::ClothMeshDesc::GetFilteredTriangles() const
```

Границы Ctags · строки 69–69

```
69 Возвращает FilteredTriangles
```

<a id="sym-1186151"></a>

## ClothingMeshUtils::ClothMeshDesc::GatherAllSourceTrianglesForTargetVertex

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 72 · prototype

```
void ClothingMeshUtils::ClothMeshDesc::GatherAllSourceTrianglesForTargetVertex(const TArray<FMeshToMeshFilterSet> & FilterSets,int32 TargetVertex) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185963)

Комментарий исходника

```
Create an array with all source triangles whose filter set from the given array containts the specified target vertex.
```

<a id="sym-1186152"></a>

## ClothingMeshUtils::ClothMeshDesc::FindCandidateTriangles

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 75 · prototype

```
TArray<int32> ClothingMeshUtils::ClothMeshDesc::FindCandidateTriangles(const FVector & InPoint,float InTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185965)

Комментарий исходника

```
Find the closest triangles from the specified point.
```

<a id="sym-1186153"></a>

## ClothingMeshUtils::ClothMeshDesc::GetMaxEdgeLengths

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 81 · prototype

```
TConstArrayView<float> ClothingMeshUtils::ClothMeshDesc::GetMaxEdgeLengths() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185966)

Комментарий исходника

```
Return the max edge length for each edge coming out of a mesh vertex.
Useful for guiding the search radius when searching for nearest triangles.
```

<a id="sym-1186154"></a>

## ClothingMeshUtils::ClothMeshDesc::ComputeAveragedNormals

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 84 · prototype

```
void ClothingMeshUtils::ClothMeshDesc::ComputeAveragedNormals()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185967)

<a id="sym-1186155"></a>

## ClothingMeshUtils::SkinPhysicsMesh

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 105 · prototype

```
void ClothingMeshUtils::SkinPhysicsMesh(const TArray<int32> & BoneMap,const FClothPhysicalMeshData & InMesh,const FTransform & PostTransform,const FMatrix44f * InBoneMatrices,const int32 InNumBoneMatrices,TArray<FVector3f> & OutPositions,TArray<FVector3f> & OutNormals)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185969)

Комментарий исходника

```
Static method for calculating a skinned mesh result from source data
```

<a id="sym-1186156"></a>

## ClothingMeshUtils::GenerateMeshToMeshVertData

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 126 · prototype

```
void ClothingMeshUtils::GenerateMeshToMeshVertData(TArray<FMeshToMeshVertData> & OutMeshToMeshVertData,const ClothMeshDesc & TargetMesh,const ClothMeshDesc & SourceMesh,const FPointWeightMap * MaxDistances,bool bUseSmoothTransitions,bool bUseMultipleInfluences,float KernelMaxDistance,const TArray<FMeshToMeshFilterSet> & FilterSets=TArray<FMeshToMeshFilterSet> ())
```

[Разбор связанной реализации](symbols-1186.md#sym-1185980)

Комментарий исходника

```
Given mesh information for two meshes, generate a list of skinning data to embed TargetMesh in SourceMesh

@param OutMeshToMeshVertData      - Final skinning data
@param TargetMesh                 - Mesh data for the mesh we are embedding
@param SourceMesh                 - Mesh data for the mesh we are embedding into
@param MaxDistances               - Fixed positions mask used to update the vertex contributions, or null if the update is not required
@param bUseSmoothTransitions      - Set blend weight to smoothen transitions between the fixed and deformed vertices when updating the vertex contributions
@param bUseMultipleInfluences     - Whether to take a weighted average of influences from multiple source triangles
@param KernelMaxDistance          - Max distance parameter for weighting kernel for when using multiple influences
@param FilterSets                 - A set of source triangle indices to filter the search from, will use all source triangles if empty
```

<a id="sym-1186157"></a>

## ClothingMeshUtils::ComputeVertexContributions

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 140 · prototype

```
void ClothingMeshUtils::ComputeVertexContributions(TArray<FMeshToMeshVertData> & InOutSkinningData,const FPointWeightMap * const InMaxDistances,const bool bInSmoothTransition,const bool bInUseMultipleInfluences=false)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185991)

Комментарий исходника

```
Computes how much each vertex contributes to the final mesh. The final mesh is a blend
between the cloth and the skinned mesh.
```

<a id="sym-1186158"></a>

## ClothingMeshUtils::GetPointBaryAndDist

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 158 · prototype

```
FVector4f ClothingMeshUtils::GetPointBaryAndDist(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & Point)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185981)

Комментарий исходника

```
Given a triangle ABC with normals at each vertex NA, NB and NC, get a barycentric coordinate
and corresponding distance from the triangle encoded in an FVector4 where the components are
(BaryX, BaryY, BaryZ, Dist)
@param A		- Position of triangle vertex A
@param B		- Position of triangle vertex B
@param C		- Position of triangle vertex C
@param NA	- Normal at vertex A
@param NB	- Normal at vertex B
@param NC	- Normal at vertex C
@param Point	- Point to calculate Bary+Dist for
```

<a id="sym-1186159"></a>

## ClothingMeshUtils::GetPointBaryAndDistWithNormals

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 176 · prototype

```
FVector4f ClothingMeshUtils::GetPointBaryAndDistWithNormals(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & NA,const FVector3f & NB,const FVector3f & NC,const FVector3f & Point)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185990)

Комментарий исходника

```
Given a triangle ABC with normals at each vertex NA, NB and NC, get a barycentric coordinate
and corresponding distance from the triangle encoded in an FVector4 where the components are
(BaryX, BaryY, BaryZ, Dist)
@param A		- Position of triangle vertex A
@param B		- Position of triangle vertex B
@param C		- Position of triangle vertex C
@param NA	- Normal at vertex A
@param NB	- Normal at vertex B
@param NC	- Normal at vertex C
@param Point	- Point to calculate Bary+Dist for
```

<a id="sym-1186160"></a>

## ClothingMeshUtils::FVertexParameterMapper::FVertexParameterMapper

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 194 · function

```
FVertexParameterMapper ClothingMeshUtils::FVertexParameterMapper::FVertexParameterMapper(TConstArrayView<FVector3f> InMesh0Positions,TConstArrayView<FVector3f> InMesh0Normals,TConstArrayView<FVector3f> InMesh1Positions,TConstArrayView<FVector3f> InMesh1Normals,TConstArrayView<uint32> InMesh1Indices)
```

AST · строки 194–205

```
199 Инициализирует — : Mesh0Positions(InMesh0Positions) , Mesh0Normals(InMesh0Normals) , Mesh1Positions(InMesh1Positions) , Mesh1Normals(InMesh1Normals) , Mesh1Indices(InMesh1Indices)
204 Пустое тело функции.
```

<a id="sym-1186161"></a>

## ClothingMeshUtils::FVertexParameterMapper::Map

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 209 · function

```
void ClothingMeshUtils::FVertexParameterMapper::Map(TConstArrayView<T> & SourceData,TArray<T> & DestData,const Lambda & Func)
```

AST · строки 209–270

```
213 Операция — static_assert(std::is_same_v<T, typename TDecay<decltype(Func(DeclVal<FVector3f>(), DeclVal<T>(), DeclVal<T>(), DeclVal<T>()))>::Type>, "Invalid Lambda signature passed to Map");
215 Объявляет — const int32 NumMesh0Positions = Mesh0Positions.Num();
216 Объявляет — const int32 NumMesh0Normals = Mesh0Normals.Num();
218 Объявляет — const int32 NumMesh1Positions = Mesh1Positions.Num();
219 Объявляет — const int32 NumMesh1Normals = Mesh1Normals.Num();
220 Объявляет — const int32 NumMesh1Indices = Mesh1Indices.Num();
223 Вызывает check(NumMesh0Positions == NumMesh0Normals)
224 Вызывает check(NumMesh1Positions == NumMesh1Normals)
225 Вызывает check(NumMesh1Indices % 3 == 0)
226 Вызывает check(SourceData.Num() == NumMesh1Positions)
228 Если (DestData.Num() != NumMesh0Positions)
230   Вызывает DestData.Reset()
231   Вызывает DestData.AddUninitialized(NumMesh0Positions)
234 Объявляет — TArray<FVector4> EmbeddedPositions;
235 Объявляет — TArray<int32> SourceIndices;
236 Вызывает GenerateEmbeddedPositions(EmbeddedPositions, SourceIndices)
238 Цикл — for(int32 DestVertIndex = 0 ; DestVertIndex < NumMesh0Positions ; ++DestVertIndex)
241   Объявляет — FVector Bary = EmbeddedPositions[DestVertIndex];
243   Объявляет — const int32 SourceTriBaseIdx = DestVertIndex * 3;
244   Объявляет — T A = SourceData[SourceIndices[SourceTriBaseIdx + 0]];
245   Объявляет — T B = SourceData[SourceIndices[SourceTriBaseIdx + 1]];
246   Объявляет — T C = SourceData[SourceIndices[SourceTriBaseIdx + 2]];
248   Объявляет — T& DestVal = DestData[DestVertIndex];
252   Объявляет — FVector DiffVec = FVector::OneVector - Bary;
253   Если (FMath::Abs(DiffVec.X) <= SMALL_NUMBER)
255     Записывает в DestVal значение A
257   Иначе
257     Если (FMath::Abs(DiffVec.Y) <= SMALL_NUMBER)
259       Записывает в DestVal значение B
261     Иначе
261       Если (FMath::Abs(DiffVec.Z) <= SMALL_NUMBER)
263         Записывает в DestVal значение C
265       Иначе
267         Записывает в DestVal значение Func((FVector3f)Bary, A, B, C)
```

<a id="sym-1186162"></a>

## ClothingMeshUtils::FVertexParameterMapper::Map

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 277 · prototype

```
void ClothingMeshUtils::FVertexParameterMapper::Map(TConstArrayView<float> Source,TArray<float> & Dest)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185992)

Комментарий исходника

```
Remap float scalar values.
This transfers the values from source to dest by matching the mesh topologies using
barycentric coordinates of the dest mesh (Mesh0) positions over the source mesh (Mesh1).
```

<a id="sym-1186163"></a>

## ClothingMeshUtils::FVertexParameterMapper::GenerateEmbeddedPositions

Source/Runtime/ClothingSystemRuntimeCommon/Public/Utils/ClothingMeshUtils.h, строка 286 · prototype

```
void ClothingMeshUtils::FVertexParameterMapper::GenerateEmbeddedPositions(TArray<FVector4> & OutEmbeddedPositions,TArray<int32> & OutSourceIndices)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185994)

Комментарий исходника

```
Embeds a list of positions into a source mesh
@param OutEmbeddedPositions Embedded version of the original positions, a barycentric coordinate and distance along the normal of the triangle
@param OutSourceIndices Source index list for the embedded positions, 3 per position to denote the source triangle
```

<a id="sym-1186164"></a>

## FClothCollisionData::Reset

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothCollisionData.cpp, строка 7 · function

```
void FClothCollisionData::Reset()
```

AST · строки 7–14

```
9 Вызывает Spheres.Reset()
10 Вызывает SphereConnections.Reset()
11 Вызывает Convexes.Reset()
12 Вызывает Boxes.Reset()
13 Вызывает ExtrudedTaperedCapsules.Reset()
```

<a id="sym-1186165"></a>

## FClothCollisionData::Append

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothCollisionData.cpp, строка 16 · function

```
void FClothCollisionData::Append(const FClothCollisionData & InOther)
```

AST · строки 16–42

```
18 Объявляет — const int32 NumSpheresBefore = Spheres.Num();
19 Объявляет — const int32 NumSphereConnectionsBefore = SphereConnections.Num();
21 Вызывает Spheres.Append(InOther.Spheres)
22 Вызывает SphereConnections.Append(InOther.SphereConnections)
24 Объявляет — const int32 NumSphereConnectionsAfter = SphereConnections.Num();
26 Если (NumSpheresBefore > 0)
29   Цикл — for(int32 NewConnectionIndex = NumSphereConnectionsBefore; NewConnectionIndex < NumSphereConnectionsAfter; ++NewConnectionIndex)
31     Объявляет — FClothCollisionPrim_SphereConnection& Connection = SphereConnections[NewConnectionIndex];
32     Обновляет Connection.SphereIndices[0] операцией += с NumSpheresBefore
33     Обновляет Connection.SphereIndices[1] операцией += с NumSpheresBefore
37 Вызывает Convexes.Append(InOther.Convexes)
39 Вызывает Boxes.Append(InOther.Boxes)
41 Вызывает ExtrudedTaperedCapsules.Append(InOther.ExtrudedTaperedCapsules)
```

<a id="sym-1186166"></a>

## FClothCollisionData::AppendTransformed

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothCollisionData.cpp, строка 44 · function

```
void FClothCollisionData::AppendTransformed(const FClothCollisionData & InOther,const TArray<FTransform> & BoneTransforms)
```

AST · строки 44–76

```
46 Объявляет — const int32 NumSpheresBefore = Spheres.Num();
47 Объявляет — const int32 NumConvexesBefore = Convexes.Num();
48 Объявляет — const int32 NumBoxesBefore = Boxes.Num();
49 Объявляет — const int32 NumExtrudedCapsulesBefore = ExtrudedTaperedCapsules.Num();
51 Вызывает Append(InOther)
53 Цикл — for (int32 Index = NumSpheresBefore; Index < Spheres.Num(); ++Index)
55   Объявляет — const FTransform& Transform = BoneTransforms[Spheres[Index].BoneIndex];
56   Записывает в Spheres[Index].LocalPosition значение Transform.TransformPosition(Spheres[Index].LocalPosition)
58 Цикл — for (int32 Index = NumConvexesBefore; Index < Convexes.Num(); ++Index)
60   Объявляет — const FTransform& Transform = BoneTransforms[Convexes[Index].BoneIndex];
61   Записывает в Convexes[Index].LocalPosition значение Transform.TransformPosition(Convexes[Index].LocalPosition)
62   Записывает в Convexes[Index].LocalRotation значение Transform.TransformRotation(Convexes[Index].LocalRotation)
64 Цикл — for (int32 Index = NumBoxesBefore; Index < Boxes.Num(); ++Index)
66   Объявляет — const FTransform& Transform = BoneTransforms[Boxes[Index].BoneIndex];
67   Записывает в Boxes[Index].LocalPosition значение Transform.TransformPosition(Boxes[Index].LocalPosition)
68   Записывает в Boxes[Index].LocalRotation значение Transform.TransformRotation(Boxes[Index].LocalRotation)
70 Цикл — for (int32 Index = NumExtrudedCapsulesBefore; Index < ExtrudedTaperedCapsules.Num(); ++Index)
72   Объявляет — const FTransform& Transform = BoneTransforms[ExtrudedTaperedCapsules[Index].BoneIndex];
73   Записывает в ExtrudedTaperedCapsules[Index].LocalPosition значение Transform.TransformPosition(ExtrudedTaperedCapsules[Index].LocalPosition)
74   Записывает в ExtrudedTaperedCapsules[Index].LocalRotation значение Transform.TransformRotation(ExtrudedTaperedCapsules[Index].LocalRotation)
```

<a id="sym-1186167"></a>

## FClothCollisionData::AppendUnique

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothCollisionData.cpp, строка 78 · function

```
void FClothCollisionData::AppendUnique(const FClothCollisionData & InOther)
```

AST · строки 78–119

```
80 Объявляет — TArray<int32> OldToNewSphereIndices;
81 Вызывает OldToNewSphereIndices.SetNumUninitialized(InOther.Spheres.Num())
83 Вызывает Spheres.Reserve(Spheres.Num() + InOther.Spheres.Num())
84 Цикл — for (int32 SphereIndex = 0; SphereIndex < InOther.Spheres.Num(); ++SphereIndex)
86   Записывает в OldToNewSphereIndices[SphereIndex] значение Spheres.AddUnique(InOther.Spheres[SphereIndex])
89 Вызывает SphereConnections.Reserve(SphereConnections.Num() + InOther.SphereConnections.Num())
90 Цикл — for (int32 SphereConnectionIndex = 0; SphereConnectionIndex < InOther.SphereConnections.Num(); ++SphereConnectionIndex)
92   Объявляет — FClothCollisionPrim_SphereConnection SphereConnection = InOther.SphereConnections[SphereConnectionIndex];
93   Если (OldToNewSphereIndices.IsValidIndex(SphereConnection.SphereIndices[0]) && OldToNewSphereIndices.IsValidIndex(SphereConnection.SphereIndices[1]))
96     Записывает в SphereConnection.SphereIndices[0] значение OldToNewSphereIndices[SphereConnection.SphereIndices[0]]
97     Записывает в SphereConnection.SphereIndices[1] значение OldToNewSphereIndices[SphereConnection.SphereIndices[1]]
99   Вызывает SphereConnections.AddUnique(MoveTemp(SphereConnection))
102 Вызывает Convexes.Reserve(Convexes.Num() + InOther.Convexes.Num())
103 Перебор — for (const FClothCollisionPrim_Convex& Convex : InOther.Convexes)
105   Вызывает Convexes.AddUnique(Convex)
108 Вызывает Boxes.Reserve(Boxes.Num() + InOther.Boxes.Num())
109 Перебор — for (const FClothCollisionPrim_Box& Box : InOther.Boxes)
111   Вызывает Boxes.AddUnique(Box)
114 Вызывает ExtrudedTaperedCapsules.Reserve(ExtrudedTaperedCapsules.Num() + InOther.ExtrudedTaperedCapsules.Num())
115 Перебор — for (const FClothCollisionPrim_ExtrudedTaperedCapsule& Capsule : InOther.ExtrudedTaperedCapsules)
117   Вызывает ExtrudedTaperedCapsules.AddUnique(Capsule)
```

<a id="sym-1186168"></a>

## UClothConfigBase::UClothConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothConfigBase.cpp, строка 7 · function

```
UClothConfigBase::UClothConfigBase()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-1186169"></a>

## UClothConfigBase::~UClothConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothConfigBase.cpp, строка 10 · function

```
UClothConfigBase::~UClothConfigBase()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1186170"></a>

## UClothPhysicalMeshDataBase_Legacy::UClothPhysicalMeshDataBase_Legacy

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 7 · function

```
UClothPhysicalMeshDataBase_Legacy::UClothPhysicalMeshDataBase_Legacy()
```

AST · строки 7–10

```
8 Инициализирует — : NumFixedVerts(0) , MaxBoneWeights(0)
10 Пустое тело функции.
```

<a id="sym-1186171"></a>

## UClothPhysicalMeshDataBase_Legacy::~UClothPhysicalMeshDataBase_Legacy

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 12 · function

```
UClothPhysicalMeshDataBase_Legacy::~UClothPhysicalMeshDataBase_Legacy()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-1186172"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArray

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 15 · function

```
TArray<float> * UClothPhysicalMeshDataBase_Legacy::GetFloatArray(const uint32 Id) const
```

AST · строки 15–19

```
17 Вызывает check(IdToArray.Contains(Id))
18 Возвращает IdToArray[Id]
```

<a id="sym-1186173"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArrayIds

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 21 · function

```
TArray<uint32> UClothPhysicalMeshDataBase_Legacy::GetFloatArrayIds() const
```

AST · строки 21–26

```
23 Объявляет — TArray<uint32> Keys;
24 Вызывает IdToArray.GetKeys(Keys)
25 Возвращает Keys
```

<a id="sym-1186174"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArrays

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 28 · function

```
TArray<TArray<float> * > UClothPhysicalMeshDataBase_Legacy::GetFloatArrays() const
```

AST · строки 28–33

```
30 Объявляет — TArray<TArray<float>*> Values;
31 Вызывает IdToArray.GenerateValueArray(Values)
32 Возвращает Values
```

<a id="sym-1186175"></a>

## UClothPhysicalMeshDataBase_Legacy::RegisterFloatArray

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothPhysicalMeshDataBase_Legacy.cpp, строка 35 · function

```
void UClothPhysicalMeshDataBase_Legacy::RegisterFloatArray(const uint32 Id,TArray<float> * Array)
```

AST · строки 35–43

```
39 Вызывает check(Id != INDEX_NONE)
40 Вызывает check(Array != nullptr)
41 Вызывает check(!IdToArray.Contains(Id) || IdToArray[Id] == Array)
42 Вызывает IdToArray.Add(Id, Array)
```

<a id="sym-1186176"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingAssetBase.cpp, строка 12 · function

```
DEFINE_LOG_CATEGORY(LogClothingAsset)
```

Границы Ctags · строки 12–19

```
17 Вызывает Super::PostInitProperties()
18 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1186177"></a>

## UClothingAssetBase::WarningNotification

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingAssetBase.cpp, строка 21 · function

```
void UClothingAssetBase::WarningNotification(const FText & Text)
```

AST · строки 21–28

```
23 Объявляет — FNotificationInfo* const NotificationInfo = new FNotificationInfo(Text);
24 Записывает в NotificationInfo->ExpireDuration значение 5.0f
25 Вызывает FSlateNotificationManager::Get().QueueNotification(NotificationInfo)
27 Вызывает UE_LOGF(LogClothingAsset, Warning, "%ls", *Text.ToString())
```

<a id="sym-1186178"></a>

## UClothingSimulationFactory::GetDefaultClothingSimulationFactoryClass

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationFactory.cpp, строка 26 · function

```
UE_AUTORTFM_ALWAYS_OPEN TSubclassOf<class UClothingSimulationFactory> UClothingSimulationFactory::GetDefaultClothingSimulationFactoryClass()
```

AST · строки 26–55

```
28 Объявляет — TSubclassOf<UClothingSimulationFactory> DefaultClothingSimulationFactoryClass = nullptr;
30 Объявляет — const FString DefaultClothingSimulationFactoryClassName = ClothingSimulationFactoryConsoleVariables::CVarDefaultClothingSimulationFactoryClass.GetValueOnAnyThread();
32 Вызывает IModularFeatures::Get().LockModularFeatureList()
33 Объявляет — const TArray<IClothingSimulationFactoryClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingSimulationFactoryClassProvider>(IClothingSimulationFactoryClassProvider::FeatureName);
34 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
35 Перебор — for (const auto& ClassProvider : ClassProviders)
37   Если (ClassProvider)
39     Объявляет — const TSubclassOf<UClothingSimulationFactory> ClothingSimulationFactoryClass = ClassProvider->GetClothingSimulationFactoryClass();
40     Если (ClothingSimulationFactoryClass.Get() != nullptr)
43       Записывает в DefaultClothingSimulationFactoryClass значение ClothingSimulationFactoryClass
46       Если (ClothingSimulationFactoryClass->GetName() == DefaultClothingSimulationFactoryClassName)
48         Выходит из ближайшего цикла или switch — break;
54 Возвращает DefaultClothingSimulationFactoryClass
```

<a id="sym-1186179"></a>

## UClothingSimulationFactory::GetClothingSimulationFactory

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationFactory.cpp, строка 57 · function

```
UClothingSimulationFactory * UClothingSimulationFactory::GetClothingSimulationFactory(const UClothingAssetBase * InAsset)
```

AST · строки 57–77

```
59 Вызывает IModularFeatures::Get().LockModularFeatureList()
60 Объявляет — const TArray<IClothingSimulationFactoryClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingSimulationFactoryClassProvider>(IClothingSimulationFactoryClassProvider::FeatureName);
61 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
63 Перебор — for (const IClothingSimulationFactoryClassProvider* const ClassProvider : ClassProviders)
65   Если (ClassProvider)
67     Объявляет — const TSubclassOf<UClothingSimulationFactory> ClothingSimulationFactoryClass = ClassProvider->GetClothingSimulationFactoryClass();
68     Объявляет — UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationFactoryClass.GetDefaultObject();
69     Если (ClothingSimulationFactory && ClothingSimulationFactory->SupportsAsset(InAsset))
71       Возвращает ClothingSimulationFactory
76 Возвращает nullptr
```

<a id="sym-1186180"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 11 · function

```
FClothingSimulationInstance::FClothingSimulationInstance(USkeletalMeshComponent * SkeletalMeshComponent,const FFactoryAssetGroup & FactoryAssetGroup)
```

AST · строки 11–37

```
12 Инициализирует — : ClothingSimulation(static_cast<const UClothingSimulationFactory*>(FactoryAssetGroup.ClothingSimulationFactory)->CreateSimulation()) // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") , ClothingSimulationContext(ClothingSimulation ? ClothingSimulation->CreateContext() : nullptr) , ClothingSimulationInteractor(static_cast<const UClothingSimulationFactory*>(FactoryAssetGroup.ClothingSimulationFactory)->SupportsRuntimeInteraction() ? FactoryAssetGroup.ClothingSimulationFactory->CreateInteractor() : nullptr) , ClothingSimulationFactory(FactoryAssetGroup.ClothingSimulationFactory)
17 Вызывает check(ClothingSimulation)
18 Вызывает ClothingSimulation->Initialize()
20 Объявляет — constexpr bool bIsInitialization = true;
21 Вызывает FillContextAndPrepareTick(SkeletalMeshComponent, 0.f, bIsInitialization)
23 Цикл — for (int32 ClothingAssetIndex = 0; ClothingAssetIndex < FactoryAssetGroup.ClothingAssets.Num(); ++ClothingAssetIndex)
25   Если (const UClothingAssetBase* const ClothingAsset = FactoryAssetGroup.ClothingAssets[ClothingAssetIndex])
27     Вызывает ClothingSimulation->CreateActor(SkeletalMeshComponent, ClothingAsset, ClothingAssetIndex)
29     Если (ClothingSimulationInteractor)
31       Вызывает ClothingSimulationInteractor->CreateClothingInteractor(ClothingAsset, ClothingAssetIndex)
32       Вызывает ClothingSimulationInteractor->Sync(ClothingSimulation, ClothingSimulationContext)
36 Вызывает ClothingSimulation->EndCreateActor()
```

<a id="sym-1186181"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 39 · prototype

```
FClothingSimulationInstance::FClothingSimulationInstance()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186182"></a>

## FClothingSimulationInstance::~FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 41 · function

```
FClothingSimulationInstance::~FClothingSimulationInstance()
```

AST · строки 41–56

```
43 Если (ClothingSimulation)
45   Если (ClothingSimulationContext)
47     Вызывает ClothingSimulation->DestroyContext(ClothingSimulationContext)
49   Вызывает ClothingSimulation->DestroyActors()
50   Вызывает ClothingSimulation->Shutdown()
51   Если (ClothingSimulationFactory)
53     Вызывает ClothingSimulationFactory->DestroySimulation(ClothingSimulation)
```

<a id="sym-1186183"></a>

## FClothingSimulationInstance::RemoveAllClothingActors

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 58 · function

```
void FClothingSimulationInstance::RemoveAllClothingActors()
```

AST · строки 58–65

```
60 Если (ClothingSimulationInteractor)
62   Вызывает ClothingSimulationInteractor->DestroyClothingInteractors()
64 Вызывает ClothingSimulation->DestroyActors()
```

<a id="sym-1186184"></a>

## FClothingSimulationInstance::SyncClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 67 · function

```
void FClothingSimulationInstance::SyncClothingInteractor()
```

AST · строки 67–73

```
69 Если (ClothingSimulationInteractor && ClothingSimulation->ShouldSimulateLOD(CurrentOwnerLODIndex))
71   Вызывает ClothingSimulationInteractor->Sync(ClothingSimulation, ClothingSimulationContext)
```

<a id="sym-1186185"></a>

## FClothingSimulationInstance::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInstance.cpp, строка 75 · function

```
void FClothingSimulationInstance::FillContextAndPrepareTick(const USkeletalMeshComponent * OwnerComponent,float DeltaTime,bool bIsInitialization)
```

AST · строки 75–83

```
77 Если (!bIsInitialization)
79   Записывает в CurrentOwnerLODIndex значение OwnerComponent ? OwnerComponent->GetPredictedLODLevel() : INDEX_NONE
81 Объявляет — const bool bForceTeleportResetOnly = !bIsInitialization && !ClothingSimulation->ShouldSimulateLOD(CurrentOwnerLODIndex);
82 Вызывает ClothingSimulation->FillContextAndPrepareTick(OwnerComponent, DeltaTime, ClothingSimulationContext, bIsInitialization, bForceTeleportResetOnly)
```

<a id="sym-1186186"></a>

## UClothingSimulationInteractor::CreateClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInteractor.cpp, строка 9 · function

```
void UClothingSimulationInteractor::CreateClothingInteractor(const UClothingAssetBase * ClothingAsset,int32 ClothingId)
```

AST · строки 9–20

```
11 Если (ClothingAsset)
13   Если (UClothingInteractor* const ClothingInteractor = CreateClothingInteractor())
15     Записывает в ClothingInteractor->ClothingId значение ClothingId
17     Вызывает ClothingInteractors.Emplace(ClothingAsset->GetName(), ClothingInteractor)
```

<a id="sym-1186187"></a>

## UClothingSimulationInteractor::DestroyClothingInteractors

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInteractor.cpp, строка 22 · function

```
void UClothingSimulationInteractor::DestroyClothingInteractors()
```

Передаёт управление ClothingInteractors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ClothingInteractors.Reset()
```

<a id="sym-1186188"></a>

## UClothingSimulationInteractor::GetClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInteractor.cpp, строка 27 · function

```
UClothingInteractor * UClothingSimulationInteractor::GetClothingInteractor(const FName ClothingAssetName) const
```

AST · строки 27–36

```
29 Если (const TObjectPtr<UClothingInteractor>* ClothingInteractor = ClothingInteractors.Find(ClothingAssetName))
31   Возвращает *ClothingInteractor
35 Возвращает UClothingInteractor::StaticClass()->GetDefaultObject<UClothingInteractor>()
```

<a id="sym-1186189"></a>

## UClothingSimulationInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInteractor.cpp, строка 38 · function

```
void UClothingSimulationInteractor::Sync(IClothingSimulationInterface * Simulation,const IClothingSimulationContext * Context)
```

AST с фрагментами · строки 38–74

```
40 Если (Simulation)
42   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") if (Simulation->DynamicCastToIClothingSimulation())
45   Вызывает Sync(Simulation->DynamicCastToIClothingSimulation(), Context)
46   Завершает вызов без значения
48   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS LastNumCloths = Simulation->GetNumCloths();
51   Записывает в LastNumKinematicParticles значение Simulation->GetNumKinematicParticles()
52   Записывает в LastNumDynamicParticles значение Simulation->GetNumDynamicParticles()
53   Записывает в LastNumIterations значение Simulation->GetNumIterations()
54   Записывает в LastNumSubsteps значение Simulation->GetNumSubsteps()
55   Записывает в LastSimulationTime значение Simulation->GetSimulationTime()
57   Перебор — for (const TPair<FName, TObjectPtr<UClothingInteractor>>& ClothingInteractor : UClothingSimulationInteractor::ClothingInteractors)
59     Если (ClothingInteractor.Value)
61       Вызывает ClothingInteractor.Value->Sync(Simulation)
65 Иначе
67   Записывает в LastNumCloths значение 0
68   Записывает в LastNumKinematicParticles значение 0
69   Записывает в LastNumDynamicParticles значение 0
70   Записывает в LastNumIterations значение 0
71   Записывает в LastNumSubsteps значение 0
72   Записывает в LastSimulationTime значение 0.f
```

<a id="sym-1186190"></a>

## UClothingSimulationInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInteractor.cpp, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UClothingSimulationInteractor::Sync(IClothingSimulation * Simulation,IClothingSimulationContext *)
```

AST · строки 78–97

```
80 Если (Simulation)
82   Записывает в LastNumCloths значение Simulation->GetNumCloths()
83   Записывает в LastNumKinematicParticles значение Simulation->GetNumKinematicParticles()
84   Записывает в LastNumDynamicParticles значение Simulation->GetNumDynamicParticles()
85   Записывает в LastNumIterations значение Simulation->GetNumIterations()
86   Записывает в LastNumSubsteps значение Simulation->GetNumSubsteps()
87   Записывает в LastSimulationTime значение Simulation->GetSimulationTime()
89   Перебор — for (const auto& ClothingInteractor : UClothingSimulationInteractor::ClothingInteractors)
91     Если (ClothingInteractor.Value)
93       Вызывает ClothingInteractor.Value->Sync(static_cast<IClothingSimulationInterface*>(Simulation))
```

<a id="sym-1186191"></a>

## IClothingSimulationContext::IClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 9 · prototype

```
IClothingSimulationContext::IClothingSimulationContext()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186192"></a>

## IClothingSimulationContext::~IClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 10 · prototype

```
IClothingSimulationContext::~IClothingSimulationContext()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186193"></a>

## IClothingSimulationInterface::IClothingSimulationInterface

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 16 · prototype

```
IClothingSimulationInterface::IClothingSimulationInterface()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186194"></a>

## IClothingSimulationInterface::~IClothingSimulationInterface

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 17 · prototype

```
IClothingSimulationInterface::~IClothingSimulationInterface()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186195"></a>

## IClothingSimulation::IClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 23 · function

```
IClothingSimulation::IClothingSimulation()
```

AST с фрагментами · строки 23–28

```
25 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsLegacyInterface = true;
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186196"></a>

## IClothingSimulation::~IClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationInterface.cpp, строка 29 · prototype

```
IClothingSimulation::~IClothingSimulation()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186197"></a>

## UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSimulationTeleportHelpers.cpp, строка 14 · function

```
EClothingTeleportMode UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport(EClothingTeleportMode CurrentTeleportMode,const FMatrix & CurRootBoneMat,const FMatrix & PrevRootBoneMat,bool bResetAfterTeleport,float ClothTeleportDistThresholdSquared,float ClothTeleportCosineThresholdInRad)
```

AST · строки 14–66

```
16 Объявляет — EClothingTeleportMode ClothTeleportMode = CurrentTeleportMode;
19 Объявляет — bool bResetAfterTeleportOverride;
20 Объявляет — float ClothTeleportDistThresholdSquaredOverride;
21 Объявляет — float ClothTeleportCosineThresholdInRadOverride;
23 Если (CVarClothTeleportOverride.GetValueOnGameThread())
25   Записывает в bResetAfterTeleportOverride значение CVarClothResetAfterTeleport.GetValueOnGameThread()
26   Объявляет — const float TeleportDistanceThresholdOverride = CVarClothTeleportDistanceThreshold.GetValueOnGameThread();
27   Записывает в ClothTeleportDistThresholdSquaredOverride значение TeleportDistanceThresholdOverride > 0.f ? FMath::Square(TeleportDistanceThresholdOverride) : 0.f
28   Объявляет — const float TeleportRotationThresholdOverride = CVarClothTeleportRotationThreshold.GetValueOnGameThread();
29   Записывает в ClothTeleportCosineThresholdInRadOverride значение FMath::Cos(FMath::DegreesToRadians(TeleportRotationThresholdOverride))
31 Иначе
33   Записывает в bResetAfterTeleportOverride значение bResetAfterTeleport
34   Записывает в ClothTeleportDistThresholdSquaredOverride значение ClothTeleportDistThresholdSquared
35   Записывает в ClothTeleportCosineThresholdInRadOverride значение ClothTeleportCosineThresholdInRad
40 Если (ClothTeleportDistThresholdSquaredOverride > 0 && ClothTeleportMode == EClothingTeleportMode::None)
42   Объявляет — float DistSquared = FVector::DistSquared(PrevRootBoneMat.GetOrigin(), CurRootBoneMat.GetOrigin());
43   Если (DistSquared > ClothTeleportDistThresholdSquaredOverride)
45     Записывает в ClothTeleportMode значение bResetAfterTeleportOverride ? EClothingTeleportMode::TeleportAndReset : EClothingTeleportMode::Teleport
51 Если (ClothTeleportCosineThresholdInRadOverride < 1 && ClothTeleportMode == EClothingTeleportMode::None)
55   Объявляет — FMatrix AInvB = CurRootBoneMat * PrevRootBoneMat.InverseFast();
56   Объявляет — float Trace = AInvB.M[0][0] + AInvB.M[1][1] + AInvB.M[2][2];
57   Объявляет — float CosineTheta = (Trace - 1.0f) / 2.0f;
59   Если (CosineTheta < ClothTeleportCosineThresholdInRadOverride)
61     Записывает в ClothTeleportMode значение bResetAfterTeleportOverride ? EClothingTeleportMode::TeleportAndReset : EClothingTeleportMode::Teleport
65 Возвращает ClothTeleportMode
```

<a id="sym-1186198"></a>

## IMPLEMENT_MODULE

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSystemRuntimeInterfaceModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FClothingSystemRuntimeInterfaceModule,ClothingSystemRuntimeInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1186199"></a>

## FClothingSystemRuntimeInterfaceModule::FClothingSystemRuntimeInterfaceModule

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSystemRuntimeInterfaceModule.cpp, строка 8 · function

```
FClothingSystemRuntimeInterfaceModule::FClothingSystemRuntimeInterfaceModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1186200"></a>

## FClothingSystemRuntimeInterfaceModule::StartupModule

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSystemRuntimeInterfaceModule.cpp, строка 12 · function

```
void FClothingSystemRuntimeInterfaceModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1186201"></a>

## FClothingSystemRuntimeInterfaceModule::ShutdownModule

Source/Runtime/ClothingSystemRuntimeInterface/Private/ClothingSystemRuntimeInterfaceModule.cpp, строка 16 · function

```
void FClothingSystemRuntimeInterfaceModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1186202"></a>

## FClothCollisionData::Reset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionData.h, строка 17 · prototype

```
UE_API void FClothCollisionData::Reset()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186164)

<a id="sym-1186203"></a>

## FClothCollisionData::Append

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionData.h, строка 19 · prototype

```
UE_API void FClothCollisionData::Append(const FClothCollisionData & InOther)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186165)

<a id="sym-1186204"></a>

## FClothCollisionData::AppendTransformed

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionData.h, строка 21 · prototype

```
UE_API void FClothCollisionData::AppendTransformed(const FClothCollisionData & InOther,const TArray<FTransform> & BoneTransforms)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186166)

<a id="sym-1186205"></a>

## FClothCollisionData::AppendUnique

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionData.h, строка 27 · prototype

```
UE_API void FClothCollisionData::AppendUnique(const FClothCollisionData & InOther)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186167)

Комментарий исходника

```
Append collision data, but only the individual collision elements that don't already exist as to avoid duplicates.
@Note This is an expensive operation and therefore it is best to call Append() on the first batch of collision data to merge right after a Reset().
```

<a id="sym-1186206"></a>

## FClothCollisionData::IsEmpty

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionData.h, строка 29 · function

```
bool FClothCollisionData::IsEmpty() const
```

AST · строки 29–32

```
31 Возвращает Spheres.IsEmpty() && SphereConnections.IsEmpty() && Convexes.IsEmpty() && Boxes.IsEmpty() && ExtrudedTaperedCapsules.IsEmpty()
31 Операция — ;
```

<a id="sym-1186207"></a>

## FClothCollisionPrim_Sphere::FClothCollisionPrim_Sphere

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 17 · function

```
FClothCollisionPrim_Sphere::FClothCollisionPrim_Sphere(float InRadius=0.0f,const FVector & InLocalPosition=FVector::ZeroVector,int32 InBoneIndex=INDEX_NONE)
```

AST · строки 17–21

```
18 Инициализирует — : BoneIndex(InBoneIndex) , Radius(InRadius) , LocalPosition(InLocalPosition)
21 Пустое тело функции.
```

<a id="sym-1186208"></a>

## FClothCollisionPrim_Sphere::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 23 · function

```
bool FClothCollisionPrim_Sphere::operator ==(const FClothCollisionPrim_Sphere & Other) const
```

AST · строки 23–29

```
25 Возвращает BoneIndex == Other.BoneIndex && FMath::IsNearlyEqual(Radius, Other.Radius) && LocalPosition.Equals(Other.LocalPosition)
```

<a id="sym-1186209"></a>

## FClothCollisionPrim_SphereConnection::FClothCollisionPrim_SphereConnection

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 49 · function

```
FClothCollisionPrim_SphereConnection::FClothCollisionPrim_SphereConnection(int32 SphereIndex0=INDEX_NONE,int32 SphereIndex1=INDEX_NONE,const FVector & InOneSidedPlaneNormal=FVector::ZeroVector)
```

AST · строки 49–54

```
51 Записывает в SphereIndices[0] значение SphereIndex0
52 Записывает в SphereIndices[1] значение SphereIndex1
53 Записывает в OneSidedPlaneNormal значение InOneSidedPlaneNormal
```

<a id="sym-1186210"></a>

## FClothCollisionPrim_SphereConnection::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 56 · function

```
bool FClothCollisionPrim_SphereConnection::operator ==(const FClothCollisionPrim_SphereConnection & Other) const
```

AST · строки 56–62

```
58 Возвращает SphereIndices[0] == Other.SphereIndices[0] && SphereIndices[1] == Other.SphereIndices[1] && OneSidedPlaneNormal == Other.OneSidedPlaneNormal
```

<a id="sym-1186211"></a>

## FClothCollisionPrim_ConvexFace::FClothCollisionPrim_ConvexFace

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 78 · function

```
FClothCollisionPrim_ConvexFace::FClothCollisionPrim_ConvexFace()
```

AST · строки 78–78

```
78 Инициализирует — : Plane(ForceInit)
78 Пустое тело функции.
```

<a id="sym-1186212"></a>

## FClothCollisionPrim_ConvexFace::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 80 · function

```
bool FClothCollisionPrim_ConvexFace::operator ==(const FClothCollisionPrim_ConvexFace & Other) const
```

AST · строки 80–83

```
82 Возвращает Plane.Equals(Other.Plane) && Indices == Other.Indices
```

<a id="sym-1186213"></a>

## FClothCollisionPrim_Convex::FClothCollisionPrim_Convex

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 102 · function

```
FClothCollisionPrim_Convex::FClothCollisionPrim_Convex()
```

AST · строки 102–104

```
103 Инициализирует — : BoneIndex(INDEX_NONE)
104 Пустое тело функции.
```

<a id="sym-1186214"></a>

## FClothCollisionPrim_Convex::FClothCollisionPrim_Convex

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 106 · function

```
FClothCollisionPrim_Convex::FClothCollisionPrim_Convex(TArray<FClothCollisionPrim_ConvexFace> && InFaces,TArray<FVector> && InSurfacePoints,int32 InBoneIndex=INDEX_NONE,const FVector & InLocalPosition=FVector::ZeroVector,const FQuat & InLocalRotation=FQuat::Identity)
```

AST · строки 106–117

```
112 Инициализирует — : Faces(InFaces) , SurfacePoints(InSurfacePoints) , LocalPosition(InLocalPosition) , LocalRotation(InLocalRotation) , BoneIndex(InBoneIndex)
117 Пустое тело функции.
```

<a id="sym-1186215"></a>

## FClothCollisionPrim_Convex::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 119 · function

```
bool FClothCollisionPrim_Convex::operator ==(const FClothCollisionPrim_Convex & Other) const
```

AST · строки 119–137

```
121 Если (BoneIndex == Other.BoneIndex && LocalPosition == Other.LocalPosition && LocalRotation == Other.LocalRotation && Faces == Other.Faces && SurfacePoints.Num() == Other.SurfacePoints.Num())
127   Цикл — for (int32 Index = 0; Index < SurfacePoints.Num(); ++Index)
129     Если (!SurfacePoints[Index].Equals(Other.SurfacePoints[Index]))
131       Возвращает false
134   Возвращает true
136 Возвращает false
```

<a id="sym-1186216"></a>

## FClothCollisionPrim_Box::FClothCollisionPrim_Box

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 166 · function

```
FClothCollisionPrim_Box::FClothCollisionPrim_Box(const FVector & InLocalPosition=FVector::ZeroVector,const FQuat & InLocalRotation=FQuat::Identity,const FVector & InHalfExtents=FVector::ZeroVector,int32 InBoneIndex=INDEX_NONE)
```

AST · строки 166–175

```
171 Инициализирует — : LocalPosition(InLocalPosition) , LocalRotation(InLocalRotation) , HalfExtents(InHalfExtents) , BoneIndex(InBoneIndex)
175 Пустое тело функции.
```

<a id="sym-1186217"></a>

## FClothCollisionPrim_Box::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 177 · function

```
bool FClothCollisionPrim_Box::operator ==(const FClothCollisionPrim_Box & Other) const
```

AST · строки 177–184

```
179 Возвращает BoneIndex == Other.BoneIndex && LocalPosition.Equals(Other.LocalPosition) && LocalRotation.Equals(Other.LocalRotation) && HalfExtents.Equals(Other.HalfExtents)
```

<a id="sym-1186218"></a>

## FClothCollisionPrim_ExtrudedTaperedCapsule::FClothCollisionPrim_ExtrudedTaperedCapsule

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 205 · function

```
FClothCollisionPrim_ExtrudedTaperedCapsule::FClothCollisionPrim_ExtrudedTaperedCapsule(const FVector & InLocalPosition=FVector::ZeroVector,const FQuat & InLocalRotation=FQuat::Identity,float InLength=0.f,float InWidth=0.f,float InRadius1=0.f,float InRadius2=0.f,int32 InBoneIndex=INDEX_NONE)
```

AST · строки 205–221

```
213 Инициализирует — : LocalPosition(InLocalPosition) , LocalRotation(InLocalRotation) , Length(InLength) , Width(InWidth) , Radius1(InRadius1) , Radius2(InRadius2) , BoneIndex(InBoneIndex)
220 Пустое тело функции.
```

<a id="sym-1186219"></a>

## FClothCollisionPrim_ExtrudedTaperedCapsule::operator ==

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothCollisionPrim.h, строка 223 · function

```
bool FClothCollisionPrim_ExtrudedTaperedCapsule::operator ==(const FClothCollisionPrim_ExtrudedTaperedCapsule & Other) const
```

AST · строки 223–233

```
225 Возвращает BoneIndex == Other.BoneIndex && LocalPosition.Equals(Other.LocalPosition) && LocalRotation.Equals(Other.LocalRotation) && Length == Other.Length && Width == Other.Width && Radius1 == Other.Radius1 && Radius2 == Other.Radius2
```

<a id="sym-1186220"></a>

## UClothConfigBase::UClothConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 22 · prototype

```
UClothConfigBase::UClothConfigBase()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186168)

<a id="sym-1186221"></a>

## UClothConfigBase::~UClothConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 23 · prototype

```
UClothConfigBase::~UClothConfigBase()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186169)

<a id="sym-1186222"></a>

## UClothConfigBase::NeedsSelfCollisionData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 26 · prototype

```
bool UClothConfigBase::NeedsSelfCollisionData() const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186223"></a>

## UClothConfigBase::NeedsInverseMasses

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 30 · prototype

```
bool UClothConfigBase::NeedsInverseMasses() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186224"></a>

## UClothConfigBase::NeedsNumInfluences

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 34 · prototype

```
bool UClothConfigBase::NeedsNumInfluences() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186225"></a>

## UClothConfigBase::NeedsTethers

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 38 · prototype

```
bool UClothConfigBase::NeedsTethers() const
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186226"></a>

## UClothConfigBase::GetSelfCollisionRadius

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 42 · prototype

```
float UClothConfigBase::GetSelfCollisionRadius() const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186227"></a>

## UClothConfigBase::TethersUseGeodesicDistance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 46 · prototype

```
bool UClothConfigBase::TethersUseGeodesicDistance() const
```

Явное объявление · строки 46–46

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186228"></a>

## UDEPRECATED_ClothSharedSimConfigBase::UDEPRECATED_ClothSharedSimConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 59 · function

```
UDEPRECATED_ClothSharedSimConfigBase::UDEPRECATED_ClothSharedSimConfigBase()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1186229"></a>

## UDEPRECATED_ClothSharedSimConfigBase::~UDEPRECATED_ClothSharedSimConfigBase

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 60 · prototype

```
UDEPRECATED_ClothSharedSimConfigBase::~UDEPRECATED_ClothSharedSimConfigBase()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186230"></a>

## UDEPRECATED_ClothSharedSimConfigBase::Migrate

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothConfigBase.h, строка 65 · function

```
UClothConfigBase * UDEPRECATED_ClothSharedSimConfigBase::Migrate()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-1186231"></a>

## UClothPhysicalMeshDataBase_Legacy::UClothPhysicalMeshDataBase_Legacy

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 30 · prototype

```
UClothPhysicalMeshDataBase_Legacy::UClothPhysicalMeshDataBase_Legacy()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186170)

<a id="sym-1186232"></a>

## UClothPhysicalMeshDataBase_Legacy::~UClothPhysicalMeshDataBase_Legacy

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 31 · prototype

```
UClothPhysicalMeshDataBase_Legacy::~UClothPhysicalMeshDataBase_Legacy()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186171)

<a id="sym-1186233"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArray

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 34 · prototype

```
TArray<float> * UClothPhysicalMeshDataBase_Legacy::GetFloatArray(const uint32 Id) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186172)

Комментарий исходника

```
Retrieve a registered vertex weight array by unique @param Id.
```

<a id="sym-1186234"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArrayIds

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 37 · prototype

```
TArray<uint32> UClothPhysicalMeshDataBase_Legacy::GetFloatArrayIds() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186173)

Комментарий исходника

```
Get ids for all registered weight arrays.
```

<a id="sym-1186235"></a>

## UClothPhysicalMeshDataBase_Legacy::GetFloatArrays

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 40 · prototype

```
TArray<TArray<float> * > UClothPhysicalMeshDataBase_Legacy::GetFloatArrays() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186174)

Комментарий исходника

```
Get all registered weight arrays.
```

<a id="sym-1186236"></a>

## UClothPhysicalMeshDataBase_Legacy::RegisterFloatArray

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothPhysicalMeshDataBase_Legacy.h, строка 44 · prototype

```
void UClothPhysicalMeshDataBase_Legacy::RegisterFloatArray(const uint32 Id,TArray<float> * Array)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186175)

Комментарий исходника

```
Register an @param Array keyed by a unique @param Id.
```

<a id="sym-1186237"></a>

## FClothVertBoneData::FClothVertBoneData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothVertBoneData.h, строка 13 · function

```
FClothVertBoneData::FClothVertBoneData()
```

AST · строки 13–18

```
14 Инициализирует — : NumInfluences(0)
16 Вызывает FMemory::Memset(BoneIndices, (uint8)INDEX_NONE, sizeof(BoneIndices))
17 Вызывает FMemory::Memset(BoneWeights, 0, sizeof(BoneWeights))
```

<a id="sym-1186238"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 20 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogClothingAsset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1186239"></a>

## UClothingAssetBase::BindToSkeletalMesh

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 41 · prototype

```
bool UClothingAssetBase::BindToSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex,const int32 InAssetLodIndex)
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186240"></a>

## UClothingAssetBase::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 52 · prototype

```
void UClothingAssetBase::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex)
```

Комментарий исходника

```
Unbind Clothing Data from the specified Skeletal Mesh LOD sections.
If MeshLodIndex is INDEX_NONE, the Clothing Data will get unbound from all LODs and all sections (ignoring SectionIndex in this case).
If SectionIndex is INDEX_NONE, the Clothing Data will get unbound from all sections of the specified LOD.
@param InSkelMesh The Skeletal Mesh to unbind the Clothing Data from.
@param InMeshLodIndex Mesh LOD to remove this asset from (could still be bound to other LODs), or INDEX_NONE to unbind all LODs.
@param InSectionIndex The Skeletal Mesh section to unbind, or INDEX_NONE to unbind all sections.
```

<a id="sym-1186241"></a>

## UClothingAssetBase::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 58 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UClothingAssetBase::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1186242"></a>

## UClothingAssetBase::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 61 · function

```
void UClothingAssetBase::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1186243"></a>

## UClothingAssetBase::UpdateAllLODBiasMappings

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 67 · prototype

```
void UClothingAssetBase::UpdateAllLODBiasMappings(USkeletalMesh * SkeletalMesh)
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186244"></a>

## UClothingAssetBase::GetSimulationMesh

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 78 · prototype

```
void UClothingAssetBase::GetSimulationMesh(const int32 InMeshLodIndex,TArray<FVector3f> & OutPositions,TArray<uint32> & OutIndices,TArray<float> & OutMaxDistances) const
```

Явное объявление · строки 78–78

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186245"></a>

## UClothingAssetBase::AddNewLod

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 83 · function

```
int32 UClothingAssetBase::AddNewLod()
```

AST · строки 83–86

```
85 Возвращает INDEX_NONE
```

<a id="sym-1186246"></a>

## UClothingAssetBase::BuildLodTransitionData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 94 · function

```
void UClothingAssetBase::BuildLodTransitionData()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1186247"></a>

## UClothingAssetBase::GetStats

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 101 · function

```
TArray<TPair<FText,FText>> UClothingAssetBase::GetStats() const
```

AST · строки 101–104

```
103 Возвращает {}
```

<a id="sym-1186248"></a>

## UClothingAssetBase::GetSkinnedAssetDependency

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 111 · function

```
USkinnedAsset * UClothingAssetBase::GetSkinnedAssetDependency() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–111

```
111 Возвращает nullptr
```

<a id="sym-1186249"></a>

## UClothingAssetBase::PostInitProperties

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 115 · prototype

```
UE_API void UClothingAssetBase::PostInitProperties()
```

Комментарий исходника

```
Make sure the object is transactional.
```

<a id="sym-1186250"></a>

## UClothingAssetBase::InvalidateAllCachedData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 125 · function

```
void UClothingAssetBase::InvalidateAllCachedData()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1186251"></a>

## UClothingAssetBase::RefreshBoneMapping

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 134 · prototype

```
void UClothingAssetBase::RefreshBoneMapping(USkeletalMesh * InSkelMesh)
```

Явное объявление · строки 134–134

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186252"></a>

## UClothingAssetBase::IsValid

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 138 · function

```
bool UClothingAssetBase::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–141

```
140 Возвращает true
```

<a id="sym-1186253"></a>

## UClothingAssetBase::IsValidLod

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 145 · function

```
bool UClothingAssetBase::IsValidLod(int32 InLodIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–148

```
147 Возвращает false
```

<a id="sym-1186254"></a>

## UClothingAssetBase::GetNumLods

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 152 · function

```
int32 UClothingAssetBase::GetNumLods() const
```

AST · строки 152–155

```
154 Возвращает 0
```

<a id="sym-1186255"></a>

## UClothingAssetBase::PostUpdateAllAssets

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 158 · prototype

```
void UClothingAssetBase::PostUpdateAllAssets()
```

Явное объявление · строки 158–158

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186256"></a>

## UClothingAssetBase::GetAssetGuid

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 162 · function

```
const FGuid & UClothingAssetBase::GetAssetGuid() const
```

Границы Ctags · строки 162–165

```
164 Возвращает AssetGuid
```

<a id="sym-1186257"></a>

## UClothingAssetBase::WarningNotification

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingAssetBase.h, строка 174 · prototype

```
UE_API void UClothingAssetBase::WarningNotification(const FText & Text)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186177)

Комментарий исходника

```
Warn using slate's notification manager. Use this method to notify binding issues back to the user.
```

<a id="sym-1186258"></a>

## IClothingSimulationFactoryClassProvider::GetClothingSimulationFactoryClass

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 38 · prototype

```
TSubclassOf<class UClothingSimulationFactory> IClothingSimulationFactoryClassProvider::GetClothingSimulationFactoryClass() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186259"></a>

## UClothingSimulationFactory::GetDefaultClothingSimulationFactoryClass

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 49 · prototype

```
UE_API TSubclassOf<class UClothingSimulationFactory> UClothingSimulationFactory::GetDefaultClothingSimulationFactoryClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1186260"></a>

## UClothingSimulationFactory::GetClothingSimulationFactory

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 54 · prototype

```
UE_API UClothingSimulationFactory * UClothingSimulationFactory::GetClothingSimulationFactory(const UClothingAssetBase * InAsset)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186179)

Комментарий исходника

```
Return the clothing simulation factory for the specified asset.
Calls SupportsAsset() internally.
If multiple simulation support the specified asset type then this returns the first one registered through IClothingSimulationFactoryClassProvider.
```

<a id="sym-1186261"></a>

## UClothingSimulationFactory::CreateSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 57 · function

```
IClothingSimulationInterface * UClothingSimulationFactory::CreateSimulation() const
```

AST с фрагментами · строки 57–62

```
59 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return const_cast<UClothingSimulationFactory*>(this)->CreateSimulation();
61 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186262"></a>

## UClothingSimulationFactory::CreateSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 66 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulation * UClothingSimulationFactory::CreateSimulation()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–69

```
68 Возвращает nullptr
```

<a id="sym-1186263"></a>

## UClothingSimulationFactory::DestroySimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 73 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UClothingSimulationFactory::DestroySimulation(IClothingSimulationInterface * InSimulation) const
```

AST с фрагментами · строки 73–81

```
75 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ensureMsgf(InSimulation && InSimulation->DynamicCastToIClothingSimulation(), TEXT("DestroySimulation(IClothingSimulationInterface*) must be implemented from 5.7, as the function will become pure virtual.")))
78 Вызывает const_cast<UClothingSimulationFactory*>(this)->DestroySimulation(InSimulation->DynamicCastToIClothingSimulation())
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186264"></a>

## UClothingSimulationFactory::DestroySimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 85 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UClothingSimulationFactory::DestroySimulation(IClothingSimulation * InSimulation)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1186265"></a>

## UClothingSimulationFactory::SupportsAsset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 90 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UClothingSimulationFactory::SupportsAsset(const UClothingAssetBase * InAsset) const
```

AST · строки 90–93

```
92 Возвращает const_cast<UClothingSimulationFactory*>(this)->SupportsAsset(InAsset)
```

<a id="sym-1186266"></a>

## UClothingSimulationFactory::SupportsAsset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 96 · function

```
bool UClothingSimulationFactory::SupportsAsset(UClothingAssetBase * InAsset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-1186267"></a>

## UClothingSimulationFactory::SupportsRuntimeInteraction

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 103 · function

```
bool UClothingSimulationFactory::SupportsRuntimeInteraction() const
```

AST с фрагментами · строки 103–108

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return const_cast<UClothingSimulationFactory*>(this)->SupportsRuntimeInteraction();
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186268"></a>

## UClothingSimulationFactory::SupportsRuntimeInteraction

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 111 · function

```
bool UClothingSimulationFactory::SupportsRuntimeInteraction()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1186269"></a>

## UClothingSimulationFactory::CreateInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 118 · prototype

```
UClothingSimulationInteractor * UClothingSimulationFactory::CreateInteractor()
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186270"></a>

## UClothingSimulationFactory::GetClothConfigClasses

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 122 · prototype

```
TArrayView<const TSubclassOf<UClothConfigBase>> UClothingSimulationFactory::GetClothConfigClasses() const
```

Явное объявление · строки 122–122

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186271"></a>

## UClothingSimulationFactory::GetWeightMapTargetEnum

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationFactory.h, строка 126 · prototype

```
const UEnum * UClothingSimulationFactory::GetWeightMapTargetEnum() const
```

Явное объявление · строки 126–126

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186272"></a>

## FClothingSimulationInstance::FFactoryAssetGroup::FFactoryAssetGroup

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 39 · function

```
FClothingSimulationInstance::FFactoryAssetGroup::FFactoryAssetGroup(UClothingSimulationFactory * InClothingSimulationFactory,const int32 NumTotalClothAssets)
```

AST · строки 39–44

```
40 Инициализирует — : ClothingSimulationFactory(InClothingSimulationFactory)
42 Вызывает check(ClothingSimulationFactory)
43 Вызывает ClothingAssets.SetNumZeroed(NumTotalClothAssets)
```

<a id="sym-1186273"></a>

## FClothingSimulationInstance::FFactoryAssetGroup::AddClothingAsset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 46 · function

```
void FClothingSimulationInstance::FFactoryAssetGroup::AddClothingAsset(const UClothingAssetBase * ClothingAsset,const int32 Index)
```

AST · строки 46–49

```
48 Записывает в ClothingAssets[Index] значение ClothingAsset
```

<a id="sym-1186274"></a>

## FClothingSimulationInstance::FFactoryAssetGroup::GetClothingSimulationFactory

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 51 · function

```
const UClothingSimulationFactory * FClothingSimulationInstance::FFactoryAssetGroup::GetClothingSimulationFactory() const
```

AST · строки 51–54

```
53 Возвращает ClothingSimulationFactory
```

<a id="sym-1186275"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 63 · prototype

```
UE_API FClothingSimulationInstance::FClothingSimulationInstance(USkeletalMeshComponent * SkeletalMeshComponent,const FFactoryAssetGroup & FactoryAssetGroup)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186180)

Комментарий исходника

```
Construct a new clothing simulation instance for the specified asset group and component.
```

<a id="sym-1186276"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 65 · prototype

```
UE_API FClothingSimulationInstance::FClothingSimulationInstance()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186181)

<a id="sym-1186277"></a>

## FClothingSimulationInstance::~FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 66 · prototype

```
UE_API FClothingSimulationInstance::~FClothingSimulationInstance()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186182)

<a id="sym-1186278"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 68 · prototype

```
FClothingSimulationInstance::FClothingSimulationInstance(const FClothingSimulationInstance &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186279"></a>

## FClothingSimulationInstance::FClothingSimulationInstance

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 69 · prototype

```
FClothingSimulationInstance::FClothingSimulationInstance(FClothingSimulationInstance &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186280"></a>

## FClothingSimulationInstance::operator =

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 70 · prototype

```
FClothingSimulationInstance & FClothingSimulationInstance::operator =(const FClothingSimulationInstance &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186281"></a>

## FClothingSimulationInstance::operator =

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 71 · prototype

```
FClothingSimulationInstance & FClothingSimulationInstance::operator =(FClothingSimulationInstance &&)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186282"></a>

## FClothingSimulationInstance::GetClothingSimulationFactory

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 74 · function

```
UClothingSimulationFactory * FClothingSimulationInstance::GetClothingSimulationFactory() const
```

AST · строки 74–77

```
76 Возвращает ClothingSimulationFactory
```

<a id="sym-1186283"></a>

## FClothingSimulationInstance::GetClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 80 · function

```
const IClothingSimulationInterface * FClothingSimulationInstance::GetClothingSimulation() const
```

AST · строки 80–83

```
82 Возвращает ClothingSimulation
```

<a id="sym-1186284"></a>

## FClothingSimulationInstance::GetClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 86 · function

```
IClothingSimulationInterface * FClothingSimulationInstance::GetClothingSimulation()
```

AST · строки 86–89

```
88 Возвращает ClothingSimulation
```

<a id="sym-1186285"></a>

## FClothingSimulationInstance::GetClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 92 · function

```
const IClothingSimulationContext * FClothingSimulationInstance::GetClothingSimulationContext() const
```

AST · строки 92–95

```
94 Возвращает ClothingSimulationContext
```

<a id="sym-1186286"></a>

## FClothingSimulationInstance::GetClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 98 · function

```
IClothingSimulationContext * FClothingSimulationInstance::GetClothingSimulationContext()
```

AST · строки 98–101

```
100 Возвращает ClothingSimulationContext
```

<a id="sym-1186287"></a>

## FClothingSimulationInstance::GetClothingSimulationInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 104 · function

```
UClothingSimulationInteractor * FClothingSimulationInstance::GetClothingSimulationInteractor() const
```

AST · строки 104–107

```
106 Возвращает ClothingSimulationInteractor
```

<a id="sym-1186288"></a>

## FClothingSimulationInstance::RemoveAllClothingActors

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 110 · prototype

```
UE_API void FClothingSimulationInstance::RemoveAllClothingActors()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186183)

Комментарий исходника

```
Remove all actors.
```

<a id="sym-1186289"></a>

## FClothingSimulationInstance::SyncClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 113 · prototype

```
UE_API void FClothingSimulationInstance::SyncClothingInteractor()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186184)

Комментарий исходника

```
Synchronize the simulation with the changes requested by the interactor.
```

<a id="sym-1186290"></a>

## FClothingSimulationInstance::HardResetSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 116 · function

```
void FClothingSimulationInstance::HardResetSimulation()
```

AST · строки 116–119

```
118 Вызывает ClothingSimulation->HardResetSimulation(static_cast<const IClothingSimulationContext*>(ClothingSimulationContext))
```

<a id="sym-1186291"></a>

## FClothingSimulationInstance::GetCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 123 · function

```
void FClothingSimulationInstance::GetCollisions(FClothCollisionData & Collisions,bool bIncludeExternal) const
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1186292"></a>

## FClothingSimulationInstance::AppendUniqueCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 127 · function

```
void FClothingSimulationInstance::AppendUniqueCollisions(FClothCollisionData & OutCollisions,bool bIncludeExternal) const
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1186293"></a>

## FClothingSimulationInstance::AddExternalCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 130 · function

```
void FClothingSimulationInstance::AddExternalCollisions(const FClothCollisionData & Collisions)
```

Передаёт управление ClothingSimulation->AddExternalCollisions с аргументами Collisions. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает ClothingSimulation->AddExternalCollisions(Collisions)
```

<a id="sym-1186294"></a>

## FClothingSimulationInstance::ClearExternalCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 136 · function

```
void FClothingSimulationInstance::ClearExternalCollisions()
```

Передаёт управление ClothingSimulation->ClearExternalCollisions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает ClothingSimulation->ClearExternalCollisions()
```

<a id="sym-1186295"></a>

## FClothingSimulationInstance::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 142 · prototype

```
UE_API void FClothingSimulationInstance::FillContextAndPrepareTick(const USkeletalMeshComponent * OwnerComponent,float DeltaTime,bool bIsInitialization)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186185)

Комментарий исходника

```
Fill the simulation context and do any other related game-thread initialization.
```

<a id="sym-1186296"></a>

## FClothingSimulationInstance::Simulate

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 145 · function

```
void FClothingSimulationInstance::Simulate()
```

AST · строки 145–155

```
147 Если (ClothingSimulation->ShouldSimulateLOD(CurrentOwnerLODIndex))
149   Вызывает ClothingSimulation->Simulate_AnyThread(static_cast<const IClothingSimulationContext*>(ClothingSimulationContext))
151 Иначе
153   Вызывает ClothingSimulation->ForceClothNextUpdateTeleportAndReset_AnyThread()
```

<a id="sym-1186297"></a>

## FClothingSimulationInstance::AppendSimulationData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 158 · function

```
void FClothingSimulationInstance::AppendSimulationData(TMap<int32,FClothSimulData> & CurrentSimulationData,const USkeletalMeshComponent * OwnerComponent,const USkinnedMeshComponent * LeaderPoseComponent) const
```

AST · строки 158–164

```
160 Если (ClothingSimulation->ShouldSimulateLOD(CurrentOwnerLODIndex))
162   Вызывает ClothingSimulation->AppendSimulationData(CurrentSimulationData, OwnerComponent, LeaderPoseComponent)
```

<a id="sym-1186298"></a>

## FClothingSimulationInstance::GetBounds

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInstance.h, строка 168 · function

```
FBoxSphereBounds FClothingSimulationInstance::GetBounds(const USkeletalMeshComponent * OwnerComponent) const
```

AST · строки 168–175

```
170 Если (ClothingSimulation->ShouldSimulateLOD(CurrentOwnerLODIndex))
172   Возвращает ClothingSimulation->GetBounds(OwnerComponent)
174 Возвращает FBoxSphereBounds(ForceInit)
```

<a id="sym-1186299"></a>

## UClothingInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 37 · function

```
void UClothingInteractor::Sync(IClothingSimulationInterface * Simulation)
```

AST с фрагментами · строки 37–45

```
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Simulation && Simulation->DynamicCastToIClothingSimulation())
42 Вызывает Sync(Simulation->DynamicCastToIClothingSimulation())
44 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186300"></a>

## UClothingInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 49 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UClothingInteractor::Sync(IClothingSimulation * Simulation)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1186301"></a>

## UClothingSimulationInteractor::CreateClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 70 · prototype

```
UE_API void UClothingSimulationInteractor::CreateClothingInteractor(const UClothingAssetBase * ClothingAsset,int32 ClothingId)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186186)

Комментарий исходника

```
Create a cloth specific interactor. Override either this method or the simpler CreateClothingInteractor method.
```

<a id="sym-1186302"></a>

## UClothingSimulationInteractor::DestroyClothingInteractors

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 73 · prototype

```
UE_API void UClothingSimulationInteractor::DestroyClothingInteractors()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186187)

Комментарий исходника

```
Destroy all interactors.
```

<a id="sym-1186303"></a>

## UClothingSimulationInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 83 · prototype

```
UE_API void UClothingSimulationInteractor::Sync(IClothingSimulationInterface * Simulation,const IClothingSimulationContext * Context)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186189)

Комментарий исходника

```
Sync the interactor with the clothing simulation to use any changes made on the next simulate.
This will be called at a time that is guaranteed to never overlap with the running simulation.
The simulation will have to be written in a way to pick up these changes on the next update.
Any inherited class must call this function to also Sync the ClothingInteractors.
```

<a id="sym-1186304"></a>

## UClothingSimulationInteractor::Sync

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 87 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void UClothingSimulationInteractor::Sync(IClothingSimulation * Simulation,IClothingSimulationContext * Context)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186190)

<a id="sym-1186305"></a>

## UClothingSimulationInteractor::PhysicsAssetUpdated

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 92 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UClothingSimulationInteractor::PhysicsAssetUpdated()
```

Явное объявление · строки 92–92

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186306"></a>

## UClothingSimulationInteractor::ClothConfigUpdated

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 97 · prototype

```
void UClothingSimulationInteractor::ClothConfigUpdated()
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186307"></a>

## UClothingSimulationInteractor::SetAnimDriveSpringStiffness

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 102 · prototype

```
void UClothingSimulationInteractor::SetAnimDriveSpringStiffness(float InStiffness)
```

Явное объявление · строки 102–102

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186308"></a>

## UClothingSimulationInteractor::EnableGravityOverride

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 107 · prototype

```
void UClothingSimulationInteractor::EnableGravityOverride(const FVector & InVector)
```

Явное объявление · строки 107–107

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186309"></a>

## UClothingSimulationInteractor::DisableGravityOverride

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 112 · prototype

```
void UClothingSimulationInteractor::DisableGravityOverride()
```

Явное объявление · строки 112–112

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186310"></a>

## UClothingSimulationInteractor::SetNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 117 · prototype

```
void UClothingSimulationInteractor::SetNumIterations(int32 NumIterations=1)
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186311"></a>

## UClothingSimulationInteractor::SetMaxNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 122 · prototype

```
void UClothingSimulationInteractor::SetMaxNumIterations(int32 MaxNumIterations=10)
```

Явное объявление · строки 122–122

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186312"></a>

## UClothingSimulationInteractor::SetNumSubsteps

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 127 · prototype

```
void UClothingSimulationInteractor::SetNumSubsteps(int32 NumSubsteps=1)
```

Явное объявление · строки 127–127

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1186313"></a>

## UClothingSimulationInteractor::GetNumCloths

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 134 · function

```
int32 UClothingSimulationInteractor::GetNumCloths() const
```

AST · строки 134–134

```
134 Возвращает LastNumCloths
```

<a id="sym-1186314"></a>

## UClothingSimulationInteractor::GetNumKinematicParticles

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 138 · function

```
int32 UClothingSimulationInteractor::GetNumKinematicParticles() const
```

AST · строки 138–138

```
138 Возвращает LastNumKinematicParticles
```

<a id="sym-1186315"></a>

## UClothingSimulationInteractor::GetNumDynamicParticles

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 142 · function

```
int32 UClothingSimulationInteractor::GetNumDynamicParticles() const
```

AST · строки 142–142

```
142 Возвращает LastNumDynamicParticles
```

<a id="sym-1186316"></a>

## UClothingSimulationInteractor::GetNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 149 · function

```
int32 UClothingSimulationInteractor::GetNumIterations() const
```

AST · строки 149–149

```
149 Возвращает LastNumIterations
```

<a id="sym-1186317"></a>

## UClothingSimulationInteractor::GetNumSubsteps

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 156 · function

```
int32 UClothingSimulationInteractor::GetNumSubsteps() const
```

AST · строки 156–156

```
156 Возвращает LastNumSubsteps
```

<a id="sym-1186318"></a>

## UClothingSimulationInteractor::GetSimulationTime

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 160 · function

```
float UClothingSimulationInteractor::GetSimulationTime() const
```

AST · строки 160–160

```
160 Возвращает LastSimulationTime
```

<a id="sym-1186319"></a>

## UClothingSimulationInteractor::GetClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 164 · prototype

```
UE_API UClothingInteractor * UClothingSimulationInteractor::GetClothingInteractor(const FName ClothingAssetName) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186188)

Комментарий исходника

```
Return a cloth interactor for this simulation.
```

<a id="sym-1186320"></a>

## UClothingSimulationInteractor::GetClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 167 · function

```
UClothingInteractor * UClothingSimulationInteractor::GetClothingInteractor(const FString & ClothingAssetName) const
```

AST · строки 167–170

```
169 Возвращает GetClothingInteractor(FName(ClothingAssetName))
```

<a id="sym-1186321"></a>

## UClothingSimulationInteractor::CreateClothingInteractor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInteractor.h, строка 178 · function

```
UClothingInteractor * UClothingSimulationInteractor::CreateClothingInteractor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–181

```
180 Возвращает nullptr
```

<a id="sym-1186322"></a>

## IClothingSimulationContext::IClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 22 · prototype

```
UE_API IClothingSimulationContext::IClothingSimulationContext()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186191)

<a id="sym-1186323"></a>

## IClothingSimulationContext::~IClothingSimulationContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 23 · prototype

```
UE_API IClothingSimulationContext::~IClothingSimulationContext()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186192)

<a id="sym-1186324"></a>

## IClothingSimulationInterface::IClothingSimulationInterface

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 37 · prototype

```
UE_API IClothingSimulationInterface::IClothingSimulationInterface()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186193)

<a id="sym-1186325"></a>

## IClothingSimulationInterface::~IClothingSimulationInterface

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 38 · prototype

```
UE_API IClothingSimulationInterface::~IClothingSimulationInterface()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186194)

<a id="sym-1186326"></a>

## IClothingSimulationInterface::CreateActor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 51 · prototype

```
void IClothingSimulationInterface::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * InAsset,int32 SimDataIndex)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186327"></a>

## IClothingSimulationInterface::EndCreateActor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 54 · prototype

```
void IClothingSimulationInterface::EndCreateActor()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186328"></a>

## IClothingSimulationInterface::CreateContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 57 · prototype

```
IClothingSimulationContext * IClothingSimulationInterface::CreateContext()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186329"></a>

## IClothingSimulationInterface::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 66 · prototype

```
void IClothingSimulationInterface::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186330"></a>

## IClothingSimulationInterface::Initialize

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 69 · prototype

```
void IClothingSimulationInterface::Initialize()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186331"></a>

## IClothingSimulationInterface::Shutdown

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 75 · prototype

```
void IClothingSimulationInterface::Shutdown()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186332"></a>

## IClothingSimulationInterface::ShouldSimulateLOD

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 81 · prototype

```
bool IClothingSimulationInterface::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186333"></a>

## IClothingSimulationInterface::Simulate_AnyThread

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 91 · prototype

```
void IClothingSimulationInterface::Simulate_AnyThread(const IClothingSimulationContext * InContext)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186334"></a>

## IClothingSimulationInterface::ForceClothNextUpdateTeleportAndReset_AnyThread

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 97 · prototype

```
void IClothingSimulationInterface::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186335"></a>

## IClothingSimulationInterface::HardResetSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 100 · prototype

```
void IClothingSimulationInterface::HardResetSimulation(const IClothingSimulationContext * InContext)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186336"></a>

## IClothingSimulationInterface::DestroyActors

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 103 · prototype

```
void IClothingSimulationInterface::DestroyActors()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186337"></a>

## IClothingSimulationInterface::DestroyContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 109 · prototype

```
void IClothingSimulationInterface::DestroyContext(IClothingSimulationContext * InContext)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186338"></a>

## IClothingSimulationInterface::AppendSimulationData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 118 · prototype

```
void IClothingSimulationInterface::AppendSimulationData(TMap<int32,FClothSimulData> & InOutData,const USkeletalMeshComponent * OwnerComponent,const USkinnedMeshComponent * OverrideComponent) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186339"></a>

## IClothingSimulationInterface::GetBounds

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 121 · prototype

```
FBoxSphereBounds IClothingSimulationInterface::GetBounds(const USkeletalMeshComponent * InOwnerComponent) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186340"></a>

## IClothingSimulationInterface::AddExternalCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 129 · prototype

```
void IClothingSimulationInterface::AddExternalCollisions(const FClothCollisionData & InData)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186341"></a>

## IClothingSimulationInterface::ClearExternalCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 136 · prototype

```
void IClothingSimulationInterface::ClearExternalCollisions()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186342"></a>

## IClothingSimulationInterface::GetCollisions

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 139 · function

```
void IClothingSimulationInterface::GetCollisions(FClothCollisionData & OutCollisions,bool bIncludeExternal=true) const
```

Границы Ctags · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1186343"></a>

## IClothingSimulationInterface::DynamicCastToIClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 144 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const IClothingSimulation * IClothingSimulationInterface::DynamicCastToIClothingSimulation() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186372)

<a id="sym-1186344"></a>

## IClothingSimulationInterface::DynamicCastToIClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 147 · prototype

```
IClothingSimulation * IClothingSimulationInterface::DynamicCastToIClothingSimulation()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186373)

<a id="sym-1186345"></a>

## IClothingSimulationInterface::GetNumCloths

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 151 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 IClothingSimulationInterface::GetNumCloths() const
```

AST · строки 151–151

```
151 Возвращает 0
```

<a id="sym-1186346"></a>

## IClothingSimulationInterface::GetNumKinematicParticles

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 153 · function

```
int32 IClothingSimulationInterface::GetNumKinematicParticles() const
```

AST · строки 153–153

```
153 Возвращает 0
```

<a id="sym-1186347"></a>

## IClothingSimulationInterface::GetNumDynamicParticles

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 155 · function

```
int32 IClothingSimulationInterface::GetNumDynamicParticles() const
```

AST · строки 155–155

```
155 Возвращает 0
```

<a id="sym-1186348"></a>

## IClothingSimulationInterface::GetNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 161 · function

```
int32 IClothingSimulationInterface::GetNumIterations() const
```

AST · строки 161–161

```
161 Возвращает 0
```

<a id="sym-1186349"></a>

## IClothingSimulationInterface::GetNumSubsteps

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 167 · function

```
int32 IClothingSimulationInterface::GetNumSubsteps() const
```

AST · строки 167–167

```
167 Возвращает 0
```

<a id="sym-1186350"></a>

## IClothingSimulationInterface::GetSimulationTime

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 169 · function

```
float IClothingSimulationInterface::GetSimulationTime() const
```

AST · строки 169–169

```
169 Возвращает 0.f
```

<a id="sym-1186351"></a>

## IClothingSimulationInterface::IsTeleported

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 171 · function

```
bool IClothingSimulationInterface::IsTeleported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1186352"></a>

## IClothingSimulation::IClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 183 · prototype

```
UE_API IClothingSimulation::IClothingSimulation()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186195)

<a id="sym-1186353"></a>

## IClothingSimulation::~IClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 184 · prototype

```
UE_API IClothingSimulation::~IClothingSimulation()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186196)

<a id="sym-1186354"></a>

## IClothingSimulation::CreateActor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 209 · function

```
void IClothingSimulation::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * InAsset,int32 SimDataIndex)
```

AST с фрагментами · строки 209–214

```
211 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateActor(InOwnerComponent, const_cast<UClothingAssetBase*>(InAsset), SimDataIndex);
213 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186355"></a>

## IClothingSimulation::CreateActor

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 217 · function

```
void IClothingSimulation::CreateActor(USkeletalMeshComponent * InOwnerComponent,UClothingAssetBase * InAsset,int32 SimDataIndex)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1186356"></a>

## IClothingSimulation::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 226 · function

```
void IClothingSimulation::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

AST с фрагментами · строки 226–231

```
228 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FillContext(const_cast<USkeletalMeshComponent*>(InComponent), InDeltaTime, InOutContext, bIsInitialization);
230 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186357"></a>

## IClothingSimulation::FillContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 234 · function

```
void IClothingSimulation::FillContext(USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization)
```

AST с фрагментами · строки 234–239

```
236 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FillContext(InComponent, InDeltaTime, InOutContext);
238 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186358"></a>

## IClothingSimulation::FillContext

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 241 · function

```
void IClothingSimulation::FillContext(USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext)
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1186359"></a>

## IClothingSimulation::ShouldSimulate

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 248 · function

```
bool IClothingSimulation::ShouldSimulate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-1186360"></a>

## IClothingSimulation::ShouldSimulateLOD

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 256 · function

```
bool IClothingSimulation::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

AST с фрагментами · строки 256–261

```
258 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ShouldSimulate();
260 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186361"></a>

## IClothingSimulation::Simulate_AnyThread

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 270 · function

```
void IClothingSimulation::Simulate_AnyThread(const IClothingSimulationContext * InContext)
```

AST с фрагментами · строки 270–275

```
272 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Simulate(const_cast<IClothingSimulationContext*>(InContext));
274 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186362"></a>

## IClothingSimulation::Simulate

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 278 · function

```
void IClothingSimulation::Simulate(IClothingSimulationContext * InContext)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1186363"></a>

## IClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 281 · function

```
void IClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-1186364"></a>

## IClothingSimulation::HardResetSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 284 · function

```
void IClothingSimulation::HardResetSimulation(const IClothingSimulationContext * InContext)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1186365"></a>

## IClothingSimulation::AppendSimulationData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 293 · function

```
void IClothingSimulation::AppendSimulationData(TMap<int32,FClothSimulData> & InOutData,const USkeletalMeshComponent * OwnerComponent,const USkinnedMeshComponent * OverrideComponent) const
```

AST с фрагментами · строки 293–298

```
295 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetSimulationData(InOutData, const_cast<USkeletalMeshComponent*>(OwnerComponent), const_cast<USkinnedMeshComponent*>(OverrideComponent));
297 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1186366"></a>

## IClothingSimulation::GetSimulationData

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 301 · function

```
void IClothingSimulation::GetSimulationData(TMap<int32,FClothSimulData> & OutData,USkeletalMeshComponent * InOwnerComponent,USkinnedMeshComponent * InOverrideComponent) const
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1186367"></a>

## IClothingSimulation::GatherStats

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 305 · function

```
void IClothingSimulation::GatherStats() const
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1186368"></a>

## IClothingSimulation::SetNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 308 · function

```
void IClothingSimulation::SetNumIterations(int32 NumIterations)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1186369"></a>

## IClothingSimulation::SetMaxNumIterations

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 310 · function

```
void IClothingSimulation::SetMaxNumIterations(int32 MaxNumIterations)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1186370"></a>

## IClothingSimulation::SetNumSubsteps

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 312 · function

```
void IClothingSimulation::SetNumSubsteps(int32 NumSubsteps)
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1186371"></a>

## IClothingSimulation::UpdateWorldForces

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 315 · function

```
void IClothingSimulation::UpdateWorldForces(const USkeletalMeshComponent * OwnerComponent)
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-1186372"></a>

## IClothingSimulationInterface::DynamicCastToIClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 319 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const class IClothingSimulation * IClothingSimulationInterface::DynamicCastToIClothingSimulation() const
```

AST · строки 319–322

```
321 Возвращает bIsLegacyInterface ? static_cast<const class IClothingSimulation*>(this) : nullptr
```

<a id="sym-1186373"></a>

## IClothingSimulationInterface::DynamicCastToIClothingSimulation

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationInterface.h, строка 324 · function

```
IClothingSimulation * IClothingSimulationInterface::DynamicCastToIClothingSimulation()
```

AST · строки 324–327

```
326 Возвращает bIsLegacyInterface ? static_cast<class IClothingSimulation*>(this) : nullptr
```

<a id="sym-1186374"></a>

## UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationTeleportHelpers.h, строка 10 · function

```
float UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(float ThresholdInDegrees)
```

AST · строки 10–16

```
15 Возвращает ThresholdInDegrees > 0.f ? FMath::Cos(FMath::DegreesToRadians(ThresholdInDegrees)) : 1.f
```

<a id="sym-1186375"></a>

## UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationTeleportHelpers.h, строка 18 · function

```
float UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(float ThresholdDistance)
```

AST · строки 18–22

```
21 Возвращает ThresholdDistance > 0.f ? FMath::Square(ThresholdDistance) : 0.f
```

<a id="sym-1186376"></a>

## UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSimulationTeleportHelpers.h, строка 24 · prototype

```
EClothingTeleportMode UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport(EClothingTeleportMode CurrentTeleportMode,const FMatrix & CurRootBoneMat,const FMatrix & PrevRootBoneMat,bool bResetAfterTeleport,float ClothTeleportDistThresholdSquared,float ClothTeleportCosineThresholdInRad)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186197)

<a id="sym-1186377"></a>

## FClothingSystemRuntimeInterfaceModule::FClothingSystemRuntimeInterfaceModule

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeInterfaceModule.h, строка 12 · prototype

```
FClothingSystemRuntimeInterfaceModule::FClothingSystemRuntimeInterfaceModule()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186199)

<a id="sym-1186378"></a>

## FClothingSystemRuntimeInterfaceModule::StartupModule

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeInterfaceModule.h, строка 14 · prototype

```
void FClothingSystemRuntimeInterfaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186200)

<a id="sym-1186379"></a>

## FClothingSystemRuntimeInterfaceModule::ShutdownModule

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeInterfaceModule.h, строка 15 · prototype

```
void FClothingSystemRuntimeInterfaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186201)

<a id="sym-1186380"></a>

## FClothSimulData::Reset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeTypes.h, строка 16 · function

```
void FClothSimulData::Reset()
```

AST · строки 16–21

```
18 Вызывает Positions.Reset()
19 Вызывает Normals.Reset()
20 Записывает в LODIndex значение INDEX_NONE
```

<a id="sym-1186381"></a>

## FClothSimulData::IsReset

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeTypes.h, строка 23 · function

```
bool FClothSimulData::IsReset() const
```

AST · строки 23–26

```
25 Возвращает Positions.IsEmpty() && Normals.IsEmpty() && LODIndex == INDEX_NONE
```

<a id="sym-1186382"></a>

## IClothSimulationDataProvider::GetUpdateClothSimulationData_AnyThread

Source/Runtime/ClothingSystemRuntimeInterface/Public/ClothingSystemRuntimeTypes.h, строка 59 · prototype

```
void IClothSimulationDataProvider::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutClothBlendWeight) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186383"></a>

## FClothConstraintSetupNv::FClothConstraintSetupNv

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 9 · function

```
FClothConstraintSetupNv::FClothConstraintSetupNv()
```

AST · строки 9–14

```
10 Инициализирует — : Stiffness(1.0f) , StiffnessMultiplier(1.0f) , StretchLimit(1.0f) , CompressionLimit(1.0f)
14 Пустое тело функции.
```

<a id="sym-1186384"></a>

## FClothConstraintSetupNv::MigrateFrom

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 16 · function

```
void FClothConstraintSetupNv::MigrateFrom(const FClothConstraintSetup_Legacy & Setup)
```

AST · строки 16–22

```
18 Записывает в Stiffness значение Setup.Stiffness
19 Записывает в StiffnessMultiplier значение Setup.StiffnessMultiplier
20 Записывает в StretchLimit значение Setup.StretchLimit
21 Записывает в CompressionLimit значение Setup.CompressionLimit
```

<a id="sym-1186385"></a>

## FClothConstraintSetupNv::MigrateTo

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 24 · function

```
void FClothConstraintSetupNv::MigrateTo(FClothConstraintSetup_Legacy & Setup) const
```

AST · строки 24–30

```
26 Записывает в Setup.Stiffness значение Stiffness
27 Записывает в Setup.StiffnessMultiplier значение StiffnessMultiplier
28 Записывает в Setup.StretchLimit значение StretchLimit
29 Записывает в Setup.CompressionLimit значение CompressionLimit
```

<a id="sym-1186386"></a>

## UClothConfigNv::UClothConfigNv

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 32 · function

```
UClothConfigNv::UClothConfigNv()
```

AST · строки 32–56

```
33 Инициализирует — : ClothingWindMethod(EClothingWindMethodNv::Legacy) , SelfCollisionRadius(0.0f) , SelfCollisionStiffness(0.0f) , SelfCollisionCullScale(1.0f) , Damping(0.4f) , Friction(0.1f) , WindDragCoefficient(0.02f/100.0f) , WindLiftCoefficient(0.02f/100.0f) , LinearDrag(0.2f) , AngularDrag(0.2f) , LinearInertiaScale(1.0f) , AngularInertiaScale(1.0f) , CentrifugalInertiaScale(1.0f) , SolverFrequency(120.0f) , StiffnessFrequency(100.0f) , GravityScale(1.0f) , GravityOverride(FVector::ZeroVector) , bUseGravityOverride(false) , TetherStiffness(1.0f) , TetherLimit(1.0f) , CollisionThickness(1.0f) , AnimDriveSpringStiffness(1.0f) , AnimDriveDamperStiffness(1.0f)
56 Пустое тело функции.
```

<a id="sym-1186387"></a>

## UClothConfigNv::Serialize

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 58 · function

```
void UClothConfigNv::Serialize(FArchive & Ar)
```

AST · строки 58–62

```
60 Вызывает Super::Serialize(Ar)
61 Вызывает Ar.UsingCustomVersion(FClothConfigNvCustomVersion::GUID)
```

<a id="sym-1186388"></a>

## UClothConfigNv::PostLoad

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 64 · function

```
void UClothConfigNv::PostLoad()
```

AST · строки 64–78

```
66 Вызывает Super::PostLoad()
68 Объявляет — const int32 ClothingCustomVersion = GetLinkerCustomVersion(FClothConfigNvCustomVersion::GUID);
70 Если (ClothingCustomVersion < FClothConfigNvCustomVersion::DeprecateLegacyStructureAndEnum)
72   Записывает в ClothingWindMethod значение static_cast<EClothingWindMethodNv>(WindMethod_DEPRECATED)
73   Вызывает VerticalConstraint.MigrateFrom(VerticalConstraintConfig_DEPRECATED)
74   Вызывает HorizontalConstraint.MigrateFrom(HorizontalConstraintConfig_DEPRECATED)
75   Вызывает BendConstraint.MigrateFrom(BendConstraintConfig_DEPRECATED)
76   Вызывает ShearConstraint.MigrateFrom(ShearConstraintConfig_DEPRECATED)
```

<a id="sym-1186389"></a>

## UClothConfigNv::MigrateFrom

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 80 · function

```
void UClothConfigNv::MigrateFrom(const FClothConfig_Legacy & ClothConfig)
```

AST · строки 80–109

```
82 Записывает в ClothingWindMethod значение static_cast<EClothingWindMethodNv>(ClothConfig.WindMethod)
83 Вызывает VerticalConstraint.MigrateFrom(ClothConfig.VerticalConstraintConfig)
84 Вызывает HorizontalConstraint.MigrateFrom(ClothConfig.HorizontalConstraintConfig)
85 Вызывает BendConstraint.MigrateFrom(ClothConfig.BendConstraintConfig)
86 Вызывает ShearConstraint.MigrateFrom(ClothConfig.ShearConstraintConfig)
87 Записывает в SelfCollisionRadius значение ClothConfig.SelfCollisionRadius
88 Записывает в SelfCollisionStiffness значение ClothConfig.SelfCollisionStiffness
89 Записывает в SelfCollisionCullScale значение ClothConfig.SelfCollisionCullScale
90 Записывает в Damping значение ClothConfig.Damping
91 Записывает в Friction значение ClothConfig.Friction
92 Записывает в WindDragCoefficient значение ClothConfig.WindDragCoefficient
93 Записывает в WindLiftCoefficient значение ClothConfig.WindLiftCoefficient
94 Записывает в LinearDrag значение ClothConfig.LinearDrag
95 Записывает в AngularDrag значение ClothConfig.AngularDrag
96 Записывает в LinearInertiaScale значение ClothConfig.LinearInertiaScale
97 Записывает в AngularInertiaScale значение ClothConfig.AngularInertiaScale
98 Записывает в CentrifugalInertiaScale значение ClothConfig.CentrifugalInertiaScale
99 Записывает в SolverFrequency значение ClothConfig.SolverFrequency
100 Записывает в StiffnessFrequency значение ClothConfig.StiffnessFrequency
101 Записывает в GravityScale значение ClothConfig.GravityScale
102 Записывает в GravityOverride значение ClothConfig.GravityOverride
103 Записывает в bUseGravityOverride значение ClothConfig.bUseGravityOverride
104 Записывает в TetherStiffness значение ClothConfig.TetherStiffness
105 Записывает в TetherLimit значение ClothConfig.TetherLimit
106 Записывает в CollisionThickness значение ClothConfig.CollisionThickness
107 Записывает в AnimDriveSpringStiffness значение ClothConfig.AnimDriveSpringStiffness
108 Записывает в AnimDriveDamperStiffness значение ClothConfig.AnimDriveDamperStiffness
```

<a id="sym-1186390"></a>

## UClothConfigNv::MigrateTo

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNv.cpp, строка 111 · function

```
bool UClothConfigNv::MigrateTo(FClothConfig_Legacy & ClothConfig) const
```

AST · строки 111–142

```
113 Записывает в ClothConfig.WindMethod значение static_cast<EClothingWindMethod_Legacy>(ClothingWindMethod)
114 Вызывает VerticalConstraint.MigrateTo(ClothConfig.VerticalConstraintConfig)
115 Вызывает HorizontalConstraint.MigrateTo(ClothConfig.HorizontalConstraintConfig)
116 Вызывает BendConstraint.MigrateTo(ClothConfig.BendConstraintConfig)
117 Вызывает ShearConstraint.MigrateTo(ClothConfig.ShearConstraintConfig)
118 Записывает в ClothConfig.SelfCollisionRadius значение SelfCollisionRadius
119 Записывает в ClothConfig.SelfCollisionStiffness значение SelfCollisionStiffness
120 Записывает в ClothConfig.SelfCollisionCullScale значение SelfCollisionCullScale
121 Записывает в ClothConfig.Damping значение Damping
122 Записывает в ClothConfig.Friction значение Friction
123 Записывает в ClothConfig.WindDragCoefficient значение WindDragCoefficient
124 Записывает в ClothConfig.WindLiftCoefficient значение WindLiftCoefficient
125 Записывает в ClothConfig.LinearDrag значение LinearDrag
126 Записывает в ClothConfig.AngularDrag значение AngularDrag
127 Записывает в ClothConfig.LinearInertiaScale значение LinearInertiaScale
128 Записывает в ClothConfig.AngularInertiaScale значение AngularInertiaScale
129 Записывает в ClothConfig.CentrifugalInertiaScale значение CentrifugalInertiaScale
130 Записывает в ClothConfig.SolverFrequency значение SolverFrequency
131 Записывает в ClothConfig.StiffnessFrequency значение StiffnessFrequency
132 Записывает в ClothConfig.GravityScale значение GravityScale
133 Записывает в ClothConfig.GravityOverride значение GravityOverride
134 Записывает в ClothConfig.bUseGravityOverride значение bUseGravityOverride
135 Записывает в ClothConfig.TetherStiffness значение TetherStiffness
136 Записывает в ClothConfig.TetherLimit значение TetherLimit
137 Записывает в ClothConfig.CollisionThickness значение CollisionThickness
138 Записывает в ClothConfig.AnimDriveSpringStiffness значение AnimDriveSpringStiffness
139 Записывает в ClothConfig.AnimDriveDamperStiffness значение AnimDriveDamperStiffness
141 Возвращает true
```

<a id="sym-1186391"></a>

## FClothConfigNvCustomVersion::FClothConfigNvCustomVersion

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothConfigNvCustomVersion.h, строка 27 · function

```
FClothConfigNvCustomVersion::FClothConfigNvCustomVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1186392"></a>

## UClothPhysicalMeshDataNv_Legacy::UClothPhysicalMeshDataNv_Legacy

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothPhysicalMeshDataNv_Legacy.cpp, строка 7 · function

```
UClothPhysicalMeshDataNv_Legacy::UClothPhysicalMeshDataNv_Legacy()
```

AST · строки 7–13

```
9 Вызывает Super::RegisterFloatArray((uint32)EWeightMapTargetCommon::MaxDistance, &MaxDistances)
10 Вызывает Super::RegisterFloatArray((uint32)EWeightMapTargetCommon::BackstopDistance, &BackstopDistances)
11 Вызывает Super::RegisterFloatArray((uint32)EWeightMapTargetCommon::BackstopRadius, &BackstopRadiuses)
12 Вызывает Super::RegisterFloatArray((uint32)EWeightMapTargetCommon::AnimDriveStiffness, &AnimDriveMultipliers)
```

<a id="sym-1186393"></a>

## UClothPhysicalMeshDataNv_Legacy::~UClothPhysicalMeshDataNv_Legacy

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothPhysicalMeshDataNv_Legacy.cpp, строка 15 · function

```
UClothPhysicalMeshDataNv_Legacy::~UClothPhysicalMeshDataNv_Legacy()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1186394"></a>

## UClothingSimulationFactoryNv::CreateSimulation

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulationInterface * UClothingSimulationFactoryNv::CreateSimulation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 10–13

```
12 Возвращает nullptr
```

<a id="sym-1186395"></a>

## UClothingSimulationFactoryNv::DestroySimulation

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 15 · function

```
void UClothingSimulationFactoryNv::DestroySimulation(IClothingSimulationInterface * InSimulation) const
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1186396"></a>

## UClothingSimulationFactoryNv::SupportsAsset

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 19 · function

```
bool UClothingSimulationFactoryNv::SupportsAsset(const UClothingAssetBase * InAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-1186397"></a>

## UClothingSimulationFactoryNv::SupportsRuntimeInteraction

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 24 · function

```
bool UClothingSimulationFactoryNv::SupportsRuntimeInteraction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1186398"></a>

## UClothingSimulationFactoryNv::CreateInteractor

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 29 · function

```
UClothingSimulationInteractor * UClothingSimulationFactoryNv::CreateInteractor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–32

```
31 Возвращает nullptr
```

<a id="sym-1186399"></a>

## UClothingSimulationFactoryNv::GetClothConfigClasses

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 34 · function

```
TArrayView<const TSubclassOf<UClothConfigBase>> UClothingSimulationFactoryNv::GetClothConfigClasses() const
```

AST · строки 34–37

```
36 Возвращает TArrayView<const TSubclassOf<UClothConfigBase>>()
```

<a id="sym-1186400"></a>

## UClothingSimulationFactoryNv::GetWeightMapTargetEnum

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationFactoryNv.cpp, строка 39 · function

```
const UEnum * UClothingSimulationFactoryNv::GetWeightMapTargetEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-1186401"></a>

## UClothingSimulationInteractorNv::PhysicsAssetUpdated

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 11 · function

```
void UClothingSimulationInteractorNv::PhysicsAssetUpdated()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1186402"></a>

## UClothingSimulationInteractorNv::ClothConfigUpdated

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 15 · function

```
void UClothingSimulationInteractorNv::ClothConfigUpdated()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1186403"></a>

## UClothingSimulationInteractorNv::Sync

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 19 · function

```
void UClothingSimulationInteractorNv::Sync(IClothingSimulationInterface * InSimulation,const IClothingSimulationContext * InContext)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1186404"></a>

## UClothingSimulationInteractorNv::SetAnimDriveSpringStiffness

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 23 · function

```
void UClothingSimulationInteractorNv::SetAnimDriveSpringStiffness(float InStiffness)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1186405"></a>

## UClothingSimulationInteractorNv::SetAnimDriveDamperStiffness

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 27 · function

```
void UClothingSimulationInteractorNv::SetAnimDriveDamperStiffness(float InStiffness)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1186406"></a>

## UClothingSimulationInteractorNv::EnableGravityOverride

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 30 · function

```
void UClothingSimulationInteractorNv::EnableGravityOverride(const FVector & InVector)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1186407"></a>

## UClothingSimulationInteractorNv::DisableGravityOverride

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSimulationInteractorNv.cpp, строка 34 · function

```
void UClothingSimulationInteractorNv::DisableGravityOverride()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1186408"></a>

## IMPLEMENT_MODULE

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FClothingSystemRuntimeModuleNv,ClothingSystemRuntimeNv)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1186409"></a>

## FClothingSystemRuntimeModuleNv::FClothingSystemRuntimeModuleNv

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 15 · function

```
FClothingSystemRuntimeModuleNv::FClothingSystemRuntimeModuleNv()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-1186410"></a>

## FClothingSystemRuntimeModuleNv::StartupModule

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 20 · function

```
void FClothingSystemRuntimeModuleNv::StartupModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1186411"></a>

## FClothingSystemRuntimeModuleNv::ShutdownModule

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 24 · function

```
void FClothingSystemRuntimeModuleNv::ShutdownModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1186412"></a>

## FClothingSystemRuntimeModuleNv::GetSoftwareFactory

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 28 · function

```
nv::cloth::Factory * FClothingSystemRuntimeModuleNv::GetSoftwareFactory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–31

```
30 Возвращает nullptr
```

<a id="sym-1186413"></a>

## FClothingSystemRuntimeModuleNv::GetMeshQuadifier

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 33 · function

```
nv::cloth::ClothMeshQuadifier * FClothingSystemRuntimeModuleNv::GetMeshQuadifier()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–36

```
35 Возвращает nullptr
```

<a id="sym-1186414"></a>

## FClothingSystemRuntimeModuleNv::GetClothingSimulationFactoryClass

Source/Runtime/ClothingSystemRuntimeNv/Private/ClothingSystemRuntimeModuleNv.cpp, строка 38 · function

```
TSubclassOf<UClothingSimulationFactory> FClothingSystemRuntimeModuleNv::GetClothingSimulationFactoryClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–41

```
40 Возвращает nullptr
```

<a id="sym-1186415"></a>

## FClothConstraintSetupNv::FClothConstraintSetupNv

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 23 · prototype

```
FClothConstraintSetupNv::FClothConstraintSetupNv()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186383)

<a id="sym-1186416"></a>

## FClothConstraintSetupNv::MigrateFrom

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 26 · prototype

```
void FClothConstraintSetupNv::MigrateFrom(const FClothConstraintSetup_Legacy & Setup)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186384)

Комментарий исходника

```
Migrate from the legacy FClothConstraintSetup structure.
```

<a id="sym-1186417"></a>

## FClothConstraintSetupNv::MigrateTo

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 29 · prototype

```
void FClothConstraintSetupNv::MigrateTo(FClothConstraintSetup_Legacy & Setup) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186385)

Комментарий исходника

```
Migrate to the legacy FClothConstraintSetup structure.
```

<a id="sym-1186418"></a>

## UClothConfigNv::UClothConfigNv

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 69 · prototype

```
UClothConfigNv::UClothConfigNv()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186386)

<a id="sym-1186419"></a>

## UClothConfigNv::Serialize

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 72 · prototype

```
void UClothConfigNv::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186387)

Комментарий исходника

```
Set up custom version serialization.
```

<a id="sym-1186420"></a>

## UClothConfigNv::PostLoad

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 75 · prototype

```
void UClothConfigNv::PostLoad()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186388)

Комментарий исходника

```
Update the deprecated properties.
```

<a id="sym-1186421"></a>

## UClothConfigNv::MigrateFrom

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 78 · prototype

```
void UClothConfigNv::MigrateFrom(const FClothConfig_Legacy & ClothConfig)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186389)

Комментарий исходника

```
Migrate from the legacy FClothConfig structure.
```

<a id="sym-1186422"></a>

## UClothConfigNv::MigrateTo

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 81 · prototype

```
bool UClothConfigNv::MigrateTo(FClothConfig_Legacy & ClothConfig) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186390)

Комментарий исходника

```
Migrate to the legacy FClothConfig structure.
```

<a id="sym-1186423"></a>

## UClothConfigNv::NeedsSelfCollisionData

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 84 · function

```
bool UClothConfigNv::NeedsSelfCollisionData() const
```

AST · строки 84–84

```
84 Возвращает SelfCollisionRadius > 0.0f && SelfCollisionStiffness > 0.0f
```

<a id="sym-1186424"></a>

## UClothConfigNv::NeedsInverseMasses

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 87 · function

```
bool UClothConfigNv::NeedsInverseMasses() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1186425"></a>

## UClothConfigNv::NeedsTethers

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 90 · function

```
bool UClothConfigNv::NeedsTethers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1186426"></a>

## UClothConfigNv::GetSelfCollisionRadius

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothConfigNv.h, строка 93 · function

```
float UClothConfigNv::GetSelfCollisionRadius() const
```

AST · строки 93–93

```
93 Возвращает NeedsSelfCollisionData() ? SelfCollisionRadius * SelfCollisionCullScale : 0.0f
```

<a id="sym-1186427"></a>

## UClothPhysicalMeshDataNv_Legacy::UClothPhysicalMeshDataNv_Legacy

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothPhysicalMeshDataNv_Legacy.h, строка 22 · prototype

```
UClothPhysicalMeshDataNv_Legacy::UClothPhysicalMeshDataNv_Legacy()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186392)

<a id="sym-1186428"></a>

## UClothPhysicalMeshDataNv_Legacy::~UClothPhysicalMeshDataNv_Legacy

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothPhysicalMeshDataNv_Legacy.h, строка 23 · prototype

```
UClothPhysicalMeshDataNv_Legacy::~UClothPhysicalMeshDataNv_Legacy()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186393)

<a id="sym-1186429"></a>

## UClothingSimulationFactoryNv::CreateSimulation

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 28 · prototype

```
IClothingSimulationInterface * UClothingSimulationFactoryNv::CreateSimulation() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186394)

<a id="sym-1186430"></a>

## UClothingSimulationFactoryNv::DestroySimulation

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 29 · prototype

```
void UClothingSimulationFactoryNv::DestroySimulation(IClothingSimulationInterface * InSimulation) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186395)

<a id="sym-1186431"></a>

## UClothingSimulationFactoryNv::SupportsAsset

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 30 · prototype

```
bool UClothingSimulationFactoryNv::SupportsAsset(const UClothingAssetBase * InAsset) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186396)

<a id="sym-1186432"></a>

## UClothingSimulationFactoryNv::SupportsRuntimeInteraction

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 32 · prototype

```
bool UClothingSimulationFactoryNv::SupportsRuntimeInteraction() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186397)

<a id="sym-1186433"></a>

## UClothingSimulationFactoryNv::CreateInteractor

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 33 · prototype

```
UClothingSimulationInteractor * UClothingSimulationFactoryNv::CreateInteractor()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186398)

<a id="sym-1186434"></a>

## UClothingSimulationFactoryNv::GetClothConfigClasses

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 35 · prototype

```
TArrayView<const TSubclassOf<UClothConfigBase>> UClothingSimulationFactoryNv::GetClothConfigClasses() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186399)

<a id="sym-1186435"></a>

## UClothingSimulationFactoryNv::GetWeightMapTargetEnum

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationFactoryNv.h, строка 36 · prototype

```
const UEnum * UClothingSimulationFactoryNv::GetWeightMapTargetEnum() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186400)

<a id="sym-1186436"></a>

## UClothingSimulationInteractorNv::Sync

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 33 · prototype

```
void UClothingSimulationInteractorNv::Sync(IClothingSimulationInterface * InSimulation,const IClothingSimulationContext * InContext)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186403)

Комментарий исходника

```
UClothingSimulationInteractor Interface
```

<a id="sym-1186437"></a>

## UClothingSimulationInteractorNv::PhysicsAssetUpdated

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 35 · prototype

```
void UClothingSimulationInteractorNv::PhysicsAssetUpdated()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186401)

<a id="sym-1186438"></a>

## UClothingSimulationInteractorNv::ClothConfigUpdated

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 36 · prototype

```
void UClothingSimulationInteractorNv::ClothConfigUpdated()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186402)

<a id="sym-1186439"></a>

## UClothingSimulationInteractorNv::SetAnimDriveSpringStiffness

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 37 · prototype

```
void UClothingSimulationInteractorNv::SetAnimDriveSpringStiffness(float InStiffness)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186404)

<a id="sym-1186440"></a>

## UClothingSimulationInteractorNv::EnableGravityOverride

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 38 · prototype

```
void UClothingSimulationInteractorNv::EnableGravityOverride(const FVector & InVector)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186406)

<a id="sym-1186441"></a>

## UClothingSimulationInteractorNv::DisableGravityOverride

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 39 · prototype

```
void UClothingSimulationInteractorNv::DisableGravityOverride()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186407)

<a id="sym-1186442"></a>

## UClothingSimulationInteractorNv::SetNumIterations

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 42 · function

```
void UClothingSimulationInteractorNv::SetNumIterations(int32)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1186443"></a>

## UClothingSimulationInteractorNv::SetMaxNumIterations

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 43 · function

```
void UClothingSimulationInteractorNv::SetMaxNumIterations(int32)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1186444"></a>

## UClothingSimulationInteractorNv::SetNumSubsteps

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 44 · function

```
void UClothingSimulationInteractorNv::SetNumSubsteps(int32)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1186445"></a>

## UClothingSimulationInteractorNv::SetAnimDriveDamperStiffness

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 49 · prototype

```
void UClothingSimulationInteractorNv::SetAnimDriveDamperStiffness(float InStiffness)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186405)

Комментарий исходника

```
Set the stiffness of the resistive damping force for anim drive
```

<a id="sym-1186446"></a>

## UClothingSimulationInteractorNv::CreateClothingInteractor

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSimulationInteractorNv.h, строка 53 · function

```
UClothingInteractor * UClothingSimulationInteractorNv::CreateClothingInteractor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-1186447"></a>

## FClothingSystemRuntimeModuleNv::FClothingSystemRuntimeModuleNv

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 23 · prototype

```
FClothingSystemRuntimeModuleNv::FClothingSystemRuntimeModuleNv()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186409)

<a id="sym-1186448"></a>

## FClothingSystemRuntimeModuleNv::StartupModule

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 25 · prototype

```
void FClothingSystemRuntimeModuleNv::StartupModule()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186410)

<a id="sym-1186449"></a>

## FClothingSystemRuntimeModuleNv::ShutdownModule

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 26 · prototype

```
void FClothingSystemRuntimeModuleNv::ShutdownModule()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186411)

<a id="sym-1186450"></a>

## FClothingSystemRuntimeModuleNv::GetSoftwareFactory

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 28 · prototype

```
nv::cloth::Factory * FClothingSystemRuntimeModuleNv::GetSoftwareFactory()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186412)

<a id="sym-1186451"></a>

## FClothingSystemRuntimeModuleNv::GetMeshQuadifier

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 29 · prototype

```
nv::cloth::ClothMeshQuadifier * FClothingSystemRuntimeModuleNv::GetMeshQuadifier()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186413)

<a id="sym-1186452"></a>

## FClothingSystemRuntimeModuleNv::GetClothingSimulationFactoryClass

Source/Runtime/ClothingSystemRuntimeNv/Public/ClothingSystemRuntimeModuleNv.h, строка 32 · prototype

```
TSubclassOf<UClothingSimulationFactory> FClothingSystemRuntimeModuleNv::GetClothingSimulationFactoryClass() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186414)

Комментарий исходника

```
IClothingSimulationFactoryClassProvider Interface
```

<a id="sym-1186453"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookOnTheFly,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1186454"></a>

## UE::Cook::ENUM_CLASS_FLAGS

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 54 · prototype

```
UE::Cook::ENUM_CLASS_FLAGS(ECookOnTheFlyMessage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1186455"></a>

## UE::Cook::LexToString

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 59 · function

```
const TCHAR * UE::Cook::LexToString(ECookOnTheFlyMessage Message)
```

AST · строки 59–84

```
61 Вызывает EnumRemoveFlags(Message, ECookOnTheFlyMessage::TypeFlags)
63 Выбор ветви — switch (Message)
65   Ветка ECookOnTheFlyMessage::None
66     Возвращает TEXT("None")
67   Ветка ECookOnTheFlyMessage::CookPackage
68     Возвращает TEXT("CookPackage")
69   Ветка ECookOnTheFlyMessage::GetCookedPackages
70     Возвращает TEXT("GetCookedPackages")
71   Ветка ECookOnTheFlyMessage::RecompileShaders
72     Возвращает TEXT("RecompileShaders")
73   Ветка ECookOnTheFlyMessage::PackagesCooked
74     Возвращает TEXT("PackagesCooked")
75   Ветка ECookOnTheFlyMessage::FilesAdded
76     Возвращает TEXT("FilesAdded")
77   Ветка ECookOnTheFlyMessage::RecookPackages
78     Возвращает TEXT("RecookPackages")
79   Ветка ECookOnTheFlyMessage::NetworkPlatformFile
80     Возвращает TEXT("NetworkPlatformFile")
81   Ветка default
82     Возвращает TEXT("Unknown")
83 Операция — ;
```

<a id="sym-1186456"></a>

## UE::Cook::LexToString

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 102 · function

```
const TCHAR * UE::Cook::LexToString(ECookOnTheFlyMessageStatus Status)
```

AST · строки 102–115

```
104 Выбор ветви — switch (Status)
106   Ветка ECookOnTheFlyMessageStatus::None
107     Возвращает TEXT("None")
108   Ветка ECookOnTheFlyMessageStatus::Ok
109     Возвращает TEXT("Ok")
110   Ветка ECookOnTheFlyMessageStatus::Error
111     Возвращает TEXT("Error")
112   Ветка default
113     Возвращает TEXT("Unknown")
```

<a id="sym-1186457"></a>

## UE::Cook::FCookOnTheFlyMessageHeader::ToString

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 131 · prototype

```
FString UE::Cook::FCookOnTheFlyMessageHeader::ToString() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186494)

<a id="sym-1186458"></a>

## UE::Cook::FCookOnTheFlyMessage::FCookOnTheFlyMessage

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 143 · prototype

```
UE::Cook::FCookOnTheFlyMessage::FCookOnTheFlyMessage()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186459"></a>

## UE::Cook::FCookOnTheFlyMessage::FCookOnTheFlyMessage

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 146 · function

```
UE::Cook::FCookOnTheFlyMessage::FCookOnTheFlyMessage(ECookOnTheFlyMessage MessageType)
```

Выполняет присваивание Header.MessageType из MessageType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в Header.MessageType значение MessageType
```

<a id="sym-1186460"></a>

## UE::Cook::FCookOnTheFlyMessage::GetMessageType

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 151 · function

```
ECookOnTheFlyMessage UE::Cook::FCookOnTheFlyMessage::GetMessageType() const
```

AST · строки 151–156

```
153 Объявляет — ECookOnTheFlyMessage MessageType = Header.MessageType;
154 Вызывает EnumRemoveFlags(MessageType, ECookOnTheFlyMessage::TypeFlags)
155 Возвращает MessageType
```

<a id="sym-1186461"></a>

## UE::Cook::FCookOnTheFlyMessage::GetHeader

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 159 · function

```
FCookOnTheFlyMessageHeader & UE::Cook::FCookOnTheFlyMessage::GetHeader()
```

Границы Ctags · строки 159–162

```
161 Возвращает Header
```

<a id="sym-1186462"></a>

## UE::Cook::FCookOnTheFlyMessage::GetHeader

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 165 · function

```
const FCookOnTheFlyMessageHeader & UE::Cook::FCookOnTheFlyMessage::GetHeader() const
```

Границы Ctags · строки 165–168

```
167 Возвращает Header
```

<a id="sym-1186463"></a>

## UE::Cook::FCookOnTheFlyMessage::SetHeader

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 171 · function

```
void UE::Cook::FCookOnTheFlyMessage::SetHeader(const FCookOnTheFlyMessageHeader & InHeader)
```

Выполняет присваивание Header из InHeader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в Header значение InHeader
```

<a id="sym-1186464"></a>

## UE::Cook::FCookOnTheFlyMessage::SetStatus

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 177 · function

```
void UE::Cook::FCookOnTheFlyMessage::SetStatus(ECookOnTheFlyMessageStatus InStatus)
```

Выполняет присваивание Header.MessageStatus из InStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в Header.MessageStatus значение InStatus
```

<a id="sym-1186465"></a>

## UE::Cook::FCookOnTheFlyMessage::GetStatus

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 183 · function

```
ECookOnTheFlyMessageStatus UE::Cook::FCookOnTheFlyMessage::GetStatus() const
```

AST · строки 183–186

```
185 Возвращает Header.MessageStatus
```

<a id="sym-1186466"></a>

## UE::Cook::FCookOnTheFlyMessage::IsOk

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 189 · function

```
bool UE::Cook::FCookOnTheFlyMessage::IsOk() const
```

Результат определяет оператор == для левого операнда Header.MessageStatus и правого операнда ECookOnTheFlyMessageStatus::Ok.

AST · строки 189–192

```
191 Возвращает Header.MessageStatus == ECookOnTheFlyMessageStatus::Ok
```

<a id="sym-1186467"></a>

## UE::Cook::FCookOnTheFlyMessage::SetBody

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 195 · prototype

```
void UE::Cook::FCookOnTheFlyMessage::SetBody(TArray<uint8> InBody)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186497)

Комментарий исходника

```
Set the message body.
```

<a id="sym-1186468"></a>

## UE::Cook::FCookOnTheFlyMessage::SetBodyTo

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 199 · function

```
void UE::Cook::FCookOnTheFlyMessage::SetBodyTo(BodyType InBody)
```

AST · строки 199–204

```
201 Вызывает Body.Empty()
202 Объявляет — FMemoryWriter Ar(Body);
203 Операция — Ar << InBody
```

<a id="sym-1186469"></a>

## UE::Cook::FCookOnTheFlyMessage::GetBody

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 207 · function

```
TArray<uint8> & UE::Cook::FCookOnTheFlyMessage::GetBody()
```

Границы Ctags · строки 207–210

```
209 Возвращает Body
```

<a id="sym-1186470"></a>

## UE::Cook::FCookOnTheFlyMessage::GetBody

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 213 · function

```
const TArray<uint8> & UE::Cook::FCookOnTheFlyMessage::GetBody() const
```

Границы Ctags · строки 213–216

```
215 Возвращает Body
```

<a id="sym-1186471"></a>

## UE::Cook::FCookOnTheFlyMessage::GetBodyAs

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 220 · function

```
BodyType UE::Cook::FCookOnTheFlyMessage::GetBodyAs() const
```

AST · строки 220–227

```
222 Объявляет — BodyType Type;
223 Объявляет — FMemoryReader Ar(Body);
224 Операция — Ar << Type
226 Возвращает MoveTemp(Type)
```

<a id="sym-1186472"></a>

## UE::Cook::FCookOnTheFlyMessage::TotalSize

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 230 · function

```
int64 UE::Cook::FCookOnTheFlyMessage::TotalSize() const
```

AST · строки 230–233

```
232 Возвращает sizeof(FCookOnTheFlyMessageHeader) + Body.Num()
```

<a id="sym-1186473"></a>

## UE::Cook::FCookOnTheFlyMessage::ReadBody

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 236 · prototype

```
TUniquePtr<FArchive> UE::Cook::FCookOnTheFlyMessage::ReadBody() const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186498)

Комментарий исходника

```
Creates an archive for ready the message body.
```

<a id="sym-1186474"></a>

## UE::Cook::FCookOnTheFlyMessage::WriteBody

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 239 · prototype

```
TUniquePtr<FArchive> UE::Cook::FCookOnTheFlyMessage::WriteBody()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186499)

Комментарий исходника

```
Creates an archive for writing the message body.
```

<a id="sym-1186475"></a>

## UE::Cook::FCookOnTheFlyRequest::FCookOnTheFlyRequest

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 256 · prototype

```
UE::Cook::FCookOnTheFlyRequest::FCookOnTheFlyRequest()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186476"></a>

## UE::Cook::FCookOnTheFlyRequest::FCookOnTheFlyRequest

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 259 · function

```
UE::Cook::FCookOnTheFlyRequest::FCookOnTheFlyRequest(ECookOnTheFlyMessage MessageType)
```

AST · строки 259–262

```
260 Инициализирует — : FCookOnTheFlyMessage(MessageType | ECookOnTheFlyMessage::Request)
261 Пустое тело функции.
```

<a id="sym-1186477"></a>

## UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 273 · prototype

```
UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186478"></a>

## UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 276 · function

```
UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse(ECookOnTheFlyMessage MessageType)
```

AST · строки 276–279

```
277 Инициализирует — : FCookOnTheFlyMessage(MessageType | ECookOnTheFlyMessage::Response)
278 Пустое тело функции.
```

<a id="sym-1186479"></a>

## UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 282 · function

```
UE::Cook::FCookOnTheFlyResponse::FCookOnTheFlyResponse(const FCookOnTheFlyRequest & Request)
```

AST · строки 282–287

```
283 Инициализирует — : FCookOnTheFlyMessage(Request.GetMessageType())
285 Обновляет Header.MessageType операцией |= с ECookOnTheFlyMessage::Response
286 Записывает в Header.CorrelationId значение Request.GetHeader().CorrelationId
```

<a id="sym-1186480"></a>

## UE::Cook::ICookOnTheFlyServerConnection::~ICookOnTheFlyServerConnection

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 304 · prototype

```
UE::Cook::ICookOnTheFlyServerConnection::~ICookOnTheFlyServerConnection()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186481"></a>

## UE::Cook::ICookOnTheFlyServerConnection::GetHost

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 306 · prototype

```
const FString & UE::Cook::ICookOnTheFlyServerConnection::GetHost() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186482"></a>

## UE::Cook::ICookOnTheFlyServerConnection::GetZenProjectName

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 308 · prototype

```
const FString & UE::Cook::ICookOnTheFlyServerConnection::GetZenProjectName() const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186483"></a>

## UE::Cook::ICookOnTheFlyServerConnection::GetPlatformName

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 310 · prototype

```
const FString & UE::Cook::ICookOnTheFlyServerConnection::GetPlatformName() const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186484"></a>

## UE::Cook::ICookOnTheFlyServerConnection::GetZenHostNames

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 312 · prototype

```
const TArray<FString> UE::Cook::ICookOnTheFlyServerConnection::GetZenHostNames() const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186485"></a>

## UE::Cook::ICookOnTheFlyServerConnection::GetZenHostPort

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 314 · prototype

```
const uint16 UE::Cook::ICookOnTheFlyServerConnection::GetZenHostPort() const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186486"></a>

## UE::Cook::ICookOnTheFlyServerConnection::IsConnected

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 319 · prototype

```
bool UE::Cook::ICookOnTheFlyServerConnection::IsConnected() const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186487"></a>

## UE::Cook::ICookOnTheFlyServerConnection::IsSingleThreaded

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 321 · prototype

```
bool UE::Cook::ICookOnTheFlyServerConnection::IsSingleThreaded() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186488"></a>

## UE::Cook::ICookOnTheFlyServerConnection::SendRequest

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 328 · prototype

```
TFuture<FCookOnTheFlyResponse> UE::Cook::ICookOnTheFlyServerConnection::SendRequest(FCookOnTheFlyRequest & Request)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186489"></a>

## UE::Cook::ICookOnTheFlyServerConnection::DECLARE_EVENT_OneParam

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 333 · prototype

```
UE::Cook::ICookOnTheFlyServerConnection::DECLARE_EVENT_OneParam(ICookOnTheFlyServerConnection,FMessageEvent,const FCookOnTheFlyMessage &)
```

Явное объявление · строки 333–333

```
Объявляет событие. Аргументы объявления — (ICookOnTheFlyServerConnection,FMessageEvent,const FCookOnTheFlyMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1186490"></a>

## UE::Cook::ICookOnTheFlyServerConnection::OnMessage

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 334 · prototype

```
FMessageEvent & UE::Cook::ICookOnTheFlyServerConnection::OnMessage()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186491"></a>

## UE::Cook::ICookOnTheFlyModule::~ICookOnTheFlyModule

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 344 · prototype

```
UE::Cook::ICookOnTheFlyModule::~ICookOnTheFlyModule()
```

Явное объявление · строки 344–344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186492"></a>

## UE::Cook::ICookOnTheFlyModule::GetDefaultServerConnection

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 346 · prototype

```
TSharedPtr<ICookOnTheFlyServerConnection> UE::Cook::ICookOnTheFlyModule::GetDefaultServerConnection()
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186493"></a>

## UE::Cook::ICookOnTheFlyModule::ConnectToServer

Source/Runtime/CookOnTheFly/Internal/CookOnTheFly.h, строка 353 · prototype

```
TUniquePtr<ICookOnTheFlyServerConnection> UE::Cook::ICookOnTheFlyModule::ConnectToServer(const FCookOnTheFlyHostOptions & HostOptions)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186494"></a>

## UE::Cook::FCookOnTheFlyMessageHeader::ToString

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 12 · function

```
FString UE::Cook::FCookOnTheFlyMessageHeader::ToString() const
```

AST · строки 12–18

```
14 Возвращает FString::Printf(TEXT("Message='%s', Status='%s', CorrelationId='%u'"), LexToString(MessageType), LexToString(MessageStatus), CorrelationId)
```

<a id="sym-1186495"></a>

## UE::Cook::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 20 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookOnTheFlyMessageHeader & Header)
```

Границы Ctags · строки 20–37

```
22 Объявляет — uint32 MessageType = static_cast<uint32>(Header.MessageType);
23 Объявляет — uint32 MessageStatus = static_cast<uint32>(Header.MessageStatus);
25 Операция — Ar << MessageType
26 Операция — Ar << MessageStatus
27 Операция — Ar << Header.CorrelationId
28 Операция — Ar << Header.Timestamp
30 Если (Ar.IsLoading())
32   Записывает в Header.MessageType значение static_cast<ECookOnTheFlyMessage>(MessageType)
33   Записывает в Header.MessageStatus значение static_cast<ECookOnTheFlyMessageStatus>(MessageStatus)
36 Возвращает Ar
```

<a id="sym-1186496"></a>

## UE::Cook::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 39 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookOnTheFlyMessage & Message)
```

Границы Ctags · строки 39–45

```
41 Операция — Ar << Message.Header
42 Операция — Ar << Message.Body
44 Возвращает Ar
```

<a id="sym-1186497"></a>

## UE::Cook::FCookOnTheFlyMessage::SetBody

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 47 · function

```
void UE::Cook::FCookOnTheFlyMessage::SetBody(TArray<uint8> InBody)
```

AST · строки 47–50

```
49 Записывает в Body значение MoveTemp(InBody)
```

<a id="sym-1186498"></a>

## UE::Cook::FCookOnTheFlyMessage::ReadBody

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 52 · function

```
TUniquePtr<FArchive> UE::Cook::FCookOnTheFlyMessage::ReadBody() const
```

AST · строки 52–55

```
54 Возвращает MakeUnique<FMemoryReader>(Body)
```

<a id="sym-1186499"></a>

## UE::Cook::FCookOnTheFlyMessage::WriteBody

Source/Runtime/CookOnTheFly/Private/CookOnTheFly.cpp, строка 57 · function

```
TUniquePtr<FArchive> UE::Cook::FCookOnTheFlyMessage::WriteBody()
```

AST · строки 57–60

```
59 Возвращает MakeUnique<FMemoryWriter>(Body)
```

<a id="sym-1186500"></a>

## UE::ZenCookOnTheFly::Messaging::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyMessages.cpp, строка 8 · function

```
FArchive & UE::ZenCookOnTheFly::Messaging::operator <<(FArchive & Ar,FCompletedPackages & CompletedPackages)
```

Границы Ctags · строки 8–14

```
10 Операция — Ar << CompletedPackages.CookedPackages
11 Операция — Ar << CompletedPackages.FailedPackages
13 Возвращает Ar
```

<a id="sym-1186501"></a>

## UE::ZenCookOnTheFly::Messaging::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyMessages.cpp, строка 16 · function

```
FArchive & UE::ZenCookOnTheFly::Messaging::operator <<(FArchive & Ar,FCookPackageRequest & Request)
```

Границы Ctags · строки 16–21

```
18 Операция — Ar << Request.PackageIds
20 Возвращает Ar
```

<a id="sym-1186502"></a>

## UE::ZenCookOnTheFly::Messaging::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyMessages.cpp, строка 23 · function

```
FArchive & UE::ZenCookOnTheFly::Messaging::operator <<(FArchive & Ar,FRecookPackagesRequest & Request)
```

Границы Ctags · строки 23–28

```
25 Операция — Ar << Request.PackageIds
27 Возвращает Ar
```

<a id="sym-1186503"></a>

## UE::ZenCookOnTheFly::Messaging::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyMessages.cpp, строка 30 · function

```
FArchive & UE::ZenCookOnTheFly::Messaging::operator <<(FArchive & Ar,FRecookPackagesResponse & Response)
```

Границы Ctags · строки 30–33

```
32 Возвращает Ar
```

<a id="sym-1186504"></a>

## UE::ZenCookOnTheFly::Messaging::operator <<

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyMessages.cpp, строка 35 · function

```
FArchive & UE::ZenCookOnTheFly::Messaging::operator <<(FArchive & Ar,FGetAllOnDiskPackagesRequest & Request)
```

Границы Ctags · строки 35–39

```
37 Операция — Ar << Request.PackageIds
38 Возвращает Ar
```

<a id="sym-1186505"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogCookOnTheFly)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1186506"></a>

## FCookOnTheFlyModule::StartupModule

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 22 · function

```
void FCookOnTheFlyModule::StartupModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1186507"></a>

## FCookOnTheFlyModule::ShutdownModule

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 24 · function

```
void FCookOnTheFlyModule::ShutdownModule()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1186508"></a>

## FCookOnTheFlyModule::SupportsDynamicReloading

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 26 · function

```
bool FCookOnTheFlyModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1186509"></a>

## FCookOnTheFlyModule::GetDefaultServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 32 · function

```
TSharedPtr<UE::Cook::ICookOnTheFlyServerConnection> FCookOnTheFlyModule::GetDefaultServerConnection()
```

AST · строки 32–36

```
34 Объявляет — static TSharedPtr<UE::Cook::ICookOnTheFlyServerConnection> DefaultServerConnection = MakeShareable(CreateServerConnection(GetDefaultHostOptions()));
35 Возвращает DefaultServerConnection
```

<a id="sym-1186510"></a>

## FCookOnTheFlyModule::ConnectToServer

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 38 · function

```
TUniquePtr<UE::Cook::ICookOnTheFlyServerConnection> FCookOnTheFlyModule::ConnectToServer(const UE::Cook::FCookOnTheFlyHostOptions & HostOptions)
```

AST · строки 38–41

```
40 Возвращает TUniquePtr<UE::Cook::ICookOnTheFlyServerConnection>(CreateServerConnection(HostOptions))
```

<a id="sym-1186511"></a>

## FCookOnTheFlyModule::CreateTransportForHostAddress

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 44 · function

```
TUniquePtr<ICookOnTheFlyServerTransport> FCookOnTheFlyModule::CreateTransportForHostAddress(const FString & HostIp)
```

AST · строки 44–67

```
46 Если (HostIp.StartsWith(TEXT("tcp://")))
48   Возвращает MakeUnique<FTCPTransport>()
51 Если (HostIp.StartsWith(TEXT("platform://")) || HostIp.Equals(TEXT("PlatformProtocol"), ESearchCase::IgnoreCase))
53   Если (FPlatformMisc::GetPlatformHostCommunication().Available())
55     Возвращает MakeUnique<FPlatformTransport>(EHostProtocol::CookOnTheFly, "CookOnTheFly")
57   Иначе
59     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Platform transport (platform://) not supported for this platform.")
61     Возвращает nullptr
66 Возвращает MakeUnique<FTCPTransport>()
```

<a id="sym-1186512"></a>

## FCookOnTheFlyModule::CreateServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 69 · function

```
UE::Cook::ICookOnTheFlyServerConnection * FCookOnTheFlyModule::CreateServerConnection(const UE::Cook::FCookOnTheFlyHostOptions & HostOptions)
```

AST · строки 69–109

```
71 Если (HostOptions.Hosts.IsEmpty())
73   Возвращает nullptr
76 Объявляет — const double ServerWaitEndTime = FPlatformTime::Seconds() + HostOptions.ServerStartupWaitTime.GetTotalSeconds();
78 Цикл — for (;;)
80   Перебор — for (const FString& Host : HostOptions.Hosts)
86     Объявляет — TUniquePtr<ICookOnTheFlyServerTransport> Transport = CreateTransportForHostAddress(Host);
87     Если (Transport)
89       Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Created transport for %ls.", *Host)
90       Если (Transport->Initialize(*Host))
92         Вызывает UE_LOGF(LogCookOnTheFly, Display, "Created transport for %ls.", *Host)
93         Возвращает MakeCookOnTheFlyServerConnection(MoveTemp(Transport), Host)
95       Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Failed to initialize %ls.", *Host)
99   Если (FPlatformTime::Seconds() > ServerWaitEndTime)
101     Выходит из ближайшего цикла или switch — break;
104   Вызывает FPlatformProcess::Sleep(1.0f)
105 Операция — ;
107 Вызывает UE_LOGF(LogCookOnTheFly, Error, "Failed to connect to COTF server")
108 Возвращает nullptr
```

<a id="sym-1186513"></a>

## FCookOnTheFlyModule::GetDefaultHostOptions

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 111 · function

```
UE::Cook::FCookOnTheFlyHostOptions FCookOnTheFlyModule::GetDefaultHostOptions()
```

AST · строки 111–136

```
113 Объявляет — TArray<FString> HostIpList;
114 Объявляет — FTimespan ServerStartupWaitTime;
115 Объявляет — FString HostIpString;
116 Если (!FParse::Value(FCommandLine::Get(), TEXT("-FileHostIP="), HostIpString))
118   Если (FParse::Param(FCommandLine::Get(), TEXT("CookOnTheFly")))
120     Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ZenStoreHost="), HostIpString)
123 Если (HostIpString.ParseIntoArray(HostIpList, TEXT("+"), true) > 0)
125   Объявляет — double ServerWaitTimeInSeconds = 0.0;
126   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-CookOnTheFlyServerWaitTime="), ServerWaitTimeInSeconds)
127   Записывает в ServerStartupWaitTime значение FTimespan::FromSeconds(ServerWaitTimeInSeconds)
130 Если (FParse::Param(FCommandLine::Get(), TEXT("ZenPlatformProtocol")) || FParse::Param(FCommandLine::Get(), TEXT("PlatformProtocol")))
132   Вызывает HostIpList.Add("platform://")
135 Возвращает { HostIpList, ServerStartupWaitTime }
```

<a id="sym-1186514"></a>

## IMPLEMENT_MODULE

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyModule.cpp, строка 139 · prototype

```
IMPLEMENT_MODULE(FCookOnTheFlyModule,CookOnTheFly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1186515"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCotfServerConnection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1186516"></a>

## FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 23 · function

```
FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection(TUniquePtr<ICookOnTheFlyServerTransport> InTransport,const FString & InHost)
```

AST · строки 23–99

```
24 Инициализирует — : Transport(MoveTemp(InTransport)) , Host(InHost) , bIsSingleThreaded(!FGenericPlatformProcess::SupportsMultithreading())
28 Объявляет — using namespace UE::Cook;
30 Вызывает check(Transport)
32 Объявляет — TArray<FString> TargetPlatformNames;
33 Если (FPlatformProperties::RequiresCookedData())
35   Вызывает GetCookOnTheFlyTargetPlatforms(TargetPlatformNames)
38 Объявляет — FBufferArchive HandshakeRequestPayload;
39 Операция — HandshakeRequestPayload << TargetPlatformNames
40 Объявляет — bool bIsSingleThreaded_ = bIsSingleThreaded;
41 Операция — HandshakeRequestPayload << bIsSingleThreaded_
43 Если (!Transport->SendPayload(HandshakeRequestPayload))
45   Вызывает UE_LOGF(LogCotfServerConnection, Fatal, "Failed to send handshake request to server")
46   Завершает вызов без значения
49 Объявляет — FArrayReader ResponsePayload;
50 Если (!Transport->ReceivePayload(ResponsePayload))
52   Вызывает UE_LOGF(LogCotfServerConnection, Fatal, "Failed to receive handshake response from server")
53   Завершает вызов без значения
55 Объявляет — bool bIsOk;
56 Операция — ResponsePayload << bIsOk
57 Если (!bIsOk)
59   Вызывает UE_LOGF(LogCotfServerConnection, Fatal, "Couldn't handshake with server")
60   Завершает вызов без значения
62 Объявляет — FString ZenHostName;
63 Операция — ResponsePayload << PlatformName
64 Операция — ResponsePayload << ZenProjectName
65 Операция — ResponsePayload << ZenHostName
66 Операция — ResponsePayload << ZenHostPort
69 Если (ZenHostName == "localhost")
71   Объявляет — int32 NumRemoteHostNames = 0;
72   Операция — ResponsePayload << NumRemoteHostNames
73   Вызывает ZenHostNames.Reserve(NumRemoteHostNames)
74   Цикл — for (int32 RemoteHostIndex = 0; RemoteHostIndex < NumRemoteHostNames; RemoteHostIndex++)
76     Объявляет — FString RemoteHostName;
77     Операция — ResponsePayload << RemoteHostName
78     Вызывает ZenHostNames.Add(RemoteHostName)
81 Иначе
83   Вызывает ZenHostNames.Add(ZenHostName)
86 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FCookOnTheFlyServerConnection::OnEnginePreExit)
88 Записывает в Thread значение MakeUnique<FThread>( TEXT("CotfServerConnection"), [this]() { ThreadEntry(); }, [this]() { SingleThreadedTickFunction(); }, 8 * 1024)
```

<a id="sym-1186517"></a>

## FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection::__anon4f19f0d30102

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 91 · function

```
FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection::__anon4f19f0d30102()
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Вызывает ThreadEntry()
```

<a id="sym-1186518"></a>

## FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection::__anon4f19f0d30202

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 95 · function

```
FCookOnTheFlyServerConnection::FCookOnTheFlyServerConnection::__anon4f19f0d30202()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this]
96 Вызывает SingleThreadedTickFunction()
```

<a id="sym-1186519"></a>

## FCookOnTheFlyServerConnection::~FCookOnTheFlyServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 101 · function

```
FCookOnTheFlyServerConnection::~FCookOnTheFlyServerConnection()
```

AST · строки 101–105

```
103 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
104 Вызывает Disconnect()
```

<a id="sym-1186520"></a>

## FCookOnTheFlyServerConnection::GetHost

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 107 · function

```
const FString & FCookOnTheFlyServerConnection::GetHost() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Host
```

<a id="sym-1186521"></a>

## FCookOnTheFlyServerConnection::GetZenProjectName

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 112 · function

```
const FString & FCookOnTheFlyServerConnection::GetZenProjectName() const
```

Границы Ctags · строки 112–115

```
114 Возвращает ZenProjectName
```

<a id="sym-1186522"></a>

## FCookOnTheFlyServerConnection::GetZenHostNames

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 117 · function

```
const TArray<FString> FCookOnTheFlyServerConnection::GetZenHostNames() const
```

AST · строки 117–120

```
119 Возвращает ZenHostNames
```

<a id="sym-1186523"></a>

## FCookOnTheFlyServerConnection::GetZenHostPort

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 122 · function

```
const uint16 FCookOnTheFlyServerConnection::GetZenHostPort() const
```

AST · строки 122–125

```
124 Возвращает ZenHostPort
```

<a id="sym-1186524"></a>

## FCookOnTheFlyServerConnection::GetPlatformName

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 127 · function

```
const FString & FCookOnTheFlyServerConnection::GetPlatformName() const
```

Границы Ctags · строки 127–130

```
129 Возвращает PlatformName
```

<a id="sym-1186525"></a>

## FCookOnTheFlyServerConnection::IsSingleThreaded

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 132 · function

```
bool FCookOnTheFlyServerConnection::IsSingleThreaded() const
```

AST · строки 132–135

```
134 Возвращает bIsSingleThreaded
```

<a id="sym-1186526"></a>

## FCookOnTheFlyServerConnection::IsConnected

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 137 · function

```
bool FCookOnTheFlyServerConnection::IsConnected() const
```

Возвращает результат Transport.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Transport.IsValid()
```

<a id="sym-1186527"></a>

## FCookOnTheFlyServerConnection::SendRequest

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 142 · function

```
TFuture<UE::Cook::FCookOnTheFlyResponse> FCookOnTheFlyServerConnection::SendRequest(UE::Cook::FCookOnTheFlyRequest & Request)
```

AST · строки 142–192

```
144 Объявляет — using namespace UE::Cook;
146 Объявляет — const uint32 CorrelationId = NextCorrelationId++;
147 Объявляет — FCookOnTheFlyMessageHeader& RequestHeader = Request.GetHeader();
149 Записывает в RequestHeader.MessageStatus значение ECookOnTheFlyMessageStatus::Ok
150 Записывает в RequestHeader.CorrelationId значение CorrelationId
151 Записывает в RequestHeader.Timestamp значение FDateTime::UtcNow().GetTicks()
153 Объявляет — FBufferArchive RequestPayload;
154 Вызывает RequestPayload.Reserve(IntCastChecked<int32>(Request.TotalSize()))
156 Операция — RequestPayload << Request
158 Объявляет — FPendingRequest* PendingRequest = Alloc(CorrelationId);
159 Записывает в PendingRequest->RequestHeader значение RequestHeader
161 Объявляет — TFuture<FCookOnTheFlyResponse> FutureResponse = PendingRequest->ResponsePromise.GetFuture();
163 Объявляет — bool bOk = false;
164 Если (Transport)
166   Вызывает UE_LOGF(LogCotfServerConnection, Verbose, "Sending: %ls, Size='%lld'", *RequestHeader.ToString(), Request.TotalSize())
168   Объявляет — FScopeLock _(&TransportCritical);
169   Если (Transport->SendPayload(RequestPayload))
171     Если (bIsSingleThreaded)
173       Вызывает ProcessMessagesWhile([this, CorrelationId]() { return PendingRequests.Contains(CorrelationId); })
178     Записывает в bOk значение true
181 Если (!bOk)
183   Вызывает UE_LOGF(LogCotfServerConnection, Warning, "Failed to send: %ls, Size='%lld'", *RequestHeader.ToString(), Request.TotalSize())
185   Объявляет — FCookOnTheFlyResponse ErrorResponse(Request);
186   Вызывает ErrorResponse.SetStatus(ECookOnTheFlyMessageStatus::Error)
187   Вызывает PendingRequest->ResponsePromise.SetValue(ErrorResponse)
189   Вызывает Free(PendingRequest)
191 Возвращает FutureResponse
```

<a id="sym-1186528"></a>

## FCookOnTheFlyServerConnection::SendRequest::__anon4f19f0d30302

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 174 · function

```
FCookOnTheFlyServerConnection::SendRequest::__anon4f19f0d30302()
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [this, CorrelationId]
175 Возвращает PendingRequests.Contains(CorrelationId)
```

<a id="sym-1186529"></a>

## FCookOnTheFlyServerConnection::DECLARE_DERIVED_EVENT

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 194 · prototype

```
FCookOnTheFlyServerConnection::DECLARE_DERIVED_EVENT(FCookOnTheFlyServerConnection,UE::Cook::ICookOnTheFlyServerConnection::FMessageEvent,FMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1186530"></a>

## FCookOnTheFlyServerConnection::OnMessage

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 195 · function

```
FMessageEvent & FCookOnTheFlyServerConnection::OnMessage()
```

Границы Ctags · строки 195–198

```
197 Возвращает MessageEvent
```

<a id="sym-1186531"></a>

## FCookOnTheFlyServerConnection::GetCookOnTheFlyTargetPlatforms

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 201 · function

```
void FCookOnTheFlyServerConnection::GetCookOnTheFlyTargetPlatforms(TArray<FString> & TargetPlatformNames)
```

AST · строки 201–217

```
203 Вызывает FPlatformMisc::GetValidTargetPlatforms(TargetPlatformNames)
207 Если (FPlatformProperties::IsClientOnly())
209   Перебор — for (FString& TargetPlatformName : TargetPlatformNames)
211     Если (!TargetPlatformName.Contains(TEXT("Client")))
213       Вызывает TargetPlatformName.Append(TEXT("Client"))
```

<a id="sym-1186532"></a>

## FCookOnTheFlyServerConnection::Disconnect

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 219 · function

```
void FCookOnTheFlyServerConnection::Disconnect()
```

AST · строки 219–230

```
221 Если (!bStopRequested.Exchange(true))
223   Если (Transport)
225     Вызывает Transport->Disconnect()
227   Вызывает Thread->Join()
228   Вызывает Thread.Reset()
```

<a id="sym-1186533"></a>

## FCookOnTheFlyServerConnection::ProcessMessagesWhile

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 232 · function

```
bool FCookOnTheFlyServerConnection::ProcessMessagesWhile(TFunctionRef<bool ()> Condition)
```

AST · строки 232–293

```
234 Объявляет — using namespace UE::Cook;
236 Цикл с условием — while (Condition())
238   Объявляет — FArrayReader MessagePayload;
239   Если (!Transport || !Transport->ReceivePayload(MessagePayload))
241     Вызывает UE_LOGF(LogCotfServerConnection, Warning, "Failed to receive message from server")
242     Возвращает false
245   Объявляет — FCookOnTheFlyMessageHeader MessageHeader;
246   Объявляет — TArray<uint8> MessageBody;
248   Операция — MessagePayload << MessageHeader
249   Операция — MessagePayload << MessageBody
251   Вызывает UE_LOGF(LogCotfServerConnection, Verbose, "Received: %ls, Size='%d'", *MessageHeader.ToString(), MessagePayload.Num())
253   Объявляет — const bool bIsResponse = EnumHasAnyFlags(MessageHeader.MessageType, ECookOnTheFlyMessage::Response);
254   Объявляет — const bool bIsRequest = EnumHasAnyFlags(MessageHeader.MessageType, ECookOnTheFlyMessage::Request);
256   Если (bIsRequest)
258     Вызывает UE_LOGF(LogCotfServerConnection, Warning, "Received request from server, ignoring")
260   Иначе
260     Если (bIsResponse)
262       Объявляет — FPendingRequest* PendingRequest = GetRequest(MessageHeader.CorrelationId);
263       Если (!PendingRequest)
265         Вызывает UE_LOGF(LogCotfServerConnection, Warning, "Failed to match response with id '%u' to an existing request", MessageHeader.CorrelationId)
266         Возвращает false
269       Вызывает check(PendingRequest->RequestHeader.CorrelationId == MessageHeader.CorrelationId)
271       Объявляет — FCookOnTheFlyResponse Response;
272       Вызывает Response.SetHeader(MessageHeader)
273       Вызывает Response.SetBody(MoveTemp(MessageBody))
275       Вызывает PendingRequest->ResponsePromise.SetValue(MoveTemp(Response))
277       Вызывает Free(PendingRequest)
279     Иначе
281       Объявляет — FCookOnTheFlyMessage Message;
282       Вызывает Message.SetHeader(MessageHeader)
283       Вызывает Message.SetBody(MoveTemp(MessageBody))
285       Если (MessageEvent.IsBound())
287         Вызывает MessageEvent.Broadcast(Message)
292 Возвращает true
```

<a id="sym-1186534"></a>

## FCookOnTheFlyServerConnection::ThreadEntry

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 295 · function

```
void FCookOnTheFlyServerConnection::ThreadEntry()
```

AST · строки 295–305

```
297 Вызывает ProcessMessagesWhile([this]() { return !bStopRequested.Load(); })
302 Вызывает UE_LOGF(LogCotfServerConnection, Display, "Terminating connection to server")
303 Вызывает Flush()
304 Вызывает Transport.Reset()
```

<a id="sym-1186535"></a>

## FCookOnTheFlyServerConnection::ThreadEntry::__anon4f19f0d30402

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 298 · function

```
FCookOnTheFlyServerConnection::ThreadEntry::__anon4f19f0d30402()
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Возвращает !bStopRequested.Load()
```

<a id="sym-1186536"></a>

## FCookOnTheFlyServerConnection::SingleThreadedTickFunction

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 307 · function

```
void FCookOnTheFlyServerConnection::SingleThreadedTickFunction()
```

AST · строки 307–313

```
309 Вызывает ProcessMessagesWhile([this]() { return Transport && Transport->HasPendingPayload(); })
```

<a id="sym-1186537"></a>

## FCookOnTheFlyServerConnection::SingleThreadedTickFunction::__anon4f19f0d30502

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 310 · function

```
FCookOnTheFlyServerConnection::SingleThreadedTickFunction::__anon4f19f0d30502()
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [this]
311 Возвращает Transport && Transport->HasPendingPayload()
```

<a id="sym-1186538"></a>

## FCookOnTheFlyServerConnection::Alloc

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 321 · function

```
FPendingRequest * FCookOnTheFlyServerConnection::Alloc(uint32 CorrelationId)
```

AST · строки 321–326

```
323 Объявляет — FScopeLock _(&RequestsCriticalSection);
324 Объявляет — TUniquePtr<FPendingRequest>& NewPendingRequest = PendingRequests.Add(CorrelationId, MakeUnique<FPendingRequest>());
325 Возвращает NewPendingRequest.Get()
```

<a id="sym-1186539"></a>

## FCookOnTheFlyServerConnection::Free

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 328 · function

```
void FCookOnTheFlyServerConnection::Free(FPendingRequest * PendingRequest)
```

AST · строки 328–332

```
330 Объявляет — FScopeLock _(&RequestsCriticalSection);
331 Вызывает PendingRequests.Remove(PendingRequest->RequestHeader.CorrelationId)
```

<a id="sym-1186540"></a>

## FCookOnTheFlyServerConnection::Flush

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 334 · function

```
void FCookOnTheFlyServerConnection::Flush()
```

AST · строки 334–351

```
336 Если (!PendingRequests.IsEmpty())
338   Объявляет — using namespace UE::Cook;
339   Объявляет — FCookOnTheFlyRequest SyntheticRequest;
340   Объявляет — FScopeLock _(&RequestsCriticalSection);
341   Перебор — for (const TPair<uint32, TUniquePtr<FPendingRequest>>& Pair : PendingRequests)
343     Объявляет — FPendingRequest& PendingRequest = *Pair.Value;
344     Вызывает SyntheticRequest.SetHeader(PendingRequest.RequestHeader)
345     Объявляет — FCookOnTheFlyResponse ErrorResponse(SyntheticRequest);
346     Вызывает ErrorResponse.SetStatus(ECookOnTheFlyMessageStatus::Error)
347     Вызывает PendingRequest.ResponsePromise.SetValue(ErrorResponse)
349   Вызывает PendingRequests.Empty()
```

<a id="sym-1186541"></a>

## FCookOnTheFlyServerConnection::GetRequest

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 353 · function

```
FPendingRequest * FCookOnTheFlyServerConnection::GetRequest(uint32 CorrelationId)
```

AST · строки 353–363

```
355 Объявляет — FScopeLock _(&RequestsCriticalSection);
357 Если (TUniquePtr<FPendingRequest>* PendingRequest = PendingRequests.Find(CorrelationId))
359   Возвращает PendingRequest->Get()
362 Возвращает nullptr
```

<a id="sym-1186542"></a>

## FCookOnTheFlyServerConnection::OnEnginePreExit

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 365 · function

```
void FCookOnTheFlyServerConnection::OnEnginePreExit()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает Disconnect()
```

<a id="sym-1186543"></a>

## MakeCookOnTheFlyServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.cpp, строка 387 · function

```
UE::Cook::ICookOnTheFlyServerConnection * MakeCookOnTheFlyServerConnection(TUniquePtr<ICookOnTheFlyServerTransport> InTransport,const FString & InHost)
```

AST · строки 387–390

```
389 Возвращает new FCookOnTheFlyServerConnection(MoveTemp(InTransport), InHost)
```

<a id="sym-1186544"></a>

## ICookOnTheFlyServerTransport::ICookOnTheFlyServerTransport

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 12 · function

```
ICookOnTheFlyServerTransport::ICookOnTheFlyServerTransport()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1186545"></a>

## ICookOnTheFlyServerTransport::~ICookOnTheFlyServerTransport

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 13 · prototype

```
ICookOnTheFlyServerTransport::~ICookOnTheFlyServerTransport()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186546"></a>

## ICookOnTheFlyServerTransport::Initialize

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 15 · prototype

```
bool ICookOnTheFlyServerTransport::Initialize(const TCHAR *)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186547"></a>

## ICookOnTheFlyServerTransport::Disconnect

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 16 · prototype

```
void ICookOnTheFlyServerTransport::Disconnect()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186548"></a>

## ICookOnTheFlyServerTransport::SendPayload

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 17 · prototype

```
bool ICookOnTheFlyServerTransport::SendPayload(const TArray<uint8> & Payload)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186549"></a>

## ICookOnTheFlyServerTransport::HasPendingPayload

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 18 · prototype

```
bool ICookOnTheFlyServerTransport::HasPendingPayload()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186550"></a>

## ICookOnTheFlyServerTransport::ReceivePayload

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 19 · prototype

```
bool ICookOnTheFlyServerTransport::ReceivePayload(FArrayReader & Payload)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186551"></a>

## MakeCookOnTheFlyServerConnection

Source/Runtime/CookOnTheFly/Private/CookOnTheFlyServerConnection.h, строка 22 · prototype

```
UE::Cook::ICookOnTheFlyServerConnection * MakeCookOnTheFlyServerConnection(TUniquePtr<ICookOnTheFlyServerTransport> InTransport,const FString & InHost)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186543)

<a id="sym-1186552"></a>

## __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::FSimpleAbstractSocket_PlatformProtocol

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 19 · function

```
__anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::FSimpleAbstractSocket_PlatformProtocol(IPlatformHostSocketPtr InHostSocket)
```

AST · строки 19–23

```
20 Инициализирует — : HostSocket(InHostSocket)
22 Вызывает check(HostSocket != nullptr)
```

<a id="sym-1186553"></a>

## __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::Receive

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 25 · function

```
bool __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::Receive(uint8 * Results,int32 Size) const
```

AST · строки 25–29

```
27 Объявляет — uint64 BytesReceived;
28 Возвращает (HostSocket->Receive(Results, Size, BytesReceived) == IPlatformHostSocket::EResultNet::Ok)
```

<a id="sym-1186554"></a>

## __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::Send

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 31 · function

```
bool __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::Send(const uint8 * Buffer,int32 Size) const
```

AST · строки 31–34

```
33 Возвращает (HostSocket->Send(Buffer, Size) == IPlatformHostSocket::EResultNet::Ok)
```

<a id="sym-1186555"></a>

## __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::GetMagic

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 36 · function

```
uint32 __anon4bd09aa90111::FSimpleAbstractSocket_PlatformProtocol::GetMagic() const
```

AST · строки 36–39

```
38 Возвращает 0x9E2B83C7
```

<a id="sym-1186556"></a>

## FPlatformTransport::FPlatformTransport

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 47 · function

```
FPlatformTransport::FPlatformTransport(int32 InProtocolIndex,const FString & InProtocolName)
```

AST · строки 47–52

```
48 Инициализирует — : ProtocolIndex(InProtocolIndex) , ProtocolName(InProtocolName) , HostSocket(nullptr)
51 Пустое тело функции.
```

<a id="sym-1186557"></a>

## FPlatformTransport::Initialize

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 55 · function

```
bool FPlatformTransport::Initialize(const TCHAR * InHostIp)
```

AST · строки 55–79

```
57 Вызывает check(HostSocket == nullptr)
59 Объявляет — IPlatformHostCommunication& HostCommunication = FPlatformMisc::GetPlatformHostCommunication();
61 Если (!HostCommunication.Available())
63   Возвращает false
66 Записывает в HostSocket значение HostCommunication.OpenConnection(ProtocolIndex, ProtocolName)
68 Если (!HostSocket)
70   Возвращает false
73 Вызывает UE_LOGF(LogCookOnTheFly, Display, "Waiting for the server to accept the connection (custom protocol)...")
78 Возвращает WaitUntilConnected()
```

<a id="sym-1186558"></a>

## FPlatformTransport::SendPayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 82 · function

```
bool FPlatformTransport::SendPayload(const TArray<uint8> & Payload)
```

AST · строки 82–85

```
84 Возвращает FNFSMessageHeader::WrapAndSendPayload(Payload, FSimpleAbstractSocket_PlatformProtocol(HostSocket))
```

<a id="sym-1186559"></a>

## FPlatformTransport::ReceivePayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 88 · function

```
bool FPlatformTransport::ReceivePayload(FArrayReader & Payload)
```

AST · строки 88–91

```
90 Возвращает FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_PlatformProtocol(HostSocket))
```

<a id="sym-1186560"></a>

## FPlatformTransport::WaitUntilConnected

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 94 · function

```
bool FPlatformTransport::WaitUntilConnected()
```

AST · строки 94–111

```
96 Цикл с условием — while (true)
98   Объявляет — IPlatformHostSocket::EConnectionState ConnectionState = HostSocket->GetState();
102   Если (HostSocket->GetState() != IPlatformHostSocket::EConnectionState::Created)
104     Выходит из ближайшего цикла или switch — break;
107   Вызывает FPlatformProcess::Sleep(0.5f)
110 Возвращает HostSocket->GetState() == IPlatformHostSocket::EConnectionState::Connected
```

<a id="sym-1186561"></a>

## FPlatformTransport::HasPendingPayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 113 · function

```
bool FPlatformTransport::HasPendingPayload()
```

AST · строки 113–117

```
115 Вызывает checkNoEntry()
116 Возвращает false
```

<a id="sym-1186562"></a>

## FPlatformTransport::Disconnect

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 119 · function

```
void FPlatformTransport::Disconnect()
```

AST · строки 119–126

```
121 Объявляет — IPlatformHostCommunication& HostCommunication = FPlatformMisc::GetPlatformHostCommunication();
122 Если (HostCommunication.Available())
124   Вызывает HostCommunication.CloseConnection(HostSocket)
```

<a id="sym-1186563"></a>

## FPlatformTransport::~FPlatformTransport

Source/Runtime/CookOnTheFly/Private/PlatformTransport.cpp, строка 128 · function

```
FPlatformTransport::~FPlatformTransport()
```

AST · строки 128–141

```
130 Если (HostSocket)
132   Объявляет — IPlatformHostCommunication& HostCommunication = FPlatformMisc::GetPlatformHostCommunication();
134   Если (HostCommunication.Available())
136     Вызывает HostCommunication.CloseConnection(HostSocket)
138     Записывает в HostSocket значение nullptr
```

<a id="sym-1186564"></a>

## FPlatformTransport::FPlatformTransport

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 17 · prototype

```
FPlatformTransport::FPlatformTransport(int32 InProtocolIndex,const FString & InProtocolName)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186556)

<a id="sym-1186565"></a>

## FPlatformTransport::~FPlatformTransport

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 18 · prototype

```
FPlatformTransport::~FPlatformTransport()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186563)

<a id="sym-1186566"></a>

## FPlatformTransport::Initialize

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 21 · prototype

```
bool FPlatformTransport::Initialize(const TCHAR * HostIp)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186557)

Комментарий исходника

```
~ Begin ICookOnTheFlyServerTransport interface
```

<a id="sym-1186567"></a>

## FPlatformTransport::SendPayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 22 · prototype

```
bool FPlatformTransport::SendPayload(const TArray<uint8> & Payload)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186558)

<a id="sym-1186568"></a>

## FPlatformTransport::ReceivePayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 23 · prototype

```
bool FPlatformTransport::ReceivePayload(FArrayReader & Payload)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186559)

<a id="sym-1186569"></a>

## FPlatformTransport::HasPendingPayload

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 24 · prototype

```
bool FPlatformTransport::HasPendingPayload()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186561)

<a id="sym-1186570"></a>

## FPlatformTransport::Disconnect

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 25 · prototype

```
void FPlatformTransport::Disconnect()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186562)

<a id="sym-1186571"></a>

## FPlatformTransport::WaitUntilConnected

Source/Runtime/CookOnTheFly/Private/PlatformTransport.h, строка 34 · prototype

```
bool FPlatformTransport::WaitUntilConnected()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186560)

Комментарий исходника

```
Wait until HostSocket is in a non-default state (preferably Connected).
@return True is the socket is Connected, false otherwise (an error or if the host pc immediately disconnects).
```

<a id="sym-1186572"></a>

## FTCPTransport::FTCPTransport

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 12 · function

```
FTCPTransport::FTCPTransport()
```

AST · строки 12–16

```
13 Инициализирует — :FileSocket(NULL) ,MCSocket(NULL)
15 Пустое тело функции.
```

<a id="sym-1186573"></a>

## FTCPTransport::Initialize

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 18 · function

```
bool FTCPTransport::Initialize(const TCHAR * InHostIp)
```

AST · строки 18–67

```
20 Объявляет — ISocketSubsystem* SSS = ISocketSubsystem::Get();
22 Объявляет — FString HostIp = InHostIp;
26 Вызывает HostIp.RemoveFromStart(TEXT("tcp://"))
30 Объявляет — TSharedRef<FInternetAddr> Addr = SSS->CreateInternetAddr();
31 Объявляет — bool bIsValid;
33 Объявляет — FIPv4Endpoint FileServerEndpoint;
34 Если (FIPv4Endpoint::Parse(InHostIp, FileServerEndpoint) || FIPv4Endpoint::FromHostAndPort(InHostIp, FileServerEndpoint))
36   Вызывает Addr->SetIp(FileServerEndpoint.Address.Value)
37   Вызывает Addr->SetPort(FileServerEndpoint.Port == 0 ? DEFAULT_TCP_FILE_SERVING_PORT : FileServerEndpoint.Port)
38   Записывает в bIsValid значение true
40 Иначе
42   Вызывает Addr->SetIp(*HostIp, bIsValid)
43   Вызывает Addr->SetPort(DEFAULT_TCP_FILE_SERVING_PORT)
46 Если (bIsValid)
49   Записывает в FileSocket значение SSS->CreateSocket(NAME_Stream, TEXT("COTF tcp"), Addr->GetProtocolType())
52   Если (FileSocket == nullptr || FileSocket->Connect(*Addr) == false)
55     Вызывает SSS->DestroySocket(FileSocket)
56     Записывает в FileSocket значение NULL
57     Вызывает UE_LOGF(LogCookOnTheFly, Error, "Failed to connect to COTF server at %ls.", *Addr->ToString(true))
59   Записывает в HostName значение Addr->ToString(false)
62 Ветка препроцессора — #if USE_MCSOCKET_FOR_NFS
63   Записывает в MCSocket значение new FMultichannelTcpSocket(FileSocket, 64 * 1024 * 1024)
66 Возвращает ( FileSocket || MCSocket )
```

<a id="sym-1186574"></a>

## FTCPTransport::SendPayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 70 · function

```
bool FTCPTransport::SendPayload(const TArray<uint8> & Payload)
```

AST · строки 70–77

```
72 Ветка препроцессора — #if USE_MCSOCKET_FOR_NFS
73   Возвращает FNFSMessageHeader::WrapAndSendPayload(Payload, FSimpleAbstractSocket_FMultichannelTCPSocket(MCSocket, NFS_Channels::Main))
74   Ветка препроцессора — #else
75     Возвращает FNFSMessageHeader::WrapAndSendPayload(Payload, FSimpleAbstractSocket_FSocket(FileSocket))
```

<a id="sym-1186575"></a>

## FTCPTransport::ReceivePayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 80 · function

```
bool FTCPTransport::ReceivePayload(FArrayReader & Payload)
```

AST · строки 80–87

```
82 Ветка препроцессора — #if USE_MCSOCKET_FOR_NFS
83   Возвращает FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_FMultichannelTCPSocket(MCSocket, NFS_Channels::Main))
84   Ветка препроцессора — #else
85     Возвращает FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_FSocket(FileSocket))
```

<a id="sym-1186576"></a>

## FTCPTransport::HasPendingPayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 89 · function

```
bool FTCPTransport::HasPendingPayload()
```

AST · строки 89–97

```
91 Ветка препроцессора — #if USE_MCSOCKET_FOR_NFS
92   Возвращает MCSocket->DataAvailable(NFS_Channels::Main) > 0
93   Ветка препроцессора — #else
94     Объявляет — uint32 PendingDataSize;
95     Возвращает FileSocket->HasPendingData(PendingDataSize)
```

<a id="sym-1186577"></a>

## FTCPTransport::Disconnect

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 99 · function

```
void FTCPTransport::Disconnect()
```

AST · строки 99–106

```
101 Ветка препроцессора — #if USE_MCSOCKET_FOR_NFS
102   Вызывает checkNoEntry()
103   Ветка препроцессора — #else
104     Вызывает FileSocket->Close()
```

<a id="sym-1186578"></a>

## FTCPTransport::~FTCPTransport

Source/Runtime/CookOnTheFly/Private/TCPTransport.cpp, строка 108 · function

```
FTCPTransport::~FTCPTransport()
```

AST · строки 108–115

```
111 Операция — delete MCSocket
112 Записывает в MCSocket значение NULL
113 Вызывает ISocketSubsystem::Get()->DestroySocket(FileSocket)
114 Записывает в FileSocket значение NULL
```

<a id="sym-1186579"></a>

## FTCPTransport::FTCPTransport

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 13 · prototype

```
FTCPTransport::FTCPTransport()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186572)

<a id="sym-1186580"></a>

## FTCPTransport::~FTCPTransport

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 14 · prototype

```
FTCPTransport::~FTCPTransport()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186578)

<a id="sym-1186581"></a>

## FTCPTransport::Initialize

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 17 · prototype

```
bool FTCPTransport::Initialize(const TCHAR * HostIp)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186573)

Комментарий исходника

```
ITransport Interface.
```

<a id="sym-1186582"></a>

## FTCPTransport::SendPayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 18 · prototype

```
bool FTCPTransport::SendPayload(const TArray<uint8> & Payload)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186574)

<a id="sym-1186583"></a>

## FTCPTransport::ReceivePayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 19 · prototype

```
bool FTCPTransport::ReceivePayload(FArrayReader & Payload)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186575)

<a id="sym-1186584"></a>

## FTCPTransport::HasPendingPayload

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 20 · prototype

```
bool FTCPTransport::HasPendingPayload()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186576)

<a id="sym-1186585"></a>

## FTCPTransport::Disconnect

Source/Runtime/CookOnTheFly/Private/TCPTransport.h, строка 21 · prototype

```
void FTCPTransport::Disconnect()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186577)

<a id="sym-1186586"></a>

## IsRunningHybridCookedEditor

Source/Runtime/Core/Internal/CoreGlobalsInternal.h, строка 17 · function

```
bool IsRunningHybridCookedEditor()
```

AST · строки 17–29

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (!PRIVATE_GHasInitializedHybridCookedEditor)
22     Записывает в PRIVATE_GIsRunningHybridCookedEditor значение FParse::Param(FCommandLine::Get(), TEXT("hybridcookededitor"))
23     Записывает в PRIVATE_GHasInitializedHybridCookedEditor значение true
25   Возвращает PRIVATE_GIsRunningHybridCookedEditor
26   Ветка препроцессора — #else
27     Возвращает false
```

<a id="sym-1186587"></a>

## UE::FGenericPlatformIoDispatcher::FFileHandle::IsValid

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 22 · function

```
bool UE::FGenericPlatformIoDispatcher::FFileHandle::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Handle.IsValid()
```

<a id="sym-1186588"></a>

## UE::FGenericPlatformIoDispatcher::FGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 31 · prototype

```
UE::FGenericPlatformIoDispatcher::FGenericPlatformIoDispatcher(FPlatformIoDispatcherCreateParams && Params)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186598)

<a id="sym-1186589"></a>

## UE::FGenericPlatformIoDispatcher::~FGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 32 · prototype

```
UE::FGenericPlatformIoDispatcher::~FGenericPlatformIoDispatcher()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186599)

<a id="sym-1186590"></a>

## UE::FGenericPlatformIoDispatcher::OpenFile

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 35 · prototype

```
TIoStatusOr<FIoFileHandle> UE::FGenericPlatformIoDispatcher::OpenFile(const TCHAR * Filename,const FIoFileProperties & FileProperties,FIoFileStat * OutStat=nullptr)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186600)

Комментарий исходника

```
IIoPlatformFile
```

<a id="sym-1186591"></a>

## UE::FGenericPlatformIoDispatcher::CloseFile

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 36 · prototype

```
FIoStatus UE::FGenericPlatformIoDispatcher::CloseFile(FIoFileHandle FileHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186601)

<a id="sym-1186592"></a>

## UE::FGenericPlatformIoDispatcher::OnInitialize

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 40 · prototype

```
FIoStatus UE::FGenericPlatformIoDispatcher::OnInitialize()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186602)

Комментарий исходника

```
FPlatformIoDispatcherBase
```

<a id="sym-1186593"></a>

## UE::FGenericPlatformIoDispatcher::Tick

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 41 · prototype

```
bool UE::FGenericPlatformIoDispatcher::Tick()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186603)

<a id="sym-1186594"></a>

## UE::FGenericPlatformIoDispatcher::OnIoThreadEntry

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 42 · prototype

```
uint32 UE::FGenericPlatformIoDispatcher::OnIoThreadEntry()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186604)

<a id="sym-1186595"></a>

## UE::FGenericPlatformIoDispatcher::OnWakeUp

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 43 · prototype

```
void UE::FGenericPlatformIoDispatcher::OnWakeUp()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186605)

<a id="sym-1186596"></a>

## UE::FGenericPlatformIoDispatcher::GetPlatformFileInfo

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 44 · prototype

```
FIoPlatformFileInfo UE::FGenericPlatformIoDispatcher::GetPlatformFileInfo(FIoFileHandle FileHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186607)

<a id="sym-1186597"></a>

## UE::FGenericPlatformIoDispatcher::ProcessFileIo

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 46 · prototype

```
bool UE::FGenericPlatformIoDispatcher::ProcessFileIo(bool & bOutWaitingForMemory)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186606)

<a id="sym-1186598"></a>

## UE::FGenericPlatformIoDispatcher::FGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 51 · function

```
UE::FGenericPlatformIoDispatcher::FGenericPlatformIoDispatcher(FPlatformIoDispatcherCreateParams && Params)
```

AST · строки 51–54

```
52 Инициализирует — : FPlatformIoDispatcherBase(MoveTemp(Params))
53 Пустое тело функции.
```

<a id="sym-1186599"></a>

## UE::FGenericPlatformIoDispatcher::~FGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 56 · function

```
UE::FGenericPlatformIoDispatcher::~FGenericPlatformIoDispatcher()
```

AST · строки 56–64

```
58 Записывает в bStopRequested значение true
59 Если (Thread.IsValid())
61   Вызывает WakeUpEvent->Trigger()
62   Вызывает Thread.Reset()
```

<a id="sym-1186600"></a>

## UE::FGenericPlatformIoDispatcher::OpenFile

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 66 · function

```
TIoStatusOr<FIoFileHandle> UE::FGenericPlatformIoDispatcher::OpenFile(const TCHAR * Filename,const FIoFileProperties & FileProperties,FIoFileStat * OutStat)
```

AST · строки 66–93

```
68 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
70 Объявляет — TUniquePtr<FFileHandle> FileHandle = MakeUnique<FFileHandle>();
71 Записывает в FileHandle->FileSize значение Ipf.FileSize(Filename)
72 Записывает в FileHandle->CompressionBlockSize значение FileProperties.CompressionBlockSize
73 Записывает в FileHandle->FileId значение GetNextFileId()
74 Вызывает check(FileHandle->FileId > 0)
76 Если (FileHandle->FileSize < 0)
78   Возвращает FIoStatus(EIoErrorCode::NotFound)
81 Вызывает FileHandle->Handle.Reset(Ipf.OpenReadNoBuffering(Filename))
82 Если (FileHandle.IsValid() == false)
84   Возвращает FIoStatus(EIoErrorCode::NotFound)
87 Если (OutStat != nullptr)
89   Записывает в OutStat->FileSize значение FileHandle->FileSize
92 Возвращает FIoFileHandle(UPTRINT(FileHandle.Release()))
```

<a id="sym-1186601"></a>

## UE::FGenericPlatformIoDispatcher::CloseFile

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 95 · function

```
FIoStatus UE::FGenericPlatformIoDispatcher::CloseFile(FIoFileHandle FileHandle)
```

AST · строки 95–104

```
97 Если (FileHandle.IsValid())
99   Объявляет — FFileHandle* Handle = reinterpret_cast<FFileHandle*>(FileHandle.Value());
100   Операция — delete Handle
103 Возвращает FIoStatus::Ok
```

<a id="sym-1186602"></a>

## UE::FGenericPlatformIoDispatcher::OnInitialize

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 106 · function

```
FIoStatus UE::FGenericPlatformIoDispatcher::OnInitialize()
```

AST · строки 106–121

```
108 Записывает в FileBlockSize значение (GIoDispatcherBufferSizeKB > 0 ? uint32(GIoDispatcherBufferSizeKB) << 10 : 256 << 10)
109 Объявляет — const bool bSortByOffset = GIoDispatcherSortRequestsByOffset > 0;
110 Объявляет — const uint32 DefaultCompressionBlockSize = 64 << 10;
112 Вызывает UE_LOGF(LogPlatformIoDispatcher, Log, "Initializing, Platform='%ls', ReadSize=%dKB, ReadMemory=%dMB, FileCache=%dMB, RequestSorting=%ls, MaxConcurrentDecodeJobs=%d", TEXT("Generic"), GIoDispatcherBufferSizeKB, GIoDispatcherBufferMemoryMB, GIoDispatcherCacheSizeMB, bSortByOffset ? TEXT("ByOffset") : TEXT("BySeqNo"), GIoDispatcherDecompressionWorkerCount)
115 Вызывает ChunkBlockMemoryPool.Initialize(GIoDispatcherDecompressionWorkerCount + 1, DefaultCompressionBlockSize)
116 Вызывает FileBlockMemoryPool.Initialize(FileBlockSize, GIoDispatcherBufferMemoryMB << 20, GIoDispatcherBufferAlignment)
117 Вызывает FileBlockCache.Initialize(FileBlockSize, uint64(GIoDispatcherCacheSizeMB) << 20)
118 Вызывает IoQueue.SortByOffset(bSortByOffset)
120 Возвращает FIoStatus::Ok
```

<a id="sym-1186603"></a>

## UE::FGenericPlatformIoDispatcher::Tick

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 123 · function

```
bool UE::FGenericPlatformIoDispatcher::Tick()
```

AST · строки 123–138

```
126 Объявляет — bool bDidSomething = false;
127 Цикл — for (;;)
129   Объявляет — bool bWaitingForMemory = false;
130   Если (ProcessFileIo(bWaitingForMemory) == false)
132     Выходит из ближайшего цикла или switch — break;
134   Записывает в bDidSomething значение true
137 Возвращает bDidSomething
```

<a id="sym-1186604"></a>

## UE::FGenericPlatformIoDispatcher::OnIoThreadEntry

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 140 · function

```
uint32 UE::FGenericPlatformIoDispatcher::OnIoThreadEntry()
```

AST · строки 140–167

```
142 Цикл — for(;;)
144   Объявляет — bool bWaitingForMemory = false;
145   Объявляет — const bool bDidSomething = ProcessFileIo(bWaitingForMemory);
146   Если (bDidSomething == false)
148     Если (bStopRequested)
150       Выходит из ближайшего цикла или switch — break;
153     Если (bWaitingForMemory)
155       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForMemory)
156       Вызывает WakeUpEvent->Wait()
158     Иначе
160       Вызывает WakeUpEvent->Wait()
166 Возвращает 0
```

<a id="sym-1186605"></a>

## UE::FGenericPlatformIoDispatcher::OnWakeUp

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 169 · function

```
void UE::FGenericPlatformIoDispatcher::OnWakeUp()
```

Передаёт управление WakeUpEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает WakeUpEvent->Trigger()
```

<a id="sym-1186606"></a>

## UE::FGenericPlatformIoDispatcher::ProcessFileIo

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 174 · function

```
bool UE::FGenericPlatformIoDispatcher::ProcessFileIo(bool & bOutWaitingForMemory)
```

AST · строки 174–244

```
176 Записывает в bOutWaitingForMemory значение false
177 Объявляет — FIoFileBlockRequest* FileBlockRequest = nullptr;
179 Объявляет — UE::TUniqueLock QueueLock(IoQueue);
180 Если (FIoFileBlockRequest* NextPending = IoQueue.Peek(); NextPending != nullptr)
182   Если (NextPending->ErrorCode == EIoErrorCode::Cancelled)
184     Записывает в FileBlockRequest значение IoQueue.Dequeue()
186   Иначе
188     Записывает в NextPending->Buffer значение FileBlockMemoryPool.Alloc(NextPending->BufferHandle)
189     Если (NextPending->BufferHandle.IsValid())
191       Записывает в FileBlockRequest значение IoQueue.Dequeue()
193     Иначе
195       Записывает в bOutWaitingForMemory значение true
201 Если (FileBlockRequest == nullptr)
203   Возвращает false
205 Вызывает check(FileBlockRequest->Size > 0)
206 Вызывает check(FileBlockRequest->EncodedBlockRequests.IsEmpty() == false)
207 Вызывает check(FileBlockRequest->QueueStatus == FIoFileBlockRequest::EQueueStatus::Dequeued)
209 Если (FileBlockRequest->ErrorCode != EIoErrorCode::Cancelled)
211   Записывает в FileBlockRequest->ErrorCode значение EIoErrorCode::Ok
212   Если (FileBlockCache.Get(*FileBlockRequest) == false)
214     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadBlockFromFile)
216     Объявляет — FFileHandle& FileHandle = *reinterpret_cast<FFileHandle*>(FileBlockRequest->FileHandle.Value());
217     Объявляет — int32 RetryCount = 0;
219     Вызывает Stats.OnFileBlockReadStarted(*FileBlockRequest)
220     Записывает в FileBlockRequest->ErrorCode значение EIoErrorCode::ReadError
221     Цикл с условием — while (RetryCount++ < 10)
223       Если (FileHandle.Handle->Seek(int64(FileBlockRequest->FileOffset)) == false)
225         Вызывает UE_LOGF(LogPlatformIoDispatcher, Warning, "Failed to seek to offset %lld", int64(FileBlockRequest->FileOffset))
226         Переходит к следующей итерации — continue;
228       Если (FileHandle.Handle->Read(reinterpret_cast<uint8*>(FileBlockRequest->Buffer), int64(FileBlockRequest->Size)) == false)
230         Вызывает UE_LOGF(LogPlatformIoDispatcher, Warning, "Failed to read %lld bytes at offset %lld", int64(FileBlockRequest->Size), int64(FileBlockRequest->FileOffset))
231         Переходит к следующей итерации — continue;
233       Записывает в FileBlockRequest->ErrorCode значение EIoErrorCode::Ok
234       Вызывает FileBlockCache.Put(*FileBlockRequest)
235       Выходит из ближайшего цикла или switch — break;
237     Вызывает Stats.OnFileBlockReadCompleted(*FileBlockRequest)
241 Вызывает EnqueueCompletedFileBlock(*FileBlockRequest)
243 Возвращает true
```

<a id="sym-1186607"></a>

## UE::FGenericPlatformIoDispatcher::GetPlatformFileInfo

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 246 · function

```
FIoPlatformFileInfo UE::FGenericPlatformIoDispatcher::GetPlatformFileInfo(FIoFileHandle FileHandle)
```

AST · строки 246–259

```
248 Если (const FFileHandle* InternalHandle = reinterpret_cast<const FFileHandle*>(FileHandle.Value()))
250   Возвращает FIoPlatformFileInfo { .FileSize = InternalHandle->FileSize, .FileId = InternalHandle->FileId, .CompressionBlockSize = InternalHandle->CompressionBlockSize }
258 Возвращает FIoPlatformFileInfo{}
```

<a id="sym-1186608"></a>

## UE::FGenericPlatformIoDispatcherFactory::Create

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 262 · function

```
TUniquePtr<IPlatformIoDispatcher> UE::FGenericPlatformIoDispatcherFactory::Create(FPlatformIoDispatcherCreateParams && Params)
```

AST · строки 262–265

```
264 Возвращает MakeUnique<FGenericPlatformIoDispatcher>(MoveTemp(Params))
```

<a id="sym-1186609"></a>

## UE::MakeGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.cpp, строка 268 · function

```
TUniquePtr<IPlatformIoDispatcher> UE::MakeGenericPlatformIoDispatcher(FPlatformIoDispatcherCreateParams && Params)
```

AST · строки 268–271

```
270 Возвращает MakeUnique<FGenericPlatformIoDispatcher>(MoveTemp(Params))
```

<a id="sym-1186610"></a>

## UE::FGenericPlatformIoDispatcherFactory::Create

Source/Runtime/Core/Internal/IO/GenericPlatformIoDispatcher.h, строка 13 · prototype

```
TUniquePtr<class IPlatformIoDispatcher> UE::FGenericPlatformIoDispatcherFactory::Create(struct FPlatformIoDispatcherCreateParams &&)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186608)

<a id="sym-1186611"></a>

## TSingleThreadedSlabAllocator::TSingleThreadedSlabAllocator

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 28 · function

```
TSingleThreadedSlabAllocator::TSingleThreadedSlabAllocator()
```

AST · строки 28–31

```
30 Записывает в CurrentSlab значение new FSlab()
```

<a id="sym-1186612"></a>

## TSingleThreadedSlabAllocator::~TSingleThreadedSlabAllocator

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 33 · function

```
TSingleThreadedSlabAllocator::~TSingleThreadedSlabAllocator()
```

AST · строки 33–37

```
35 Вызывает check(CurrentSlab->Allocated == CurrentSlab->Freed)
36 Операция — delete CurrentSlab
```

<a id="sym-1186613"></a>

## TSingleThreadedSlabAllocator::Construct

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 40 · function

```
T * TSingleThreadedSlabAllocator::Construct(ArgsType &&...Args)
```

AST · строки 40–43

```
42 Возвращает new(Alloc()) T(Forward<ArgsType>(Args)...)
```

<a id="sym-1186614"></a>

## TSingleThreadedSlabAllocator::Destroy

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 45 · function

```
void TSingleThreadedSlabAllocator::Destroy(T * Ptr)
```

AST · строки 45–49

```
47 Вызывает Ptr->~T()
48 Вызывает Free(Ptr)
```

<a id="sym-1186615"></a>

## TSingleThreadedSlabAllocator::Alloc

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 51 · function

```
T * TSingleThreadedSlabAllocator::Alloc()
```

AST · строки 51–63

```
53 Объявляет — uint16 ElementIndex = CurrentSlab->Allocated++;
54 Вызывает check(ElementIndex < SlabSize)
55 Объявляет — FElement* Element = CurrentSlab->Elements + ElementIndex;
56 Записывает в Element->Slab значение CurrentSlab
57 Если (CurrentSlab->Allocated == SlabSize)
60   Записывает в CurrentSlab значение new FSlab()
62 Возвращает Element->Data.GetTypedPtr()
```

<a id="sym-1186616"></a>

## TSingleThreadedSlabAllocator::Free

Source/Runtime/Core/Internal/IO/IoAllocators.h, строка 65 · function

```
void TSingleThreadedSlabAllocator::Free(T * Ptr)
```

AST · строки 65–75

```
67 Объявляет — FElement* Element = reinterpret_cast<FElement*>(Ptr);
68 Объявляет — FSlab* Slab = Element->Slab;
69 Если (++Slab->Freed == SlabSize)
72   Вызывает check(Slab->Freed == Slab->Allocated)
73   Операция — delete Slab
```

<a id="sym-1186617"></a>

## FIoContainerMetaHeader::IsValid

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 64 · prototype

```
bool FIoContainerMetaHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194085)

<a id="sym-1186618"></a>

## FIoContainerMetaResourceView::IsValid

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 78 · function

```
bool FIoContainerMetaResourceView::IsValid() const
```

AST · строки 78–78

```
78 Возвращает Header != nullptr && Header->IsValid()
```

<a id="sym-1186619"></a>

## FIoContainerMetaResourceView::GetString

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 79 · prototype

```
FUtf8StringView FIoContainerMetaResourceView::GetString(uint32 StringTableEntryIndex) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186623)

<a id="sym-1186620"></a>

## FIoContainerMetaResourceView::GetString

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 80 · prototype

```
FUtf8StringView FIoContainerMetaResourceView::GetString(FIoMetaStringTableEntry Entry) const
```

[Разбор связанной реализации](symbols-1187.md#sym-1186622)

<a id="sym-1186621"></a>

## FIoContainerMetaResourceView::MakeView

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 82 · prototype

```
FIoContainerMetaResourceView FIoContainerMetaResourceView::MakeView(FMemoryView MemoryView)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194100)

<a id="sym-1186622"></a>

## FIoContainerMetaResourceView::GetString

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 94 · function

```
FUtf8StringView FIoContainerMetaResourceView::GetString(FIoMetaStringTableEntry Entry) const
```

AST · строки 94–97

```
96 Возвращает FUtf8StringView(reinterpret_cast<const UTF8CHAR*>(StringTable.RightChop(Entry.Offset).GetData()), Entry.Len)
```

<a id="sym-1186623"></a>

## FIoContainerMetaResourceView::GetString

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 99 · function

```
FUtf8StringView FIoContainerMetaResourceView::GetString(uint32 StringTableEntryIndex) const
```

AST · строки 99–103

```
101 Вызывает check(StringTableEntryIndex != ~uint32(0))
102 Возвращает GetString(StringTableEntries[int32(StringTableEntryIndex)])
```

<a id="sym-1186624"></a>

## FIoContainerMetaReader::~FIoContainerMetaReader

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 125 · prototype

```
FIoContainerMetaReader::~FIoContainerMetaReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194086)

<a id="sym-1186625"></a>

## FIoContainerMetaReader::GetFilename

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 126 · prototype

```
FUtf8StringView FIoContainerMetaReader::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194087)

<a id="sym-1186626"></a>

## FIoContainerMetaReader::Iterate

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 127 · prototype

```
void FIoContainerMetaReader::Iterate(FIoContainerMetaVisistor && Visitor)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194088)

<a id="sym-1186627"></a>

## FIoContainerMetaReader::Load

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 128 · prototype

```
TIoStatusOr<FIoContainerMetaReader> FIoContainerMetaReader::Load(const FString & FilePath,bool bEnableMemoryMapping=true)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194089)

<a id="sym-1186628"></a>

## FIoContainerMetaReader::operator =

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 130 · prototype

```
FIoContainerMetaReader & FIoContainerMetaReader::operator =(const FIoContainerMetaReader &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186629"></a>

## FIoContainerMetaReader::operator =

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 131 · prototype

```
FIoContainerMetaReader & FIoContainerMetaReader::operator =(FIoContainerMetaReader &&)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186630"></a>

## FIoContainerMetaReader::FIoContainerMetaReader

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 132 · prototype

```
FIoContainerMetaReader::FIoContainerMetaReader(FIoContainerMetaReader &&)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186631"></a>

## FIoContainerMetaReader::FIoContainerMetaReader

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 133 · prototype

```
FIoContainerMetaReader::FIoContainerMetaReader(const FIoContainerMetaReader &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186632"></a>

## FIoContainerMetaReader::GetFilename

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 136 · prototype

```
FUtf8StringView FIoContainerMetaReader::GetFilename(uint32 File,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194090)

<a id="sym-1186633"></a>

## FIoContainerMetaReader::FIoContainerMetaReader

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 138 · function

```
FIoContainerMetaReader::FIoContainerMetaReader(FMemoryStorage && InStorage,FIoContainerMetaResourceView InView)
```

AST · строки 138–142

```
139 Инициализирует — : View(InView)
141 Вызывает Storage.Emplace<FMemoryStorage>(MoveTemp(InStorage))
```

<a id="sym-1186634"></a>

## FIoContainerMetaReader::FIoContainerMetaReader

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 144 · function

```
FIoContainerMetaReader::FIoContainerMetaReader(FMappedFileStorage && InStorage,FIoContainerMetaResourceView InView)
```

AST · строки 144–148

```
145 Инициализирует — : View(InView)
147 Вызывает Storage.Emplace<FMappedFileStorage>(MoveTemp(InStorage))
```

<a id="sym-1186635"></a>

## FIoContainerMetaWriter::FIoContainerMetaWriter

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 158 · prototype

```
FIoContainerMetaWriter::FIoContainerMetaWriter()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194091)

<a id="sym-1186636"></a>

## FIoContainerMetaWriter::AddFile

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 159 · prototype

```
void FIoContainerMetaWriter::AddFile(FStringView ContainerName,const FIoChunkId & ChunkId,FStringView Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194092)

<a id="sym-1186637"></a>

## FIoContainerMetaWriter::Save

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 160 · prototype

```
void FIoContainerMetaWriter::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194093)

<a id="sym-1186638"></a>

## FIoContainerMetaWriter::Save

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 161 · prototype

```
int64 FIoContainerMetaWriter::Save(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194094)

<a id="sym-1186639"></a>

## FIoContainerMetaWriter::FIoContainerMetaWriter

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 163 · prototype

```
FIoContainerMetaWriter::FIoContainerMetaWriter(const FIoContainerMetaWriter &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186640"></a>

## FIoContainerMetaWriter::operator =

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 164 · prototype

```
FIoContainerMetaWriter & FIoContainerMetaWriter::operator =(const FIoContainerMetaWriter &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186641"></a>

## FIoContainerMetaWriter::GetDirectory

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 166 · prototype

```
uint32 FIoContainerMetaWriter::GetDirectory(uint32 DirectoryName,uint32 Parent)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194095)

<a id="sym-1186642"></a>

## FIoContainerMetaWriter::CreateDirectory

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 167 · prototype

```
uint32 FIoContainerMetaWriter::CreateDirectory(FStringView DirectoryName,uint32 Parent)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194096)

<a id="sym-1186643"></a>

## FIoContainerMetaWriter::CreateDirectoryTree

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 168 · prototype

```
uint32 FIoContainerMetaWriter::CreateDirectoryTree(FStringView Path)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194097)

<a id="sym-1186644"></a>

## FIoContainerMetaWriter::AddFile

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 169 · prototype

```
uint32 FIoContainerMetaWriter::AddFile(FStringView FileName,FStringView ContainerName,uint32 Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194098)

<a id="sym-1186645"></a>

## FIoContainerMetaWriter::GetNameIndex

Source/Runtime/Core/Internal/IO/IoContainerMeta.h, строка 170 · prototype

```
uint32 FIoContainerMetaWriter::GetNameIndex(const FStringView & String)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194099)

<a id="sym-1186646"></a>

## UE::Private::TIntrusiveListIterator::TIntrusiveListIterator

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 16 · function

```
UE::Private::TIntrusiveListIterator::TIntrusiveListIterator(ElementType * InElement)
```

AST · строки 16–18

```
17 Инициализирует — : Element(InElement)
18 Пустое тело функции.
```

<a id="sym-1186647"></a>

## UE::Private::TIntrusiveListIterator::operator *

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 20 · function

```
ElementType & UE::Private::TIntrusiveListIterator::operator *() const
```

Границы Ctags · строки 20–20

```
20 Вызывает check(Element)
20 Возвращает *Element
```

<a id="sym-1186648"></a>

## UE::Private::TIntrusiveListIterator::operator bool

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 21 · function

```
UE::Private::TIntrusiveListIterator::operator bool()
```

Результат определяет оператор != для левого операнда Element и правого операнда nullptr.

Границы Ctags · строки 21–21

```
21 Возвращает Element != nullptr
```

<a id="sym-1186649"></a>

## UE::Private::TIntrusiveListIterator::operator ++

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 22 · function

```
void UE::Private::TIntrusiveListIterator::operator ++()
```

AST · строки 22–22

```
22 Вызывает check(Element)
22 Записывает в Element значение TypeTraits::GetNext(Element)
```

<a id="sym-1186650"></a>

## UE::Private::TIntrusiveListIterator::operator !=

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 23 · function

```
bool UE::Private::TIntrusiveListIterator::operator !=(const TIntrusiveListIterator & Other) const
```

Результат определяет оператор != для левого операнда Element и правого операнда Other.Element.

AST · строки 23–23

```
23 Возвращает Element != Other.Element
```

<a id="sym-1186651"></a>

## UE::Private::TIntrusiveTwoWayListIterator::TIntrusiveTwoWayListIterator

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 35 · function

```
UE::Private::TIntrusiveTwoWayListIterator::TIntrusiveTwoWayListIterator(ElementType * InElement)
```

AST · строки 35–37

```
36 Инициализирует — : Element(InElement)
37 Пустое тело функции.
```

<a id="sym-1186652"></a>

## UE::Private::TIntrusiveTwoWayListIterator::operator *

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 39 · function

```
ElementType & UE::Private::TIntrusiveTwoWayListIterator::operator *() const
```

Границы Ctags · строки 39–39

```
39 Вызывает check(Element)
39 Возвращает *Element
```

<a id="sym-1186653"></a>

## UE::Private::TIntrusiveTwoWayListIterator::operator bool

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 40 · function

```
UE::Private::TIntrusiveTwoWayListIterator::operator bool()
```

Результат определяет оператор != для левого операнда Element и правого операнда nullptr.

Границы Ctags · строки 40–40

```
40 Возвращает Element != nullptr
```

<a id="sym-1186654"></a>

## UE::Private::TIntrusiveTwoWayListIterator::operator ++

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 41 · function

```
void UE::Private::TIntrusiveTwoWayListIterator::operator ++()
```

AST · строки 41–41

```
41 Вызывает check(Element)
41 Записывает в Element значение TypeTraits::GetNext(Element)
```

<a id="sym-1186655"></a>

## UE::Private::TIntrusiveTwoWayListIterator::operator !=

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 42 · function

```
bool UE::Private::TIntrusiveTwoWayListIterator::operator !=(const TIntrusiveTwoWayListIterator & Other) const
```

Результат определяет оператор != для левого операнда Element и правого операнда Other.Element.

AST · строки 42–42

```
42 Возвращает Element != Other.Element
```

<a id="sym-1186656"></a>

## TIntrusiveListElement::GetNext

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 55 · function

```
Type * TIntrusiveListElement::GetNext(const ElementType * Element)
```

AST · строки 55–58

```
57 Возвращает Element->Next
```

<a id="sym-1186657"></a>

## TIntrusiveListElement::SetNext

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 60 · function

```
void TIntrusiveListElement::SetNext(ElementType * Element,ElementType * Next)
```

Выполняет присваивание Element->Next из Next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Element->Next значение Next
```

<a id="sym-1186658"></a>

## TIntrusiveList::TIntrusiveList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 74 · prototype

```
TIntrusiveList::TIntrusiveList()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186659"></a>

## TIntrusiveList::TIntrusiveList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 75 · prototype

```
TIntrusiveList::TIntrusiveList(const TIntrusiveList &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186660"></a>

## TIntrusiveList::TIntrusiveList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 76 · function

```
TIntrusiveList::TIntrusiveList(TIntrusiveList && Other)
```

AST · строки 76–81

```
77 Инициализирует — : Head(Other.Head) , Tail(Other.Tail)
80 Записывает в Other.Head значение Other.Tail = nullptr
```

<a id="sym-1186661"></a>

## TIntrusiveList::TIntrusiveList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 82 · function

```
TIntrusiveList::TIntrusiveList(ElementType * Element)
```

AST · строки 82–85

```
84 Записывает в Head значение Tail = Element
```

<a id="sym-1186662"></a>

## TIntrusiveList::operator =

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 87 · prototype

```
TIntrusiveList & TIntrusiveList::operator =(const TIntrusiveList &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186663"></a>

## TIntrusiveList::operator =

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 88 · function

```
TIntrusiveList & TIntrusiveList::operator =(TIntrusiveList && Other)
```

Границы Ctags · строки 88–94

```
90 Записывает в Head значение Other.Head
91 Записывает в Tail значение Other.Tail
92 Записывает в Other.Head значение Other.Tail = nullptr
93 Возвращает *this
```

<a id="sym-1186664"></a>

## TIntrusiveList::AddHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 96 · function

```
void TIntrusiveList::AddHead(ElementType * Element)
```

AST · строки 96–110

```
98 Вызывает check(Element != nullptr && TypeTraits::GetNext(Element) == nullptr)
100 Если (Tail == nullptr)
102   Вызывает check(Head == nullptr)
103   Записывает в Tail значение Element
105 Иначе
107   Вызывает TypeTraits::SetNext(Element, Head)
109 Записывает в Head значение Element
```

<a id="sym-1186665"></a>

## TIntrusiveList::AddTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 112 · function

```
void TIntrusiveList::AddTail(ElementType * Element)
```

AST · строки 112–127

```
114 Вызывает check(Element != nullptr && TypeTraits::GetNext(Element) == nullptr)
116 Если (Tail != nullptr)
118   Вызывает check(Head != nullptr)
119   Вызывает TypeTraits::SetNext(Tail, Element)
120   Записывает в Tail значение Element
122 Иначе
124   Вызывает check(Head == nullptr)
125   Записывает в Head значение Tail = Element
```

<a id="sym-1186666"></a>

## TIntrusiveList::AddTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 129 · function

```
void TIntrusiveList::AddTail(ElementType * First,ElementType * Last)
```

AST · строки 129–146

```
131 Вызывает check(First && Last)
132 Вызывает check(TypeTraits::GetNext(First) != nullptr || First == Last)
134 Если (Tail != nullptr)
136   Вызывает check(Head != nullptr)
137   Вызывает TypeTraits::SetNext(Tail, First)
138   Записывает в Tail значение Last
140 Иначе
142   Вызывает check(Head == nullptr)
143   Записывает в Head значение First
144   Записывает в Tail значение Last
```

<a id="sym-1186667"></a>

## TIntrusiveList::AddTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 148 · function

```
void TIntrusiveList::AddTail(TIntrusiveList && Other)
```

AST · строки 148–155

```
150 Если (!Other.IsEmpty())
152   Вызывает AddTail(Other.Head, Other.Tail)
153   Записывает в Other.Head значение Other.Tail = nullptr
```

<a id="sym-1186668"></a>

## TIntrusiveList::PopHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 157 · function

```
ElementType * TIntrusiveList::PopHead()
```

AST · строки 157–171

```
159 Объявляет — ElementType* Element = Head;
160 Если (Element != nullptr)
162   Записывает в Head значение TypeTraits::GetNext(Element)
163   Если (Head == nullptr)
165     Записывает в Tail значение nullptr
167   Вызывает TypeTraits::SetNext(Element, nullptr)
170 Возвращает Element
```

<a id="sym-1186669"></a>

## TIntrusiveList::PeekHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 173 · function

```
ElementType * TIntrusiveList::PeekHead()
```

AST · строки 173–176

```
175 Возвращает Head
```

<a id="sym-1186670"></a>

## TIntrusiveList::PeekHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 178 · function

```
const ElementType * TIntrusiveList::PeekHead() const
```

AST · строки 178–181

```
180 Возвращает Head
```

<a id="sym-1186671"></a>

## TIntrusiveList::Remove

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 183 · function

```
bool TIntrusiveList::Remove(ElementType * Element)
```

AST · строки 183–217

```
185 Если (Element == nullptr || IsEmpty())
187   Возвращает false
190 Если (Element == Head)
192   Вызывает PopHead()
193   Возвращает true
196 Объявляет — ElementType* It = Head;
197 Объявляет — ElementType* NextElement = TypeTraits::GetNext(It);
198 Цикл с условием — while (NextElement != nullptr && NextElement != Element)
200   Записывает в It значение NextElement
201   Записывает в NextElement значение TypeTraits::GetNext(It)
204 Если (NextElement != Element)
206   Возвращает false
209 Записывает в It->Next значение TypeTraits::GetNext(Element)
210 Вызывает TypeTraits::SetNext(Element, nullptr)
211 Если (Element == Tail)
213   Записывает в Tail значение It
216 Возвращает true
```

<a id="sym-1186672"></a>

## TIntrusiveList::AddOrInsertBefore

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 226 · function

```
void TIntrusiveList::AddOrInsertBefore(ElementType * Element,PredicateType Predicate)
```

AST · строки 226–252

```
228 Вызывает check(Element != nullptr && TypeTraits::GetNext(Element) == nullptr)
230 Если (IsEmpty() || Predicate(*Element, *Head))
232   Вызывает AddHead(Element)
233   Завершает вызов без значения
236 Объявляет — ElementType* It = Head;
237 Объявляет — ElementType* NextElement = TypeTraits::GetNext(It);
238 Цикл с условием — while (NextElement != nullptr)
240   Если (Predicate(*Element, *NextElement))
242     Вызывает TypeTraits::SetNext(It, Element)
243     Вызывает TypeTraits::SetNext(Element, NextElement)
244     Завершает вызов без значения
247   Записывает в It значение NextElement
248   Записывает в NextElement значение TypeTraits::GetNext(It)
251 Вызывает AddTail(Element)
```

<a id="sym-1186673"></a>

## TIntrusiveList::IsEmpty

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 254 · function

```
bool TIntrusiveList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Head и правого операнда nullptr.

AST · строки 254–254

```
254 Возвращает Head == nullptr
```

<a id="sym-1186674"></a>

## TIntrusiveList::GetHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 255 · function

```
ElementType * TIntrusiveList::GetHead()
```

AST · строки 255–255

```
255 Возвращает Head
```

<a id="sym-1186675"></a>

## TIntrusiveList::GetHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 256 · function

```
const ElementType * TIntrusiveList::GetHead() const
```

AST · строки 256–256

```
256 Возвращает Head
```

<a id="sym-1186676"></a>

## TIntrusiveList::GetTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 257 · function

```
ElementType * TIntrusiveList::GetTail()
```

AST · строки 257–257

```
257 Возвращает Tail
```

<a id="sym-1186677"></a>

## TIntrusiveList::GetTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 258 · function

```
const ElementType * TIntrusiveList::GetTail() const
```

AST · строки 258–258

```
258 Возвращает Tail
```

<a id="sym-1186678"></a>

## TIntrusiveList::begin

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 260 · function

```
FIterator TIntrusiveList::begin()
```

Возвращает результат FIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает FIterator(Head)
```

<a id="sym-1186679"></a>

## TIntrusiveList::begin

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 261 · function

```
FConstIterator TIntrusiveList::begin() const
```

Возвращает результат FConstIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает FConstIterator(Head)
```

<a id="sym-1186680"></a>

## TIntrusiveList::end

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 262 · function

```
FIterator TIntrusiveList::end()
```

Возвращает результат FIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает FIterator(nullptr)
```

<a id="sym-1186681"></a>

## TIntrusiveList::end

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 263 · function

```
FConstIterator TIntrusiveList::end() const
```

Возвращает результат FConstIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает FConstIterator(nullptr)
```

<a id="sym-1186682"></a>

## TIntrusiveTwoWayListTraits::GetNext

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 275 · function

```
Type * TIntrusiveTwoWayListTraits::GetNext(const ElementType * Element)
```

AST · строки 275–278

```
277 Возвращает Element->Next
```

<a id="sym-1186683"></a>

## TIntrusiveTwoWayListTraits::SetNext

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 280 · function

```
void TIntrusiveTwoWayListTraits::SetNext(ElementType * Element,ElementType * Next)
```

Выполняет присваивание Element->Next из Next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–283

```
282 Записывает в Element->Next значение Next
```

<a id="sym-1186684"></a>

## TIntrusiveTwoWayListTraits::GetPrev

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 285 · function

```
Type * TIntrusiveTwoWayListTraits::GetPrev(const ElementType * Element)
```

AST · строки 285–288

```
287 Возвращает Element->Prev
```

<a id="sym-1186685"></a>

## TIntrusiveTwoWayListTraits::SetPrev

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 290 · function

```
void TIntrusiveTwoWayListTraits::SetPrev(ElementType * Element,ElementType * Prev)
```

Выполняет присваивание Element->Prev из Prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в Element->Prev значение Prev
```

<a id="sym-1186686"></a>

## TIntrusiveTwoWayList::TIntrusiveTwoWayList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 304 · prototype

```
TIntrusiveTwoWayList::TIntrusiveTwoWayList()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186687"></a>

## TIntrusiveTwoWayList::TIntrusiveTwoWayList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 305 · prototype

```
TIntrusiveTwoWayList::TIntrusiveTwoWayList(const TIntrusiveTwoWayList &)
```

Явное объявление · строки 305–305

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186688"></a>

## TIntrusiveTwoWayList::TIntrusiveTwoWayList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 306 · function

```
TIntrusiveTwoWayList::TIntrusiveTwoWayList(TIntrusiveTwoWayList && Other)
```

AST · строки 306–311

```
307 Инициализирует — : Head(Other.Head) , Tail(Other.Tail)
310 Записывает в Other.Head значение Other.Tail = nullptr
```

<a id="sym-1186689"></a>

## TIntrusiveTwoWayList::TIntrusiveTwoWayList

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 312 · function

```
TIntrusiveTwoWayList::TIntrusiveTwoWayList(ElementType * Element)
```

AST · строки 312–315

```
314 Записывает в Head значение Tail = Element
```

<a id="sym-1186690"></a>

## TIntrusiveTwoWayList::operator =

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 317 · prototype

```
TIntrusiveTwoWayList & TIntrusiveTwoWayList::operator =(const TIntrusiveTwoWayList &)
```

Явное объявление · строки 317–317

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186691"></a>

## TIntrusiveTwoWayList::operator =

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 318 · function

```
TIntrusiveTwoWayList & TIntrusiveTwoWayList::operator =(TIntrusiveTwoWayList && Other)
```

Границы Ctags · строки 318–324

```
320 Записывает в Head значение Other.Head
321 Записывает в Tail значение Other.Tail
322 Записывает в Other.Head значение Other.Tail = nullptr
323 Возвращает *this
```

<a id="sym-1186692"></a>

## TIntrusiveTwoWayList::AddTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 326 · function

```
void TIntrusiveTwoWayList::AddTail(ElementType * Element)
```

AST · строки 326–342

```
328 Вызывает check(Element != nullptr && TypeTraits::GetNext(Element) == nullptr && TypeTraits::GetPrev(Element) == nullptr)
330 Если (Tail != nullptr)
332   Вызывает check(Head != nullptr)
333   Вызывает TypeTraits::SetNext(Tail, Element)
334   Вызывает TypeTraits::SetPrev(Element, Tail)
335   Записывает в Tail значение Element
337 Иначе
339   Вызывает check(Head == nullptr)
340   Записывает в Head значение Tail = Element
```

<a id="sym-1186693"></a>

## TIntrusiveTwoWayList::AddHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 344 · function

```
void TIntrusiveTwoWayList::AddHead(ElementType * Element)
```

AST · строки 344–360

```
346 Вызывает check(Element != nullptr && TypeTraits::GetNext(Element) == nullptr && TypeTraits::GetPrev(Element) == nullptr)
348 Если (Head != nullptr)
350   Вызывает check(Tail != nullptr)
351   Вызывает TypeTraits::SetNext(Element, Head)
352   Вызывает TypeTraits::SetPrev(Head, Element)
353   Записывает в Head значение Element
355 Иначе
357   Вызывает check(Tail == nullptr)
358   Записывает в Head значение Tail = Element
```

<a id="sym-1186694"></a>

## TIntrusiveTwoWayList::PopHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 362 · function

```
ElementType * TIntrusiveTwoWayList::PopHead()
```

AST · строки 362–381

```
364 Объявляет — ElementType* Element = Head;
365 Если (Element != nullptr)
367   Записывает в Head значение TypeTraits::GetNext(Element)
368   Вызывает TypeTraits::SetNext(Element, nullptr)
370   Если (Head != nullptr)
372     Вызывает TypeTraits::SetPrev(Head, nullptr)
374   Иначе
376     Записывает в Tail значение nullptr
380 Возвращает Element
```

<a id="sym-1186695"></a>

## TIntrusiveTwoWayList::PeekHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 383 · function

```
ElementType * TIntrusiveTwoWayList::PeekHead()
```

AST · строки 383–386

```
385 Возвращает Head
```

<a id="sym-1186696"></a>

## TIntrusiveTwoWayList::IsEmpty

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 388 · function

```
bool TIntrusiveTwoWayList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Head и правого операнда nullptr.

AST · строки 388–388

```
388 Возвращает Head == nullptr
```

<a id="sym-1186697"></a>

## TIntrusiveTwoWayList::GetHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 389 · function

```
ElementType * TIntrusiveTwoWayList::GetHead()
```

AST · строки 389–389

```
389 Возвращает Head
```

<a id="sym-1186698"></a>

## TIntrusiveTwoWayList::GetHead

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 390 · function

```
const ElementType * TIntrusiveTwoWayList::GetHead() const
```

AST · строки 390–390

```
390 Возвращает Head
```

<a id="sym-1186699"></a>

## TIntrusiveTwoWayList::GetTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 391 · function

```
ElementType * TIntrusiveTwoWayList::GetTail()
```

AST · строки 391–391

```
391 Возвращает Tail
```

<a id="sym-1186700"></a>

## TIntrusiveTwoWayList::GetTail

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 392 · function

```
const ElementType * TIntrusiveTwoWayList::GetTail() const
```

AST · строки 392–392

```
392 Возвращает Tail
```

<a id="sym-1186701"></a>

## TIntrusiveTwoWayList::begin

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 394 · function

```
FIterator TIntrusiveTwoWayList::begin()
```

Возвращает результат FIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает FIterator(Head)
```

<a id="sym-1186702"></a>

## TIntrusiveTwoWayList::begin

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 395 · function

```
FConstIterator TIntrusiveTwoWayList::begin() const
```

Возвращает результат FConstIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает FConstIterator(Head)
```

<a id="sym-1186703"></a>

## TIntrusiveTwoWayList::end

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 396 · function

```
FIterator TIntrusiveTwoWayList::end()
```

Возвращает результат FIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает FIterator(nullptr)
```

<a id="sym-1186704"></a>

## TIntrusiveTwoWayList::end

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 397 · function

```
FConstIterator TIntrusiveTwoWayList::end() const
```

Возвращает результат FConstIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает FConstIterator(nullptr)
```

<a id="sym-1186705"></a>

## TIntrusiveTwoWayList::Remove

Source/Runtime/Core/Internal/IO/IoContainers.h, строка 399 · function

```
void TIntrusiveTwoWayList::Remove(ElementType * Element)
```

AST · строки 399–437

```
401 Вызывает check(Element != nullptr)
403 Если (Head == Element && Tail == Element)
405   Вызывает check(TypeTraits::GetNext(Element) == nullptr)
406   Вызывает check(TypeTraits::GetPrev(Element) == nullptr)
408   Записывает в Head значение Tail = nullptr
410 Иначе
410   Если (Head == Element)
412     Вызывает check(TypeTraits::GetPrev(Element) == nullptr)
414     Записывает в Head значение TypeTraits::GetNext(Element)
415     Вызывает TypeTraits::SetPrev(Head, nullptr)
416     Вызывает TypeTraits::SetNext(Element, nullptr)
418   Иначе
418     Если (Tail == Element)
420       Вызывает check(Element->Next == nullptr)
422       Записывает в Tail значение TypeTraits::GetPrev(Element)
423       Вызывает TypeTraits::SetNext(Tail, nullptr)
424       Вызывает TypeTraits::SetPrev(Element, nullptr)
426     Иначе
428       Объявляет — ElementType* NextElement = TypeTraits::GetNext(Element);
429       Объявляет — ElementType* PrevElement = TypeTraits::GetPrev(Element);
431       Вызывает TypeTraits::SetPrev(NextElement, PrevElement)
432       Вызывает TypeTraits::SetNext(PrevElement, NextElement)
434       Вызывает TypeTraits::SetNext(Element, nullptr)
435       Вызывает TypeTraits::SetPrev(Element, nullptr)
```

<a id="sym-1186706"></a>

## IoDirectoryIndexUtils::GetCommonRootPath

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 18 · prototype

```
FString IoDirectoryIndexUtils::GetCommonRootPath(const TArray<FStringView> & Filenames)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194102)

<a id="sym-1186707"></a>

## FIoDirectoryIndexWriter::FIoDirectoryIndexWriter

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 53 · prototype

```
FIoDirectoryIndexWriter::FIoDirectoryIndexWriter()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194108)

<a id="sym-1186708"></a>

## FIoDirectoryIndexWriter::SetMountPoint

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 55 · prototype

```
void FIoDirectoryIndexWriter::SetMountPoint(FString InMountPoint)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194109)

<a id="sym-1186709"></a>

## FIoDirectoryIndexWriter::AddFile

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 56 · prototype

```
uint32 FIoDirectoryIndexWriter::AddFile(const FStringView & InFileName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194110)

<a id="sym-1186710"></a>

## FIoDirectoryIndexWriter::SetFileUserData

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 57 · prototype

```
void FIoDirectoryIndexWriter::SetFileUserData(uint32 InFileEntryIndex,uint32 InUserData)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194111)

<a id="sym-1186711"></a>

## FIoDirectoryIndexWriter::Flush

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 61 · prototype

```
void FIoDirectoryIndexWriter::Flush(TArray<uint8> & OutBuffer,FAES::FAESKey InEncryptionKey)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194112)

Комментарий исходника

```
Flush() can be called only once, because afterwards contents of Strings member
will be empty as all strings have been moved away
```

<a id="sym-1186712"></a>

## FIoDirectoryIndexWriter::GetDirectory

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 64 · prototype

```
uint32 FIoDirectoryIndexWriter::GetDirectory(uint32 DirectoryName,uint32 Parent)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194113)

<a id="sym-1186713"></a>

## FIoDirectoryIndexWriter::CreateDirectory

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 65 · prototype

```
uint32 FIoDirectoryIndexWriter::CreateDirectory(const FStringView & DirectoryName,uint32 Parent)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194114)

<a id="sym-1186714"></a>

## FIoDirectoryIndexWriter::GetNameIndex

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 66 · prototype

```
uint32 FIoDirectoryIndexWriter::GetNameIndex(const FStringView & String)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194115)

<a id="sym-1186715"></a>

## FIoDirectoryIndexWriter::AddFile

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 67 · prototype

```
uint32 FIoDirectoryIndexWriter::AddFile(const FStringView & FileName,uint32 Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194116)

<a id="sym-1186716"></a>

## FIoDirectoryIndexWriter::IsValid

Source/Runtime/Core/Internal/IO/IoDirectoryIndex.h, строка 69 · function

```
bool FIoDirectoryIndexWriter::IsValid(uint32 Index)
```

AST · строки 69–72

```
71 Возвращает Index != ~uint32(0)
```

<a id="sym-1186717"></a>

## IsPlatformIoDispatcherEnabled

Source/Runtime/Core/Internal/IO/IoDispatcherConfig.cpp, строка 118 · function

```
bool IsPlatformIoDispatcherEnabled()
```

AST · строки 118–148

```
120 Объявляет — static struct FIoDispatcherConfig { bool bPlatformIoDispatcherEnabled = false; FIoDispatcherConfig(const TCHAR* CmdLine) { #if UE_PLATFORM_IO_DISPATCHER_ENABLED bPlatformIoDispatcherEnabled = true; #endif if (FParse::Param(CmdLine, TEXT("NoPlatformIo"))) { bPlatformIoDispatcherEnabled = false; return; } bPlatformIoDispatcherEnabled |= FParse::Param(CmdLine, TEXT("PlatformIo")); if (!bPlatformIoDispatcherEnabled) { FString Line; const bool bShouldStopOnSeparator = false; while (FParse::Value(CmdLine, TEXT("ExecCmds="), Line, bShouldStopOnSeparator, &CmdLine) && !bPlatformIoDispatcherEnabled) { bPlatformIoDispatcherEnabled = Line.Contains(TEXT("s.PlatformIo 1"), ESearchCase::IgnoreCase); } } } } IoDispatcherConfig(FCommandLine::Get());
147 Возвращает IoDispatcherConfig.bPlatformIoDispatcherEnabled
```

<a id="sym-1186718"></a>

## IsPlatformIoDispatcherEnabled::FIoDispatcherConfig::FIoDispatcherConfig

Source/Runtime/Core/Internal/IO/IoDispatcherConfig.cpp, строка 123 · function

```
IsPlatformIoDispatcherEnabled::FIoDispatcherConfig::FIoDispatcherConfig(const TCHAR * CmdLine)
```

AST · строки 123–144

```
125 Ветка препроцессора — #if UE_PLATFORM_IO_DISPATCHER_ENABLED
126   Записывает в bPlatformIoDispatcherEnabled значение true
128 Если (FParse::Param(CmdLine, TEXT("NoPlatformIo")))
130   Записывает в bPlatformIoDispatcherEnabled значение false
131   Завершает вызов без значения
134 Обновляет bPlatformIoDispatcherEnabled операцией |= с FParse::Param(CmdLine, TEXT("PlatformIo"))
135 Если (!bPlatformIoDispatcherEnabled)
137   Объявляет — FString Line;
138   Объявляет — const bool bShouldStopOnSeparator = false;
139   Цикл с условием — while (FParse::Value(CmdLine, TEXT("ExecCmds="), Line, bShouldStopOnSeparator, &CmdLine) && !bPlatformIoDispatcherEnabled)
141     Записывает в bPlatformIoDispatcherEnabled значение Line.Contains(TEXT("s.PlatformIo 1"), ESearchCase::IgnoreCase)
```

<a id="sym-1186719"></a>

## IsPlatformIoDispatcherEnabled

Source/Runtime/Core/Internal/IO/IoDispatcherConfig.h, строка 23 · prototype

```
bool IsPlatformIoDispatcherEnabled()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186717)

<a id="sym-1186720"></a>

## UE::CSV_DEFINE_CATEGORY

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 12 · prototype

```
UE::CSV_DEFINE_CATEGORY(IoDispatcherFileBackend,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1186721"></a>

## UE::CSV_DEFINE_CATEGORY

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 13 · prototype

```
UE::CSV_DEFINE_CATEGORY(IoDispatcherFileBackendVerbose,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1186722"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 19 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackend,FrameBytesScatteredKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

Комментарий исходника

```
These stats go to both insights and csv by default
TODO: Ideally these should go to insights even if CSV is not capturing, but not be doubled-up if both CSV and Insights are capturing
TODO: It would also be nice to send these to insights as int64 without unit conversion where appropriate
IoDispatcher thread
```

<a id="sym-1186723"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 20 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackend,QueuedFilesystemReadMB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186724"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 21 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,QueuedFilesystemReads)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186725"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 22 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,QueuedUncompressBlocks)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186726"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 23 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,QueuedUncompressInMB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186727"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 24 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,QueuedUncompressOutMB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186728"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 25 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBytesReadKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186729"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 26 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBytesUncompressedInKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186730"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 27 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBytesUncompressedOutKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186731"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 30 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackend,FrameFilesystemBytesReadKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

Комментарий исходника

```
FileIoStore thread
```

<a id="sym-1186732"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 31 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackend,FrameSequentialReads)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186733"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 32 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackend,FrameSeeks)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186734"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 33 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameFilesystemReads)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186735"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 34 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameForwardSeeks)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186736"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 35 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBackwardSeeks)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186737"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 36 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameHandleChangeSeeks)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186738"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 37 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameSeekDistanceMB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186739"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 38 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheStores)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186740"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 39 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheStoresKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186741"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 40 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheHits)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186742"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 41 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheHitKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186743"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 42 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheMisses)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186744"></a>

## UE::CSV_DEFINE_STAT

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 43 · prototype

```
UE::CSV_DEFINE_STAT(IoDispatcherFileBackendVerbose,FrameBlockCacheMissKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1186745"></a>

## UE::IoDispatcherFilesystemStats::BytesToApproxMB

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 49 · function

```
float UE::IoDispatcherFilesystemStats::BytesToApproxMB(uint64 Bytes)
```

AST · строки 49–52

```
51 Возвращает float(double(Bytes) / 1024.0 / 1024.0)
```

<a id="sym-1186746"></a>

## UE::IoDispatcherFilesystemStats::BytesToApproxKB

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 54 · function

```
float UE::IoDispatcherFilesystemStats::BytesToApproxKB(uint64 Bytes)
```

AST · строки 54–57

```
56 Возвращает float(double(Bytes) / 1024.0)
```

<a id="sym-1186747"></a>

## UE::FIoDispatcherFilesystemStats::FIoDispatcherFilesystemStats

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 62 · function

```
UE::FIoDispatcherFilesystemStats::FIoDispatcherFilesystemStats()
```

Границы Ctags · строки 62–86

```
83 Ветка препроцессора — #if CSV_PROFILER_STATS
84   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIoDispatcherFilesystemStats::CsvTick))
```

<a id="sym-1186748"></a>

## UE::FIoDispatcherFilesystemStats::~FIoDispatcherFilesystemStats

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 88 · function

```
UE::FIoDispatcherFilesystemStats::~FIoDispatcherFilesystemStats()
```

AST · строки 88–93

```
90 Ветка препроцессора — #if CSV_PROFILER_STATS
91   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1186749"></a>

## UE::FIoDispatcherFilesystemStats::CsvTick

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 95 · function

```
bool UE::FIoDispatcherFilesystemStats::CsvTick(float DeltaTime)
```

AST · строки 95–108

```
97 Объявляет — using namespace IoDispatcherFilesystemStats;
98 Ветка препроцессора — #if CSV_PROFILER_STATS
99   Вызывает CSV_CUSTOM_STAT_DEFINED(QueuedFilesystemReadMB, BytesToApproxMB(QueuedFilesystemReadBytes.load(std::memory_order_relaxed)), ECsvCustomStatOp::Set)
100   Вызывает CSV_CUSTOM_STAT_DEFINED(QueuedFilesystemReads, (int32)QueuedFilesystemReads.load(std::memory_order_relaxed), ECsvCustomStatOp::Set)
102   Вызывает CSV_CUSTOM_STAT_DEFINED(QueuedUncompressBlocks, int32(QueuedUncompressBlocks), ECsvCustomStatOp::Set)
103   Вызывает CSV_CUSTOM_STAT_DEFINED(QueuedUncompressInMB, BytesToApproxMB(QueuedUncompressBytesIn), ECsvCustomStatOp::Set)
104   Вызывает CSV_CUSTOM_STAT_DEFINED(QueuedUncompressOutMB, BytesToApproxMB(QueuedUncompressBytesOut), ECsvCustomStatOp::Set)
107 Возвращает true
```

<a id="sym-1186750"></a>

## UE::FIoDispatcherFilesystemStats::OnReadRequestsQueued

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 110 · function

```
void UE::FIoDispatcherFilesystemStats::OnReadRequestsQueued(uint64 ByteCount,uint64 ReadCount)
```

AST · строки 110–119

```
112 Ветка препроцессора — #if CSV_PROFILER_STATS
113   Вызывает QueuedFilesystemReadBytes.fetch_add(ByteCount, std::memory_order_relaxed)
114   Вызывает QueuedFilesystemReads.fetch_add(ReadCount, std::memory_order_relaxed)
116 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
117   Вызывает QueuedReadRequestsSizeCounter.Add(ByteCount)
```

<a id="sym-1186751"></a>

## UE::FIoDispatcherFilesystemStats::OnFilesystemReadStarted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 121 · function

```
void UE::FIoDispatcherFilesystemStats::OnFilesystemReadStarted(uint64 FileHandle,uint64 Offset,uint64 Size)
```

AST · строки 121–143

```
123 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameFilesystemReads, 1, ECsvCustomStatOp::Accumulate)
125 Если (LastFileReadInfo.FileHandle != FileHandle)
127   Вызывает OnHandleChangeSeek()
129 Иначе
129   Если (LastFileReadInfo.Offset == Offset)
131     Вызывает OnSequentialRead()
133   Иначе
135     Вызывает OnSeek(LastFileReadInfo.Offset, Offset)
138 Записывает в LastFileReadInfo значение FFileReadInfo { .FileHandle = FileHandle, .Offset = Offset + Size }
```

<a id="sym-1186752"></a>

## UE::FIoDispatcherFilesystemStats::OnFilesystemReadCompleted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 145 · function

```
void UE::FIoDispatcherFilesystemStats::OnFilesystemReadCompleted(uint64 FileHandle,uint64 Offset,uint64 Size)
```

AST · строки 145–151

```
147 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameFilesystemBytesReadKB, IoDispatcherFilesystemStats::BytesToApproxKB(Size), ECsvCustomStatOp::Accumulate)
148 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
149   Вызывает FileSystemCompletedRequestsSizeCounter.Add(Size)
```

<a id="sym-1186753"></a>

## UE::FIoDispatcherFilesystemStats::OnReadRequestsCompleted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 153 · function

```
void UE::FIoDispatcherFilesystemStats::OnReadRequestsCompleted(uint64 ByteCount,uint64 ReadCount)
```

AST · строки 153–166

```
155 Ветка препроцессора — #if CSV_PROFILER_STATS
156   Обновляет QueuedFilesystemReadBytes операцией -= с ByteCount
157   Обновляет QueuedFilesystemReads операцией -= с ReadCount
160 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBytesReadKB, IoDispatcherFilesystemStats::BytesToApproxKB(ByteCount), ECsvCustomStatOp::Accumulate)
162 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
163   Вызывает QueuedReadRequestsSizeCounter.Subtract(ByteCount)
164   Вызывает CompletedReadRequestsSizeCounter.Add(ByteCount)
```

<a id="sym-1186754"></a>

## UE::FIoDispatcherFilesystemStats::OnDecompressQueued

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 168 · function

```
void UE::FIoDispatcherFilesystemStats::OnDecompressQueued(uint64 CompressedSize,uint64 UncompressedSize)
```

AST · строки 168–180

```
170 Ветка препроцессора — #if CSV_PROFILER_STATS
171   Операция — ++QueuedUncompressBlocks
172   Обновляет QueuedUncompressBytesIn операцией += с CompressedSize
173   Обновляет QueuedUncompressBytesOut операцией += с UncompressedSize
176 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
177   Вызывает QueuedCompressedSizeCounter.Add(CompressedSize)
178   Вызывает QueuedUncompressedSizeCounter.Add(UncompressedSize)
```

<a id="sym-1186755"></a>

## UE::FIoDispatcherFilesystemStats::OnDecompressComplete

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 182 · function

```
void UE::FIoDispatcherFilesystemStats::OnDecompressComplete(uint64 CompressedSize,uint64 UncompressedSize)
```

AST · строки 182–201

```
184 Объявляет — using namespace IoDispatcherFilesystemStats;
185 Ветка препроцессора — #if CSV_PROFILER_STATS
186   Операция — --QueuedUncompressBlocks
187   Обновляет QueuedUncompressBytesIn операцией -= с CompressedSize
188   Обновляет QueuedUncompressBytesOut операцией -= с UncompressedSize
191 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBytesUncompressedInKB, BytesToApproxKB(CompressedSize), ECsvCustomStatOp::Accumulate)
192 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBytesUncompressedOutKB, BytesToApproxKB(UncompressedSize), ECsvCustomStatOp::Accumulate)
194 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
195   Вызывает QueuedCompressedSizeCounter.Subtract(CompressedSize)
196   Вызывает QueuedUncompressedSizeCounter.Subtract(UncompressedSize)
198   Вызывает CompletedCompressedSizeCounter.Add(CompressedSize)
199   Вызывает CompletedUncompressedSizeCounter.Add(UncompressedSize)
```

<a id="sym-1186756"></a>

## UE::FIoDispatcherFilesystemStats::OnBytesScattered

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 203 · function

```
void UE::FIoDispatcherFilesystemStats::OnBytesScattered(int64 NumBytes)
```

AST · строки 203–209

```
205 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBytesScatteredKB, IoDispatcherFilesystemStats::BytesToApproxKB(NumBytes), ECsvCustomStatOp::Accumulate)
206 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
207   Вызывает ScatteredSizeCounter.Add(NumBytes)
```

<a id="sym-1186757"></a>

## UE::FIoDispatcherFilesystemStats::OnSequentialRead

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 211 · function

```
void UE::FIoDispatcherFilesystemStats::OnSequentialRead()
```

Передаёт управление CSV_CUSTOM_STAT_DEFINED с аргументами FrameSequentialReads, 1, ECsvCustomStatOp::Accumulate. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameSequentialReads, 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1186758"></a>

## UE::FIoDispatcherFilesystemStats::OnSeek

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 216 · function

```
void UE::FIoDispatcherFilesystemStats::OnSeek(uint64 PrevOffset,uint64 NewOffset)
```

AST · строки 216–244

```
218 Объявляет — using namespace IoDispatcherFilesystemStats;
219 Если (NewOffset > PrevOffset)
221   Объявляет — int64 Delta = NewOffset - PrevOffset;
223   Вызывает CSV_CUSTOM_STAT_DEFINED(FrameForwardSeeks, 1, ECsvCustomStatOp::Accumulate)
224   Вызывает CSV_CUSTOM_STAT_DEFINED(FrameSeekDistanceMB, BytesToApproxMB(Delta), ECsvCustomStatOp::Accumulate)
226   Ветка препроцессора — #if COUNTERSTRACE_ENABLED
227     Вызывает FileSystemSeeksTotalDistanceCounter.Add(Delta)
228     Вызывает FileSystemSeeksForwardCountCounter.Increment()
231 Иначе
233   Объявляет — int64 Delta = PrevOffset - NewOffset;
234   Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBackwardSeeks, 1, ECsvCustomStatOp::Accumulate)
235   Вызывает CSV_CUSTOM_STAT_DEFINED(FrameSeekDistanceMB, BytesToApproxMB(Delta), ECsvCustomStatOp::Accumulate)
237   Ветка препроцессора — #if COUNTERSTRACE_ENABLED
238     Вызывает FileSystemSeeksTotalDistanceCounter.Add(Delta)
239     Вызывает FileSystemSeeksBackwardCountCounter.Increment()
243 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameSeeks, 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1186759"></a>

## UE::FIoDispatcherFilesystemStats::OnHandleChangeSeek

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 246 · function

```
void UE::FIoDispatcherFilesystemStats::OnHandleChangeSeek()
```

AST · строки 246–254

```
248 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameHandleChangeSeeks, 1, ECsvCustomStatOp::Accumulate)
249 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameSeeks, 1, ECsvCustomStatOp::Accumulate)
251 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
252   Вызывает FileSystemSeeksChangeHandleCountCounter.Increment()
```

<a id="sym-1186760"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheStore

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 256 · function

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheStore(uint64 NumBytes)
```

AST · строки 256–264

```
258 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheStores, 1, ECsvCustomStatOp::Accumulate)
259 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheStoresKB, IoDispatcherFilesystemStats::BytesToApproxKB(NumBytes), ECsvCustomStatOp::Accumulate)
261 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
262   Вызывает BlockCacheStoredSizeCounter.Add(NumBytes)
```

<a id="sym-1186761"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheHit

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 266 · function

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheHit(uint64 NumBytes)
```

AST · строки 266–274

```
268 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheHits, 1, ECsvCustomStatOp::Accumulate)
269 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheHitKB, IoDispatcherFilesystemStats::BytesToApproxKB(NumBytes), ECsvCustomStatOp::Accumulate)
271 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
272   Вызывает BlockCacheHitSizeCounter.Add(NumBytes)
```

<a id="sym-1186762"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheMiss

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 276 · function

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheMiss(uint64 NumBytes)
```

AST · строки 276–284

```
278 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheMisses, 1, ECsvCustomStatOp::Accumulate)
279 Вызывает CSV_CUSTOM_STAT_DEFINED(FrameBlockCacheMissKB, IoDispatcherFilesystemStats::BytesToApproxKB(NumBytes), ECsvCustomStatOp::Accumulate)
281 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
282   Вызывает BlockCacheMissedSizeCounter.Add(NumBytes)
```

<a id="sym-1186763"></a>

## UE::FIoDispatcherFilesystemStats::OnTocMounted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 286 · function

```
void UE::FIoDispatcherFilesystemStats::OnTocMounted(uint64 AllocatedSize)
```

AST · строки 286–291

```
288 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
289   Вызывает TocMemoryCounter.Add(AllocatedSize)
```

<a id="sym-1186764"></a>

## UE::FIoDispatcherFilesystemStats::OnTocUnmounted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 293 · function

```
void UE::FIoDispatcherFilesystemStats::OnTocUnmounted(uint64 AllocatedSize)
```

AST · строки 293–298

```
295 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
296   Вызывает TocMemoryCounter.Subtract(AllocatedSize)
```

<a id="sym-1186765"></a>

## UE::FIoDispatcherFilesystemStats::OnBufferReleased

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 300 · function

```
void UE::FIoDispatcherFilesystemStats::OnBufferReleased()
```

AST · строки 300–305

```
302 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
303   Вызывает AvailableBuffersCounter.Increment()
```

<a id="sym-1186766"></a>

## UE::FIoDispatcherFilesystemStats::OnBufferAllocated

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.cpp, строка 307 · function

```
void UE::FIoDispatcherFilesystemStats::OnBufferAllocated()
```

AST · строки 307–312

```
309 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
310   Вызывает AvailableBuffersCounter.Decrement()
```

<a id="sym-1186767"></a>

## UE::FIoDispatcherFilesystemStats::FIoDispatcherFilesystemStats

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 24 · prototype

```
UE::FIoDispatcherFilesystemStats::FIoDispatcherFilesystemStats()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186747)

<a id="sym-1186768"></a>

## UE::FIoDispatcherFilesystemStats::~FIoDispatcherFilesystemStats

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 25 · prototype

```
UE::FIoDispatcherFilesystemStats::~FIoDispatcherFilesystemStats()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186748)

<a id="sym-1186769"></a>

## UE::FIoDispatcherFilesystemStats::CsvTick

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 26 · prototype

```
bool UE::FIoDispatcherFilesystemStats::CsvTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186749)

<a id="sym-1186770"></a>

## UE::FIoDispatcherFilesystemStats::OnReadRequestsQueued

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 27 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnReadRequestsQueued(uint64 ByteCount,uint64 ReadCount)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186750)

<a id="sym-1186771"></a>

## UE::FIoDispatcherFilesystemStats::OnFilesystemReadStarted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 28 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnFilesystemReadStarted(uint64 FileHandle,uint64 Offset,uint64 Size)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186751)

<a id="sym-1186772"></a>

## UE::FIoDispatcherFilesystemStats::OnFilesystemReadCompleted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 29 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnFilesystemReadCompleted(uint64 FileHandle,uint64 Offset,uint64 Size)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186752)

<a id="sym-1186773"></a>

## UE::FIoDispatcherFilesystemStats::OnReadRequestsCompleted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 30 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnReadRequestsCompleted(uint64 ByteCount,uint64 ReadCount)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186753)

<a id="sym-1186774"></a>

## UE::FIoDispatcherFilesystemStats::OnDecompressQueued

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 31 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnDecompressQueued(uint64 CompressedSize,uint64 UncompressedSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186754)

<a id="sym-1186775"></a>

## UE::FIoDispatcherFilesystemStats::OnDecompressComplete

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 32 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnDecompressComplete(uint64 CompressedSize,uint64 UncompressedSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186755)

<a id="sym-1186776"></a>

## UE::FIoDispatcherFilesystemStats::OnBytesScattered

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 33 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBytesScattered(int64 BytesScattered)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186756)

<a id="sym-1186777"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheStore

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 34 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheStore(uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186760)

<a id="sym-1186778"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheHit

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 35 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheHit(uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186761)

<a id="sym-1186779"></a>

## UE::FIoDispatcherFilesystemStats::OnBlockCacheMiss

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 36 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBlockCacheMiss(uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186762)

<a id="sym-1186780"></a>

## UE::FIoDispatcherFilesystemStats::OnTocMounted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 37 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnTocMounted(uint64 AllocatedSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186763)

<a id="sym-1186781"></a>

## UE::FIoDispatcherFilesystemStats::OnTocUnmounted

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 38 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnTocUnmounted(uint64 AllocatedSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186764)

<a id="sym-1186782"></a>

## UE::FIoDispatcherFilesystemStats::OnBufferReleased

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 39 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBufferReleased()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186765)

<a id="sym-1186783"></a>

## UE::FIoDispatcherFilesystemStats::OnBufferAllocated

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 40 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnBufferAllocated()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186766)

<a id="sym-1186784"></a>

## UE::FIoDispatcherFilesystemStats::OnSequentialRead

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 43 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnSequentialRead()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186757)

<a id="sym-1186785"></a>

## UE::FIoDispatcherFilesystemStats::OnSeek

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 44 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnSeek(uint64 PrevOffset,uint64 NewOffset)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186758)

<a id="sym-1186786"></a>

## UE::FIoDispatcherFilesystemStats::OnHandleChangeSeek

Source/Runtime/Core/Internal/IO/IoDispatcherFilesystemStats.h, строка 45 · prototype

```
void UE::FIoDispatcherFilesystemStats::OnHandleChangeSeek()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186759)

<a id="sym-1186787"></a>

## FIoDispatcherInternal::HasPackageData

Source/Runtime/Core/Internal/IO/IoDispatcherInternal.h, строка 19 · prototype

```
bool FIoDispatcherInternal::HasPackageData()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194258)

<a id="sym-1186788"></a>

## FIoDispatcherInternal::MountContainerMeta

Source/Runtime/Core/Internal/IO/IoDispatcherInternal.h, строка 20 · prototype

```
void FIoDispatcherInternal::MountContainerMeta(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194259)

<a id="sym-1186789"></a>

## FIoDispatcherInternal::GetFilename

Source/Runtime/Core/Internal/IO/IoDispatcherInternal.h, строка 21 · prototype

```
FUtf8StringView FIoDispatcherInternal::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194260)

<a id="sym-1186790"></a>

## FIoDispatcherInternal::GetDebugInfo

Source/Runtime/Core/Internal/IO/IoDispatcherInternal.h, строка 22 · prototype

```
void FIoDispatcherInternal::GetDebugInfo(const FIoRequest & IoRequest,FIoRequestDebugInfo & OutDebugInfo)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194261)

<a id="sym-1186791"></a>

## FIoOffsetAndLength::FIoOffsetAndLength

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 13 · prototype

```
FIoOffsetAndLength::FIoOffsetAndLength()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186792"></a>

## FIoOffsetAndLength::FIoOffsetAndLength

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 15 · function

```
FIoOffsetAndLength::FIoOffsetAndLength(const uint64 Offset,const uint64 Length)
```

AST · строки 15–19

```
17 Вызывает SetOffset(Offset)
18 Вызывает SetLength(Length)
```

<a id="sym-1186793"></a>

## FIoOffsetAndLength::GetOffset

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 21 · function

```
uint64 FIoOffsetAndLength::GetOffset() const
```

AST · строки 21–29

```
23 Возвращает OffsetAndLength[4] | (uint64(OffsetAndLength[3]) << 8) | (uint64(OffsetAndLength[2]) << 16) | (uint64(OffsetAndLength[1]) << 24) | (uint64(OffsetAndLength[0]) << 32)
```

<a id="sym-1186794"></a>

## FIoOffsetAndLength::GetLength

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 31 · function

```
uint64 FIoOffsetAndLength::GetLength() const
```

AST · строки 31–39

```
33 Возвращает OffsetAndLength[9] | (uint64(OffsetAndLength[8]) << 8) | (uint64(OffsetAndLength[7]) << 16) | (uint64(OffsetAndLength[6]) << 24) | (uint64(OffsetAndLength[5]) << 32)
```

<a id="sym-1186795"></a>

## FIoOffsetAndLength::SetOffset

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 41 · function

```
void FIoOffsetAndLength::SetOffset(uint64 Offset)
```

AST · строки 41–48

```
43 Записывает в OffsetAndLength[0] значение uint8(Offset >> 32)
44 Записывает в OffsetAndLength[1] значение uint8(Offset >> 24)
45 Записывает в OffsetAndLength[2] значение uint8(Offset >> 16)
46 Записывает в OffsetAndLength[3] значение uint8(Offset >> 8)
47 Записывает в OffsetAndLength[4] значение uint8(Offset >> 0)
```

<a id="sym-1186796"></a>

## FIoOffsetAndLength::SetLength

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 50 · function

```
void FIoOffsetAndLength::SetLength(uint64 Length)
```

AST · строки 50–57

```
52 Записывает в OffsetAndLength[5] значение uint8(Length >> 32)
53 Записывает в OffsetAndLength[6] значение uint8(Length >> 24)
54 Записывает в OffsetAndLength[7] значение uint8(Length >> 16)
55 Записывает в OffsetAndLength[8] значение uint8(Length >> 8)
56 Записывает в OffsetAndLength[9] значение uint8(Length >> 0)
```

<a id="sym-1186797"></a>

## FIoOffsetAndLength::IsValid

Source/Runtime/Core/Internal/IO/IoOffsetLength.h, строка 60 · function

```
bool FIoOffsetAndLength::IsValid() const
```

AST · строки 60–63

```
62 Возвращает !FMemory::MemIsZero(OffsetAndLength, 10)
```

<a id="sym-1186798"></a>

## TIoPriorityQueue::TInternalQueue::TInternalQueue

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 15 · function

```
TIoPriorityQueue::TInternalQueue::TInternalQueue(int32 InPriority)
```

AST · строки 15–19

```
16 Инициализирует — : Priority(InPriority)
17 Пустое тело функции.
```

<a id="sym-1186799"></a>

## TIoPriorityQueue::TInternalQueue::Remove

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 22 · function

```
bool TIoPriorityQueue::TInternalQueue::Remove(T * Item)
```

AST · строки 22–56

```
24 Объявляет — T* Prev = Item->Prev;
25 Объявляет — T* Next = Item->Next;
26 Записывает в Item->Prev значение nullptr
27 Записывает в Item->Next значение nullptr
28 Если (Prev && Next)
30   Записывает в Prev->Next значение Next
31   Записывает в Next->Prev значение Prev
32   Возвращает false
34 Если (Prev)
36   Записывает в Prev->Next значение Next
38 Иначе
40   Записывает в Head значение Next
42 Если (Next)
44   Записывает в Next->Prev значение Prev
46 Иначе
48   Записывает в Tail значение Prev
50 Если (!Head)
52   Вызывает check(!Tail)
53   Возвращает true
55 Возвращает false
```

<a id="sym-1186800"></a>

## TIoPriorityQueue::TIterator::operator ++

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 69 · function

```
TIterator & TIoPriorityQueue::TIterator::operator ++()
```

Границы Ctags · строки 69–74

```
71 Записывает в Current значение Next
72 Записывает в Next значение Current ? Current->Next : nullptr
73 Возвращает *this
```

<a id="sym-1186801"></a>

## TIoPriorityQueue::TIterator::operator ++

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 76 · function

```
TIterator TIoPriorityQueue::TIterator::operator ++(int)
```

AST · строки 76–82

```
78 Объявляет — TIterator Tmp(*this);
79 Записывает в Current значение Next
80 Записывает в Next значение Current ? Current->Next : nullptr
81 Возвращает Tmp
```

<a id="sym-1186802"></a>

## TIoPriorityQueue::TIterator::operator *

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 84 · function

```
T & TIoPriorityQueue::TIterator::operator *() const
```

Границы Ctags · строки 84–90

```
86 Вызывает check(Current)
87 Вызывает check(InternalQueue)
88 Вызывает check(Current->Priority == InternalQueue->Priority)
89 Возвращает *Current
```

<a id="sym-1186803"></a>

## TIoPriorityQueue::TIterator::operator ->

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 92 · function

```
T * TIoPriorityQueue::TIterator::operator ->() const
```

AST · строки 92–98

```
94 Вызывает check(Current)
95 Вызывает check(InternalQueue)
96 Вызывает check(Current->Priority == InternalQueue->Priority)
97 Возвращает Current
```

<a id="sym-1186804"></a>

## TIoPriorityQueue::TIterator::operator bool

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 100 · function

```
TIoPriorityQueue::TIterator::operator bool() const
```

Границы Ctags · строки 100–103

```
102 Возвращает !!Current
```

<a id="sym-1186805"></a>

## TIoPriorityQueue::TIterator::RemoveCurrent

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 105 · function

```
void TIoPriorityQueue::TIterator::RemoveCurrent()
```

AST · строки 105–115

```
107 Вызывает check(Current)
108 Вызывает check(InternalQueue)
109 Вызывает check(Current->Priority == InternalQueue->Priority)
110 Если (InternalQueue->Remove(Current))
112   Вызывает Outer.RemoveQueueByPriority(InternalQueue->Priority)
114 Записывает в Current значение reinterpret_cast<T*>(-1)
```

<a id="sym-1186806"></a>

## TIoPriorityQueue::TIterator::TIterator

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 118 · function

```
TIoPriorityQueue::TIterator::TIterator(TIoPriorityQueue<T> & InOuter,int32 InPriority)
```

AST · строки 118–131

```
119 Инициализирует — : Outer(InOuter)
121 Записывает в InternalQueue значение Outer.FindQueueByPriority(InPriority)
122 Если (InternalQueue)
124   Записывает в Current значение InternalQueue->Head
125   Записывает в Next значение Current->Next
127 Иначе
129   Записывает в Current значение Next = nullptr
```

<a id="sym-1186807"></a>

## TIoPriorityQueue::IsEmpty

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 139 · function

```
bool TIoPriorityQueue::IsEmpty() const
```

Возвращает результат InternalQueues.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает InternalQueues.IsEmpty()
```

<a id="sym-1186808"></a>

## TIoPriorityQueue::GetMaxPriority

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 144 · function

```
int32 TIoPriorityQueue::GetMaxPriority() const
```

AST · строки 144–151

```
146 Если (InternalQueues.IsEmpty())
148   Возвращает MIN_int32
150 Возвращает InternalQueues.Last()->Priority
```

<a id="sym-1186809"></a>

## TIoPriorityQueue::Push

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 153 · function

```
void TIoPriorityQueue::Push(T * Item,int32 Priority)
```

AST · строки 153–170

```
155 Вызывает check(!Item->Prev)
156 Вызывает check(!Item->Next)
157 Записывает в Item->Priority значение Priority
158 Объявляет — TInternalQueue& Queue = FindOrAddQueueByPriority(Priority);
159 Если (!Queue.Head)
161   Вызывает check(!Queue.Tail)
162   Записывает в Queue.Head значение Queue.Tail = Item
164 Иначе
166   Записывает в Item->Prev значение Queue.Tail
167   Записывает в Queue.Tail->Next значение Item
168   Записывает в Queue.Tail значение Item
```

<a id="sym-1186810"></a>

## TIoPriorityQueue::Pop

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 172 · function

```
T * TIoPriorityQueue::Pop()
```

AST · строки 172–202

```
174 Если (InternalQueues.IsEmpty())
176   Возвращает nullptr
178 Объявляет — int QueueIndex = InternalQueues.Num() - 1;
179 Объявляет — TInternalQueue* QueueWithHighestPriority = InternalQueues[QueueIndex];
180 Вызывает check(QueueWithHighestPriority)
181 Вызывает check(QueueWithHighestPriority->Head)
182 Вызывает check(QueueWithHighestPriority->Tail)
184 Объявляет — T* Item = QueueWithHighestPriority->Head;
185 Вызывает check(Item)
186 Вызывает check(Item->Priority == QueueWithHighestPriority->Priority)
187 Объявляет — T* Next = Item->Next;
188 Если (Next)
190   Записывает в Next->Prev значение nullptr
191   Записывает в QueueWithHighestPriority->Head значение Next
193 Иначе
195   Вызывает check(Item == QueueWithHighestPriority->Tail)
196   Записывает в QueueWithHighestPriority->Head значение QueueWithHighestPriority->Tail = nullptr
197   Вызывает RemoveQueueAtIndex(QueueIndex)
199 Записывает в Item->Prev значение Item->Next = nullptr
201 Возвращает Item
```

<a id="sym-1186811"></a>

## TIoPriorityQueue::CreateIterator

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 204 · function

```
TIterator TIoPriorityQueue::CreateIterator(int32 Priority)
```

Возвращает результат TIterator с аргументами *this, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает TIterator(*this, Priority)
```

<a id="sym-1186812"></a>

## TIoPriorityQueue::Remove

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 209 · function

```
void TIoPriorityQueue::Remove(T * Item)
```

AST · строки 209–228

```
211 Объявляет — T* Prev = Item->Prev;
212 Объявляет — T* Next = Item->Next;
213 Если (Prev && Next)
215   Записывает в Item->Prev значение nullptr
216   Записывает в Item->Next значение nullptr
217   Записывает в Prev->Next значение Next
218   Записывает в Next->Prev значение Prev
219   Завершает вызов без значения
221 Объявляет — int32 QueueIndex;
222 Объявляет — TInternalQueue* InternalQueue = FindQueueByPriority(Item->Priority, QueueIndex);
223 Вызывает check(InternalQueue)
224 Если (InternalQueue->Remove(Item))
226   Вызывает RemoveQueueAtIndex(QueueIndex)
```

<a id="sym-1186813"></a>

## TIoPriorityQueue::Reprioritize

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 230 · function

```
void TIoPriorityQueue::Reprioritize(T * Item,int32 NewPriority)
```

AST · строки 230–234

```
232 Вызывает Remove(Item)
233 Вызывает Push(Item, NewPriority)
```

<a id="sym-1186814"></a>

## TIoPriorityQueue::MergeInto

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 236 · function

```
void TIoPriorityQueue::MergeInto(TIoPriorityQueue<T> & Other,int32 Priority)
```

AST · строки 236–259

```
238 Объявляет — int32 QueueIndex;
239 Объявляет — TInternalQueue* Queue = FindQueueByPriority(Priority, QueueIndex);
240 Если (!Queue)
242   Завершает вызов без значения
244 Объявляет — TInternalQueue& OtherQueue = Other.FindOrAddQueueByPriority(Priority);
245 Если (OtherQueue.Head)
247   Вызывает check(OtherQueue.Tail)
248   Записывает в Queue->Head->Prev значение OtherQueue.Tail
249   Записывает в OtherQueue.Tail->Next значение Queue->Head
250   Записывает в OtherQueue.Tail значение Queue->Tail
252 Иначе
254   Записывает в OtherQueue.Head значение Queue->Head
255   Записывает в OtherQueue.Tail значение Queue->Tail
257 Записывает в Queue->Head значение Queue->Tail = nullptr
258 Вызывает RemoveQueueAtIndex(QueueIndex)
```

<a id="sym-1186815"></a>

## TIoPriorityQueue::FindQueueByPriority

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 262 · function

```
TInternalQueue * TIoPriorityQueue::FindQueueByPriority(int32 Priority) const
```

AST · строки 262–270

```
264 Объявляет — int32 Index = Algo::LowerBoundBy(InternalQueues, Priority, &TInternalQueue::Priority);
265 Если (InternalQueues.IsValidIndex(Index) && InternalQueues[Index]->Priority == Priority)
267   Возвращает InternalQueues[Index]
269 Возвращает nullptr
```

<a id="sym-1186816"></a>

## TIoPriorityQueue::FindQueueByPriority

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 272 · function

```
TInternalQueue * TIoPriorityQueue::FindQueueByPriority(int32 Priority,int32 & OutIndex) const
```

AST · строки 272–281

```
274 Объявляет — int32 Index = Algo::LowerBoundBy(InternalQueues, Priority, &TInternalQueue::Priority);
275 Если (InternalQueues.IsValidIndex(Index) && InternalQueues[Index]->Priority == Priority)
277   Записывает в OutIndex значение Index
278   Возвращает InternalQueues[Index]
280 Возвращает nullptr
```

<a id="sym-1186817"></a>

## TIoPriorityQueue::FindOrAddQueueByPriority

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 283 · function

```
TInternalQueue & TIoPriorityQueue::FindOrAddQueueByPriority(int32 Priority)
```

Границы Ctags · строки 283–291

```
285 Объявляет — int32 Index = Algo::LowerBoundBy(InternalQueues, Priority, &TInternalQueue::Priority);
286 Если (!InternalQueues.IsValidIndex(Index) || InternalQueues[Index]->Priority != Priority)
288   Вызывает InternalQueues.Insert(AllocInternalQueue(Priority), Index)
290 Возвращает *InternalQueues[Index]
```

<a id="sym-1186818"></a>

## TIoPriorityQueue::RemoveQueueByPriority

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 293 · function

```
void TIoPriorityQueue::RemoveQueueByPriority(int32 Priority)
```

AST · строки 293–300

```
295 Объявляет — int32 QueueIndex;
296 Если (TInternalQueue* InternalQueue = FindQueueByPriority(Priority, QueueIndex))
298   Вызывает RemoveQueueAtIndex(QueueIndex)
```

<a id="sym-1186819"></a>

## TIoPriorityQueue::RemoveQueueAtIndex

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 302 · function

```
void TIoPriorityQueue::RemoveQueueAtIndex(int32 Index)
```

AST · строки 302–306

```
304 Вызывает FreeInternalQueue(InternalQueues[Index])
305 Вызывает InternalQueues.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1186820"></a>

## TIoPriorityQueue::AllocInternalQueue

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 308 · function

```
TInternalQueue * TIoPriorityQueue::AllocInternalQueue(int32 Priority)
```

AST · строки 308–318

```
310 Если (TInternalQueue* FromPool = FirstFreeQueue)
312   Записывает в FirstFreeQueue значение FromPool->NextFree
313   Записывает в FromPool->NextFree значение nullptr
314   Записывает в FromPool->Priority значение Priority
315   Возвращает FromPool
317 Возвращает new TInternalQueue(Priority)
```

<a id="sym-1186821"></a>

## TIoPriorityQueue::FreeInternalQueue

Source/Runtime/Core/Internal/IO/IoPriorityQueue.h, строка 320 · function

```
void TIoPriorityQueue::FreeInternalQueue(TInternalQueue * InternalQueue)
```

AST · строки 320–326

```
322 Вызывает check(!InternalQueue->Head)
323 Вызывает check(!InternalQueue->Tail)
324 Записывает в InternalQueue->NextFree значение FirstFreeQueue
325 Записывает в FirstFreeQueue значение InternalQueue
```

<a id="sym-1186822"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Internal/IO/IoStore.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIoStore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1186823"></a>

## FIoStoreTocHeader::MakeMagic

Source/Runtime/Core/Internal/IO/IoStore.h, строка 71 · function

```
void FIoStoreTocHeader::MakeMagic()
```

Передаёт управление FMemory::Memcpy с аргументами TocMagic, TocMagicImg, sizeof TocMagic. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FMemory::Memcpy(TocMagic, TocMagicImg, sizeof TocMagic)
```

<a id="sym-1186824"></a>

## FIoStoreTocHeader::CheckMagic

Source/Runtime/Core/Internal/IO/IoStore.h, строка 76 · function

```
bool FIoStoreTocHeader::CheckMagic() const
```

AST · строки 76–79

```
78 Возвращает FMemory::Memcmp(TocMagic, TocMagicImg, sizeof TocMagic) == 0
```

<a id="sym-1186825"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Internal/IO/IoStore.h, строка 89 · prototype

```
ENUM_CLASS_FLAGS(FIoStoreTocEntryMetaFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1186826"></a>

## FIoStoreTocCompressedBlockEntry::GetOffset

Source/Runtime/Core/Internal/IO/IoStore.h, строка 113 · function

```
uint64 FIoStoreTocCompressedBlockEntry::GetOffset() const
```

AST · строки 113–117

```
115 Объявляет — const uint64* Offset = reinterpret_cast<const uint64*>(Data);
116 Возвращает *Offset & OffsetMask
```

<a id="sym-1186827"></a>

## FIoStoreTocCompressedBlockEntry::SetOffset

Source/Runtime/Core/Internal/IO/IoStore.h, строка 119 · function

```
void FIoStoreTocCompressedBlockEntry::SetOffset(uint64 InOffset)
```

AST · строки 119–123

```
121 Объявляет — uint64* Offset = reinterpret_cast<uint64*>(Data);
122 Записывает в *Offset значение InOffset & OffsetMask
```

<a id="sym-1186828"></a>

## FIoStoreTocCompressedBlockEntry::GetCompressedSize

Source/Runtime/Core/Internal/IO/IoStore.h, строка 125 · function

```
uint32 FIoStoreTocCompressedBlockEntry::GetCompressedSize() const
```

AST · строки 125–129

```
127 Объявляет — const uint32* Size = reinterpret_cast<const uint32*>(Data) + 1;
128 Возвращает (*Size >> SizeShift) & SizeMask
```

<a id="sym-1186829"></a>

## FIoStoreTocCompressedBlockEntry::SetCompressedSize

Source/Runtime/Core/Internal/IO/IoStore.h, строка 131 · function

```
void FIoStoreTocCompressedBlockEntry::SetCompressedSize(uint32 InSize)
```

AST · строки 131–135

```
133 Объявляет — uint32* Size = reinterpret_cast<uint32*>(Data) + 1;
134 Обновляет *Size операцией |= с (uint32(InSize) << SizeShift)
```

<a id="sym-1186830"></a>

## FIoStoreTocCompressedBlockEntry::GetUncompressedSize

Source/Runtime/Core/Internal/IO/IoStore.h, строка 137 · function

```
uint32 FIoStoreTocCompressedBlockEntry::GetUncompressedSize() const
```

AST · строки 137–141

```
139 Объявляет — const uint32* UncompressedSize = reinterpret_cast<const uint32*>(Data) + 2;
140 Возвращает *UncompressedSize & SizeMask
```

<a id="sym-1186831"></a>

## FIoStoreTocCompressedBlockEntry::SetUncompressedSize

Source/Runtime/Core/Internal/IO/IoStore.h, строка 143 · function

```
void FIoStoreTocCompressedBlockEntry::SetUncompressedSize(uint32 InSize)
```

AST · строки 143–147

```
145 Объявляет — uint32* UncompressedSize = reinterpret_cast<uint32*>(Data) + 2;
146 Записывает в *UncompressedSize значение InSize & SizeMask
```

<a id="sym-1186832"></a>

## FIoStoreTocCompressedBlockEntry::GetCompressionMethodIndex

Source/Runtime/Core/Internal/IO/IoStore.h, строка 149 · function

```
uint8 FIoStoreTocCompressedBlockEntry::GetCompressionMethodIndex() const
```

AST · строки 149–153

```
151 Объявляет — const uint32* Index = reinterpret_cast<const uint32*>(Data) + 2;
152 Возвращает static_cast<uint8>(*Index >> SizeBits)
```

<a id="sym-1186833"></a>

## FIoStoreTocCompressedBlockEntry::SetCompressionMethodIndex

Source/Runtime/Core/Internal/IO/IoStore.h, строка 155 · function

```
void FIoStoreTocCompressedBlockEntry::SetCompressionMethodIndex(uint8 InIndex)
```

AST · строки 155–159

```
157 Объявляет — uint32* Index = reinterpret_cast<uint32*>(Data) + 2;
158 Обновляет *Index операцией |= с uint32(InIndex) << SizeBits
```

<a id="sym-1186834"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Internal/IO/IoStore.h, строка 176 · prototype

```
ENUM_CLASS_FLAGS(EIoStoreTocReadOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1186835"></a>

## FIoStoreTocResourceStorage::FIoStoreTocResourceStorage

Source/Runtime/Core/Internal/IO/IoStore.h, строка 181 · prototype

```
FIoStoreTocResourceStorage::FIoStoreTocResourceStorage()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186836"></a>

## FIoStoreTocResourceStorage::FIoStoreTocResourceStorage

Source/Runtime/Core/Internal/IO/IoStore.h, строка 182 · prototype

```
FIoStoreTocResourceStorage::FIoStoreTocResourceStorage(const TCHAR * TocFilePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194379)

<a id="sym-1186837"></a>

## FIoStoreTocResourceStorage::IsLoaded

Source/Runtime/Core/Internal/IO/IoStore.h, строка 184 · function

```
bool FIoStoreTocResourceStorage::IsLoaded() const
```

AST · строки 184–184

```
184 Возвращает !Data.IsType<FEmptyVariantState>()
```

<a id="sym-1186838"></a>

## FIoStoreTocResourceStorage::GetAllocatedSize

Source/Runtime/Core/Internal/IO/IoStore.h, строка 185 · prototype

```
uint64 FIoStoreTocResourceStorage::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194380)

<a id="sym-1186839"></a>

## FIoStoreTocResourceStorage::ChopView

Source/Runtime/Core/Internal/IO/IoStore.h, строка 188 · function

```
TConstArrayView<T> FIoStoreTocResourceStorage::ChopView(int32 Num)
```

AST · строки 188–194

```
190 Объявляет — const int32 RequestedSize = Num * static_cast<int32>(sizeof(T));
191 Объявляет — TConstArrayView<uint8> Bytes = ChopBytes(RequestedSize);
192 Вызывает check(RequestedSize == Bytes.Num())
193 Возвращает TConstArrayView<T>(reinterpret_cast<const T*>(Bytes.GetData()), Num)
```

<a id="sym-1186840"></a>

## FIoStoreTocResourceStorage::ChopArray

Source/Runtime/Core/Internal/IO/IoStore.h, строка 197 · function

```
TArray<T> FIoStoreTocResourceStorage::ChopArray(int32 Num)
```

AST · строки 197–205

```
199 Объявляет — TArray<T> Result(ChopView<T>(Num));
200 Если (!Result.IsEmpty())
202   Вызывает ReleaseOwnershipOfLastBlock()
204 Возвращает Result
```

<a id="sym-1186841"></a>

## FIoStoreTocResourceStorage::FinalizeRead

Source/Runtime/Core/Internal/IO/IoStore.h, строка 207 · prototype

```
void FIoStoreTocResourceStorage::FinalizeRead()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194386)

<a id="sym-1186842"></a>

## FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock

Source/Runtime/Core/Internal/IO/IoStore.h, строка 210 · prototype

```
void FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194384)

<a id="sym-1186843"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Internal/IO/IoStore.h, строка 238 · prototype

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(FMappedFile & File,int32 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194383)

<a id="sym-1186844"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Internal/IO/IoStore.h, строка 239 · prototype

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(FReadBlocks & File,int32 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194382)

<a id="sym-1186845"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Internal/IO/IoStore.h, строка 241 · function

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(FEmptyVariantState &,int32 Size)
```

AST · строки 241–244

```
243 Возвращает {}
```

<a id="sym-1186846"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Internal/IO/IoStore.h, строка 246 · function

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(int32 Size)
```

AST · строки 246–249

```
248 Возвращает Visit([this, Size](auto&& Value) { return ChopBytes(Value, Size); }, Data)
```

<a id="sym-1186847"></a>

## FIoStoreTocResourceStorage::ChopBytes::__anonf0f1a9de0102

Source/Runtime/Core/Internal/IO/IoStore.h, строка 248 · function

```
FIoStoreTocResourceStorage::ChopBytes::__anonf0f1a9de0102(auto&& Value)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this, Size]
248 Возвращает ChopBytes(Value, Size)
```

<a id="sym-1186848"></a>

## FIoStoreTocResourceView::Read

Source/Runtime/Core/Internal/IO/IoStore.h, строка 270 · prototype

```
FIoStatus FIoStoreTocResourceView::Read(const TCHAR * TocFilePath,EIoStoreTocReadOptions ReadOptions,FIoStoreTocResourceView & OutTocResource,FIoStoreTocResourceStorage & OutTocResourceStorage)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194388)

<a id="sym-1186849"></a>

## FIoStoreTocResourceView::GetTocChunkInfo

Source/Runtime/Core/Internal/IO/IoStore.h, строка 271 · prototype

```
FIoStoreTocChunkInfo FIoStoreTocResourceView::GetTocChunkInfo(int32 TocEntryIndex) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194324)

<a id="sym-1186850"></a>

## FIoStoreTocResource::GetTocChunkInfo

Source/Runtime/Core/Internal/IO/IoStore.h, строка 303 · prototype

```
FIoStoreTocChunkInfo FIoStoreTocResource::GetTocChunkInfo(int32 TocEntryIndex) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194389)

<a id="sym-1186851"></a>

## FIoStoreTocResource::BuildResourceFromMappedView

Source/Runtime/Core/Internal/IO/IoStore.h, строка 305 · prototype

```
FIoStoreTocResource FIoStoreTocResource::BuildResourceFromMappedView(const FIoStoreTocResourceView & View)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194390)

<a id="sym-1186852"></a>

## FIoStoreTocResource::Read

Source/Runtime/Core/Internal/IO/IoStore.h, строка 306 · prototype

```
FIoStatus FIoStoreTocResource::Read(const TCHAR * TocFilePath,EIoStoreTocReadOptions ReadOptions,FIoStoreTocResource & OutTocResource)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194391)

<a id="sym-1186853"></a>

## FIoStoreTocResource::Write

Source/Runtime/Core/Internal/IO/IoStore.h, строка 307 · prototype

```
TIoStatusOr<uint64> FIoStoreTocResource::Write(const TCHAR * TocFilePath,FIoStoreTocResource & TocResource,uint32 CompressionBlockSize,uint64 MaxPartitionSize,const FIoContainerSettings & ContainerSettings)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194393)

<a id="sym-1186854"></a>

## FIoStoreTocResource::HashChunkIdWithSeed

Source/Runtime/Core/Internal/IO/IoStore.h, строка 309 · prototype

```
uint64 FIoStoreTocResource::HashChunkIdWithSeed(int32 Seed,const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194395)

<a id="sym-1186855"></a>

## FIoStoreTocResource::AsView

Source/Runtime/Core/Internal/IO/IoStore.h, строка 311 · prototype

```
FIoStoreTocResourceView FIoStoreTocResource::AsView() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194394)

<a id="sym-1186856"></a>

## IIoStoreTocReader::GetTocResource

Source/Runtime/Core/Internal/IO/IoStore.h, строка 321 · prototype

```
const FIoStoreTocResourceView & IIoStoreTocReader::GetTocResource() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186857"></a>

## IIoStoreTocReader::GetTocChunkInfo

Source/Runtime/Core/Internal/IO/IoStore.h, строка 322 · prototype

```
FIoStoreTocChunkInfo IIoStoreTocReader::GetTocChunkInfo(int32 TocEntryIndex) const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186858"></a>

## IIoStoreTocReader::~IIoStoreTocReader

Source/Runtime/Core/Internal/IO/IoStore.h, строка 323 · prototype

```
IIoStoreTocReader::~IIoStoreTocReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194321)

<a id="sym-1186859"></a>

## IIoStoreTocReader::ReadFromDisk

Source/Runtime/Core/Internal/IO/IoStore.h, строка 327 · prototype

```
TIoStatusOr<TUniquePtr<IIoStoreTocReader>> IIoStoreTocReader::ReadFromDisk(const TCHAR * TocFilePath,const TMap<FGuid,FAES::FAESKey> & DecryptionKeys)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194322)

Комментарий исходника

```
Creates an instance for accessing the TOC. The TocFilePath should be a path to the
.utoc file (not the ucas or undecorated).
```

<a id="sym-1186860"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogPlatformIoDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1186861"></a>

## UE::MakeGenericPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 19 · prototype

```
TUniquePtr<IPlatformIoDispatcher> UE::MakeGenericPlatformIoDispatcher(FPlatformIoDispatcherCreateParams &&)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186609)

<a id="sym-1186862"></a>

## UE::FPlatformIoDispatcher::Create

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 21 · function

```
void UE::FPlatformIoDispatcher::Create(FPlatformIoDispatcherCreateParams && Params)
```

AST · строки 21–31

```
23 Если (Params.bForceGeneric)
25   Записывает в GPlatformIoDispatcher значение MakeGenericPlatformIoDispatcher(MoveTemp(Params))
27 Иначе
29   Записывает в GPlatformIoDispatcher значение FPlatformIoDispatcherFactory::Create(MoveTemp(Params))
```

<a id="sym-1186863"></a>

## UE::FPlatformIoDispatcher::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 33 · function

```
void UE::FPlatformIoDispatcher::Initialize()
```

AST · строки 33–39

```
35 Если (GPlatformIoDispatcher.IsValid())
37   Вызывает GPlatformIoDispatcher->Initialize()
```

<a id="sym-1186864"></a>

## UE::FPlatformIoDispatcher::Shutdown

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 41 · function

```
void UE::FPlatformIoDispatcher::Shutdown()
```

Передаёт управление GPlatformIoDispatcher.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает GPlatformIoDispatcher.Reset()
```

<a id="sym-1186865"></a>

## UE::FPlatformIoDispatcher::Get

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 46 · function

```
IPlatformIoDispatcher & UE::FPlatformIoDispatcher::Get()
```

Границы Ctags · строки 46–49

```
48 Возвращает *GPlatformIoDispatcher
```

<a id="sym-1186866"></a>

## UE::FPlatformIoDispatcher::TryGet

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.cpp, строка 51 · function

```
IPlatformIoDispatcher * UE::FPlatformIoDispatcher::TryGet()
```

Возвращает результат GPlatformIoDispatcher.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GPlatformIoDispatcher.Get()
```

<a id="sym-1186867"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlatformIoDispatcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1186868"></a>

## UE::FIoFileHandle::FIoFileHandle

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 27 · prototype

```
UE::FIoFileHandle::FIoFileHandle()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186869"></a>

## UE::FIoFileHandle::FIoFileHandle

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 28 · function

```
UE::FIoFileHandle::FIoFileHandle(uint64 InHandle)
```

AST · строки 28–30

```
29 Инициализирует — : Handle(InHandle)
30 Пустое тело функции.
```

<a id="sym-1186870"></a>

## UE::FIoFileHandle::Value

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 32 · function

```
uint64 UE::FIoFileHandle::Value() const
```

AST · строки 32–32

```
32 Возвращает Handle
```

<a id="sym-1186871"></a>

## UE::FIoFileHandle::IsValid

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 33 · function

```
bool UE::FIoFileHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда 0.

AST · строки 33–33

```
33 Возвращает Handle != 0
```

<a id="sym-1186872"></a>

## UE::GetTypeHash

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 35 · function

```
uint32 UE::GetTypeHash(FIoFileHandle FileHandle)
```

Возвращает результат GetTypeHash с аргументами FileHandle.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает GetTypeHash(FileHandle.Handle)
```

<a id="sym-1186873"></a>

## UE::operator ==

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 36 · function

```
bool UE::operator ==(FIoFileHandle LHS,FIoFileHandle RHS)
```

Результат определяет оператор == для левого операнда LHS.Handle и правого операнда RHS.Handle.

AST · строки 36–36

```
36 Возвращает LHS.Handle == RHS.Handle
```

<a id="sym-1186874"></a>

## UE::operator !=

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 37 · function

```
bool UE::operator !=(FIoFileHandle LHS,FIoFileHandle RHS)
```

Результат определяет оператор != для левого операнда LHS.Handle и правого операнда RHS.Handle.

AST · строки 37–37

```
37 Возвращает LHS.Handle != RHS.Handle
```

<a id="sym-1186875"></a>

## UE::operator <

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 38 · function

```
bool UE::operator <(FIoFileHandle LHS,FIoFileHandle RHS)
```

Результат определяет оператор < для левого операнда LHS.Handle и правого операнда RHS.Handle.

AST · строки 38–38

```
38 Возвращает LHS.Handle < RHS.Handle
```

<a id="sym-1186876"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 57 · prototype

```
UE::ENUM_CLASS_FLAGS(EIoFilePropertyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1186877"></a>

## UE::FIoFileReadRequest::FIoFileReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 76 · prototype

```
UE::FIoFileReadRequest::FIoFileReadRequest()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186878"></a>

## UE::FIoFileReadRequest::FIoFileReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 77 · function

```
UE::FIoFileReadRequest::FIoFileReadRequest(uint64 InHandle)
```

AST · строки 77–79

```
78 Инициализирует — : Handle(InHandle)
79 Пустое тело функции.
```

<a id="sym-1186879"></a>

## UE::FIoFileReadRequest::Value

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 81 · function

```
uint64 UE::FIoFileReadRequest::Value() const
```

AST · строки 81–81

```
81 Возвращает Handle
```

<a id="sym-1186880"></a>

## UE::FIoFileReadRequest::IsValid

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 82 · function

```
bool UE::FIoFileReadRequest::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда 0.

AST · строки 82–82

```
82 Возвращает Handle != 0
```

<a id="sym-1186881"></a>

## UE::FIoScatterGatherRequestParams::FIoScatterGatherRequestParams

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 122 · function

```
UE::FIoScatterGatherRequestParams::FIoScatterGatherRequestParams(FIoFileHandle InFileHandle,FIoBuffer & InDestination,uint64 InDestinationSize,void * InUserData,int32 InPriority)
```

AST · строки 122–133

```
128 Инициализирует — : FileHandle(InFileHandle) , Destination(InDestination) , DestinationSize(InDestinationSize) , UserData(InUserData) , Priority(InPriority)
133 Пустое тело функции.
```

<a id="sym-1186882"></a>

## UE::FIoScatterGatherRequestParams::Scatter

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 149 · function

```
void UE::FIoScatterGatherRequestParams::Scatter(uint64 BlockFileOffset,uint32 BlockIndex,uint32 BlockCompressedSize,uint32 BlockUncompresedSize,uint64 ScatterOffset,uint64 ScatterSize,uint64 DestinationOffset,FName CompressionMethod,FMemoryView EncryptionKey,FMemoryView BlockHash)
```

Передаёт управление Params.Add с аргументами FScatterParams { .BlockFileOffset = BlockFileOffset, .BlockCompressedSize = BlockCompressedSize, .BlockUncompresedSize = BlockUncompresedSize, .ScatterOffset = ScatterOffset, .ScatterSize = ScatterSize, .DestinationOffset = DestinationOffset, .BlockIndex = BlockIndex, .CompressionMethod = CompressionMethod, .EncryptionKey = EncryptionKey, .BlockHash = BlockHash }. Сам вызов записан как отдельная инструкция.

AST · строки 149–174

```
161 Вызывает Params.Add(FScatterParams { .BlockFileOffset = BlockFileOffset, .BlockCompressedSize = BlockCompressedSize, .BlockUncompresedSize = BlockUncompresedSize, .ScatterOffset = ScatterOffset, .ScatterSize = ScatterSize, .DestinationOffset = DestinationOffset, .BlockIndex = BlockIndex, .CompressionMethod = CompressionMethod, .EncryptionKey = EncryptionKey, .BlockHash = BlockHash })
```

<a id="sym-1186883"></a>

## UE::IPlatformIoDispatcher::~IPlatformIoDispatcher

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 215 · prototype

```
UE::IPlatformIoDispatcher::~IPlatformIoDispatcher()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186884"></a>

## UE::IPlatformIoDispatcher::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 217 · prototype

```
FIoStatus UE::IPlatformIoDispatcher::Initialize()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186885"></a>

## UE::IPlatformIoDispatcher::OpenFile

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 219 · prototype

```
TIoStatusOr<FIoFileHandle> UE::IPlatformIoDispatcher::OpenFile(const TCHAR * Filename,const FIoFileProperties & FileProperties,FIoFileStat * OutStat=nullptr)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186886"></a>

## UE::IPlatformIoDispatcher::CloseFile

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 221 · prototype

```
FIoStatus UE::IPlatformIoDispatcher::CloseFile(FIoFileHandle FileHandle)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186887"></a>

## UE::IPlatformIoDispatcher::ScatterGather

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 223 · prototype

```
FIoFileReadRequest UE::IPlatformIoDispatcher::ScatterGather(FIoScatterGatherRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186888"></a>

## UE::IPlatformIoDispatcher::ReadDirect

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 225 · prototype

```
FIoFileReadRequest UE::IPlatformIoDispatcher::ReadDirect(FIoDirectReadRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186889"></a>

## UE::IPlatformIoDispatcher::Tick

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 227 · prototype

```
bool UE::IPlatformIoDispatcher::Tick()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186890"></a>

## UE::IPlatformIoDispatcher::UpdatePriority

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 229 · prototype

```
void UE::IPlatformIoDispatcher::UpdatePriority(FIoFileReadRequest Request,int32 NewPriority)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186891"></a>

## UE::IPlatformIoDispatcher::CancelRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 231 · prototype

```
void UE::IPlatformIoDispatcher::CancelRequest(FIoFileReadRequest Request)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186892"></a>

## UE::IPlatformIoDispatcher::CancelAllRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 233 · prototype

```
void UE::IPlatformIoDispatcher::CancelAllRequests(FIoFileHandle FileHandle)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186893"></a>

## UE::IPlatformIoDispatcher::DeleteRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 235 · prototype

```
void UE::IPlatformIoDispatcher::DeleteRequest(FIoFileReadRequest Request)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1186894"></a>

## UE::FPlatformIoDispatcher::Create

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 241 · prototype

```
void UE::FPlatformIoDispatcher::Create(FPlatformIoDispatcherCreateParams && Config)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186862)

<a id="sym-1186895"></a>

## UE::FPlatformIoDispatcher::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 242 · prototype

```
void UE::FPlatformIoDispatcher::Initialize()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186863)

<a id="sym-1186896"></a>

## UE::FPlatformIoDispatcher::Shutdown

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 243 · prototype

```
void UE::FPlatformIoDispatcher::Shutdown()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186864)

<a id="sym-1186897"></a>

## UE::FPlatformIoDispatcher::Get

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 244 · prototype

```
IPlatformIoDispatcher & UE::FPlatformIoDispatcher::Get()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186865)

<a id="sym-1186898"></a>

## UE::FPlatformIoDispatcher::TryGet

Source/Runtime/Core/Internal/IO/PlatformIoDispatcher.h, строка 245 · prototype

```
IPlatformIoDispatcher * UE::FPlatformIoDispatcher::TryGet()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186866)

<a id="sym-1186899"></a>

## UE::IsIoErrorAnyOf

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 24 · function

```
bool UE::IsIoErrorAnyOf(EIoErrorCode ErrorCode,Args...Expected)
```

AST · строки 24–27

```
26 Возвращает ((ErrorCode == Expected) || ...)
```

<a id="sym-1186900"></a>

## UE::FIoQueue::FIoQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 33 · function

```
UE::FIoQueue::FIoQueue(FPlatformIoDispatcherStats & InStats)
```

AST · строки 33–36

```
34 Инициализирует — : Stats(InStats)
35 Пустое тело функции.
```

<a id="sym-1186901"></a>

## UE::FIoQueue::Enqueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 38 · function

```
void UE::FIoQueue::Enqueue(FIoFileBlockRequestList && FileBlockRequests)
```

AST · строки 38–55

```
40 Цикл с условием — while (FIoFileBlockRequest* Request = FileBlockRequests.PopHead())
42   Вызывает check(Request->QueueStatus == FIoFileBlockRequest::EQueueStatus::None)
43   Записывает в Request->QueueStatus значение FIoFileBlockRequest::EQueueStatus::Enqueued
44   Если (bSortByOffset)
46     Вызывает AddToPrioQueue(*Request)
48   Иначе
50     Вызывает Heap.HeapPush(Request, SeqNoLess)
53   Вызывает Stats.OnFileBlockRequestEnqueued(*Request)
```

<a id="sym-1186902"></a>

## UE::FIoQueue::Dequeue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 57 · function

```
FIoFileBlockRequest * UE::FIoQueue::Dequeue()
```

AST · строки 57–80

```
59 Объявляет — const bool bDequeue = true;
60 Объявляет — FIoFileBlockRequest* Request = GetCancelled(bDequeue);
61 Если (Request == nullptr)
63   Если (bSortByOffset)
65     Записывает в Request значение GetByOffset(bDequeue)
67   Иначе
67     Если (Heap.IsEmpty() == false)
69       Вызывает Heap.HeapPop(Request, SeqNoLess, EAllowShrinking::No)
73 Если (Request != nullptr)
75   Записывает в Request->QueueStatus значение FIoFileBlockRequest::EQueueStatus::Dequeued
76   Вызывает Stats.OnFileBlockRequestDequeued(*Request)
79 Возвращает Request
```

<a id="sym-1186903"></a>

## UE::FIoQueue::Peek

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 82 · function

```
FIoFileBlockRequest * UE::FIoQueue::Peek()
```

AST · строки 82–99

```
84 Объявляет — const bool bDequeue = false;
85 Объявляет — FIoFileBlockRequest* Request = GetCancelled(bDequeue);
86 Если (Request == nullptr)
88   Если (bSortByOffset)
90     Записывает в Request значение GetByOffset(bDequeue)
92   Иначе
92     Если (Heap.IsEmpty() == false)
94       Записывает в Request значение Heap.HeapTop()
98 Возвращает Request
```

<a id="sym-1186904"></a>

## UE::FIoQueue::Reprioritize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 101 · function

```
void UE::FIoQueue::Reprioritize()
```

AST · строки 101–135

```
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueueUpdateOrder)
105 Если (bSortByOffset)
107   Объявляет — TArray<FIoFileBlockRequest*> RequestsToReprioritize;
108   Перебор — for (FPrioQueue& PrioQueue : PrioQueues)
110     Записывает в PrioQueue.PeekIndex значение INDEX_NONE
112     Цикл — for (int32 RequestIdx = PrioQueue.ByOffset.Num() - 1; RequestIdx >= 0; --RequestIdx)
114       Объявляет — FIoFileBlockRequest* Request = PrioQueue.ByOffset[RequestIdx];
115       Если (Request->Priority != PrioQueue.Priority)
117         Вызывает RequestsToReprioritize.Add(Request)
118         Вызывает PrioQueue.ByOffset.RemoveAt(RequestIdx, EAllowShrinking::No)
119         Вызывает PrioQueue.BySequence.Remove(Request)
124   Вызывает PrioQueues.RemoveAll([](FPrioQueue& PrioQueue) { return PrioQueue.ByOffset.IsEmpty(); })
126   Перебор — for (FIoFileBlockRequest* Request : RequestsToReprioritize)
128     Вызывает AddToPrioQueue(*Request)
131 Иначе
131   Если (Heap.IsEmpty() == false)
133     Вызывает Heap.Heapify(SeqNoLess)
```

<a id="sym-1186905"></a>

## UE::FIoQueue::Reprioritize::__anon1221e4530102

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 124 · function

```
UE::FIoQueue::Reprioritize::__anon1221e4530102(FPrioQueue& PrioQueue)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает PrioQueue.ByOffset.IsEmpty()
```

<a id="sym-1186906"></a>

## UE::FIoQueue::AddToPrioQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 137 · function

```
void UE::FIoQueue::AddToPrioQueue(FIoFileBlockRequest & Request)
```

AST · строки 137–154

```
139 Объявляет — const int32 QueueIndex = Algo::LowerBoundBy(PrioQueues, Request.Priority, QueueToPriority, TLess<int32>());
140 Если (!PrioQueues.IsValidIndex(QueueIndex) || PrioQueues[QueueIndex].Priority != Request.Priority)
142   Вызывает PrioQueues.Insert(FPrioQueue(Request.Priority), QueueIndex)
145 Вызывает check(PrioQueues.IsValidIndex(QueueIndex))
146 Вызывает check(Algo::IsSortedBy(PrioQueues, QueueToPriority, TLess<int32>()))
147 Объявляет — FPrioQueue& PrioQueue = PrioQueues[QueueIndex];
148 Объявляет — const int32 Idx = Algo::UpperBoundBy(PrioQueue.ByOffset, ToFileOffset(&Request), ToFileOffset, FileOffsetLess);
150 Вызывает check(PrioQueue.Priority == Request.Priority)
151 Вызывает PrioQueue.ByOffset.Insert(&Request, Idx)
152 Вызывает PrioQueue.BySequence.AddTail(&Request)
153 Записывает в PrioQueue.PeekIndex значение INDEX_NONE
```

<a id="sym-1186907"></a>

## UE::FIoQueue::GetByOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 156 · function

```
FIoFileBlockRequest * UE::FIoQueue::GetByOffset(bool bDequeue)
```

AST · строки 156–171

```
158 Объявляет — FIoFileBlockRequest* Request = nullptr;
159 Если (!PrioQueues.IsEmpty())
161   Объявляет — FPrioQueue& PrioQueue = PrioQueues.Last();
162   Записывает в Request значение GetByOffset(PrioQueue, bDequeue)
164   Если (PrioQueue.ByOffset.IsEmpty())
166     Вызывает PrioQueues.Pop()
170 Возвращает Request
```

<a id="sym-1186908"></a>

## UE::FIoQueue::GetByOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 173 · function

```
FIoFileBlockRequest * UE::FIoQueue::GetByOffset(FPrioQueue & PrioQueue,bool bDequeue)
```

AST · строки 173–231

```
175 Вызывает check(!PrioQueue.ByOffset.IsEmpty() && !PrioQueue.BySequence.IsEmpty())
177 Объявляет — int32 RequestIndex = INDEX_NONE;
178 Если (PrioQueue.PeekIndex != INDEX_NONE)
180   Записывает в RequestIndex значение PrioQueue.PeekIndex
182 Иначе
184   Объявляет — bool bHeadRequestTooOld = false;
185   Если (GIoDispatcherRequestLatencyCircuitBreakerMS > 0)
188     Объявляет — const uint64 ThresholdCycles = FPlatformTime::SecondsToCycles64(GIoDispatcherRequestLatencyCircuitBreakerMS * 1000.0);
189     Записывает в bHeadRequestTooOld значение (FPlatformTime::Cycles64() - PrioQueue.BySequence.PeekHead()->TimeCreated) >= ThresholdCycles
192   Объявляет — const bool bChooseByOffset = LastFileOffset.FileHandle.IsValid() && !bHeadRequestTooOld && (GIoDispatcherMaintainSortingOnPriorityChange || LastFileOffset.Priority == PrioQueue.Priority);
196   Если (bChooseByOffset)
198     Записывает в RequestIndex значение Algo::LowerBoundBy(PrioQueue.ByOffset, LastFileOffset, ToFileOffset, FileOffsetLess)
199     Если (PrioQueue.ByOffset.IsValidIndex(RequestIndex))
201       Если (PrioQueue.ByOffset[RequestIndex]->FileHandle.Value() != LastFileOffset.FileHandle.Value())
204         Записывает в RequestIndex значение INDEX_NONE
209   Если (PrioQueue.ByOffset.IsValidIndex(RequestIndex) == false)
211     Записывает в RequestIndex значение PrioQueue.ByOffset.Find(PrioQueue.BySequence.PeekHead())
212     Вызывает check(PrioQueue.ByOffset[RequestIndex] == PrioQueue.BySequence.PeekHead())
216 Вызывает check(PrioQueue.ByOffset.IsValidIndex(RequestIndex))
217 Объявляет — FIoFileBlockRequest* Request = PrioQueue.ByOffset[RequestIndex];
218 Если (bDequeue)
220   Вызывает PrioQueue.ByOffset.RemoveAt(RequestIndex, EAllowShrinking::No)
221   Вызывает PrioQueue.BySequence.Remove(Request)
222   Записывает в PrioQueue.PeekIndex значение INDEX_NONE
223   Записывает в LastFileOffset значение ToFileOffset(Request)
225 Иначе
227   Записывает в PrioQueue.PeekIndex значение RequestIndex
230 Возвращает Request
```

<a id="sym-1186909"></a>

## UE::FIoQueue::GetCancelled

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 233 · function

```
FIoFileBlockRequest * UE::FIoQueue::GetCancelled(bool bDequeue)
```

AST · строки 233–287

```
235 Если (bReprioritizeCancelled)
237   Записывает в bReprioritizeCancelled значение false
238   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueueRemoveCancelled)
239   Если (bSortByOffset)
241     Перебор — for (FPrioQueue& PrioQueue : PrioQueues)
243       Записывает в PrioQueue.PeekIndex значение INDEX_NONE
244       Цикл — for (int32 RequestIdx = PrioQueue.ByOffset.Num() - 1; RequestIdx >= 0; --RequestIdx)
246         Объявляет — FIoFileBlockRequest* Request = PrioQueue.ByOffset[RequestIdx];
247         Если (Request->ErrorCode == EIoErrorCode::Cancelled)
249           Вызывает CancelledHeap.HeapPush(Request, SeqNoLess)
250           Вызывает PrioQueue.ByOffset.RemoveAt(RequestIdx, EAllowShrinking::No)
251           Вызывает PrioQueue.BySequence.Remove(Request)
256     Вызывает PrioQueues.RemoveAll([](FPrioQueue& PrioQueue) { return PrioQueue.ByOffset.IsEmpty(); })
258   Иначе
260     Цикл — for (int32 Idx = Heap.Num() - 1; Idx >= 0; --Idx)
262       Объявляет — FIoFileBlockRequest* Request = Heap[Idx];
263       Если (Request->ErrorCode == EIoErrorCode::Cancelled)
265         Вызывает CancelledHeap.HeapPush(Request, SeqNoLess)
266         Вызывает Heap.RemoveAt(Idx, EAllowShrinking::No)
269     Вызывает Heap.Heapify(SeqNoLess)
273 Объявляет — FIoFileBlockRequest* Cancelled = nullptr;
274 Если (CancelledHeap.IsEmpty() == false)
276   Если (bDequeue)
278     Вызывает CancelledHeap.HeapPop(Cancelled, SeqNoLess, EAllowShrinking::No)
280   Иначе
282     Записывает в Cancelled значение CancelledHeap.HeapTop()
286 Возвращает Cancelled
```

<a id="sym-1186910"></a>

## UE::FIoQueue::GetCancelled::__anon1221e4530202

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 256 · function

```
UE::FIoQueue::GetCancelled::__anon1221e4530202(FPrioQueue& PrioQueue)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Возвращает PrioQueue.ByOffset.IsEmpty()
```

<a id="sym-1186911"></a>

## UE::FIoFileBlockMemoryPool::FIoFileBlockMemoryPool

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 290 · function

```
UE::FIoFileBlockMemoryPool::FIoFileBlockMemoryPool(FPlatformIoDispatcherStats & InStats)
```

AST · строки 290–293

```
291 Инициализирует — : Stats(InStats)
292 Пустое тело функции.
```

<a id="sym-1186912"></a>

## UE::FIoFileBlockMemoryPool::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 295 · function

```
void UE::FIoFileBlockMemoryPool::Initialize(uint32 FileBlockSize,uint32 FilePoolSize,uint32 Alignment)
```

AST · строки 295–320

```
297 Вызывает check(FileBlockSize > 0 && FilePoolSize > 0)
299 Объявляет — const uint32 Padding = Alignment - sizeof(FMemoryBlock);
300 Объявляет — const uint32 BlockCount = FilePoolSize / FileBlockSize;
301 Объявляет — const uint32 MemorySize = FileBlockSize * BlockCount;
303 Записывает в BlockSize значение FileBlockSize
304 Вызывает BlockMemory.Reset(FMemory::Malloc(MemorySize, Alignment))
305 Вызывает MemoryBlocks.SetNum(BlockCount)
307 Объявляет — uint8* Memory = reinterpret_cast<uint8*>(BlockMemory.Get());
308 Цикл — for (int32 Idx = 0; Idx < MemoryBlocks.Num(); ++Idx)
310   Объявляет — FMemoryBlock& Block = MemoryBlocks[Idx];
311   Записывает в Block.Next значение FreeBlock
312   Записывает в Block.Memory значение Memory
313   Записывает в Block.Index значение Idx
315   Записывает в FreeBlock значение &Block
316   Обновляет Memory операцией += с FileBlockSize
318   Вызывает Stats.OnFileBlockMemoryFreed(BlockSize)
```

<a id="sym-1186913"></a>

## UE::FIoFileBlockMemoryPool::Alloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 322 · function

```
void * UE::FIoFileBlockMemoryPool::Alloc(FIoBufferHandle & OutHandle)
```

AST · строки 322–341

```
324 Объявляет — TUniqueLock Lock(Mutex);
326 Если (FMemoryBlock* Block = FreeBlock)
328   Вызывает check(Block->RefCount == 0)
330   Записывает в FreeBlock значение Block->Next
331   Записывает в Block->Next значение nullptr
332   Записывает в Block->RefCount значение 1
333   Записывает в OutHandle значение FIoBufferHandle(Block->Index)
335   Вызывает Stats.OnFileBlockMemoryAllocated(BlockSize)
336   Возвращает Block->Memory
339 Записывает в OutHandle значение FIoBufferHandle()
340 Возвращает nullptr
```

<a id="sym-1186914"></a>

## UE::FIoFileBlockMemoryPool::Free

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 343 · function

```
bool UE::FIoFileBlockMemoryPool::Free(FIoBufferHandle & Handle)
```

AST · строки 343–368

```
345 Объявляет — bool bFreed = false;
346 Объявляет — TUniqueLock Lock(Mutex);
348 Если (Handle.IsValid() == false)
350   Возвращает bFreed
353 Объявляет — FMemoryBlock& Block = MemoryBlocks[Handle.Value()];
354 Вызывает check(Block.Next == nullptr)
355 Вызывает check(Block.RefCount > 0)
357 Если (--Block.RefCount == 0)
359   Записывает в Block.Next значение FreeBlock
360   Записывает в FreeBlock значение &Block
361   Записывает в bFreed значение true
363   Вызывает Stats.OnFileBlockMemoryFreed(BlockSize)
366 Записывает в Handle значение FIoBufferHandle()
367 Возвращает bFreed
```

<a id="sym-1186915"></a>

## UE::FIoFileBlockMemoryPool::AddRef

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 370 · function

```
void UE::FIoFileBlockMemoryPool::AddRef(FIoBufferHandle Handle)
```

AST · строки 370–376

```
372 Объявляет — TUniqueLock Lock(Mutex);
373 Вызывает check(Handle.IsValid())
374 Объявляет — FMemoryBlock& Block = MemoryBlocks[Handle.Value()];
375 Операция — Block.RefCount++
```

<a id="sym-1186916"></a>

## UE::FIoChunkBlockMemoryPool::FIoChunkBlockMemoryPool

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 379 · function

```
UE::FIoChunkBlockMemoryPool::FIoChunkBlockMemoryPool()
```

AST · строки 379–381

```
380 Пустое тело функции.
```

<a id="sym-1186917"></a>

## UE::FIoChunkBlockMemoryPool::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 383 · function

```
void UE::FIoChunkBlockMemoryPool::Initialize(uint32 MaxBlockCount,uint32 DefaultBlockSize)
```

AST · строки 383–395

```
385 Вызывает MemoryBlocks.SetNum(MaxBlockCount)
386 Цикл — for (uint32 Idx = 0; Idx < MaxBlockCount; ++Idx)
388   Объявляет — FMemoryBlock& Block = MemoryBlocks[Idx];
389   Записывает в Block.Next значение FreeBlock
390   Записывает в Block.Memory значение FMemory::Malloc(DefaultBlockSize)
391   Записывает в Block.Size значение DefaultBlockSize
392   Записывает в Block.Index значение Idx
393   Записывает в FreeBlock значение &Block
```

<a id="sym-1186918"></a>

## UE::FIoChunkBlockMemoryPool::Alloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 397 · function

```
void * UE::FIoChunkBlockMemoryPool::Alloc(uint32 BlockSize,FIoBufferHandle & OutHandle)
```

AST · строки 397–416

```
399 Если (FMemoryBlock* Block = FreeBlock)
401   Записывает в FreeBlock значение Block->Next
402   Записывает в Block->Next значение nullptr
404   Если (Block->Size < BlockSize)
406     Записывает в Block->Memory значение FMemory::Realloc(Block->Memory, BlockSize)
407     Записывает в Block->Size значение BlockSize
410   Записывает в OutHandle значение FIoBufferHandle(Block->Index)
411   Возвращает Block->Memory
414 Записывает в OutHandle значение FIoBufferHandle()
415 Возвращает nullptr
```

<a id="sym-1186919"></a>

## UE::FIoChunkBlockMemoryPool::Realloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 418 · function

```
void * UE::FIoChunkBlockMemoryPool::Realloc(FIoBufferHandle Handle,uint32 BlockSize)
```

AST · строки 418–430

```
420 Вызывает check(Handle.Value() < MemoryBlocks.Num())
421 Объявляет — FMemoryBlock& Block = MemoryBlocks[Handle.Value()];
423 Если (Block.Size < BlockSize)
425   Записывает в Block.Memory значение FMemory::Realloc(Block.Memory, BlockSize)
426   Записывает в Block.Size значение BlockSize
429 Возвращает Block.Memory
```

<a id="sym-1186920"></a>

## UE::FIoChunkBlockMemoryPool::Free

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 432 · function

```
void UE::FIoChunkBlockMemoryPool::Free(FIoBufferHandle & Handle)
```

AST · строки 432–445

```
434 Если (Handle.IsValid() == false)
436   Завершает вызов без значения
439 Вызывает check(Handle.Value() < MemoryBlocks.Num())
440 Объявляет — FMemoryBlock& Block = MemoryBlocks[Handle.Value()];
441 Записывает в Block.Next значение FreeBlock
442 Записывает в FreeBlock значение &Block
444 Записывает в Handle значение FIoBufferHandle()
```

<a id="sym-1186921"></a>

## UE::FIoFileBlockCache::FIoFileBlockCache

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 448 · function

```
UE::FIoFileBlockCache::FIoFileBlockCache(FPlatformIoDispatcherStats & InStats)
```

AST · строки 448–451

```
449 Инициализирует — : Stats(InStats)
450 Пустое тело функции.
```

<a id="sym-1186922"></a>

## UE::FIoFileBlockCache::~FIoFileBlockCache

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 453 · function

```
UE::FIoFileBlockCache::~FIoFileBlockCache()
```

AST · строки 453–455

```
454 Пустое тело функции.
```

<a id="sym-1186923"></a>

## UE::FIoFileBlockCache::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 457 · function

```
void UE::FIoFileBlockCache::Initialize(uint64 InCacheBlockSize,uint64 InCacheSize)
```

AST · строки 457–479

```
459 Записывает в CacheBlockSize значение InCacheBlockSize
460 Объявляет — const uint64 CacheBlockCount = InCacheSize / InCacheBlockSize;
461 Если (CacheBlockCount > 0)
463   Объявляет — const uint64 TotalCacheSize = CacheBlockCount * InCacheBlockSize;
464   Записывает в CacheMemory значение MakeUnique<uint8[]>(TotalCacheSize)
466   Объявляет — FCachedBlock* Prev = &CacheLruHead;
467   Цикл — for (uint64 CacheBlockIndex = 0; CacheBlockIndex < CacheBlockCount; ++CacheBlockIndex)
469     Объявляет — FCachedBlock* CachedBlock = new FCachedBlock();
470     Записывает в CachedBlock->Key значение uint64(-1)
471     Записывает в CachedBlock->Buffer значение CacheMemory.Get() + CacheBlockIndex * InCacheBlockSize
472     Записывает в Prev->LruNext значение CachedBlock
473     Записывает в CachedBlock->LruPrev значение Prev
474     Записывает в Prev значение CachedBlock
476   Записывает в Prev->LruNext значение &CacheLruTail
477   Записывает в CacheLruTail.LruPrev значение Prev
```

<a id="sym-1186924"></a>

## UE::FIoFileBlockCache::Get

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 481 · function

```
bool UE::FIoFileBlockCache::Get(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 481–512

```
483 Если (CacheMemory == nullptr)
485   Возвращает false
488 Вызывает check(FileBlockRequest.BlockKey.IsValid())
489 Вызывает check(FileBlockRequest.BufferHandle.IsValid())
491 Объявляет — FCachedBlock* CachedBlock = CachedBlocks.FindRef(FileBlockRequest.BlockKey.GetHash());
492 Если (CachedBlock == nullptr)
494   Вызывает Stats.OnFileBlockCacheMiss(CacheBlockSize)
495   Возвращает false
498 Записывает в CachedBlock->LruPrev->LruNext значение CachedBlock->LruNext
499 Записывает в CachedBlock->LruNext->LruPrev значение CachedBlock->LruPrev
501 Записывает в CachedBlock->LruPrev значение &CacheLruHead
502 Записывает в CachedBlock->LruNext значение CacheLruHead.LruNext
504 Записывает в CachedBlock->LruPrev->LruNext значение CachedBlock
505 Записывает в CachedBlock->LruNext->LruPrev значение CachedBlock
507 Вызывает check(CachedBlock->Buffer)
508 Вызывает Stats.OnFileBlockCacheHit(CacheBlockSize)
509 Вызывает FMemory::Memcpy(FileBlockRequest.Buffer, CachedBlock->Buffer, CacheBlockSize)
511 Возвращает true
```

<a id="sym-1186925"></a>

## UE::FIoFileBlockCache::Put

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 514 · function

```
void UE::FIoFileBlockCache::Put(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 514–544

```
516 Объявляет — bool bIsCacheableBlock = CacheMemory != nullptr && FileBlockRequest.BytesUsed < FileBlockRequest.Size;
517 Если (!bIsCacheableBlock)
519   Завершает вызов без значения
521 Вызывает check(FileBlockRequest.BufferHandle.IsValid())
522 Объявляет — FCachedBlock* BlockToReplace = CacheLruTail.LruPrev;
523 Если (BlockToReplace == &CacheLruHead)
525   Завершает вызов без значения
527 Вызывает check(BlockToReplace)
528 Вызывает CachedBlocks.Remove(BlockToReplace->Key)
529 Записывает в BlockToReplace->Key значение FileBlockRequest.BlockKey.GetHash()
531 Записывает в BlockToReplace->LruPrev->LruNext значение BlockToReplace->LruNext
532 Записывает в BlockToReplace->LruNext->LruPrev значение BlockToReplace->LruPrev
534 Записывает в BlockToReplace->LruPrev значение &CacheLruHead
535 Записывает в BlockToReplace->LruNext значение CacheLruHead.LruNext
537 Записывает в BlockToReplace->LruPrev->LruNext значение BlockToReplace
538 Записывает в BlockToReplace->LruNext->LruPrev значение BlockToReplace
540 Вызывает check(BlockToReplace->Buffer)
541 Вызывает FMemory::Memcpy(BlockToReplace->Buffer, FileBlockRequest.Buffer, CacheBlockSize)
542 Вызывает CachedBlocks.Add(BlockToReplace->Key, BlockToReplace)
543 Вызывает Stats.OnFileBlockCacheStore(CacheBlockSize)
```

<a id="sym-1186926"></a>

## UE::FPlatformIoDispatcherRequestMgr::FPlatformIoDispatcherRequestMgr

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 547 · function

```
UE::FPlatformIoDispatcherRequestMgr::FPlatformIoDispatcherRequestMgr()
```

AST · строки 547–549

```
548 Пустое тело функции.
```

<a id="sym-1186927"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateScatterGatherRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 551 · function

```
FIoPlatformReadRequest & UE::FPlatformIoDispatcherRequestMgr::CreateScatterGatherRequest(FIoFileReadRequestCompleted && OnCompleted,FIoBuffer & Dst,uint64 DstSize,void * UserData,uint32 FileId)
```

Границы Ctags · строки 551–566

```
558 Объявляет — FIoPlatformReadRequest* ReadRequest = ReadRequestAllocator.Construct( MoveTemp(OnCompleted), Dst, DstSize, UserData, FileId);
565 Возвращает *ReadRequest
```

<a id="sym-1186928"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateDirectReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 568 · function

```
FIoPlatformReadRequest & UE::FPlatformIoDispatcherRequestMgr::CreateDirectReadRequest(FIoFileReadRequestCompleted && OnCompleted,FIoBuffer & Dst,uint64 DstSize,uint64 FileOffset,void * UserData)
```

Границы Ctags · строки 568–583

```
575 Объявляет — FIoPlatformReadRequest* ReadRequest = ReadRequestAllocator.Construct( MoveTemp(OnCompleted), Dst, DstSize, FileOffset, UserData);
582 Возвращает *ReadRequest
```

<a id="sym-1186929"></a>

## UE::FPlatformIoDispatcherRequestMgr::TryCancelReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 585 · function

```
bool UE::FPlatformIoDispatcherRequestMgr::TryCancelReadRequest(FIoPlatformReadRequest & ReadRequest,bool & bAnyBlockCancelled)
```

AST · строки 585–648

```
587 Записывает в bAnyBlockCancelled значение false
588 Объявляет — bool bCompleteReadRequest = false;
590 Если (ReadRequest.IsScatterGather())
592   Если (ReadRequest.ScatterGather.RemainingBlocks.load(std::memory_order_seq_cst) == 0)
594     Возвращает bCompleteReadRequest
597   Записывает в bCompleteReadRequest значение true
598   Цикл — for (FIoFileBlockLink* Link = &ReadRequest.ScatterGather.FileBlockLink; Link != nullptr; Link = Link->NextLink)
600     Вызывает check(Link->FileBlockCount > 0)
601     Цикл — for (uint32 Idx = 0; Idx < Link->FileBlockCount; ++Idx)
604       Объявляет — const FIoBlockKey FileBlockKey = FIoBlockKey(ReadRequest.ScatterGather.FileId, Link->FileBlockIds[Idx]);
605       Объявляет — FIoFileBlockRequest* FileBlockRequest = FileBlockLookup.FindRef(FileBlockKey);
606       Если (FileBlockRequest == nullptr || FileBlockRequest->QueueStatus == FIoFileBlockRequest::EQueueStatus::Dequeued)
609         Записывает в bCompleteReadRequest значение false
610         Переходит к следующей итерации — continue;
614       Объявляет — bool bCancelFileBlock = true;
615       Перебор — for (FIoEncodedBlockRequest* EncodedBlockRequest : FileBlockRequest->EncodedBlockRequests)
617         Объявляет — bool bCancelEncodedBlock = true;
618         Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : EncodedBlockRequest->ScatterTargets)
620           Если (ScatterTarget.Request == &ReadRequest)
622             Записывает в ScatterTarget.SizeInBlock значение 0
624           Иначе
624             Если (ScatterTarget.SizeInBlock > 0)
626               Записывает в bCancelEncodedBlock значение false
627               Записывает в bCancelFileBlock значение false
630         Если (bCancelEncodedBlock)
632           Записывает в EncodedBlockRequest->ErrorCode значение EIoErrorCode::Cancelled
633           Вызывает EncodedBlockLookup.Remove(EncodedBlockRequest->BlockKey)
637       Если (bCancelFileBlock)
639         Записывает в FileBlockRequest->ErrorCode значение EIoErrorCode::Cancelled
640         Вызывает FileBlockLookup.Remove(FileBlockRequest->BlockKey)
641         Записывает в bAnyBlockCancelled значение true
647 Возвращает bCompleteReadRequest
```

<a id="sym-1186930"></a>

## UE::FPlatformIoDispatcherRequestMgr::TryCancelAllReadRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 650 · function

```
bool UE::FPlatformIoDispatcherRequestMgr::TryCancelAllReadRequests(FIoFileHandle FileHandle)
```

AST · строки 650–681

```
653 Объявляет — TArray<FIoFileBlockRequest*> BlocksToCancel;
654 Перебор — for (TTuple<FIoBlockKey, FIoFileBlockRequest*>& Kv : FileBlockLookup)
656   Объявляет — FIoFileBlockRequest* FileBlockRequest = Kv.Value;
657   Если (FileBlockRequest->FileHandle == FileHandle && FileBlockRequest->QueueStatus == FIoFileBlockRequest::EQueueStatus::Enqueued)
659     Вызывает BlocksToCancel.Add(FileBlockRequest)
663 Перебор — for (FIoFileBlockRequest* FileBlockRequest : BlocksToCancel)
665   Перебор — for (FIoEncodedBlockRequest* EncodedBlockRequest : FileBlockRequest->EncodedBlockRequests)
667     Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : EncodedBlockRequest->ScatterTargets)
669       Записывает в ScatterTarget.SizeInBlock значение 0
672     Записывает в EncodedBlockRequest->ErrorCode значение EIoErrorCode::Cancelled
673     Вызывает EncodedBlockLookup.Remove(EncodedBlockRequest->BlockKey)
676   Записывает в FileBlockRequest->ErrorCode значение EIoErrorCode::Cancelled
677   Вызывает FileBlockLookup.Remove(FileBlockRequest->BlockKey)
680 Возвращает BlocksToCancel.IsEmpty() == false
```

<a id="sym-1186931"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 683 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoPlatformReadRequest & ReadRequest)
```

AST · строки 683–694

```
685 Вызывает check(ReadRequest.RefCount > 0)
686 Если (--ReadRequest.RefCount == 0)
688   Если (ReadRequest.IsScatterGather())
690     Вызывает Destroy(ReadRequest.ScatterGather.FileBlockLink.NextLink)
692   Вызывает ReadRequestAllocator.Destroy(&ReadRequest)
```

<a id="sym-1186932"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetOrCreateFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 696 · function

```
FIoFileBlockRequest & UE::FPlatformIoDispatcherRequestMgr::GetOrCreateFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoBlockKey BlockKey,bool & bCreated)
```

Границы Ctags · строки 696–714

```
698 Вызывает check(BlockKey.IsValid())
699 Если (FIoFileBlockRequest* Existing = FileBlockLookup.FindRef(BlockKey))
701   Вызывает AddToLink(&ReadRequest.ScatterGather.FileBlockLink, BlockKey)
702   Записывает в bCreated значение false
703   Возвращает *Existing
706 Объявляет — FIoFileBlockRequest* Request = FileBlockAllocator.Construct();
707 Записывает в Request->BlockKey значение BlockKey
708 Записывает в bCreated значение true
710 Вызывает AddToLink(&ReadRequest.ScatterGather.FileBlockLink, BlockKey)
711 Вызывает FileBlockLookup.Add(BlockKey, Request)
713 Возвращает *Request
```

<a id="sym-1186933"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 716 · function

```
FIoFileBlockRequest & UE::FPlatformIoDispatcherRequestMgr::CreateFileBlockRequest()
```

Границы Ctags · строки 716–719

```
718 Возвращает *FileBlockAllocator.Construct()
```

<a id="sym-1186934"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 721 · function

```
FIoFileBlockRequest * UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequest(FIoBlockKey BlockKey)
```

Возвращает результат FileBlockLookup.FindRef с аргументами BlockKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает FileBlockLookup.FindRef(BlockKey)
```

<a id="sym-1186935"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 726 · function

```
void UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequests(FIoPlatformReadRequest & ReadRequest,FTempArray<FIoFileBlockRequest * > & OutRequests)
```

AST · строки 726–740

```
728 Цикл — for (FIoFileBlockLink* Link = &ReadRequest.ScatterGather.FileBlockLink; Link != nullptr; Link = Link->NextLink)
730   Вызывает check(Link->FileBlockCount > 0)
731   Цикл — for (uint32 Idx = 0; Idx < Link->FileBlockCount; ++Idx)
733     Объявляет — const FIoBlockKey FileBlockKey = FIoBlockKey(ReadRequest.ScatterGather.FileId, Link->FileBlockIds[Idx]);
734     Если (FIoFileBlockRequest* FileBlockRequest = FileBlockLookup.FindRef(FileBlockKey))
736       Вызывает OutRequests.Add(FileBlockRequest)
```

<a id="sym-1186936"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 742 · function

```
void UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoFileBlockRequest & FileBlockRequest)
```

Передаёт управление AddToLink с аргументами &ReadRequest.ScatterGather.FileBlockLink, FileBlockRequest.BlockKey. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает AddToLink(&ReadRequest.ScatterGather.FileBlockLink, FileBlockRequest.BlockKey)
```

<a id="sym-1186937"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 747 · function

```
void UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoBlockKey FileBlockKey)
```

Передаёт управление AddToLink с аргументами &ReadRequest.ScatterGather.FileBlockLink, FileBlockKey. Сам вызов записан как отдельная инструкция.

AST · строки 747–750

```
749 Вызывает AddToLink(&ReadRequest.ScatterGather.FileBlockLink, FileBlockKey)
```

<a id="sym-1186938"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetOrCreateEncodedBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 752 · function

```
FIoEncodedBlockRequest & UE::FPlatformIoDispatcherRequestMgr::GetOrCreateEncodedBlockRequest(FIoBlockKey BlockKey,bool & bCreated)
```

Границы Ctags · строки 752–767

```
754 Вызывает check(BlockKey.IsValid())
755 Если (FIoEncodedBlockRequest* Existing = EncodedBlockLookup.FindRef(BlockKey))
757   Записывает в bCreated значение false
758   Возвращает *Existing
761 Объявляет — FIoEncodedBlockRequest* Request = EncodedBlockAllocator.Construct();
762 Записывает в Request->BlockKey значение BlockKey
763 Записывает в bCreated значение true
765 Вызывает EncodedBlockLookup.Add(BlockKey, Request)
766 Возвращает *Request
```

<a id="sym-1186939"></a>

## UE::FPlatformIoDispatcherRequestMgr::Remove

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 769 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Remove(FIoEncodedBlockRequest & Request)
```

AST · строки 769–780

```
772 Если (Request.ErrorCode != EIoErrorCode::Cancelled)
774   Вызывает EncodedBlockLookup.Remove(Request.BlockKey)
775   Если (EncodedBlockLookup.IsEmpty())
777     Вызывает EncodedBlockLookup.Empty(128)
```

<a id="sym-1186940"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 782 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoFileBlockRequest & Request)
```

AST · строки 782–794

```
785 Если (Request.ErrorCode != EIoErrorCode::Cancelled)
787   Вызывает FileBlockLookup.Remove(Request.BlockKey)
788   Если (FileBlockLookup.IsEmpty())
790     Вызывает FileBlockLookup.Empty(128)
793 Вызывает FileBlockAllocator.Destroy(&Request)
```

<a id="sym-1186941"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 796 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoEncodedBlockRequest & Request)
```

AST · строки 796–803

```
798 Если (Request.FileBlockCount > 1 && Request.EncodedData != nullptr)
800   Вызывает FMemory::Free(Request.EncodedData)
802 Вызывает EncodedBlockAllocator.Destroy(&Request)
```

<a id="sym-1186942"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 805 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoFileBlockLink * Link)
```

AST · строки 805–813

```
807 Цикл с условием — while (Link != nullptr)
809   Объявляет — FIoFileBlockLink* ToDestroy = Link;
810   Записывает в Link значение Link->NextLink
811   Вызывает FileBlockLinkAllocator.Destroy(ToDestroy)
```

<a id="sym-1186943"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddToLink

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 815 · function

```
void UE::FPlatformIoDispatcherRequestMgr::AddToLink(FIoFileBlockLink * Link,FIoBlockKey FileBlockKey)
```

AST · строки 815–843

```
817 Вызывает check(FileBlockKey.IsValid())
818 Вызывает check(Link != nullptr)
820 Цикл — for(;;)
822   Цикл — for(uint32 Idx = 0; Idx < Link->FileBlockCount; ++Idx)
824     Если (Link->FileBlockIds[Idx] == FileBlockKey.GetBlockId())
826       Завершает вызов без значения
830   Если (Link->FileBlockCount < FIoFileBlockLink::MaxFileCount)
832     Вызывает check(Link->NextLink == nullptr)
833     Записывает в Link->FileBlockIds[Link->FileBlockCount++] значение FileBlockKey.GetBlockId()
834     Завершает вызов без значения
837   Если (Link->NextLink == nullptr)
839     Записывает в Link->NextLink значение FileBlockLinkAllocator.Construct()
841   Записывает в Link значение Link->NextLink
```

<a id="sym-1186944"></a>

## UE::FIoServiceThread::FIoServiceThread

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 852 · function

```
UE::FIoServiceThread::FIoServiceThread(FPlatformIoDispatcherBase * InDispatcher,FThreadEntry InThreadEntry,const TCHAR * InName,EThreadPriority InPriority)
```

AST · строки 852–856

```
853 Инициализирует — : Dispatcher(InDispatcher) , ThreadEntry(InThreadEntry) , Thread(FRunnableThread::Create(this, InName, 0, InPriority))
856 Пустое тело функции.
```

<a id="sym-1186945"></a>

## UE::FIoServiceThread::Stop

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 858 · function

```
void UE::FIoServiceThread::Stop()
```

AST · строки 858–858

```
858 Вызывает bStopRequested.store(true, std::memory_order_seq_cst)
858 Вызывает WakeUpEvent->Trigger()
```

<a id="sym-1186946"></a>

## UE::FIoServiceThread::WakeUp

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 859 · function

```
void UE::FIoServiceThread::WakeUp() const
```

Передаёт управление WakeUpEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 859–859

```
859 Вызывает WakeUpEvent->Trigger()
```

<a id="sym-1186947"></a>

## UE::FIoServiceThread::Join

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 860 · function

```
void UE::FIoServiceThread::Join() const
```

Передаёт управление Thread->WaitForCompletion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 860–860

```
860 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1186948"></a>

## UE::FIoServiceThread::Run

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 863 · prototype

```
uint32 UE::FIoServiceThread::Run()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186949)

<a id="sym-1186949"></a>

## UE::FIoServiceThread::Run

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 873 · function

```
uint32 UE::FIoServiceThread::Run()
```

AST с фрагментами · строки 873–888

```
875 Цикл — for (;;)
877   Цикл с условием — while((Dispatcher->*ThreadEntry)())
880   Если (bStopRequested.load(std::memory_order_relaxed))
882     Выходит из ближайшего цикла или switch — break;
884   Вызывает WakeUpEvent->Wait()
887 Возвращает 0
```

<a id="sym-1186950"></a>

## UE::FPlatformIoDispatcherBase::FPlatformIoDispatcherBase

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 891 · function

```
UE::FPlatformIoDispatcherBase::FPlatformIoDispatcherBase(FPlatformIoDispatcherCreateParams && Params)
```

AST · строки 891–897

```
892 Инициализирует — : FileBlockMemoryPool(Stats) , IoQueue(Stats) , FileBlockCache(Stats)
896 Записывает в bMultithreaded значение Params.bMultithreaded
```

<a id="sym-1186951"></a>

## UE::FPlatformIoDispatcherBase::~FPlatformIoDispatcherBase

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 899 · function

```
UE::FPlatformIoDispatcherBase::~FPlatformIoDispatcherBase()
```

AST · строки 899–908

```
901 Вызывает check(bStopRequested)
902 Вызывает check(Thread.IsValid() == false)
903 Если (SupportThread.IsValid())
905   Вызывает SupportThread->Stop()
906   Вызывает SupportThread->Join()
```

<a id="sym-1186952"></a>

## UE::FPlatformIoDispatcherBase::Init

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 910 · function

```
bool UE::FPlatformIoDispatcherBase::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 910–913

```
912 Возвращает true
```

<a id="sym-1186953"></a>

## UE::FPlatformIoDispatcherBase::Run

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 915 · function

```
uint32 UE::FPlatformIoDispatcherBase::Run()
```

Возвращает результат OnIoThreadEntry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает OnIoThreadEntry()
```

<a id="sym-1186954"></a>

## UE::FPlatformIoDispatcherBase::Stop

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 920 · function

```
void UE::FPlatformIoDispatcherBase::Stop()
```

AST · строки 920–927

```
922 Записывает в bStopRequested значение true
923 Если (SupportThread.IsValid())
925   Вызывает SupportThread->Stop()
```

<a id="sym-1186955"></a>

## UE::FPlatformIoDispatcherBase::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 929 · function

```
FIoStatus UE::FPlatformIoDispatcherBase::Initialize()
```

AST · строки 929–939

```
931 Объявляет — FIoStatus Status = OnInitialize();
932 Если (Status.IsOk() && bMultithreaded)
934   Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("IoService #1"), 0, TPri_AboveNormal))
935   Записывает в SupportThread значение MakeUnique<FIoServiceThread>(this, &FPlatformIoDispatcherBase::ProcessBlocks, TEXT("IoService #2"), TPri_BelowNormal)
938 Возвращает Status
```

<a id="sym-1186956"></a>

## UE::FPlatformIoDispatcherBase::ScatterGather

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 941 · function

```
FIoFileReadRequest UE::FPlatformIoDispatcherBase::ScatterGather(FIoScatterGatherRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

AST · строки 941–1062

```
943 Объявляет — FIoFileReadRequest RequestHandle;
944 Объявляет — FIoFileBlockRequestList CreatedFileBlockRequests;
945 Объявляет — bool bReprioritizeReadQueue = false;
947 Объявляет — TUniqueLock Lock(RequestMgr);
949 Объявляет — const FIoPlatformFileInfo FileInfo = GetPlatformFileInfo(Params.FileHandle);
950 Вызывает check(FileInfo.FileId > 0)
952 Объявляет — FIoPlatformReadRequest& ReadRequest = RequestMgr.CreateScatterGatherRequest( MoveTemp(OnCompleted), Params.Destination, Params.DestinationSize, Params.UserData, FileInfo.FileId);
960 Операция — ++ReadRequest.RefCount
961 Записывает в RequestHandle значение FIoFileReadRequest(UPTRINT(&ReadRequest))
963 Перебор — for (FIoScatterGatherRequestParams::FScatterParams& ScatterParams : Params.Params)
965   Объявляет — const FIoBlockKey EncodedBlockKey = FIoBlockKey(FileInfo.FileId, ScatterParams.BlockIndex);
966   Объявляет — bool bEncodedBlockRequestCreated = false;
967   Объявляет — FIoEncodedBlockRequest& BlockRequest = RequestMgr.GetOrCreateEncodedBlockRequest(EncodedBlockKey, bEncodedBlockRequestCreated);
970   Вызывает BlockRequest.ScatterTargets.Add(FIoEncodedBlockRequest::FScatterTarget { .Request = &ReadRequest, .OffsetInDst = ScatterParams.DestinationOffset, .OffsetInBlock = IntCastChecked<uint32>(ScatterParams.ScatterOffset), .SizeInBlock = IntCastChecked<uint32>(ScatterParams.ScatterSize) })
977   Вызывает ReadRequest.ScatterGather.RemainingBlocks.fetch_add(1, std::memory_order_relaxed)
980   Объявляет — const uint64 EncodedBlockFileSize = Align(ScatterParams.BlockCompressedSize, FAES::AESBlockSize);
981   Объявляет — const uint64 FirstFileBlockIndex = ScatterParams.BlockFileOffset / FileBlockSize;
982   Объявляет — const uint64 LastFileBlockIndex = (ScatterParams.BlockFileOffset + EncodedBlockFileSize - 1) / FileBlockSize;
983   Вызывает check(FirstFileBlockIndex < MAX_uint32)
984   Вызывает check(LastFileBlockIndex < MAX_uint32)
986   Если (bEncodedBlockRequestCreated == false)
988     Цикл — for (uint64 FileBlockIndex = FirstFileBlockIndex; FileBlockIndex <= LastFileBlockIndex; ++FileBlockIndex)
990       Объявляет — const FIoBlockKey FileBlockKey = FIoBlockKey(FileInfo.FileId, IntCastChecked<uint32>(FileBlockIndex));
991       Объявляет — FIoFileBlockRequest* FileBlockRequest = RequestMgr.GetFileBlockRequest(FileBlockKey);
993       Если (FileBlockRequest != nullptr && Params.Priority > FileBlockRequest->Priority)
995         Записывает в FileBlockRequest->Priority значение Params.Priority
996         Записывает в bReprioritizeReadQueue значение true
998       Вызывает RequestMgr.AddFileBlockRequest(ReadRequest, FileBlockKey)
1001     Переходит к следующей итерации — continue;
1004   Записывает в BlockRequest.FileOffset значение ScatterParams.BlockFileOffset
1005   Записывает в BlockRequest.EncryptionKey значение ScatterParams.EncryptionKey
1006   Записывает в BlockRequest.BlockHash значение ScatterParams.BlockHash
1007   Записывает в BlockRequest.BlockCompressedSize значение ScatterParams.BlockCompressedSize
1008   Записывает в BlockRequest.BlockUncompressedSize значение ScatterParams.BlockUncompresedSize
1009   Записывает в BlockRequest.CompressionMethod значение ScatterParams.CompressionMethod
1011   Цикл — for (uint64 FileBlockIndex = FirstFileBlockIndex; FileBlockIndex <= LastFileBlockIndex; ++FileBlockIndex)
1013     Вызывает check(FileInfo.FileSize > 0)
1015     Объявляет — bool bFileBlockRequestCreated = false;
1016     Объявляет — const FIoBlockKey FileBlockKey = FIoBlockKey(FileInfo.FileId, IntCastChecked<uint32>(FileBlockIndex));
1017     Объявляет — FIoFileBlockRequest& FileBlockRequest = RequestMgr.GetOrCreateFileBlockRequest(ReadRequest, FileBlockKey, bFileBlockRequestCreated);
1019     Вызывает FileBlockRequest.EncodedBlockRequests.Add(&BlockRequest)
1021     Если (bFileBlockRequestCreated)
1023       Объявляет — const uint64 FileBlockOffset = FileBlockIndex * FileBlockSize;
1024       Объявляет — const uint64 LocalFileBlockSize = FMath::Min(FileBlockOffset + FileBlockSize, uint64(FileInfo.FileSize)) - FileBlockOffset;
1026       Записывает в FileBlockRequest.FileHandle значение Params.FileHandle
1027       Записывает в FileBlockRequest.FileOffset значение FileBlockOffset
1028       Записывает в FileBlockRequest.FileSize значение FileInfo.FileSize
1029       Записывает в FileBlockRequest.Size значение LocalFileBlockSize
1030       Записывает в FileBlockRequest.Priority значение Params.Priority
1032       Вызывает CreatedFileBlockRequests.AddTail(&FileBlockRequest)
1034     Иначе
1034       Если (Params.Priority > FileBlockRequest.Priority)
1036         Записывает в FileBlockRequest.Priority значение Params.Priority
1037         Записывает в bReprioritizeReadQueue значение true
1040     Обновляет FileBlockRequest.BytesUsed операцией += с uint32(FMath::Min(BlockRequest.FileOffset + Align(BlockRequest.BlockCompressedSize, FAES::AESBlockSize), FileBlockRequest.FileOffset + FileBlockRequest.FileSize) - FMath::Max(BlockRequest.FileOffset, FileBlockRequest.FileOffset))
1044     Вызывает check(BlockRequest.RemainingFileBlocks < MAX_uint8)
1045     Вызывает check(BlockRequest.FileBlockCount < MAX_uint8)
1046     Операция — BlockRequest.RemainingFileBlocks++
1047     Операция — BlockRequest.FileBlockCount++
1052 Объявляет — TUniqueLock QueueLock(IoQueue);
1053 Если (bReprioritizeReadQueue)
1055   Вызывает IoQueue.Reprioritize()
1057 Вызывает IoQueue.Enqueue(MoveTemp(CreatedFileBlockRequests))
1059 Вызывает OnWakeUp()
1061 Возвращает RequestHandle
```

<a id="sym-1186957"></a>

## UE::FPlatformIoDispatcherBase::ReadDirect

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1064 · function

```
FIoFileReadRequest UE::FPlatformIoDispatcherBase::ReadDirect(FIoDirectReadRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

Возвращает результат FIoFileReadRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает FIoFileReadRequest()
```

<a id="sym-1186958"></a>

## UE::FPlatformIoDispatcherBase::CancelRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1069 · function

```
void UE::FPlatformIoDispatcherBase::CancelRequest(FIoFileReadRequest Request)
```

AST · строки 1069–1113

```
1071 Если (Request.IsValid() == false)
1073   Вызывает UE_LOGF(LogPlatformIoDispatcher, Warning, "Trying to cancel an invalid file read request")
1074   Завершает вызов без значения
1077 Объявляет — FIoPlatformReadRequest& ReadRequest = *reinterpret_cast<FIoPlatformReadRequest*>(Request.Value());
1078 Если (ReadRequest.ScatterGather.RemainingBlocks.load(std::memory_order_relaxed) == 0)
1080   Завершает вызов без значения
1083 Объявляет — EIoErrorCode Expected = EIoErrorCode::Ok;
1084 Если (ReadRequest.ErrorCode.compare_exchange_weak(Expected, EIoErrorCode::Cancelled) == false)
1086   Завершает вызов без значения
1089 Объявляет — FIoFileReadRequestCompleted OnCompleted;
1091 Объявляет — TUniqueLock MgrLock(RequestMgr);
1092 Объявляет — TUniqueLock QueueLock(IoQueue);
1094 Объявляет — bool bAnyBlockCancelled = false;
1095 Если (RequestMgr.TryCancelReadRequest(ReadRequest, bAnyBlockCancelled))
1097   Записывает в OnCompleted значение MoveTemp(ReadRequest.OnCompleted)
1099 Если (bAnyBlockCancelled)
1101   Вызывает IoQueue.ReprioritizeCancelled()
1105 Если (OnCompleted)
1107   Вызывает OnCompleted(FIoFileReadResult { .UserData = ReadRequest.UserData, .ErrorCode = EIoErrorCode::Cancelled })
```

<a id="sym-1186959"></a>

## UE::FPlatformIoDispatcherBase::CancelAllRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1115 · function

```
void UE::FPlatformIoDispatcherBase::CancelAllRequests(FIoFileHandle FileHandle)
```

AST · строки 1115–1131

```
1117 Если (FileHandle.IsValid() == false)
1119   Вызывает UE_LOGF(LogPlatformIoDispatcher, Warning, "Trying to cancel I/O requests for an invalid file")
1120   Завершает вызов без значения
1124 Объявляет — TUniqueLock MgrLock(RequestMgr);
1125 Объявляет — TUniqueLock QueueLock(IoQueue);
1126 Если (RequestMgr.TryCancelAllReadRequests(FileHandle))
1128   Вызывает IoQueue.ReprioritizeCancelled()
```

<a id="sym-1186960"></a>

## UE::FPlatformIoDispatcherBase::UpdatePriority

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1133 · function

```
void UE::FPlatformIoDispatcherBase::UpdatePriority(FIoFileReadRequest Request,int32 NewPriority)
```

AST · строки 1133–1163

```
1135 Если (Request.IsValid() == false)
1137   Вызывает UE_LOGF(LogPlatformIoDispatcher, Warning, "Trying to update priority for an invalid file read request")
1138   Завершает вызов без значения
1141 Объявляет — FIoPlatformReadRequest& ReadRequest = *reinterpret_cast<FIoPlatformReadRequest*>(Request.Value());
1142 Объявляет — bool bReprioritize = false;
1144 Объявляет — TUniqueLock MgrLock(RequestMgr);
1145 Объявляет — TUniqueLock QueueLock(IoQueue);
1147 Объявляет — FTempArray<FIoFileBlockRequest*> FileBlockRequests;
1148 Вызывает RequestMgr.GetFileBlockRequests(ReadRequest, FileBlockRequests)
1150 Перебор — for (FIoFileBlockRequest* FileBlockRequest : FileBlockRequests)
1152   Если (NewPriority > FileBlockRequest->Priority)
1154     Записывает в FileBlockRequest->Priority значение NewPriority
1155     Записывает в bReprioritize значение true
1158 Если (bReprioritize)
1160   Вызывает IoQueue.Reprioritize()
```

<a id="sym-1186961"></a>

## UE::FPlatformIoDispatcherBase::DeleteRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1165 · function

```
void UE::FPlatformIoDispatcherBase::DeleteRequest(FIoFileReadRequest Request)
```

AST · строки 1165–1173

```
1167 Если (Request.IsValid())
1169   Объявляет — FIoPlatformReadRequest* ReadRequest = reinterpret_cast<FIoPlatformReadRequest*>(Request.Value());
1170   Объявляет — TUniqueLock Lock(RequestMgr);
1171   Вызывает RequestMgr.Destroy(*ReadRequest)
```

<a id="sym-1186962"></a>

## UE::FPlatformIoDispatcherBase::OnInitialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1175 · function

```
FIoStatus UE::FPlatformIoDispatcherBase::OnInitialize()
```

AST · строки 1175–1178

```
1177 Возвращает FIoStatus::Ok
```

<a id="sym-1186963"></a>

## UE::FPlatformIoDispatcherBase::GetNextFileId

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1180 · function

```
uint32 UE::FPlatformIoDispatcherBase::GetNextFileId()
```

AST · строки 1180–1188

```
1182 Объявляет — const uint32 FileId = NextFileId.fetch_add(1);
1183 Если (FileId > 0)
1185   Возвращает FileId
1187 Возвращает NextFileId.fetch_add(1)
```

<a id="sym-1186964"></a>

## UE::FPlatformIoDispatcherBase::EnqueueCompletedFileBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1190 · function

```
void UE::FPlatformIoDispatcherBase::EnqueueCompletedFileBlock(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 1190–1206

```
1192 Если (bMultithreaded)
1195   Объявляет — TUniqueLock Lock(FileBlockMutex);
1196   Вызывает FileBlocksToComplete.AddTail(&FileBlockRequest)
1198   Вызывает SupportThread->WakeUp()
1200 Иначе
1202   Вызывает FileBlocksToComplete.AddTail(&FileBlockRequest)
1203   Цикл с условием — while (ProcessBlocks())
```

<a id="sym-1186965"></a>

## UE::FPlatformIoDispatcherBase::CompleteFileBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1208 · function

```
void UE::FPlatformIoDispatcherBase::CompleteFileBlock(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 1208–1324

```
1210 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompleteeFileBlock)
1211 Вызывает check(IsIoErrorAnyOf(FileBlockRequest.ErrorCode, EIoErrorCode::Ok, EIoErrorCode::Cancelled, EIoErrorCode::ReadError))
1213 Объявляет — const EIoErrorCode FileBlockErrorCode = FileBlockRequest.ErrorCode;
1214 Объявляет — const uint64 FileBlockOffset = FileBlockRequest.FileOffset;
1215 Объявляет — FIoBufferHandle FileBlockBufferHandle = FileBlockRequest.BufferHandle;
1216 Объявляет — FMutableMemoryView FileBlockBufferView(FileBlockRequest.Buffer, FileBlockRequest.Size);
1217 Объявляет — FIoFileBlockRequest::FEncodedBlocksArray EncodedBlockRequests;
1219 Вызывает Stats.OnFileBlockCompleted(FileBlockRequest)
1221 Объявляет — TUniqueLock Lock(RequestMgr);
1222 Записывает в EncodedBlockRequests значение MoveTemp(FileBlockRequest.EncodedBlockRequests)
1223 Вызывает RequestMgr.Destroy(FileBlockRequest)
1226 Объявляет — FIoEncodedBlockRequestList CancelledOrFailedBlocks;
1227 Перебор — for (FIoEncodedBlockRequest* EncodedBlockRequest : EncodedBlockRequests)
1229   Вызывает check(IsIoErrorAnyOf(EncodedBlockRequest->ErrorCode, EIoErrorCode::Unknown, EIoErrorCode::Cancelled, EIoErrorCode::ReadError))
1230   Вызывает check(EncodedBlockRequest->RemainingFileBlocks > 0)
1232   Если (FileBlockErrorCode != EIoErrorCode::Ok && EncodedBlockRequest->ErrorCode == EIoErrorCode::Unknown)
1234     Записывает в EncodedBlockRequest->ErrorCode значение FileBlockErrorCode
1237   Если (EncodedBlockRequest->ErrorCode == EIoErrorCode::Unknown)
1239     Объявляет — const uint64 EncodedBlockFileSize = Align(EncodedBlockRequest->BlockCompressedSize, FAES::AESBlockSize);
1240     Объявляет — const int64 OffsetInFileBlock = EncodedBlockRequest->FileOffset - FileBlockOffset;
1243     Если (EncodedBlockRequest->FileBlockCount > 1)
1246       Если (EncodedBlockRequest->EncodedData == nullptr)
1248         Записывает в EncodedBlockRequest->EncodedData значение FMemory::Malloc(EncodedBlockFileSize)
1251       Объявляет — FMemoryView FileBlock = FileBlockBufferView;
1252       Объявляет — FMutableMemoryView EncodedBlock(EncodedBlockRequest->EncodedData, EncodedBlockFileSize);
1254       Если (OffsetInFileBlock < 0)
1257         Вызывает EncodedBlock.RightChopInline(FMath::Abs(OffsetInFileBlock))
1258         Вызывает FileBlock.LeftInline(EncodedBlock.GetSize())
1260       Иначе
1263         Вызывает FileBlock.MidInline(OffsetInFileBlock, EncodedBlock.GetSize())
1265       Вызывает EncodedBlock.CopyFrom(FileBlock)
1267     Иначе
1270       Вызывает check(OffsetInFileBlock >= 0)
1271       Записывает в EncodedBlockRequest->FileBufferHandle значение FileBlockBufferHandle
1272       Записывает в EncodedBlockRequest->EncodedData значение FileBlockBufferView.Mid(OffsetInFileBlock, EncodedBlockFileSize).GetData()
1273       Вызывает FileBlockMemoryPool.AddRef(EncodedBlockRequest->FileBufferHandle)
1277   Если (--EncodedBlockRequest->RemainingFileBlocks == 0)
1279     Объявляет — TUniqueLock Lock(RequestMgr);
1280     Вызывает RequestMgr.Remove(*EncodedBlockRequest)
1281     Если (EncodedBlockRequest->ErrorCode == EIoErrorCode::Unknown)
1283       Вызывает BlocksToDecode.AddTail(EncodedBlockRequest)
1284       Вызывает Stats.OnDecodeRequestEnqueued(*EncodedBlockRequest)
1286     Иначе
1288       Вызывает check(IsIoErrorAnyOf(EncodedBlockRequest->ErrorCode, EIoErrorCode::Cancelled, EIoErrorCode::ReadError))
1289       Вызывает CancelledOrFailedBlocks.AddTail(EncodedBlockRequest)
1294 Если (FileBlockMemoryPool.Free(FileBlockBufferHandle))
1296   Вызывает OnWakeUp()
1299 Если (CancelledOrFailedBlocks.IsEmpty() == false)
1301   Объявляет — FIoPlatformReadRequestList CompletedReadRequests;
1302   Перебор — for (FIoEncodedBlockRequest& ToComplete : CancelledOrFailedBlocks)
1304     Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : ToComplete.ScatterTargets)
1306       Записывает в ScatterTarget.Request->ErrorCode значение ToComplete.ErrorCode
1308     Вызывает CompleteDecodedBlock(ToComplete, CompletedReadRequests)
1312   Объявляет — TUniqueLock Lock(RequestMgr);
1313   Цикл с условием — while (FIoPlatformReadRequest* ReadRequest = CompletedReadRequests.PopHead())
1315     Вызывает RequestMgr.Destroy(*ReadRequest)
1318   Цикл с условием — while (FIoEncodedBlockRequest* ToComplete = CancelledOrFailedBlocks.PopHead())
1320     Вызывает RequestMgr.Destroy(*ToComplete)
```

<a id="sym-1186966"></a>

## UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1326 · function

```
void UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode(FIoEncodedBlockRequest & EncodedBlockRequest)
```

AST · строки 1326–1350

```
1329 Вызывает check(EncodedBlockRequest.ErrorCode == EIoErrorCode::Unknown)
1330 Вызывает check(EncodedBlockRequest.EncodedData != nullptr)
1331 Вызывает check(EncodedBlockRequest.DecodedData != nullptr && EncodedBlockRequest.BufferHandle.IsValid())
1333 Объявляет — auto OnBlockDecoded = [this, &EncodedBlockRequest](FIoChunkBlockDecodeResult&& DecodeResult, FIoChunkBlockDecodeRequest& Next) { ProcessDecodedBlock(EncodedBlockRequest, MoveTemp(DecodeResult), Next); };
1337 Вызывает FIoChunkBlockDecoder::Get().Enqueue( FIoChunkBlockDecodeRequest { .Params = FIoChunkBlockDecodingParams { .EncryptionKey = EncodedBlockRequest.EncryptionKey, .BlockHash = EncodedBlockRequest.BlockHash, .CompressionFormat = EncodedBlockRequest.CompressionMethod, }, .EncodedBlock = FMutableMemoryView(EncodedBlockRequest.EncodedData, EncodedBlockRequest.BlockCompressedSize), .DecodedBlock = FMutableMemoryView(EncodedBlockRequest.DecodedData, EncodedBlockRequest.BlockUncompressedSize), .OnDecoded = MoveTemp(OnBlockDecoded) })
```

<a id="sym-1186967"></a>

## UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode::__anon1221e4530302

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1334 · function

```
UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode::__anon1221e4530302(FIoChunkBlockDecodeResult&& DecodeResult, FIoChunkBlockDecodeRequest& Next)
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — [this, &EncodedBlockRequest]
1335 Вызывает ProcessDecodedBlock(EncodedBlockRequest, MoveTemp(DecodeResult), Next)
```

<a id="sym-1186968"></a>

## UE::FPlatformIoDispatcherBase::ProcessDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1352 · function

```
void UE::FPlatformIoDispatcherBase::ProcessDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest,FIoChunkBlockDecodeResult && Result,FIoChunkBlockDecodeRequest & NextDecodeRequest)
```

AST · строки 1352–1378

```
1354 Вызывает check(Result.ErrorCode == EIoErrorCode::Ok || Result.ErrorCode == EIoErrorCode::SignatureError || Result.ErrorCode == EIoErrorCode::CompressionError)
1355 Записывает в EncodedBlockRequest.DecodedData значение Result.DecodedBlock.GetData()
1356 Записывает в EncodedBlockRequest.ErrorCode значение Result.ErrorCode
1357 Вызывает check(EncodedBlockRequest.ErrorCode != EIoErrorCode::Unknown)
1359 Вызывает ScatterDecodedBlock(EncodedBlockRequest)
1362 Если (FileBlockMemoryPool.Free(EncodedBlockRequest.FileBufferHandle))
1364   Вызывает OnWakeUp()
1368 Объявляет — TUniqueLock Lock(EncodedBlockMutex);
1369 Вызывает BlocksToComplete.AddTail(&EncodedBlockRequest)
1370 Вызывает Stats.OnDecodeRequestCompleted(EncodedBlockRequest)
1374 Если (SupportThread.IsValid())
1376   Вызывает SupportThread->WakeUp()
```

<a id="sym-1186969"></a>

## UE::FPlatformIoDispatcherBase::ScatterDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1380 · function

```
void UE::FPlatformIoDispatcherBase::ScatterDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest)
```

AST · строки 1380–1402

```
1382 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherScatter)
1383 Вызывает check(EncodedBlockRequest.ErrorCode != EIoErrorCode::Unknown)
1385 Объявляет — FMemoryView DecodedBlock(EncodedBlockRequest.DecodedData, EncodedBlockRequest.BlockUncompressedSize);
1386 Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : EncodedBlockRequest.ScatterTargets)
1388   Объявляет — FIoPlatformReadRequest& Request = *ScatterTarget.Request;
1389   Вызывает check(Request.IsScatterGather())
1390   Вызывает check(Request.ScatterGather.RemainingBlocks > 0)
1392   Объявляет — const bool bScatterBlock = ScatterTarget.SizeInBlock > 0 && EncodedBlockRequest.ErrorCode == EIoErrorCode::Ok;
1393   Если (bScatterBlock)
1395     Вызывает check(ScatterTarget.Request->Dst.GetSize() > 0)
1396     Объявляет — FMutableMemoryView Dst = Request.Dst.GetMutableView().RightChop(ScatterTarget.OffsetInDst);
1397     Объявляет — FMemoryView Src = DecodedBlock.Mid(ScatterTarget.OffsetInBlock, ScatterTarget.SizeInBlock);
1398     Вызывает Dst.CopyFrom(Src)
1399     Вызывает Stats.OnBytesScattered(ScatterTarget.SizeInBlock)
```

<a id="sym-1186970"></a>

## UE::FPlatformIoDispatcherBase::CompleteDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1404 · function

```
void UE::FPlatformIoDispatcherBase::CompleteDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest,FIoPlatformReadRequestList & OutCompletedReadRequests)
```

AST · строки 1404–1439

```
1406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompleteDecodedBlock)
1407 Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : EncodedBlockRequest.ScatterTargets)
1409   Объявляет — FIoPlatformReadRequest& Request = *ScatterTarget.Request;
1410   Вызывает check(Request.IsScatterGather())
1411   Вызывает check(Request.ScatterGather.RemainingBlocks > 0)
1413   Если (EncodedBlockRequest.ErrorCode != EIoErrorCode::Ok)
1415     Вызывает Request.ErrorCode.store(EncodedBlockRequest.ErrorCode, std::memory_order_relaxed)
1416     Записывает в Request.FailedBlockId значение EncodedBlockRequest.BlockKey.GetBlockId()
1418   Иначе
1420     Объявляет — EIoErrorCode Expected = EIoErrorCode::Ok;
1421     Вызывает Request.ErrorCode.compare_exchange_weak(Expected, EncodedBlockRequest.ErrorCode)
1424   Если (1 == Request.ScatterGather.RemainingBlocks.fetch_sub(1, std::memory_order_relaxed))
1426     Объявляет — FIoFileReadRequestCompleted OnCompleted = MoveTemp(Request.OnCompleted);
1427     Если (OnCompleted)
1429       Вызывает OnCompleted(FIoFileReadResult { .UserData = Request.UserData, .FailedBlockId = Request.FailedBlockId, .ErrorCode = Request.ErrorCode.load(std::memory_order_relaxed), })
1436     Вызывает OutCompletedReadRequests.AddTail(&Request)
```

<a id="sym-1186971"></a>

## UE::FPlatformIoDispatcherBase::ProcessCompletedFileBlocks

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1441 · function

```
bool UE::FPlatformIoDispatcherBase::ProcessCompletedFileBlocks()
```

AST · строки 1441–1461

```
1443 Объявляет — FIoFileBlockRequestList ToComplete;
1445 Объявляет — UE::TUniqueLock Lock(FileBlockMutex);
1446 Записывает в ToComplete значение MoveTemp(FileBlocksToComplete)
1447 Записывает в FileBlocksToComplete значение FIoFileBlockRequestList()
1450 Если (ToComplete.IsEmpty())
1452   Возвращает false
1455 Цикл с условием — while (FIoFileBlockRequest* FileBlock = ToComplete.PopHead())
1457   Вызывает CompleteFileBlock(*FileBlock)
1460 Возвращает true
```

<a id="sym-1186972"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocksToDecode

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1463 · function

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocksToDecode()
```

AST · строки 1463–1562

```
1465 Объявляет — bool bDidSomething = false;
1466 Объявляет — FIoPlatformReadRequestList ReadRequestsToDestroy;
1467 Объявляет — FIoEncodedBlockRequestList EncodedBlockRequestsToDestroy;
1469 Цикл с условием — while (FIoEncodedBlockRequest* NextEncodedBlockRequest = BlocksToDecode.PeekHead())
1471   Вызывает check(NextEncodedBlockRequest->ErrorCode == EIoErrorCode::Unknown)
1472   Вызывает check(NextEncodedBlockRequest->BufferHandle.IsValid() == false)
1475   Записывает в NextEncodedBlockRequest->DecodedData значение ChunkBlockMemoryPool.Alloc(NextEncodedBlockRequest->BlockUncompressedSize, NextEncodedBlockRequest->BufferHandle)
1476   Если (NextEncodedBlockRequest->BufferHandle.IsValid() == false)
1478     Выходит из ближайшего цикла или switch — break;
1481   Объявляет — FIoEncodedBlockRequest* EncodedBlockRequest = BlocksToDecode.PopHead();
1482   Записывает в bDidSomething значение true
1486   Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
1488   Перебор — for (FIoEncodedBlockRequest::FScatterTarget& ScatterTarget : EncodedBlockRequest->ScatterTargets)
1490     Объявляет — FIoPlatformReadRequest& Request = *ScatterTarget.Request;
1492     Если (ScatterTarget.SizeInBlock > 0)
1494       Вызывает check(Request.IsScatterGather())
1495       Если (Request.Dst.GetSize() == 0)
1497         Объявляет — UE::FInheritedContextScope InheritedContextScope = Request.RestoreInheritedContext();
1498         Записывает в Request.Dst значение FIoBuffer(ScatterTarget.Request->DstSize)
1504   Объявляет — const bool bDecodeAndScatterAsync = bMultithreaded && (!EncodedBlockRequest->CompressionMethod.IsNone() || !EncodedBlockRequest->EncryptionKey.IsEmpty() || !EncodedBlockRequest->BlockHash.IsEmpty());
1509   Если (bDecodeAndScatterAsync)
1511     Вызывает EnqueueBlockToDecode(*EncodedBlockRequest)
1513   Иначе
1516     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherDecodeBlock)
1517     Объявляет — const FIoChunkBlockDecodeResult Result = FIoChunkEncoding::DecodeBlock( FIoChunkBlockDecodingParams { .EncryptionKey = EncodedBlockRequest->EncryptionKey, .BlockHash = EncodedBlockRequest->BlockHash, .CompressionFormat = EncodedBlockRequest->CompressionMethod, }, FMutableMemoryView(EncodedBlockRequest->EncodedData, EncodedBlockRequest->BlockCompressedSize), FMutableMemoryView(EncodedBlockRequest->DecodedData, EncodedBlockRequest->BlockUncompressedSize));
1527     Записывает в EncodedBlockRequest->DecodedData значение Result.DecodedBlock.GetData()
1528     Записывает в EncodedBlockRequest->ErrorCode значение Result.ErrorCode
1531     Вызывает ScatterDecodedBlock(*EncodedBlockRequest)
1532     Вызывает CompleteDecodedBlock(*EncodedBlockRequest, ReadRequestsToDestroy)
1533     Вызывает EncodedBlockRequestsToDestroy.AddTail(EncodedBlockRequest)
1536     Если (FileBlockMemoryPool.Free(EncodedBlockRequest->FileBufferHandle))
1538       Вызывает OnWakeUp()
1541     Вызывает ChunkBlockMemoryPool.Free(EncodedBlockRequest->BufferHandle)
1542     Записывает в EncodedBlockRequest->DecodedData значение nullptr
1543     Вызывает Stats.OnDecodeRequestCompleted(*EncodedBlockRequest)
1549 Объявляет — TUniqueLock Lock(RequestMgr);
1550 Цикл с условием — while (FIoPlatformReadRequest* ToDestroy = ReadRequestsToDestroy.PopHead())
1552   Вызывает RequestMgr.Destroy(*ToDestroy)
1555 Цикл с условием — while (FIoEncodedBlockRequest* ToDestroy = EncodedBlockRequestsToDestroy.PopHead())
1557   Вызывает RequestMgr.Destroy(*ToDestroy)
1561 Возвращает bDidSomething
```

<a id="sym-1186973"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocksToComplete

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1564 · function

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocksToComplete()
```

AST · строки 1564–1600

```
1566 Объявляет — FIoEncodedBlockRequestList ToComplete;
1568 Объявляет — TUniqueLock Lock(EncodedBlockMutex);
1569 Записывает в ToComplete значение MoveTemp(BlocksToComplete)
1570 Записывает в BlocksToComplete значение FIoEncodedBlockRequestList()
1573 Если (ToComplete.IsEmpty())
1575   Возвращает false
1578 Объявляет — FIoPlatformReadRequestList CompletedReadRequests;
1579 Перебор — for (FIoEncodedBlockRequest& EncodedBlockRequest : ToComplete)
1581   Вызывает ChunkBlockMemoryPool.Free(EncodedBlockRequest.BufferHandle)
1582   Записывает в EncodedBlockRequest.DecodedData значение nullptr
1583   Вызывает CompleteDecodedBlock(EncodedBlockRequest, CompletedReadRequests)
1587 Объявляет — TUniqueLock Lock(RequestMgr);
1588 Цикл с условием — while (FIoPlatformReadRequest* ReadRequest = CompletedReadRequests.PopHead())
1590   Вызывает RequestMgr.Destroy(*ReadRequest)
1593 Цикл с условием — while (FIoEncodedBlockRequest* EncodedBlockRequest = ToComplete.PopHead())
1595   Вызывает RequestMgr.Destroy(*EncodedBlockRequest)
1599 Возвращает true
```

<a id="sym-1186974"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocks

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.cpp, строка 1602 · function

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocks()
```

AST · строки 1602–1613

```
1604 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessIO)
1606 Объявляет — bool bDidSomething = false;
1608 Обновляет bDidSomething операцией |= с ProcessCompletedFileBlocks()
1609 Обновляет bDidSomething операцией |= с ProcessBlocksToComplete()
1610 Обновляет bDidSomething операцией |= с ProcessBlocksToDecode()
1612 Возвращает bDidSomething
```

<a id="sym-1186975"></a>

## UE::FIoBufferHandle::FIoBufferHandle

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 33 · prototype

```
UE::FIoBufferHandle::FIoBufferHandle()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186976"></a>

## UE::FIoBufferHandle::FIoBufferHandle

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 35 · function

```
UE::FIoBufferHandle::FIoBufferHandle(int32 InHandle)
```

AST · строки 35–39

```
36 Инициализирует — : Handle(InHandle)
38 Вызывает check(InHandle != INDEX_NONE)
```

<a id="sym-1186977"></a>

## UE::FIoBufferHandle::Value

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 41 · function

```
int32 UE::FIoBufferHandle::Value() const
```

AST · строки 41–41

```
41 Возвращает Handle
```

<a id="sym-1186978"></a>

## UE::FIoBufferHandle::IsValid

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 42 · function

```
bool UE::FIoBufferHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда INDEX_NONE.

AST · строки 42–42

```
42 Возвращает Handle != INDEX_NONE
```

<a id="sym-1186979"></a>

## UE::FIoBlockKey::FIoBlockKey

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 51 · function

```
UE::FIoBlockKey::FIoBlockKey()
```

AST · строки 51–53

```
52 Инициализирует — : Hash(0)
53 Пустое тело функции.
```

<a id="sym-1186980"></a>

## UE::FIoBlockKey::FIoBlockKey

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 55 · function

```
UE::FIoBlockKey::FIoBlockKey(uint32 InFileId,uint32 InBlockId)
```

AST · строки 55–58

```
56 Инициализирует — : FileId(InFileId) , BlockId(InBlockId)
58 Пустое тело функции.
```

<a id="sym-1186981"></a>

## UE::FIoBlockKey::GetHash

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 60 · function

```
uint64 UE::FIoBlockKey::GetHash() const
```

AST · строки 60–60

```
60 Возвращает Hash
```

<a id="sym-1186982"></a>

## UE::FIoBlockKey::GetBlockId

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 61 · function

```
uint32 UE::FIoBlockKey::GetBlockId() const
```

AST · строки 61–61

```
61 Возвращает BlockId
```

<a id="sym-1186983"></a>

## UE::FIoBlockKey::IsValid

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 62 · function

```
bool UE::FIoBlockKey::IsValid() const
```

Результат определяет оператор != для левого операнда Hash и правого операнда 0.

AST · строки 62–62

```
62 Возвращает Hash != 0
```

<a id="sym-1186984"></a>

## UE::operator ==

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 64 · function

```
bool UE::operator ==(const FIoBlockKey & A,const FIoBlockKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 64–67

```
66 Возвращает A.Hash == B.Hash
```

<a id="sym-1186985"></a>

## UE::GetTypeHash

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 69 · function

```
uint32 UE::GetTypeHash(const FIoBlockKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает GetTypeHash(Key.Hash)
```

<a id="sym-1186986"></a>

## UE::FIoPlatformReadRequest::FIoPlatformReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 158 · function

```
UE::FIoPlatformReadRequest::FIoPlatformReadRequest(FIoFileReadRequestCompleted && InOnCompleted,FIoBuffer & InDst,uint64 InDstSize,void * InUserData,uint32 InFileId)
```

AST · строки 158–172

```
164 Инициализирует — : OnCompleted(MoveTemp(InOnCompleted)) , ScatterGather() , Dst(InDst) , DstSize(InDstSize) , UserData(InUserData) , Type(EType::ScatterGather)
171 Записывает в ScatterGather.FileId значение InFileId
```

<a id="sym-1186987"></a>

## UE::FIoPlatformReadRequest::FIoPlatformReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 174 · function

```
UE::FIoPlatformReadRequest::FIoPlatformReadRequest(FIoFileReadRequestCompleted && InOnCompleted,FIoBuffer & InDst,uint64 InDstSize,uint64 InFileOffset,void * InUserData)
```

AST · строки 174–188

```
180 Инициализирует — : OnCompleted(MoveTemp(InOnCompleted)) , DirectRead() , Dst(InDst) , DstSize(InDstSize) , UserData(InUserData) , Type(EType::DirectRead)
187 Записывает в DirectRead.FileOffset значение InFileOffset
```

<a id="sym-1186988"></a>

## UE::FIoPlatformReadRequest::IsScatterGather

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 190 · function

```
bool UE::FIoPlatformReadRequest::IsScatterGather() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::ScatterGather.

AST · строки 190–190

```
190 Возвращает Type == EType::ScatterGather
```

<a id="sym-1186989"></a>

## UE::FIoPlatformReadRequest::IsDirectRead

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 191 · function

```
bool UE::FIoPlatformReadRequest::IsDirectRead() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::DirectRead.

AST · строки 191–191

```
191 Возвращает Type == EType::DirectRead
```

<a id="sym-1186990"></a>

## UE::FIoQueue::FPrioQueue::FPrioQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 271 · function

```
UE::FIoQueue::FPrioQueue::FPrioQueue(int32 InPriority)
```

AST · строки 271–271

```
271 Инициализирует — : Priority(InPriority)
271 Пустое тело функции.
```

<a id="sym-1186991"></a>

## UE::FIoQueue::FPrioQueue::FPrioQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 272 · prototype

```
UE::FIoQueue::FPrioQueue::FPrioQueue(const FPrioQueue &)
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1186992"></a>

## UE::FIoQueue::FPrioQueue::FPrioQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 273 · prototype

```
UE::FIoQueue::FPrioQueue::FPrioQueue(FPrioQueue &&)
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1186993"></a>

## UE::FIoQueue::FPrioQueue::operator =

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 275 · prototype

```
FPrioQueue & UE::FIoQueue::FPrioQueue::operator =(const FPrioQueue &)
```

Явное объявление · строки 275–275

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1186994"></a>

## UE::FIoQueue::FPrioQueue::operator =

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 276 · prototype

```
FPrioQueue & UE::FIoQueue::FPrioQueue::operator =(FPrioQueue &&)
```

Явное объявление · строки 276–276

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1186995"></a>

## UE::FIoQueue::ToFileOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 284 · function

```
FFileOffset UE::FIoQueue::ToFileOffset(const FIoFileBlockRequest * Request)
```

AST · строки 284–292

```
286 Возвращает FFileOffset { .FileHandle = Request->FileHandle, .FileOffset = Request->FileOffset, .Priority = Request->Priority }
```

<a id="sym-1186996"></a>

## UE::FIoQueue::QueueToPriority

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 294 · function

```
int32 UE::FIoQueue::QueueToPriority(const FPrioQueue & Queue)
```

AST · строки 294–294

```
294 Возвращает Queue.Priority
```

<a id="sym-1186997"></a>

## UE::FIoQueue::FileOffsetLess

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 296 · function

```
bool UE::FIoQueue::FileOffsetLess(const FFileOffset & LHS,const FFileOffset & RHS)
```

AST · строки 296–303

```
298 Если (LHS.FileHandle.Value() == RHS.FileHandle.Value())
300   Возвращает LHS.FileOffset < RHS.FileOffset
302 Возвращает LHS.FileHandle.Value() < RHS.FileHandle.Value()
```

<a id="sym-1186998"></a>

## UE::FIoQueue::SeqNoLess

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 305 · function

```
bool UE::FIoQueue::SeqNoLess(const FIoFileBlockRequest & LHS,const FIoFileBlockRequest & RHS)
```

AST · строки 305–312

```
307 Если (LHS.Priority == RHS.Priority)
309   Возвращает LHS.SeqNo < RHS.SeqNo
311 Возвращает LHS.Priority > RHS.Priority
```

<a id="sym-1186999"></a>

## UE::FIoQueue::FIoQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 315 · prototype

```
UE::FIoQueue::FIoQueue(FPlatformIoDispatcherStats & InStats)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186900)

<a id="sym-1187000"></a>

## UE::FIoQueue::Enqueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 316 · prototype

```
void UE::FIoQueue::Enqueue(FIoFileBlockRequestList && Requests)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186901)

