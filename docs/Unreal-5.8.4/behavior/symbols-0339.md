# Записи 338001–339000

[По модулям](README.md) · [Предыдущий том](symbols-0338.md) · [Следующий том](symbols-0340.md)

<a id="sym-338001"></a>

## operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 294 · function

```
bool operator !=(const FAnimNextParamType & InLHS,const FAnimNextParamType & InRHS)
```

AST · строки 294–297

```
296 Возвращает InLHS.ValueType != InRHS.ValueType || InLHS.ContainerType != InRHS.ContainerType || InLHS.ValueTypeObject != InRHS.ValueTypeObject
```

<a id="sym-338002"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 300 · function

```
uint32 GetTypeHash(const FAnimNextParamType & InType)
```

AST · строки 300–303

```
302 Возвращает HashCombineFast(GetTypeHash((uint32)InType.ValueType | ((uint32)InType.ContainerType << 8)), GetTypeHash(InType.ValueTypeObject))
```

<a id="sym-338003"></a>

## FAnimNextParamType::IsNone

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 306 · function

```
bool FAnimNextParamType::IsNone() const
```

AST · строки 306–309

```
308 Возвращает ValueType == EValueType::None && ContainerType == EContainerType::None && !ValueTypeObject
```

<a id="sym-338004"></a>

## FAnimNextParamType::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 312 · function

```
bool FAnimNextParamType::IsValid() const
```

AST · строки 312–318

```
314 Объявляет — const bool bHasValidValueType = ValueType != EValueType::None;
315 Объявляет — const bool bHasValidContainerType = (ContainerType == EContainerType::None) || (bHasValidValueType && ContainerType != EContainerType::None);
316 Объявляет — const bool bHasValidObjectType = ((ValueType < EValueType::Enum) || ValueType == EValueType::UInt32 || ValueType == EValueType::UInt64) || (ValueType >= EValueType::Enum && ValueType <= EValueType::SoftClass && IsValidObject());
317 Возвращает bHasValidValueType && bHasValidContainerType && bHasValidObjectType
```

<a id="sym-338005"></a>

## FAnimNextParamType::IsObjectType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 321 · prototype

```
UE_API bool FAnimNextParamType::IsObjectType() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336762)

Комментарий исходника

```
@return whether this type represents an object (object/class/softobject/softclass)
```

<a id="sym-338006"></a>

## UE::UAF::ENUM_CLASS_FLAGS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 29 · prototype

```
UE::UAF::ENUM_CLASS_FLAGS(EReferencePoseGenerationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-338007"></a>

## UE::UAF::TReferencePose::TReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 84 · prototype

```
UE::UAF::TReferencePose::TReferencePose()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338008"></a>

## UE::UAF::TReferencePose::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 86 · function

```
bool UE::UAF::TReferencePose::IsValid() const
```

AST · строки 86–89

```
88 Возвращает ReferenceLocalTransforms.Num() > 0
```

<a id="sym-338009"></a>

## UE::UAF::TReferencePose::GetNumBonesForLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 91 · function

```
int32 UE::UAF::TReferencePose::GetNumBonesForLOD(int32 LODLevel) const
```

AST · строки 91–96

```
93 Объявляет — const int32 NumLODS = LODNumBones.Num();
95 Возвращает (LODLevel < NumLODS) ? LODNumBones[LODLevel] : (NumLODS > 0) ? LODNumBones[0] : 0
```

<a id="sym-338010"></a>

## UE::UAF::TReferencePose::IsBoneEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 98 · function

```
bool UE::UAF::TReferencePose::IsBoneEnabled(int32 BoneIndex,int32 LODLevel) const
```

AST · строки 98–101

```
100 Возвращает (BoneIndex < GetNumBonesForLOD(LODLevel))
```

<a id="sym-338011"></a>

## UE::UAF::TReferencePose::IsFastPath

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 103 · function

```
bool UE::UAF::TReferencePose::IsFastPath() const
```

AST · строки 103–106

```
105 Возвращает (GenerationFlags & EReferencePoseGenerationFlags::FastPath) != EReferencePoseGenerationFlags::None
```

<a id="sym-338012"></a>

## UE::UAF::TReferencePose::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 108 · function

```
void UE::UAF::TReferencePose::Initialize(const FReferenceSkeleton & RefSkeleton,const TArray<TArray<FBoneIndexType>> & InLODBoneIndexToParentLODBoneIndexMapPerLOD,const TArray<TArray<FBoneIndexType>> & InLODBoneIndexToMeshBoneIndexMapPerLOD,const TArray<TArray<FBoneIndexType>> & InLODBoneIndexToSkeletonBoneIndexMapPerLOD,const TArray<FBoneIndexType> & InSkeletonBoneIndexToLODBoneIndexMap,const TArray<FBoneIndexType> & InMeshBoneIndexToLODBoneIndexMap,const TArray<int32,AllocatorType> & InLODNumBones,const TMap<FName,FBoneIndexType> & InNameToLODBoneIndexMap,const UE::Anim::FBulkCurveFlags & InCurveFlags,bool bFastPath)
```

AST · строки 108–149

```
119 Объявляет — const int32 NumBonesLOD0 = !InLODNumBones.IsEmpty() ? InLODNumBones[0] : 0;
120 Объявляет — const int32 NumBonesMesh = RefSkeleton.GetRefBoneInfo().Num();
122 Вызывает MeshBoneIndexToParentMeshBoneIndexMap.SetNum(NumBonesMesh)
123 Вызывает ReferenceLocalTransforms.SetNum(NumBonesLOD0)
124 Записывает в LODBoneIndexToParentLODBoneIndexMapPerLOD значение InLODBoneIndexToParentLODBoneIndexMapPerLOD
125 Записывает в LODBoneIndexToMeshBoneIndexMapPerLOD значение InLODBoneIndexToMeshBoneIndexMapPerLOD
126 Записывает в LODBoneIndexToSkeletonBoneIndexMapPerLOD значение InLODBoneIndexToSkeletonBoneIndexMapPerLOD
127 Записывает в SkeletonBoneIndexToLODBoneIndexMap значение InSkeletonBoneIndexToLODBoneIndexMap
128 Записывает в MeshBoneIndexToLODBoneIndexMap значение InMeshBoneIndexToLODBoneIndexMap
129 Записывает в BoneNameToLODBoneIndexMap значение InNameToLODBoneIndexMap
130 Записывает в CurveFlags значение InCurveFlags
131 Записывает в LODNumBones значение InLODNumBones
133 Объявляет — const TArray<FTransform>& RefBonePose = RefSkeleton.GetRefBonePose();
134 Объявляет — const TArray<FBoneIndexType>& BoneLODIndexToMeshIndexMap0 = InLODBoneIndexToMeshBoneIndexMapPerLOD[0];
135 Объявляет — const TArray<FMeshBoneInfo>& RefBoneInfo = RefSkeleton.GetRefBoneInfo();
137 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumBonesLOD0; ++LODBoneIndex)
140   Записывает в ReferenceLocalTransforms[LODBoneIndex] значение RefBonePose[BoneLODIndexToMeshIndexMap0[LODBoneIndex]]
143 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBonesMesh; ++BoneIndex)
145   Записывает в MeshBoneIndexToParentMeshBoneIndexMap[BoneIndex] значение RefBoneInfo[BoneIndex].ParentIndex
148 Записывает в GenerationFlags значение bFastPath ? EReferencePoseGenerationFlags::FastPath : EReferencePoseGenerationFlags::None
```

<a id="sym-338013"></a>

## UE::UAF::TReferencePose::GetLODBoneIndexToParentLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 152 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::TReferencePose::GetLODBoneIndexToParentLODBoneIndexMap(int32 LODLevel) const
```

AST · строки 152–165

```
154 Объявляет — TArrayView<const FBoneIndexType> ArrayView;
156 Если (LODLevel >= 0 && (IsFastPath() || LODLevel < LODBoneIndexToParentLODBoneIndexMapPerLOD.Num()))
158   Объявляет — const int32 NumBonesForLOD = GetNumBonesForLOD(LODLevel);
159   Объявляет — const int32 LODIndex = IsFastPath() ? 0 : LODLevel;
161   Записывает в ArrayView значение MakeArrayView(LODBoneIndexToParentLODBoneIndexMapPerLOD[LODIndex].GetData(), NumBonesForLOD)
164 Возвращает ArrayView
```

<a id="sym-338014"></a>

## UE::UAF::TReferencePose::GetLODBoneIndexToMeshBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 168 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::TReferencePose::GetLODBoneIndexToMeshBoneIndexMap(int32 LODLevel) const
```

AST · строки 168–181

```
170 Объявляет — TArrayView<const FBoneIndexType> ArrayView;
172 Если (LODLevel >= 0 && (IsFastPath() || LODLevel < LODBoneIndexToMeshBoneIndexMapPerLOD.Num()))
174   Объявляет — const int32 NumBonesForLOD = GetNumBonesForLOD(LODLevel);
175   Объявляет — const int32 LODIndex = IsFastPath() ? 0 : LODLevel;
177   Записывает в ArrayView значение MakeArrayView(LODBoneIndexToMeshBoneIndexMapPerLOD[LODIndex].GetData(), NumBonesForLOD)
180 Возвращает ArrayView
```

<a id="sym-338015"></a>

## UE::UAF::TReferencePose::GetLODBoneIndexToSkeletonBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 184 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::TReferencePose::GetLODBoneIndexToSkeletonBoneIndexMap(int32 LODLevel) const
```

AST · строки 184–197

```
186 Объявляет — TArrayView<const FBoneIndexType> ArrayView;
188 Если (LODLevel >= 0 && (IsFastPath() || LODLevel < LODBoneIndexToSkeletonBoneIndexMapPerLOD.Num()))
190   Объявляет — const int32 NumBonesForLOD = GetNumBonesForLOD(LODLevel);
191   Объявляет — const int32 LODIndex = IsFastPath() ? 0 : LODLevel;
193   Записывает в ArrayView значение MakeArrayView(LODBoneIndexToSkeletonBoneIndexMapPerLOD[LODIndex].GetData(), NumBonesForLOD)
196 Возвращает ArrayView
```

<a id="sym-338016"></a>

## UE::UAF::TReferencePose::GetSkeletonBoneIndexToLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 200 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::TReferencePose::GetSkeletonBoneIndexToLODBoneIndexMap() const
```

AST · строки 200–203

```
202 Возвращает SkeletonBoneIndexToLODBoneIndexMap
```

<a id="sym-338017"></a>

## UE::UAF::TReferencePose::GetMeshBoneIndexToLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 206 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::TReferencePose::GetMeshBoneIndexToLODBoneIndexMap() const
```

AST · строки 206–209

```
208 Возвращает MeshBoneIndexToLODBoneIndexMap
```

<a id="sym-338018"></a>

## UE::UAF::TReferencePose::GetBoneNameToLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 211 · function

```
const TMap<FName,FBoneIndexType> & UE::UAF::TReferencePose::GetBoneNameToLODBoneIndexMap() const
```

Границы Ctags · строки 211–214

```
213 Возвращает BoneNameToLODBoneIndexMap
```

<a id="sym-338019"></a>

## UE::UAF::TReferencePose::FindLODBoneIndexFromBoneName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 218 · function

```
FBoneIndexType UE::UAF::TReferencePose::FindLODBoneIndexFromBoneName(FName BoneName) const
```

AST · строки 218–225

```
220 Если (const FBoneIndexType* BoneIndex = BoneNameToLODBoneIndexMap.Find(BoneName))
222   Возвращает *BoneIndex
224 Возвращает INVALID_BONE_INDEX
```

<a id="sym-338020"></a>

## UE::UAF::TReferencePose::GetMeshBoneIndexFromLODBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 227 · function

```
int32 UE::UAF::TReferencePose::GetMeshBoneIndexFromLODBoneIndex(FBoneIndexType LODBoneIndex) const
```

AST · строки 227–232

```
229 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToMeshBoneIndexMapPerLOD[0].Num();
230 Вызывает check(LODBoneIndex < NumBonesLOD0)
231 Возвращает LODBoneIndexToMeshBoneIndexMapPerLOD[0][LODBoneIndex]
```

<a id="sym-338021"></a>

## UE::UAF::TReferencePose::GetMeshBoneIndexToParentMeshBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 235 · function

```
TConstArrayView<FBoneIndexType> UE::UAF::TReferencePose::GetMeshBoneIndexToParentMeshBoneIndexMap() const
```

AST · строки 235–238

```
237 Возвращает MeshBoneIndexToParentMeshBoneIndexMap
```

<a id="sym-338022"></a>

## UE::UAF::TReferencePose::GetSkeletonBoneIndexFromLODBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 241 · function

```
FBoneIndexType UE::UAF::TReferencePose::GetSkeletonBoneIndexFromLODBoneIndex(FBoneIndexType LODBoneIndex) const
```

AST · строки 241–246

```
243 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToSkeletonBoneIndexMapPerLOD[0].Num();
244 Вызывает check(LODBoneIndex < NumBonesLOD0)
245 Возвращает LODBoneIndexToSkeletonBoneIndexMapPerLOD[0][LODBoneIndex]
```

<a id="sym-338023"></a>

## UE::UAF::TReferencePose::GetLODBoneIndexFromMeshBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 249 · function

```
FBoneIndexType UE::UAF::TReferencePose::GetLODBoneIndexFromMeshBoneIndex(FBoneIndexType MeshBoneIndex) const
```

AST · строки 249–253

```
251 Вызывает check(MeshBoneIndex < MeshBoneIndexToLODBoneIndexMap.Num())
252 Возвращает MeshBoneIndexToLODBoneIndexMap[MeshBoneIndex]
```

<a id="sym-338024"></a>

## UE::UAF::TReferencePose::GetLODBoneIndexFromSkeletonBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 255 · function

```
FBoneIndexType UE::UAF::TReferencePose::GetLODBoneIndexFromSkeletonBoneIndex(FBoneIndexType SkeletionBoneIndex) const
```

AST · строки 255–259

```
257 Вызывает check(SkeletionBoneIndex < SkeletonBoneIndexToLODBoneIndexMap.Num())
258 Возвращает SkeletonBoneIndexToLODBoneIndexMap[SkeletionBoneIndex]
```

<a id="sym-338025"></a>

## UE::UAF::TReferencePose::GetLODParentBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 261 · function

```
FBoneIndexType UE::UAF::TReferencePose::GetLODParentBoneIndex(int32 LODLevel,FBoneIndexType LODBoneIndex) const
```

AST · строки 261–273

```
263 Объявляет — const TArrayView<const FBoneIndexType> ParentLODMap = GetLODBoneIndexToParentLODBoneIndexMap(LODLevel);
264 Если (ParentLODMap.IsValidIndex(LODBoneIndex))
266   Объявляет — const FBoneIndexType LODParentBoneIndex = ParentLODMap[LODBoneIndex];
267   Если (LODParentBoneIndex != UINT16_MAX)
269     Возвращает LODParentBoneIndex
272 Возвращает INVALID_BONE_INDEX
```

<a id="sym-338026"></a>

## UE::UAF::TReferencePose::GetSkeletalMeshAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 275 · function

```
const USkeletalMesh * UE::UAF::TReferencePose::GetSkeletalMeshAsset() const
```

Возвращает результат SkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает SkeletalMesh.Get()
```

<a id="sym-338027"></a>

## UE::UAF::TReferencePose::GetSkeletonAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 279 · function

```
const USkeleton * UE::UAF::TReferencePose::GetSkeletonAsset() const
```

Возвращает результат Skeleton.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает Skeleton.Get()
```

<a id="sym-338028"></a>

## UE::UAF::TReferencePose::GetRefPoseTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 284 · function

```
FTransform UE::UAF::TReferencePose::GetRefPoseTransform(FBoneIndexType LODBoneIndex) const
```

AST · строки 284–290

```
286 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToMeshBoneIndexMapPerLOD[0].Num();
287 Вызывает check(LODBoneIndex < NumBonesLOD0)
289 Возвращает ReferenceLocalTransforms[LODBoneIndex]
```

<a id="sym-338029"></a>

## UE::UAF::TReferencePose::GetRefPoseRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 292 · function

```
const FQuat UE::UAF::TReferencePose::GetRefPoseRotation(FBoneIndexType LODBoneIndex) const
```

AST · строки 292–298

```
294 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToMeshBoneIndexMapPerLOD[0].Num();
295 Вызывает check(LODBoneIndex < NumBonesLOD0)
297 Возвращает ReferenceLocalTransforms[LODBoneIndex].GetRotation()
```

<a id="sym-338030"></a>

## UE::UAF::TReferencePose::GetRefPoseTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 300 · function

```
const FVector UE::UAF::TReferencePose::GetRefPoseTranslation(FBoneIndexType LODBoneIndex) const
```

AST · строки 300–306

```
302 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToMeshBoneIndexMapPerLOD[0].Num();
303 Вызывает check(LODBoneIndex < NumBonesLOD0)
305 Возвращает ReferenceLocalTransforms[LODBoneIndex].GetTranslation()
```

<a id="sym-338031"></a>

## UE::UAF::TReferencePose::GetRefPoseScale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 308 · function

```
const FVector UE::UAF::TReferencePose::GetRefPoseScale3D(FBoneIndexType LODBoneIndex) const
```

AST · строки 308–314

```
310 Объявляет — const int32 NumBonesLOD0 = LODBoneIndexToMeshBoneIndexMapPerLOD[0].Num();
311 Вызывает check(LODBoneIndex < NumBonesLOD0)
313 Возвращает ReferenceLocalTransforms[LODBoneIndex].GetScale3D()
```

<a id="sym-338032"></a>

## UE::UAF::TReferencePose::GetSourceLODLevel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ReferencePose.h, строка 321 · function

```
int32 UE::UAF::TReferencePose::GetSourceLODLevel() const
```

AST · строки 321–329

```
323 Объявляет — const USkeletalMeshComponent* MeshComponent = SkeletalMeshComponent.Get();
324 Если (MeshComponent == nullptr)
326   Возвращает 0
328 Возвращает MeshComponent->GetPredictedLODLevel()
```

<a id="sym-338033"></a>

## FRemapPoseData::ShouldReinit

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 48 · prototype

```
bool FRemapPoseData::ShouldReinit(const UE::UAF::FReferencePose & InSourceRefPose,const UE::UAF::FReferencePose & InTargetRefPose) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336797)

Комментарий исходника

```
Check if we need to re-initialize the mapping. This will return true in case of first time usage of the data,
or in the case that either the source or target pose changed.
```

<a id="sym-338034"></a>

## FRemapPoseData::Reinit

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 55 · prototype

```
void FRemapPoseData::Reinit(const UE::UAF::FReferencePose & InSourceRefPose,const UE::UAF::FReferencePose & InTargetRefPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336798)

Комментарий исходника

```
Re-initializes the mapping for each LOD. Call ShouldReinit() before to avoid unnecessary compute.
Compare the bones from the source and target pose and find the subset of the target that is also present in the source.
```

<a id="sym-338035"></a>

## FRemapPoseData::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 62 · prototype

```
void FRemapPoseData::RemapPose(const UE::UAF::FLODPoseHeap & SourcePose,UE::UAF::FLODPoseHeap & OutTargetPose) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336800)

Комментарий исходника

```
Remap a pose using the previously cached mapping. Call this at runtime.
Prepares the target pose internally (allocates, fills ref pose for unmapped bones).
```

<a id="sym-338036"></a>

## FRemapPoseData::RemapBones

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 70 · prototype

```
void FRemapPoseData::RemapBones(const UE::UAF::FLODPose & SourcePose,UE::UAF::FLODPose & OutTargetPose) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336801)

Комментарий исходника

```
Remap bone transforms from source into an already-prepared target pose.
The target must already have memory allocated and ref pose set for unmapped bones.
Operates on FLODPose base, works with any allocator (heap or stack).
```

<a id="sym-338037"></a>

## FRemapPoseData::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 79 · prototype

```
void FRemapPoseData::RemapAttributes(const UE::UAF::FLODPose & SourceLODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,const UE::UAF::FLODPose & TargetLODPose,OutContainerType & OutAttributes) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336802)

Комментарий исходника

```
Remap attributes from source into an already-prepared target attribute container.
Bone indices are translated from source LOD pose space to target LOD pose space via the skeleton bone name.
Attributes whose source bone has no counterpart in the target skeleton are silently dropped.
Templated to support both heap (FHeapAttributeContainer) and stack (FStackAttributeContainer) output containers.
```

<a id="sym-338038"></a>

## FRemapPoseData::RecursiveCalcModelspaceTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseData.h, строка 87 · prototype

```
FTransform FRemapPoseData::RecursiveCalcModelspaceTransform(const UE::UAF::FLODPose & Pose,FBoneIndexType BoneIndex) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336799)

Комментарий исходника

```
Temporary calculate modelspace transform, until the LODPose is able to do that.
```

<a id="sym-338039"></a>

## UE::UAF::FRemapPoseDataPool::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 23 · prototype

```
UE_API FRemapPoseDataPool & UE::UAF::FRemapPoseDataPool::Get()
```

[Разбор связанной реализации](symbols-0337.md#sym-336803)

Комментарий исходника

```
Access the singleton pool instance.
```

<a id="sym-338040"></a>

## UE::UAF::FRemapPoseDataPool::NeedsRemapping

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 29 · function

```
bool UE::UAF::FRemapPoseDataPool::NeedsRemapping(const FReferencePose & InSourceRefPose,const FReferencePose & InTargetRefPose)
```

AST · строки 29–32

```
31 Возвращает &InSourceRefPose != &InTargetRefPose
```

<a id="sym-338041"></a>

## UE::UAF::FRemapPoseDataPool::GetRemapData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 43 · prototype

```
UE_API const FRemapPoseData & UE::UAF::FRemapPoseDataPool::GetRemapData(const FReferencePose & InSourceRefPose,const FReferencePose & InTargetRefPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336804)

Комментарий исходника

```
Get or create remap data for a source->target reference pose pair.
On first access for a given pair, FRemapPoseData::Reinit() is called to build the bone mapping. Subsequent calls with the same pair return the cached data.
If either reference pose's skeletal mesh has changed since the last Reinit, the data is refreshed.
Thread safety notes: GetRemapData() returns a reference to the cached FRemapPoseData. The read lock is released before the reference is used by the caller. This is safe because:
  1. GarbageCollect() only runs from FDataRegistry::HandlePostGarbageCollect, which executes on the game thread between frames and never during animation evaluation.
  2. ShouldReinit() only returns true if the skeletal mesh pointer changed, which doesn't happen mid-frame.
  3. All animation evaluation completes within a single frame before GC can run. Therefore, returned references remain valid for the duration of their use during evaluation.
```

<a id="sym-338042"></a>

## UE::UAF::FRemapPoseDataPool::GarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 46 · prototype

```
UE_API void UE::UAF::FRemapPoseDataPool::GarbageCollect()
```

[Разбор связанной реализации](symbols-0337.md#sym-336805)

Комментарий исходника

```
Remove pool entries that reference stale skeletal meshes. Call periodically (e.g. on GC).
```

<a id="sym-338043"></a>

## UE::UAF::FRemapPoseDataPool::FRefPosePair::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 54 · function

```
bool UE::UAF::FRemapPoseDataPool::FRefPosePair::operator ==(const FRefPosePair & Other) const
```

AST · строки 54–57

```
56 Возвращает Source == Other.Source && Target == Other.Target
```

<a id="sym-338044"></a>

## UE::UAF::FRemapPoseDataPool::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RemapPoseDataPool.h, строка 59 · function

```
uint32 UE::UAF::FRemapPoseDataPool::GetTypeHash(const FRefPosePair & Pair)
```

AST · строки 59–62

```
61 Возвращает HashCombine(PointerHash(Pair.Source), PointerHash(Pair.Target))
```

<a id="sym-338045"></a>

## UE::UAF::FRetargetingTools::BuildRetargetingPairs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 35 · prototype

```
void UE::UAF::FRetargetingTools::BuildRetargetingPairs(const FLODPose & SourcePose,const FLODPose & TargetPose,const FRemapPoseData & RemapPoseData,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,bool bUseSourceRetargetModes,bool bDisableRetargeting,BoneTrackArray & OutSkeletonPairs,BoneTrackArray & OutAnimScalePairs,BoneTrackArray & OutAnimRelativePairs,BoneTrackArray & OutOrientAndScalePairs)
```

Комментарий исходника

```
Build sparse bone-track pairs for each translation retargeting mode.
Pre-filters Source to target bone relations into three lists:
AnimationScaled, AnimationRelative, and OrientAndScale.
@param SourcePose                Source pose to retarget from.
@param TargetPose                Retargeting target pose.
@param RemapPoseData             Cached source to target bone mapping per LOD.
@param SourceSkeleton            Source skeleton to retarget from.
@param TargetSkeleton            Retargeting target skeleton.
@param bUseSourceRetargetModes   Set to true when you wish to extract the retarget mode from the source skeleton instead of the target skeleton.
@param bDisableRetargeting       Is translational retargeting disabled?
@param OutSkeletonPairs          Output pairs for EBoneTranslationRetargetingMode::Skeleton retargeting mode where bones use ref pose translation but rotate along with the source.
@param OutAnimScalePairs         Output pairs for AnimationScaled.
@param OutAnimRelativePairs      Output pairs for AnimationRelative.
@param OutOrientAndScalePairs    Output pairs for OrientAndScale.
```

<a id="sym-338046"></a>

## UE::UAF::FRetargetingTools::TranslationRetargetReferencePoseBone

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 63 · function

```
void UE::UAF::FRetargetingTools::TranslationRetargetReferencePoseBone(const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FSkeletonRemapping & SkeletonRemapping,bool bUseSourceRetargetModes,bool bDisableRetargeting,const int32 PoseBoneIndex,const int32 TargetSkeletonBoneIndex,FLODPose & OutPose)
```

AST · строки 63–97

```
73 Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex);
74 Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
82 Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
84   Объявляет — FVector BoneTranslation = OutPose.LocalTransformsView[PoseBoneIndex].GetTranslation();
86   Если (bIsAdditive)
88     Записывает в BoneTranslation значение SkeletonRemapping.RetargetAdditiveTranslationToTargetSkeleton(TargetSkeletonBoneIndex, BoneTranslation)
90   Иначе
92     Записывает в BoneTranslation значение SkeletonRemapping.RetargetBoneTranslationToTargetSkeleton(TargetSkeletonBoneIndex, BoneTranslation)
95   Вызывает OutPose.LocalTransformsView[PoseBoneIndex].SetTranslation(BoneTranslation)
```

<a id="sym-338047"></a>

## UE::UAF::FRetargetingTools::ReferencePoseRetarget

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 108 · prototype

```
void UE::UAF::FRetargetingTools::ReferencePoseRetarget(const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FSkeletonRemapping & SkeletonRemapping,bool bUseSourceRetargetModes,bool bDisableRetargeting,FLODPose & OutPose)
```

Комментарий исходника

```
Reference-pose correction per bone.
@param SourceSkeleton            Source skeleton to retarget from.
@param TargetSkeleton            Retargeting target skeleton.
@param SkeletonRemapping         Maps source and target skeleton bone indices.
@param bUseSourceRetargetModes   Set to true when you wish to extract the retarget mode from the source skeleton instead of the target skeleton.
@param bDisableRetargeting       Is translational retargeting disabled?
@param OutPose                   Target pose to work on.
```

<a id="sym-338048"></a>

## UE::UAF::FRetargetingTools::RetargetBoneTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 133 · prototype

```
void UE::UAF::FRetargetingTools::RetargetBoneTransform(const FReferencePose & TargetReferencePose,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const int32 LODBoneIndex,const bool bIsBakedAdditive,const bool bDisableRetargeting)
```

[Разбор связанной реализации](symbols-0337.md#sym-336808)

Комментарий исходника

```
Translation retarget a pose.
Applies the bone’s EBoneTranslationRetargetingMode:
 - AnimationScaled: scale local translation by source/target ref-length ratio.
 - AnimationRelative: transfer delta from authored base into target basis.
   and add to current transform (skip if baked additive upstream).
 - OrientAndScale: orientation-aware scaling when enabled.
@param TargetReferencePose       Target reference pose.
@param SourceSkeleton            Source skeleton to retarget from.
@param TargetSkeleton            Retargeting target skeleton.
@param RetargetTransforms        The name of the retarget source to find.
@param BoneTransform             .
@param SkeletonBoneIndex         Target skeleton bone index.
@param LODBoneIndex              Bone index in current LOD view.
@param bIsBakedAdditive          Treat input as baked additive.
@param bDisableRetargeting       Early-out passthrough.
```

<a id="sym-338049"></a>

## UE::UAF::FRetargetingTools::RetargetBoneTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 159 · function

```
void UE::UAF::FRetargetingTools::RetargetBoneTransform(const FReferencePose & TargetReferencePose,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FName & RetargetSource,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const int32 LODBoneIndex,const bool bIsBakedAdditive,const bool bDisableRetargeting)
```

AST · строки 159–175

```
170 Если (SourceSkeleton)
172   Объявляет — const TArray<FTransform>& RetargetTransforms = SourceSkeleton->GetRefLocalPoses(RetargetSource);
173   Вызывает RetargetBoneTransform(TargetReferencePose, SourceSkeleton, TargetSkeleton, RetargetSource, RetargetTransforms, BoneTransform, SkeletonBoneIndex, LODBoneIndex, bIsBakedAdditive, bDisableRetargeting)
```

<a id="sym-338050"></a>

## UE::UAF::FRetargetingTools::RetargetBone_AnimRelative

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 186 · prototype

```
void UE::UAF::FRetargetingTools::RetargetBone_AnimRelative(const int32 TargetPoseBoneIndex,const int32 TargetSkeletonBoneIndex,const FReferencePose & TargetReferencePose,const FSkeletonRemapping & SourceToTargetRemapping,FTransform BaseTransform,FTransform & InOutBoneTransform)
```

[Разбор связанной реализации](symbols-0337.md#sym-336809)

Комментарий исходника

```
AnimationRelative path: apply authored-base delta in target basis.
@param TargetPoseBoneIndex       Bone index of the bone on the target pose.
@param TargetSkeletonBoneIndex   Corresponding bone index in the target's skeleton.
@param TargetReferencePose       Target reference pose.
@param SourceToTargetRemapping   Maps source and target skeleton bone indices.
@param BaseTransform             Authored base (source) local-space transform.
@param InOutBoneTransform        In/out current local transform to receive delta.
```

<a id="sym-338051"></a>

## UE::UAF::FRetargetingTools::RetargetPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RetargetingTools.h, строка 207 · prototype

```
void UE::UAF::FRetargetingTools::RetargetPose(const FReferencePose & TargetReferencePose,const FSkeletonRemapping & SourceToTargetRemapping,BoneTrackArray & SkeletonRetargetingPairs,BoneTrackArray & AnimScaleRetargetingPairs,BoneTrackArray & AnimRelativeRetargetingPairs,BoneTrackArray & OrientAndScaleRetargetingPairs,const TArray<FTransform> & SourceReferencePoseTransforms,FLODPose & OutPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336810)

Комментарий исходника

```
Translation retarget a pose.
Runs the three per-mode passes (Scaled, Relative, Orient+Scale) over OutPose.
Work scales with number of pairs, not bones.
@param TargetReferencePose			Target reference pose.
@param SourceToTargetRemapping		Maps source and target skeleton bone indices.
@param SkeletonRetargetingPairs		Pairs used for retargeting where bones use ref pose translation but rotate along with the source.
@param AnimScaleRetargetingPairs		Pairs for AnimationScaled pass.
@param AnimRelativeRetargetingPairs	Pairs for AnimationRelative pass.
@param OrientAndScaleRetargetingPairs Pairs for OrientAndScale pass.
@param SourceReferencePoseTransforms  Source reference pose transforms.
@param OutPose						Target pose to work on in-place.
```

<a id="sym-338052"></a>

## UE::UAF::FUAFTrace::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RewindDebugger/UAFTrace.h, строка 35 · prototype

```
void UE::UAF::FUAFTrace::Reset()
```

[Разбор связанной реализации](symbols-0337.md#sym-336818)

<a id="sym-338053"></a>

## UE::UAF::FUAFTrace::OutputUAFInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RewindDebugger/UAFTrace.h, строка 37 · prototype

```
void UE::UAF::FUAFTrace::OutputUAFInstance(const FUAFAssetInstance * DataInterface,const UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0337.md#sym-336819)

<a id="sym-338054"></a>

## UE::UAF::FUAFTrace::OutputUAFVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RewindDebugger/UAFTrace.h, строка 38 · prototype

```
void UE::UAF::FUAFTrace::OutputUAFVariables(const FUAFAssetInstance * DataInterface,const UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0337.md#sym-336821)

<a id="sym-338055"></a>

## UE::UAF::FUAFTrace::OutputUAFVariableSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/RewindDebugger/UAFTrace.h, строка 41 · prototype

```
bool UE::UAF::FUAFTrace::OutputUAFVariableSet(const TSharedRef<FUAFInstanceVariableContainer> & VariableSet,uint64 InstanceId,const UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0337.md#sym-336822)

<a id="sym-338056"></a>

## UE::UAF::FTickFunctionBindingContext::FTickFunctionBindingContext

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/ScriptEventTickFunctionBindings.h, строка 17 · function

```
UE::UAF::FTickFunctionBindingContext::FTickFunctionBindingContext(FUAFAssetInstance & InAssetInstance,UObject * InObject,UWorld * InWorld)
```

AST · строки 17–21

```
18 Инициализирует — : AssetInstance(InAssetInstance) , Object(InObject) , World(InWorld)
21 Пустое тело функции.
```

<a id="sym-338057"></a>

## FUAFRigVMComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFRigVMComponent.h, строка 19 · function

```
FUAFRigVMComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

Границы Ctags · строки 19–29

```
24 Ветка препроцессора — #if DO_CHECK
25   Вызывает check(bIsInitialized)
27 Вызывает check(ExtendedExecuteContext.VMHash != 0)
28 Возвращает ExtendedExecuteContext
```

<a id="sym-338058"></a>

## FUAFRigVMComponent::CallEventByName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFRigVMComponent.h, строка 32 · function

```
void FUAFRigVMComponent::CallEventByName(TConstStructView<FUAFScriptContextData> InContextData)
```

AST · строки 32–35

```
34 Вызывает StaticCallEvent(TStructView<FUAFScriptComponent>(GetScriptStruct(), reinterpret_cast<uint8*>(this)), InContextData)
```

<a id="sym-338059"></a>

## FUAFRigVMComponent::GetScriptEvents

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFRigVMComponent.h, строка 36 · prototype

```
TConstArrayView<UE::UAF::FScriptEventInfo> FUAFRigVMComponent::GetScriptEvents()
```

[Разбор связанной реализации](symbols-0337.md#sym-336836)

<a id="sym-338060"></a>

## FUAFRigVMComponent::StaticCallEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFRigVMComponent.h, строка 40 · prototype

```
UE_API void FUAFRigVMComponent::StaticCallEvent(TStructView<FUAFScriptComponent> InScriptComponent,TConstStructView<FUAFScriptContextData> InContextData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336835)

Комментарий исходника

```
Calls an event in RigVM with appropriate context setup
```

<a id="sym-338061"></a>

## FUAFRigVMComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFRigVMComponent.h, строка 43 · prototype

```
void FUAFRigVMComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336834)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-338062"></a>

## UE::UAF::FScriptEvent::FScriptEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 28 · prototype

```
UE::UAF::FScriptEvent::FScriptEvent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338063"></a>

## UE::UAF::FScriptEvent::FScriptEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 30 · function

```
UE::UAF::FScriptEvent::FScriptEvent(FEventFunc InEventFunc,FName InEventName)
```

AST · строки 30–33

```
31 Инициализирует — : EventFunc(InEventFunc) , EventName(InEventName)
33 Пустое тело функции.
```

<a id="sym-338064"></a>

## UE::UAF::FScriptEvent::IsCallable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 36 · function

```
bool UE::UAF::FScriptEvent::IsCallable() const
```

AST · строки 36–39

```
38 Возвращает EventFunc != nullptr && !EventName.IsNone()
```

<a id="sym-338065"></a>

## UE::UAF::FScriptEvent::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 42 · function

```
FName UE::UAF::FScriptEvent::GetEventName() const
```

AST · строки 42–45

```
44 Возвращает EventName
```

<a id="sym-338066"></a>

## FUAFScriptComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 98 · function

```
FUAFScriptComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

Границы Ctags · строки 98–105

```
103 Вызывает check(InEvent.IsCallable())
104 Вызывает (InEvent.EventFunc)(TStructView<FUAFScriptComponent>(GetScriptStruct(), reinterpret_cast<uint8*>(this)), InContextData)
```

<a id="sym-338067"></a>

## FUAFScriptComponent::CallEventByName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Script/UAFScriptComponent.h, строка 108 · prototype

```
void FUAFScriptComponent::CallEventByName(TConstStructView<FUAFScriptContextData> InContextData)
```

Явное объявление · строки 108–108

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-338068"></a>

## FAnimNextTraitEvent::FAnimNextTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 42 · prototype

```
FAnimNextTraitEvent::FAnimNextTraitEvent()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338069"></a>

## FAnimNextTraitEvent::~FAnimNextTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 45 · prototype

```
FAnimNextTraitEvent::~FAnimNextTraitEvent()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338070"></a>

## FAnimNextTraitEvent::GetTypeUID

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 48 · function

```
UE::UAF::FTraitEventUID FAnimNextTraitEvent::GetTypeUID() const
```

Возвращает результат UE::UAF::FTraitEventUID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает UE::UAF::FTraitEventUID()
```

<a id="sym-338071"></a>

## FAnimNextTraitEvent::IsA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 52 · function

```
bool FAnimNextTraitEvent::IsA() const
```

Возвращает результат IsA с аргументами EventType::TypeUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает IsA(EventType::TypeUID)
```

<a id="sym-338072"></a>

## FAnimNextTraitEvent::IsA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 55 · function

```
bool FAnimNextTraitEvent::IsA(UE::UAF::FTraitEventUID InTypeUID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-338073"></a>

## FAnimNextTraitEvent::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 59 · function

```
bool FAnimNextTraitEvent::IsValid() const
```

AST · строки 59–59

```
59 Возвращает !IsConsumed() && !IsExpired()
```

<a id="sym-338074"></a>

## FAnimNextTraitEvent::GetLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 62 · function

```
UE::UAF::FTraitEventLifetime FAnimNextTraitEvent::GetLifetime() const
```

AST · строки 62–62

```
62 Возвращает Lifetime
```

<a id="sym-338075"></a>

## FAnimNextTraitEvent::SetLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 65 · function

```
void FAnimNextTraitEvent::SetLifetime(UE::UAF::FTraitEventLifetime InLifetime)
```

Выполняет присваивание Lifetime из InLifetime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в Lifetime значение InLifetime
```

<a id="sym-338076"></a>

## FAnimNextTraitEvent::MarkHandled

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 70 · function

```
bool FAnimNextTraitEvent::MarkHandled()
```

AST · строки 70–70

```
70 Возвращает FPlatformAtomics::InterlockedExchange(&bIsHandled, 1) == 0
```

<a id="sym-338077"></a>

## FAnimNextTraitEvent::IsHandled

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 73 · function

```
bool FAnimNextTraitEvent::IsHandled() const
```

AST · строки 73–73

```
73 Возвращает FPlatformAtomics::AtomicRead_Relaxed(&bIsHandled) != 0
```

<a id="sym-338078"></a>

## FAnimNextTraitEvent::MarkConsumed

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 78 · function

```
bool FAnimNextTraitEvent::MarkConsumed()
```

AST · строки 78–78

```
78 Возвращает FPlatformAtomics::InterlockedExchange(&bIsConsumed, 1) == 0
```

<a id="sym-338079"></a>

## FAnimNextTraitEvent::IsConsumed

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 81 · function

```
bool FAnimNextTraitEvent::IsConsumed() const
```

AST · строки 81–81

```
81 Возвращает FPlatformAtomics::AtomicRead_Relaxed(&bIsConsumed) != 0
```

<a id="sym-338080"></a>

## FAnimNextTraitEvent::IsExpired

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 84 · function

```
bool FAnimNextTraitEvent::IsExpired() const
```

Возвращает результат Lifetime.IsExpired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает Lifetime.IsExpired()
```

<a id="sym-338081"></a>

## FAnimNextTraitEvent::IsInfinite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 87 · function

```
bool FAnimNextTraitEvent::IsInfinite() const
```

Возвращает результат Lifetime.IsInfinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает Lifetime.IsInfinite()
```

<a id="sym-338082"></a>

## FAnimNextTraitEvent::IsTransient

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 90 · function

```
bool FAnimNextTraitEvent::IsTransient() const
```

Возвращает результат Lifetime.IsTransient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Lifetime.IsTransient()
```

<a id="sym-338083"></a>

## FAnimNextTraitEvent::DecrementLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 94 · prototype

```
bool FAnimNextTraitEvent::DecrementLifetime(UE::UAF::FTraitEventList & OutputEventList)
```

[Разбор связанной реализации](symbols-0337.md#sym-336838)

Комментарий исходника

```
Decrements the lifetime count and returns whether or not this event has expired in the process
OnExpired will be called on the derived type if we expire and new output events can be appended
```

<a id="sym-338084"></a>

## FAnimNextTraitEvent::AsType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 98 · function

```
EventType * FAnimNextTraitEvent::AsType()
```

AST · строки 98–98

```
98 Возвращает IsA<EventType>() ? static_cast<EventType*>(this) : nullptr
```

<a id="sym-338085"></a>

## FAnimNextTraitEvent::AsType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 102 · function

```
const EventType * FAnimNextTraitEvent::AsType() const
```

AST · строки 102–102

```
102 Возвращает IsA<EventType>() ? static_cast<const EventType*>(this) : nullptr
```

<a id="sym-338086"></a>

## FAnimNextTraitEvent::FAnimNextTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 106 · function

```
FAnimNextTraitEvent::FAnimNextTraitEvent(UE::UAF::FTraitEventLifetime InLifetime)
```

AST · строки 106–109

```
107 Инициализирует — : Lifetime(InLifetime)
108 Пустое тело функции.
```

<a id="sym-338087"></a>

## FAnimNextTraitEvent::OnExpired

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 112 · function

```
void FAnimNextTraitEvent::OnExpired(UE::UAF::FTraitEventList & OutputEventList)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-338088"></a>

## MakeTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEvent.h, строка 129 · function

```
TSharedPtr<EventType,ESPMode::ThreadSafe> MakeTraitEvent(TArgs &&...Args)
```

AST · строки 129–132

```
131 Возвращает MakeShared<EventType>(Forward<TArgs>(Args)...)
```

<a id="sym-338089"></a>

## UE::UAF::FTraitEventLifetime::MakeTransient

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 17 · function

```
FTraitEventLifetime UE::UAF::FTraitEventLifetime::MakeTransient()
```

Возвращает результат FTraitEventLifetime с аргументами TRANSIENT_LIFETIME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FTraitEventLifetime(TRANSIENT_LIFETIME)
```

<a id="sym-338090"></a>

## UE::UAF::FTraitEventLifetime::MakeUntil

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 23 · function

```
FTraitEventLifetime UE::UAF::FTraitEventLifetime::MakeUntil(uint32 LifetimeCount)
```

Возвращает результат FTraitEventLifetime с аргументами LifetimeCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FTraitEventLifetime(LifetimeCount)
```

<a id="sym-338091"></a>

## UE::UAF::FTraitEventLifetime::MakeInfinite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 29 · function

```
FTraitEventLifetime UE::UAF::FTraitEventLifetime::MakeInfinite()
```

Возвращает результат FTraitEventLifetime с аргументами INFINITE_LIFETIME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FTraitEventLifetime(INFINITE_LIFETIME)
```

<a id="sym-338092"></a>

## UE::UAF::FTraitEventLifetime::FTraitEventLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 35 · function

```
UE::UAF::FTraitEventLifetime::FTraitEventLifetime()
```

AST · строки 35–38

```
36 Инициализирует — : LifetimeCount(EXPIRED_LIFETIME)
37 Пустое тело функции.
```

<a id="sym-338093"></a>

## UE::UAF::FTraitEventLifetime::IsExpired

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 41 · function

```
bool UE::UAF::FTraitEventLifetime::IsExpired() const
```

Результат определяет оператор == для левого операнда LifetimeCount и правого операнда EXPIRED_LIFETIME.

AST · строки 41–41

```
41 Возвращает LifetimeCount == EXPIRED_LIFETIME
```

<a id="sym-338094"></a>

## UE::UAF::FTraitEventLifetime::IsInfinite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 44 · function

```
bool UE::UAF::FTraitEventLifetime::IsInfinite() const
```

Результат определяет оператор == для левого операнда LifetimeCount и правого операнда INFINITE_LIFETIME.

AST · строки 44–44

```
44 Возвращает LifetimeCount == INFINITE_LIFETIME
```

<a id="sym-338095"></a>

## UE::UAF::FTraitEventLifetime::IsTransient

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 47 · function

```
bool UE::UAF::FTraitEventLifetime::IsTransient() const
```

Результат определяет оператор == для левого операнда LifetimeCount и правого операнда TRANSIENT_LIFETIME.

AST · строки 47–47

```
47 Возвращает LifetimeCount == TRANSIENT_LIFETIME
```

<a id="sym-338096"></a>

## UE::UAF::FTraitEventLifetime::Decrement

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 50 · prototype

```
bool UE::UAF::FTraitEventLifetime::Decrement()
```

[Разбор связанной реализации](symbols-0337.md#sym-336839)

Комментарий исходника

```
Decrements the lifetime count and returns whether or not it has expired in the process
```

<a id="sym-338097"></a>

## UE::UAF::FTraitEventLifetime::FTraitEventLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventLifetime.h, строка 62 · function

```
UE::UAF::FTraitEventLifetime::FTraitEventLifetime(uint32 InLifetimeCount)
```

AST · строки 62–65

```
63 Инициализирует — : LifetimeCount(InLifetimeCount)
64 Пустое тело функции.
```

<a id="sym-338098"></a>

## UE::UAF::FTraitEventList::FTraitEventList

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 21 · prototype

```
UE::UAF::FTraitEventList::FTraitEventList()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338099"></a>

## UE::UAF::FTraitEventList::Push

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 23 · function

```
void UE::UAF::FTraitEventList::Push(FAnimNextTraitEventPtr Event)
```

AST · строки 23–23

```
23 Вызывает Events.Add(MoveTemp(Event))
```

<a id="sym-338100"></a>

## UE::UAF::FTraitEventList::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 24 · function

```
void UE::UAF::FTraitEventList::Reset()
```

Передаёт управление Events.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Events.Reset()
```

<a id="sym-338101"></a>

## UE::UAF::FTraitEventList::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 25 · function

```
int32 UE::UAF::FTraitEventList::Num() const
```

Возвращает результат Events.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Events.Num()
```

<a id="sym-338102"></a>

## UE::UAF::FTraitEventList::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 26 · function

```
bool UE::UAF::FTraitEventList::IsEmpty() const
```

Возвращает результат Events.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Events.IsEmpty()
```

<a id="sym-338103"></a>

## UE::UAF::FTraitEventList::SetNum

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 28 · function

```
void UE::UAF::FTraitEventList::SetNum(int32 NewNum,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

Передаёт управление Events.SetNum с аргументами NewNum, AllowShrinking. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает Events.SetNum(NewNum, AllowShrinking)
```

<a id="sym-338104"></a>

## UE::UAF::FTraitEventList::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 30 · function

```
void UE::UAF::FTraitEventList::Append(const FTraitEventList & Source)
```

Передаёт управление Events.Append с аргументами Source.Events. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает Events.Append(Source.Events)
```

<a id="sym-338105"></a>

## UE::UAF::FTraitEventList::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 32 · function

```
FAnimNextTraitEventPtr & UE::UAF::FTraitEventList::operator [](int32 EventIndex)
```

Возвращает результат индексирования Events значением EventIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Events.

Границы Ctags · строки 32–32

```
32 Возвращает Events[EventIndex]
```

<a id="sym-338106"></a>

## UE::UAF::FTraitEventList::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 33 · function

```
const FAnimNextTraitEventPtr & UE::UAF::FTraitEventList::operator [](int32 EventIndex) const
```

Возвращает результат индексирования Events значением EventIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Events.

Границы Ctags · строки 33–33

```
33 Возвращает Events[EventIndex]
```

<a id="sym-338107"></a>

## UE::UAF::FTraitEventList::begin

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 35 · function

```
IteratorType UE::UAF::FTraitEventList::begin()
```

Возвращает результат Events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Events.begin()
```

<a id="sym-338108"></a>

## UE::UAF::FTraitEventList::begin

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 36 · function

```
ConstIteratorType UE::UAF::FTraitEventList::begin() const
```

Возвращает результат Events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Events.begin()
```

<a id="sym-338109"></a>

## UE::UAF::FTraitEventList::end

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 37 · function

```
IteratorType UE::UAF::FTraitEventList::end()
```

Возвращает результат Events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Events.end()
```

<a id="sym-338110"></a>

## UE::UAF::FTraitEventList::end

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 38 · function

```
ConstIteratorType UE::UAF::FTraitEventList::end() const
```

Возвращает результат Events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Events.end()
```

<a id="sym-338111"></a>

## UE::UAF::DecrementLifetimeAndPurgeExpired

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TraitCore/TraitEventList.h, строка 47 · prototype

```
void UE::UAF::DecrementLifetimeAndPurgeExpired(FTraitEventList & EventList,FTraitEventList & OutputEventList)
```

[Разбор связанной реализации](symbols-0337.md#sym-336840)

Комментарий исходника

```
Decrements and purges expired entries from the specified event list
Expired events can generate new output events if they wish
```

<a id="sym-338112"></a>

## UE::UAF::TTransformArrayAoS::TTransformArrayAoS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 24 · prototype

```
UE::UAF::TTransformArrayAoS::TTransformArrayAoS()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338113"></a>

## UE::UAF::TTransformArrayAoS::TTransformArrayAoS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 27 · function

```
UE::UAF::TTransformArrayAoS::TTransformArrayAoS(const int NumTransforms)
```

Передаёт управление SetNum с аргументами NumTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetNum(NumTransforms)
```

<a id="sym-338114"></a>

## UE::UAF::TTransformArrayAoS::~TTransformArrayAoS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 32 · prototype

```
UE::UAF::TTransformArrayAoS::~TTransformArrayAoS()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338115"></a>

## UE::UAF::TTransformArrayAoS::TTransformArrayAoS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 33 · prototype

```
UE::UAF::TTransformArrayAoS::TTransformArrayAoS(const TTransformArrayAoS & Other)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338116"></a>

## UE::UAF::TTransformArrayAoS::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 34 · prototype

```
TTransformArrayAoS & UE::UAF::TTransformArrayAoS::operator =(const TTransformArrayAoS & Other)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-338117"></a>

## UE::UAF::TTransformArrayAoS::TTransformArrayAoS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 35 · prototype

```
UE::UAF::TTransformArrayAoS::TTransformArrayAoS(TTransformArrayAoS && Other)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338118"></a>

## UE::UAF::TTransformArrayAoS::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 36 · prototype

```
TTransformArrayAoS & UE::UAF::TTransformArrayAoS::operator =(TTransformArrayAoS && Other)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-338119"></a>

## UE::UAF::TTransformArrayAoS::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 38 · function

```
void UE::UAF::TTransformArrayAoS::Reset(int NumTransforms)
```

Передаёт управление Transforms.Reset с аргументами NumTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Transforms.Reset(NumTransforms)
```

<a id="sym-338120"></a>

## UE::UAF::TTransformArrayAoS::SetNum

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 43 · function

```
void UE::UAF::TTransformArrayAoS::SetNum(int32 NumTransforms,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

Передаёт управление Transforms.SetNum с аргументами NumTransforms, AllowShrinking. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Transforms.SetNum(NumTransforms, AllowShrinking)
```

<a id="sym-338121"></a>

## UE::UAF::TTransformArrayAoS::SetNumUninitialized

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 48 · function

```
void UE::UAF::TTransformArrayAoS::SetNumUninitialized(int32 NumTransforms,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

Передаёт управление Transforms.SetNumUninitialized с аргументами NumTransforms, AllowShrinking. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Transforms.SetNumUninitialized(NumTransforms, AllowShrinking)
```

<a id="sym-338122"></a>

## UE::UAF::TTransformArrayAoS::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 53 · function

```
void UE::UAF::TTransformArrayAoS::SetIdentity(bool bAdditiveIdentity=false)
```

AST · строки 53–56

```
55 Вызывает std::fill(Transforms.begin(), Transforms.end(), bAdditiveIdentity ? TransformAdditiveIdentity : FTransform::Identity)
```

<a id="sym-338123"></a>

## UE::UAF::TTransformArrayAoS::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 58 · function

```
void UE::UAF::TTransformArrayAoS::CopyTransforms(const TTransformArrayAoS & Other,int32 Index,int32 NumTransforms)
```

AST · строки 58–64

```
60 Вызывает check(Index < Num() && Index < Other.Num())
61 Вызывает check(Index + (NumTransforms - 1) < Num() && Index + (NumTransforms - 1) < Other.Num())
63 Вызывает std::copy(Other.Transforms.GetData() + Index, Other.Transforms.GetData() + (Index + NumTransforms), Transforms.GetData() + Index)
```

<a id="sym-338124"></a>

## UE::UAF::TTransformArrayAoS::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 66 · function

```
int32 UE::UAF::TTransformArrayAoS::Num() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Transforms.Num()
```

<a id="sym-338125"></a>

## UE::UAF::TTransformArrayAoS::GetTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 71 · function

```
TArray<FTransform> & UE::UAF::TTransformArrayAoS::GetTransforms()
```

Границы Ctags · строки 71–74

```
73 Возвращает Transforms
```

<a id="sym-338126"></a>

## UE::UAF::TTransformArrayAoS::GetTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 75 · function

```
const TArray<FTransform> & UE::UAF::TTransformArrayAoS::GetTransforms() const
```

Границы Ctags · строки 75–78

```
77 Возвращает Transforms
```

<a id="sym-338127"></a>

## UE::UAF::TTransformArrayAoS::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 80 · function

```
FTransform & UE::UAF::TTransformArrayAoS::operator [](int32 Index)
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 80–83

```
82 Возвращает Transforms[Index]
```

<a id="sym-338128"></a>

## UE::UAF::TTransformArrayAoS::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 85 · function

```
const FTransform & UE::UAF::TTransformArrayAoS::operator [](int32 Index) const
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 85–88

```
87 Возвращает Transforms[Index]
```

<a id="sym-338129"></a>

## UE::UAF::TTransformArrayAoS::GetView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 90 · function

```
FTransformArrayAoSView UE::UAF::TTransformArrayAoS::GetView()
```

Возвращает результат FTransformArrayAoSView с аргументами Transforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FTransformArrayAoSView(Transforms)
```

<a id="sym-338130"></a>

## UE::UAF::TTransformArrayAoS::GetConstView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 95 · function

```
FTransformArrayAoSConstView UE::UAF::TTransformArrayAoS::GetConstView() const
```

Возвращает результат FTransformArrayAoSConstView с аргументами Transforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FTransformArrayAoSConstView(Transforms)
```

<a id="sym-338131"></a>

## UE::UAF::TTransformArrayAoS::Blend

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 101 · function

```
void UE::UAF::TTransformArrayAoS::Blend(const TTransformArrayAoS & AtomArray1,const TTransformArrayAoS & AtomArray2,float BlendWeight)
```

AST с фрагментами · строки 101–156

```
103 Если (FMath::Abs(BlendWeight) <= ZERO_ANIMWEIGHT_THRESH)
107   Вызывает CopyTransforms(AtomArray1, 0, Num())
109 Иначе
109   Если (FMath::Abs(BlendWeight - 1.0f) <= ZERO_ANIMWEIGHT_THRESH)
113     Вызывает CopyTransforms(AtomArray2, 0, Num())
115   Иначе
117     Объявляет — const int32 NumTransforms = Num();
120     Вызывает check(AtomArray1.Num() == NumTransforms)
121     Вызывает check(AtomArray2.Num() == NumTransforms)
123     Ветка препроцессора — #if ANIM_ENABLE_POINTER_ITERATION
125       Объявляет — const FTransform* RESTRICT Transforms1 = AtomArray1.Transforms.GetData();
126       Объявляет — const FTransform* RESTRICT Transforms1End = AtomArray1.Transforms.GetData() + NumTransforms;
127       Объявляет — const FTransform* RESTRICT Transforms2 = AtomArray2.Transforms.GetData();
128       Операция — FTransform* RESTRICT TransformsResult = Transforms.GetData()
130       Цикл — for (; Transforms1 != Transforms1End; ++Transforms1, ++Transforms2, ++TransformsResult)
137         Вызывает TransformsResult->Blend(*Transforms1, *Transforms2, BlendWeight)
139       Ветка препроцессора — #else
141         Объявляет — const TArray<FTransform, AllocatorType>& Transforms1 = AtomArray1.Transforms;
142         Объявляет — const TArray<FTransform, AllocatorType>& Transforms2 = AtomArray2.Transforms;
143         Цикл — for (int32 i = 0; i < NumTransforms; ++i)
150           Вызывает Transforms[i].Blend(Transforms1[i], Transforms2[i], BlendWeight)
154     Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-338132"></a>

## UE::UAF::TTransformArrayAoS::ContainsNaN

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 158 · function

```
bool UE::UAF::TTransformArrayAoS::ContainsNaN() const
```

AST · строки 158–177

```
160 Перебор — for (const auto& Transform : Transforms)
162   Если (Transform.GetRotation().ContainsNaN())
164     Возвращает true
166   Если (Transform.GetTranslation().ContainsNaN())
168     Возвращает true
170   Если (Transform.GetScale3D().ContainsNaN())
172     Возвращает true
176 Возвращает false
```

<a id="sym-338133"></a>

## UE::UAF::TTransformArrayAoS::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 179 · function

```
bool UE::UAF::TTransformArrayAoS::IsValid() const
```

AST · строки 179–195

```
181 Если (ContainsNaN())
183   Возвращает false
186 Перебор — for (const auto& Transform : Transforms)
188   Если (Transform.GetRotation().IsNormalized() == false)
190     Возвращает false
194 Возвращает true
```

<a id="sym-338134"></a>

## UE::UAF::TTransformArrayAoS::DebugFill

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 198 · function

```
void UE::UAF::TTransformArrayAoS::DebugFill()
```

AST · строки 198–201

```
200 Вызывает FMemory::Memset(Transforms.GetData(), 0xCD, sizeof(FTransform) * Transforms.Num())
```

<a id="sym-338135"></a>

## UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Rotate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 205 · function

```
void UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Rotate(const FQuat & Rotation)
```

AST · строки 205–211

```
207 Если (Rotation.ContainsNaN())
209   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Rotation contains NaN"))
```

<a id="sym-338136"></a>

## UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Scale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 213 · function

```
void UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Scale3D(const FVector & Scale3D)
```

AST · строки 213–219

```
215 Если (Scale3D.ContainsNaN())
217   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Scale3D contains NaN"))
```

<a id="sym-338137"></a>

## UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Translate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 221 · function

```
void UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_Translate(const FVector & Translation)
```

AST · строки 221–227

```
223 Если (Translation.ContainsNaN())
225   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Translation contains NaN"))
```

<a id="sym-338138"></a>

## UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_All

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 229 · function

```
void UE::UAF::TTransformArrayAoS::DiagnosticCheckNaN_All() const
```

AST · строки 229–237

```
231 Перебор — for (const auto& Transform : Transforms)
233   Вызывает DiagnosticCheckNaN_Rotate(Transform.GetRotation())
234   Вызывает DiagnosticCheckNaN_Translate(Transform.GetTranslation())
235   Вызывает DiagnosticCheckNaN_Scale3D(Transform.GetScale3D())
```

<a id="sym-338139"></a>

## UE::UAF::TTransformArrayAoS::DiagnosticCheck_IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 239 · function

```
void UE::UAF::TTransformArrayAoS::DiagnosticCheck_IsValid() const
```

AST · строки 239–246

```
241 Вызывает DiagnosticCheckNaN_All()
242 Если (!IsValid())
244   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA is not valid"))
```

<a id="sym-338140"></a>

## UE::UAF::TTransformArraySoA::TTransformArraySoA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 279 · function

```
UE::UAF::TTransformArraySoA::TTransformArraySoA()
```

Передаёт управление UpdateViews с аргументами nullptr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает UpdateViews(nullptr, 0)
```

<a id="sym-338141"></a>

## UE::UAF::TTransformArraySoA::TTransformArraySoA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 285 · function

```
UE::UAF::TTransformArraySoA::TTransformArraySoA(int NumTransforms,bool bSetIdentity=true,bool bAdditiveIdentity=false)
```

AST · строки 285–293

```
287 Вызывает SetNum(NumTransforms)
289 Если (bSetIdentity)
291   Вызывает SetIdentity(bAdditiveIdentity)
```

<a id="sym-338142"></a>

## UE::UAF::TTransformArraySoA::~TTransformArraySoA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 295 · prototype

```
UE::UAF::TTransformArraySoA::~TTransformArraySoA()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338143"></a>

## UE::UAF::TTransformArraySoA::TTransformArraySoA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 297 · function

```
UE::UAF::TTransformArraySoA::TTransformArraySoA(const TTransformArraySoA & Other)
```

AST · строки 297–304

```
299 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CopyTransforms_SoA)
301 Записывает в AllocatedMemory значение Other.AllocatedMemory
303 Вызывает UpdateViews(AllocatedMemory.GetData(), Other.Num())
```

<a id="sym-338144"></a>

## UE::UAF::TTransformArraySoA::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 306 · function

```
TTransformArraySoA & UE::UAF::TTransformArraySoA::operator =(const TTransformArraySoA & Other)
```

Границы Ctags · строки 306–315

```
308 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CopyTransforms_SoA)
310 Записывает в AllocatedMemory значение Other.AllocatedMemory
312 Вызывает UpdateViews(AllocatedMemory.GetData(), Other.Num())
314 Возвращает *this
```

<a id="sym-338145"></a>

## UE::UAF::TTransformArraySoA::TTransformArraySoA

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 317 · function

```
UE::UAF::TTransformArraySoA::TTransformArraySoA(TTransformArraySoA && Other)
```

Передаёт управление Swap с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает Swap(*this, Other)
```

<a id="sym-338146"></a>

## UE::UAF::TTransformArraySoA::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 322 · function

```
TTransformArraySoA & UE::UAF::TTransformArraySoA::operator =(TTransformArraySoA && Other)
```

Границы Ctags · строки 322–326

```
324 Вызывает Swap(*this, Other)
325 Возвращает *this
```

<a id="sym-338147"></a>

## UE::UAF::TTransformArraySoA::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 328 · function

```
bool UE::UAF::TTransformArraySoA::IsEmpty() const
```

AST · строки 328–331

```
330 Возвращает Num() == 0
```

<a id="sym-338148"></a>

## UE::UAF::TTransformArraySoA::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 333 · function

```
void UE::UAF::TTransformArraySoA::Empty(int32 Slack=0)
```

AST · строки 333–338

```
335 Объявляет — const int32 Padding = Slack != 0 ? PaddingSize : 0;
336 Вызывает AllocatedMemory.Empty(Slack + Padding)
337 Вызывает UpdateViews(AllocatedMemory.GetData(), 0)
```

<a id="sym-338149"></a>

## UE::UAF::TTransformArraySoA::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 340 · function

```
void UE::UAF::TTransformArraySoA::Reset(int32 NumTransforms)
```

AST · строки 340–344

```
342 Объявляет — const int32 Padding = NumTransforms != 0 ? PaddingSize : 0;
343 Вызывает AllocatedMemory.Reset(NumTransforms * TransformSize + Padding)
```

<a id="sym-338150"></a>

## UE::UAF::TTransformArraySoA::SetNum

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 346 · function

```
void UE::UAF::TTransformArraySoA::SetNum(int32 NumTransforms,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 346–352

```
348 Объявляет — const int32 Padding = NumTransforms != 0 ? PaddingSize : 0;
349 Вызывает AllocatedMemory.SetNum(NumTransforms * TransformSize + Padding, AllowShrinking)
351 Вызывает UpdateViews(AllocatedMemory.GetData(), NumTransforms)
```

<a id="sym-338151"></a>

## UE::UAF::TTransformArraySoA::SetNumUninitialized

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 354 · function

```
void UE::UAF::TTransformArraySoA::SetNumUninitialized(int32 NumTransforms,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 354–360

```
356 Объявляет — const int32 Padding = NumTransforms != 0 ? PaddingSize : 0;
357 Вызывает AllocatedMemory.SetNumUninitialized(NumTransforms * TransformSize + Padding, AllowShrinking)
359 Вызывает UpdateViews(AllocatedMemory.GetData(), NumTransforms)
```

<a id="sym-338152"></a>

## UE::UAF::TTransformArraySoA::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 362 · function

```
void UE::UAF::TTransformArraySoA::SetIdentity(bool bAdditiveIdentity=false)
```

AST · строки 362–367

```
364 Вызывает std::fill(Translations.begin(), Translations.end(), FVector::ZeroVector)
365 Вызывает std::fill(Rotations.begin(), Rotations.end(), FQuat::Identity)
366 Вызывает std::fill(Scales3D.begin(), Scales3D.end(), bAdditiveIdentity ? FVector::ZeroVector : FVector::OneVector)
```

<a id="sym-338153"></a>

## UE::UAF::TTransformArraySoA::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 369 · function

```
void UE::UAF::TTransformArraySoA::CopyTransforms(const TTransformArraySoA & Other,int32 Index,int32 NumTransforms)
```

AST · строки 369–379

```
371 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CopyTransforms_SoA)
373 Вызывает check(Index < Num() && Index < Other.Num())
374 Вызывает check(Index + (NumTransforms - 1) < Num() && Index + (NumTransforms - 1) < Other.Num())
376 Вызывает std::copy(Other.Translations.begin() + Index, Other.Translations.begin() + (Index + NumTransforms), Translations.begin())
377 Вызывает std::copy(Other.Rotations.begin() + Index, Other.Rotations.begin() + (Index + NumTransforms), Rotations.begin())
378 Вызывает std::copy(Other.Scales3D.begin() + Index, Other.Scales3D.begin() + (Index + NumTransforms), Scales3D.begin())
```

<a id="sym-338154"></a>

## UE::UAF::TTransformArraySoA::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 381 · function

```
void UE::UAF::TTransformArraySoA::CopyTransforms(const FTransformArraySoAConstView & Other,int32 Index,int32 NumTransforms)
```

AST · строки 381–391

```
383 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CopyTransforms_SoA)
385 Вызывает check(Index < Num() && Index < Other.Num())
386 Вызывает check(Index + (NumTransforms - 1) < Num() && Index + (NumTransforms - 1) < Other.Num())
388 Вызывает std::copy(Other.Translations.begin() + Index, Other.Translations.begin() + (Index + NumTransforms), Translations.begin())
389 Вызывает std::copy(Other.Rotations.begin() + Index, Other.Rotations.begin() + (Index + NumTransforms), Rotations.begin())
390 Вызывает std::copy(Other.Scales3D.begin() + Index, Other.Scales3D.begin() + (Index + NumTransforms), Scales3D.begin())
```

<a id="sym-338155"></a>

## UE::UAF::TTransformArraySoA::Blend

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 394 · function

```
void UE::UAF::TTransformArraySoA::Blend(const TTransformArraySoA & AtomArray1,const TTransformArraySoA & AtomArray2,float BlendWeight)
```

AST с фрагментами · строки 394–481

```
396 Если (FMath::Abs(BlendWeight) <= ZERO_ANIMWEIGHT_THRESH)
400   Вызывает CopyTransforms(AtomArray1, 0, Num())
402 Иначе
402   Если (FMath::Abs(BlendWeight - 1.0f) <= ZERO_ANIMWEIGHT_THRESH)
406     Вызывает CopyTransforms(AtomArray2, 0, Num())
408   Иначе
410     Объявляет — const int32 NumTransforms = Num();
412     Ветка препроцессора — #if ANIM_ENABLE_POINTER_ITERATION
413       Операция — using TransformVectorRegister = TVectorRegisterType<double>;
416       Вызывает check(AtomArray1.Translations.Num() == Translations.Num() && AtomArray1.Rotations.Num() == Rotations.Num() && AtomArray1.Scales3D.Num() == Scales3D.Num())
417       Вызывает check(AtomArray2.Translations.Num() == Translations.Num() && AtomArray2.Rotations.Num() == Rotations.Num() && AtomArray2.Scales3D.Num() == Scales3D.Num())
419       Объявляет — const FVector* RESTRICT Translations1 = AtomArray1.Translations.GetData();
420       Объявляет — const FVector* RESTRICT Translations1End = AtomArray1.Translations.GetData() + NumTransforms;
421       Объявляет — const FVector* RESTRICT Translations2 = AtomArray2.Translations.GetData();
422       Операция — FVector* RESTRICT TranslationsResult = Translations.GetData()
423       Цикл — for (; Translations1 != Translations1End; ++Translations1, ++Translations2, ++TranslationsResult)
425         Записывает в *TranslationsResult значение FMath::Lerp(*Translations1, *Translations2, BlendWeight)
428       Объявляет — const FQuat* RESTRICT Rotations1 = AtomArray1.Rotations.GetData();
429       Объявляет — const FQuat* RESTRICT Rotations1End = AtomArray1.Rotations.GetData() + NumTransforms;
430       Объявляет — const FQuat* RESTRICT Rotations2 = AtomArray2.Rotations.GetData();
431       Операция — FQuat* RESTRICT RotationsResult = Rotations.GetData()
432       Цикл — for (; Rotations1 != Rotations1End; ++Rotations1, ++Rotations2, ++RotationsResult)
440         Записывает в *RotationsResult значение FQuat::FastLerp(*Rotations1, *Rotations2, BlendWeight).GetNormalized()
443       Объявляет — const FVector* RESTRICT Scales3D1 = AtomArray1.Scales3D.GetData();
444       Объявляет — const FVector* RESTRICT Scales3D1End = AtomArray1.Scales3D.GetData() + NumTransforms;
445       Объявляет — const FVector* RESTRICT Scales3D2 = AtomArray2.Scales3D.GetData();
446       Операция — FVector* RESTRICT Scales3DResult = Scales3D.GetData()
447       Цикл — for (; Scales3D1 != Scales3D1End; ++Scales3D1, ++Scales3D2, ++Scales3DResult)
449         Записывает в *Scales3DResult значение FMath::Lerp(*Scales3D1, *Scales3D2, BlendWeight)
451       Ветка препроцессора — #else
453         Объявляет — const TArrayView<FVector>& Translations1 = AtomArray1.Translations;
454         Объявляет — const TArrayView<FVector>& Translations2 = AtomArray2.Translations;
455         Цикл — for (int32 i = 0; i < NumTransforms; ++i)
457           Записывает в Translations[i] значение FMath::Lerp(Translations1[i], Translations2[i], BlendWeight)
459         Объявляет — const TArrayView<FQuat>& Rotations1 = AtomArray1.Rotations;
460         Объявляет — const TArrayView<FQuat>& Rotations2 = AtomArray2.Rotations;
461         Цикл — for (int32 i = 0; i < NumTransforms; ++i)
468           Записывает в Rotations[i] значение FQuat::FastLerp(Rotations1[i], Rotations2[i], BlendWeight).GetNormalized()
470         Объявляет — const TArrayView<FVector>& Scales3D1 = AtomArray1.Scales3D;
471         Объявляет — const TArrayView<FVector>& Scales3D2 = AtomArray2.Scales3D;
472         Цикл — for (int32 i = 0; i < NumTransforms; ++i)
474           Записывает в Scales3D[i] значение FMath::Lerp(Scales3D1[i], Scales3D2[i], BlendWeight)
479     Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-338156"></a>

## UE::UAF::TTransformArraySoA::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 483 · function

```
int32 UE::UAF::TTransformArraySoA::Num() const
```

Возвращает результат Translations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает Translations.Num()
```

<a id="sym-338157"></a>

## UE::UAF::TTransformArraySoA::operator [] 

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 488 · function

```
FTransformSoAAdapter UE::UAF::TTransformArraySoA::operator [] (int Index)
```

Возвращает результат FTransformSoAAdapter с аргументами Rotations[Index], Translations[Index], Scales3D[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает FTransformSoAAdapter(Rotations[Index], Translations[Index], Scales3D[Index])
```

<a id="sym-338158"></a>

## UE::UAF::TTransformArraySoA::operator [] 

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 493 · function

```
const FTransformSoAAdapterConst UE::UAF::TTransformArraySoA::operator [] (int Index) const
```

Возвращает результат FTransformSoAAdapterConst с аргументами Rotations[Index], Translations[Index], Scales3D[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает FTransformSoAAdapterConst(Rotations[Index], Translations[Index], Scales3D[Index])
```

<a id="sym-338159"></a>

## UE::UAF::TTransformArraySoA::GetView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 498 · function

```
FTransformArraySoAView UE::UAF::TTransformArraySoA::GetView()
```

AST · строки 498–505

```
500 Объявляет — FTransformArraySoAView View;
501 Записывает в View.Translations значение Translations
502 Записывает в View.Rotations значение Rotations
503 Записывает в View.Scales3D значение Scales3D
504 Возвращает View
```

<a id="sym-338160"></a>

## UE::UAF::TTransformArraySoA::GetConstView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 507 · function

```
FTransformArraySoAConstView UE::UAF::TTransformArraySoA::GetConstView() const
```

AST · строки 507–514

```
509 Объявляет — FTransformArraySoAConstView View;
510 Записывает в View.Translations значение Translations
511 Записывает в View.Rotations значение Rotations
512 Записывает в View.Scales3D значение Scales3D
513 Возвращает View
```

<a id="sym-338161"></a>

## UE::UAF::TTransformArraySoA::ContainsNaN

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 516 · function

```
bool UE::UAF::TTransformArraySoA::ContainsNaN() const
```

AST · строки 516–541

```
518 Перебор — for (const FQuat& Rotation : Rotations)
520   Если (Rotation.ContainsNaN())
522     Возвращает true
525 Перебор — for (const FVector& Translation : Translations)
527   Если (Translation.ContainsNaN())
529     Возвращает true
532 Перебор — for (const FVector& Scale3D : Scales3D)
534   Если (Scale3D.ContainsNaN())
536     Возвращает true
540 Возвращает false
```

<a id="sym-338162"></a>

## UE::UAF::TTransformArraySoA::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 543 · function

```
bool UE::UAF::TTransformArraySoA::IsValid() const
```

AST · строки 543–559

```
545 Если (ContainsNaN())
547   Возвращает false
550 Перебор — for (const FQuat& Rotation : Rotations)
552   Если (Rotation.IsNormalized() == false)
554     Возвращает false
558 Возвращает true
```

<a id="sym-338163"></a>

## UE::UAF::TTransformArraySoA::DebugFill

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 562 · function

```
void UE::UAF::TTransformArraySoA::DebugFill()
```

AST · строки 562–565

```
564 Вызывает FMemory::Memset(AllocatedMemory.GetData(), 0xCD, AllocatedMemory.Num())
```

<a id="sym-338164"></a>

## UE::UAF::TTransformArraySoA::UpdateViews

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 570 · function

```
void UE::UAF::TTransformArraySoA::UpdateViews(uint8 * Memory,int32 NumTransforms)
```

AST · строки 570–588

```
572 Если (NumTransforms > 0)
574   Записывает в Rotations значение TArrayView<FQuat>((FQuat*)(Memory), NumTransforms)
576   Объявляет — const int32 TranslationsOffset = sizeof(FQuat) * NumTransforms;
577   Записывает в Translations значение TArrayView<FVector>((FVector*)(Memory + TranslationsOffset), NumTransforms)
579   Объявляет — const int32 Scales3DOffset = TranslationsOffset + sizeof(FVector) * NumTransforms;
580   Записывает в Scales3D значение TArrayView<FVector>((FVector*)(Memory + Scales3DOffset), NumTransforms)
582 Иначе
584   Записывает в Rotations значение TArrayView<FQuat>()
585   Записывает в Translations значение TArrayView<FVector>()
586   Записывает в Scales3D значение TArrayView<FVector>()
```

<a id="sym-338165"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Scale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 591 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Scale3D(const FVector & Scale3D)
```

AST · строки 591–597

```
593 Если (Scale3D.ContainsNaN())
595   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Scale3D contains NaN"))
```

<a id="sym-338166"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Translate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 599 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Translate(const FVector & Translation)
```

AST · строки 599–605

```
601 Если (Translation.ContainsNaN())
603   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Translation contains NaN"))
```

<a id="sym-338167"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Rotate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 607 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Rotate(const FQuat & Rotation)
```

AST · строки 607–613

```
609 Если (Rotation.ContainsNaN())
611   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA Rotation contains NaN"))
```

<a id="sym-338168"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_All

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 615 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_All() const
```

AST · строки 615–629

```
617 Перебор — for (const FQuat& Rotation : Rotations)
619   Вызывает DiagnosticCheckNaN_Rotate(Rotation)
621 Перебор — for (const FVector& Translation : Translations)
623   Вызывает DiagnosticCheckNaN_Translate(Translation)
625 Перебор — for (const FVector& Scale3D : Scales3D)
627   Вызывает DiagnosticCheckNaN_Scale3D(Scale3D)
```

<a id="sym-338169"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheck_IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 631 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheck_IsValid() const
```

AST · строки 631–638

```
633 Вызывает DiagnosticCheckNaN_All()
634 Если (!IsValid())
636   Вызывает logOrEnsureNanError(TEXT("TTransformArraySoA is not valid"))
```

<a id="sym-338170"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Translate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 641 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Translate(const FVector & Translation)
```

AST · строки 641–641

```
641 Пустое тело функции.
```

<a id="sym-338171"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Rotate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 642 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Rotate(const FQuat & Rotation)
```

AST · строки 642–642

```
642 Пустое тело функции.
```

<a id="sym-338172"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Scale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 643 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_Scale3D(const FVector & Scale3D)
```

AST · строки 643–643

```
643 Пустое тело функции.
```

<a id="sym-338173"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_All

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 644 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheckNaN_All() const
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-338174"></a>

## UE::UAF::TTransformArraySoA::DiagnosticCheck_IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArray.h, строка 645 · function

```
void UE::UAF::TTransformArraySoA::DiagnosticCheck_IsValid() const
```

AST · строки 645–645

```
645 Пустое тело функции.
```

<a id="sym-338175"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 12 · prototype

```
void UE::UAF::SetIdentity(const FTransformArrayAoSView & Dest,bool bIsAdditive)
```

[Разбор связанной реализации](symbols-0337.md#sym-336841)

Комментарий исходника

```
Sets the identity (regular or additive) over the whole destination array
```

<a id="sym-338176"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 13 · prototype

```
void UE::UAF::SetIdentity(const FTransformArrayAoSView & Dest,bool bIsAdditive,int32 StartIndex,int32 NumTransformsToSet)
```

[Разбор связанной реализации](symbols-0337.md#sym-336842)

<a id="sym-338177"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 14 · prototype

```
void UE::UAF::SetIdentity(const FTransformArraySoAView & Dest,bool bIsAdditive)
```

[Разбор связанной реализации](symbols-0337.md#sym-336862)

<a id="sym-338178"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 15 · prototype

```
void UE::UAF::SetIdentity(const FTransformArraySoAView & Dest,bool bIsAdditive,int32 StartIndex,int32 NumTransformsToSet)
```

[Разбор связанной реализации](symbols-0337.md#sym-336863)

<a id="sym-338179"></a>

## UE::UAF::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 19 · prototype

```
void UE::UAF::CopyTransforms(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,int32 StartIndex=0,int32 NumToCopy=-1)
```

[Разбор связанной реализации](symbols-0337.md#sym-336843)

Комментарий исходника

```
Copies the specified number of transforms from a source into a destination starting at the specified start index
If NumToCopy is -1, we copy until the end
```

<a id="sym-338180"></a>

## UE::UAF::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 20 · prototype

```
void UE::UAF::CopyTransforms(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,int32 StartIndex=0,int32 NumToCopy=-1)
```

[Разбор связанной реализации](symbols-0337.md#sym-336864)

<a id="sym-338181"></a>

## UE::UAF::NormalizeRotations

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 23 · prototype

```
void UE::UAF::NormalizeRotations(const FTransformArrayAoSView & Input)
```

[Разбор связанной реализации](symbols-0337.md#sym-336844)

Комментарий исходника

```
Normalizes rotations in input transform view
```

<a id="sym-338182"></a>

## UE::UAF::NormalizeRotations

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 24 · prototype

```
void UE::UAF::NormalizeRotations(const FTransformArraySoAView & Input)
```

[Разбор связанной реализации](symbols-0337.md#sym-336865)

<a id="sym-338183"></a>

## UE::UAF::ConvertPoseLocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 27 · prototype

```
void UE::UAF::ConvertPoseLocalToMeshRotation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336845)

Комментарий исходника

```
Convert a pose from local space to mesh space (rotations only)
```

<a id="sym-338184"></a>

## UE::UAF::ConvertPoseLocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 28 · prototype

```
void UE::UAF::ConvertPoseLocalToMeshRotation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336866)

<a id="sym-338185"></a>

## UE::UAF::ConvertPoseMeshToLocalRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 31 · prototype

```
void UE::UAF::ConvertPoseMeshToLocalRotation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336846)

Комментарий исходника

```
Convert a pose from mesh space to local space (rotations only)
```

<a id="sym-338186"></a>

## UE::UAF::ConvertPoseMeshToLocalRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 32 · prototype

```
void UE::UAF::ConvertPoseMeshToLocalRotation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336867)

<a id="sym-338187"></a>

## UE::UAF::ConvertPoseLocalToMeshRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 35 · prototype

```
void UE::UAF::ConvertPoseLocalToMeshRotationTranslation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336847)

Комментарий исходника

```
Convert a pose from local space to mesh space (rotation and translation only)
```

<a id="sym-338188"></a>

## UE::UAF::ConvertPoseLocalToMeshRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 36 · prototype

```
void UE::UAF::ConvertPoseLocalToMeshRotationTranslation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336868)

<a id="sym-338189"></a>

## UE::UAF::ConvertPoseMeshToLocalRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 39 · prototype

```
void UE::UAF::ConvertPoseMeshToLocalRotationTranslation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336848)

Комментарий исходника

```
Convert a pose from mesh space to local space (rotation and translation only)
```

<a id="sym-338190"></a>

## UE::UAF::ConvertPoseMeshToLocalRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 40 · prototype

```
void UE::UAF::ConvertPoseMeshToLocalRotationTranslation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

[Разбор связанной реализации](symbols-0337.md#sym-336869)

<a id="sym-338191"></a>

## UE::UAF::BlendWithIdentityAndAccumulate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 46 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulate(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const float BlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336849)

Комментарий исходника

```
The additive transform view is blended with the additive identity using the provided blend weight
We then accumulate the resulting transforms on top of the base transforms
Delta = Blend(Identity, Additive, BlendWeight)
Base.Accumulate(Delta);
```

<a id="sym-338192"></a>

## UE::UAF::BlendWithIdentityAndAccumulate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 47 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulate(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const float BlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336870)

<a id="sym-338193"></a>

## UE::UAF::BlendWithIdentityAndAccumulateMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 50 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulateMesh(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const float BlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336850)

Комментарий исходника

```
Performs a BlendWithIdentityAndAccumulate in mesh space, result is in local space
```

<a id="sym-338194"></a>

## UE::UAF::BlendWithIdentityAndAccumulateMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 53 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulateMesh(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const float BlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336871)

<a id="sym-338195"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 58 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

Комментарий исходника

```
@TODO: AoS version is untested because AoS currently does not compile in UAF.
```

<a id="sym-338196"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 60 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336872)

<a id="sym-338197"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 65 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

Комментарий исходника

```
Performs a BlendWithIdentityAndAccumulatePerBoneWeight in mesh space, result is in local space
@TODO: AoS version is untested because AoS currently does not compile in UAF.
```

<a id="sym-338198"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 69 · prototype

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336873)

Комментарий исходника

```
Performs a BlendWithIdentityAndAccumulatePerBoneWeight in mesh space, result is in local space
```

<a id="sym-338199"></a>

## UE::UAF::BlendOverwriteWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 75 · prototype

```
void UE::UAF::BlendOverwriteWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const float ScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336853)

Комментарий исходника

```
The source transforms are scaled by the provided weight and the result is written in the destination
Dest = Source * ScaleWeight
```

<a id="sym-338200"></a>

## UE::UAF::BlendOverwriteWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 76 · prototype

```
void UE::UAF::BlendOverwriteWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const float ScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336874)

<a id="sym-338201"></a>

## UE::UAF::BlendAddWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 80 · prototype

```
void UE::UAF::BlendAddWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const float ScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336854)

Комментарий исходника

```
The source transforms are scaled by the provided weight and the result is added to the destination
Dest = Dest + (Source * ScaleWeight)
```

<a id="sym-338202"></a>

## UE::UAF::BlendAddWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 81 · prototype

```
void UE::UAF::BlendAddWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const float ScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336875)

<a id="sym-338203"></a>

## UE::UAF::BlendOverwritePerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 86 · prototype

```
void UE::UAF::BlendOverwritePerBoneWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight,const bool bInvert=false)
```

[Разбор связанной реализации](symbols-0337.md#sym-336855)

Комментарий исходника

```
The source transforms are scaled by the provided per bone weight and the result is written in the destination
If bInvert is set, the bone weights are set to (1 - weight), DefaultScaleWeight remains unchanged, i.e. it is not inverted
Dest = Source * (WeightIndex != INDEX_NONE ? Weights[WeightIndex] : DefaultScaleWeight)
```

<a id="sym-338204"></a>

## UE::UAF::BlendOverwritePerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 89 · prototype

```
void UE::UAF::BlendOverwritePerBoneWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight,const bool bInvert=false)
```

[Разбор связанной реализации](symbols-0337.md#sym-336876)

<a id="sym-338205"></a>

## UE::UAF::BlendAddPerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 95 · prototype

```
void UE::UAF::BlendAddPerBoneWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336856)

Комментарий исходника

```
The source transforms are scaled by the provided per bone weight and the result is added to the destination
Dest = Dest + (Source * (WeightIndex != INDEX_NONE ? Weights[WeightIndex] : DefaultScaleWeight))
```

<a id="sym-338206"></a>

## UE::UAF::BlendAddPerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 98 · prototype

```
void UE::UAF::BlendAddPerBoneWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight)
```

[Разбор связанной реализации](symbols-0337.md#sym-336877)

<a id="sym-338207"></a>

## UE::UAF::ConvertToAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 104 · prototype

```
void UE::UAF::ConvertToAdditive(const FTransformArrayAoSConstView & Input,const FTransformArrayAoSConstView & Base,const FTransformArrayAoSView & Output)
```

[Разбор связанной реализации](symbols-0337.md#sym-336857)

Комментарий исходника

```
Convert Input into an Additive Pose, by doing Output = Input - Base
@TODO: AoS version is untested because AoS currently does not compile in UAF.
```

<a id="sym-338208"></a>

## UE::UAF::ConvertToAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayOperations.h, строка 105 · prototype

```
void UE::UAF::ConvertToAdditive(const FTransformArraySoAConstView & Input,const FTransformArraySoAConstView & Base,const FTransformArraySoAView & Output)
```

[Разбор связанной реализации](symbols-0337.md#sym-336878)

<a id="sym-338209"></a>

## UE::UAF::TTransformSoAAdapter::TTransformSoAAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 17 · function

```
UE::UAF::TTransformSoAAdapter::TTransformSoAAdapter(RotationType & InRotation,TranslationType & InTranslation,ScaleType & InScale3D)
```

AST · строки 17–22

```
18 Инициализирует — : Rotation(InRotation) , Translation(InTranslation) , Scale3D(InScale3D)
21 Пустое тело функции.
```

<a id="sym-338210"></a>

## UE::UAF::TTransformSoAAdapter::GetRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 24 · function

```
RotationType & UE::UAF::TTransformSoAAdapter::GetRotation() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Rotation
```

<a id="sym-338211"></a>

## UE::UAF::TTransformSoAAdapter::SetRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 29 · function

```
void UE::UAF::TTransformSoAAdapter::SetRotation(const FQuat & InRotation)
```

Выполняет присваивание Rotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в Rotation значение InRotation
```

<a id="sym-338212"></a>

## UE::UAF::TTransformSoAAdapter::GetTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 34 · function

```
TranslationType & UE::UAF::TTransformSoAAdapter::GetTranslation() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Translation
```

<a id="sym-338213"></a>

## UE::UAF::TTransformSoAAdapter::SetTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 39 · function

```
void UE::UAF::TTransformSoAAdapter::SetTranslation(const FVector & InTranslation)
```

Выполняет присваивание Translation из InTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Translation значение InTranslation
```

<a id="sym-338214"></a>

## UE::UAF::TTransformSoAAdapter::GetScale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 44 · function

```
ScaleType & UE::UAF::TTransformSoAAdapter::GetScale3D() const
```

Границы Ctags · строки 44–47

```
46 Возвращает Scale3D
```

<a id="sym-338215"></a>

## UE::UAF::TTransformSoAAdapter::SetScale3D

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 49 · function

```
void UE::UAF::TTransformSoAAdapter::SetScale3D(const FVector & InScale3D)
```

Выполняет присваивание Scale3D из InScale3D. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в Scale3D значение InScale3D
```

<a id="sym-338216"></a>

## UE::UAF::TTransformSoAAdapter::operator FTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 54 · function

```
UE::UAF::TTransformSoAAdapter::operator FTransform()
```

Возвращает результат FTransform с аргументами Rotation, Translation, Scale3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–57

```
56 Возвращает FTransform(Rotation, Translation, Scale3D)
```

<a id="sym-338217"></a>

## UE::UAF::TTransformSoAAdapter::operator FTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 59 · function

```
UE::UAF::TTransformSoAAdapter::operator FTransform() const
```

Возвращает результат FTransform с аргументами Rotation, Translation, Scale3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает FTransform(Rotation, Translation, Scale3D)
```

<a id="sym-338218"></a>

## UE::UAF::TTransformSoAAdapter::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 64 · function

```
void UE::UAF::TTransformSoAAdapter::operator =(const FTransform & Transform)
```

AST · строки 64–69

```
66 Записывает в Rotation значение Transform.GetRotation()
67 Записывает в Translation значение Transform.GetTranslation()
68 Записывает в Scale3D значение Transform.GetScale3D()
```

<a id="sym-338219"></a>

## UE::UAF::TTransformSoAAdapter::ScaleTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 71 · function

```
void UE::UAF::TTransformSoAAdapter::ScaleTranslation(const FVector::FReal & Scale)
```

AST · строки 71–75

```
73 Обновляет Translation операцией *= с Scale
```

<a id="sym-338220"></a>

## UE::UAF::TTransformSoAAdapter::NormalizeRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 77 · function

```
void UE::UAF::TTransformSoAAdapter::NormalizeRotation()
```

Передаёт управление Rotation.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
79 Вызывает Rotation.Normalize()
```

<a id="sym-338221"></a>

## UE::UAF::FTransformArraySoAView::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 96 · function

```
bool UE::UAF::FTransformArraySoAView::IsEmpty() const
```

Возвращает результат Rotations.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает Rotations.IsEmpty()
```

<a id="sym-338222"></a>

## UE::UAF::FTransformArraySoAView::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 97 · function

```
int32 UE::UAF::FTransformArraySoAView::Num() const
```

Возвращает результат Rotations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает Rotations.Num()
```

<a id="sym-338223"></a>

## UE::UAF::FTransformArraySoAView::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 99 · function

```
FTransformSoAAdapter UE::UAF::FTransformArraySoAView::operator [](int32 Index)
```

Возвращает результат FTransformSoAAdapter с аргументами Rotations[Index], Translations[Index], Scales3D[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FTransformSoAAdapter(Rotations[Index], Translations[Index], Scales3D[Index])
```

<a id="sym-338224"></a>

## UE::UAF::FTransformArraySoAView::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 104 · function

```
const FTransformSoAAdapterConst UE::UAF::FTransformArraySoAView::operator [](int32 Index) const
```

Возвращает результат FTransformSoAAdapterConst с аргументами Rotations[Index], Translations[Index], Scales3D[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FTransformSoAAdapterConst(Rotations[Index], Translations[Index], Scales3D[Index])
```

<a id="sym-338225"></a>

## UE::UAF::FTransformArraySoAView::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 109 · function

```
bool UE::UAF::FTransformArraySoAView::IsValid() const
```

AST · строки 109–136

```
111 Перебор — for (const FQuat& Rotation : Rotations)
113   Если (Rotation.ContainsNaN() || !Rotation.IsNormalized())
115     Возвращает false
119 Перебор — for (const FVector& Translation : Translations)
121   Если (Translation.ContainsNaN())
123     Возвращает false
127 Перебор — for (const FVector& Scale3D : Scales3D)
129   Если (Scale3D.ContainsNaN())
131     Возвращает false
135 Возвращает true
```

<a id="sym-338226"></a>

## UE::UAF::FTransformArraySoAConstView::FTransformArraySoAConstView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 145 · prototype

```
UE::UAF::FTransformArraySoAConstView::FTransformArraySoAConstView()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338227"></a>

## UE::UAF::FTransformArraySoAConstView::FTransformArraySoAConstView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 146 · function

```
UE::UAF::FTransformArraySoAConstView::FTransformArraySoAConstView(const FTransformArraySoAView & Other)
```

AST · строки 146–150

```
147 Инициализирует — : Translations(Other.Translations) , Rotations(Other.Rotations) , Scales3D(Other.Scales3D)
150 Пустое тело функции.
```

<a id="sym-338228"></a>

## UE::UAF::FTransformArraySoAConstView::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 152 · function

```
bool UE::UAF::FTransformArraySoAConstView::IsEmpty() const
```

Возвращает результат Rotations.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает Rotations.IsEmpty()
```

<a id="sym-338229"></a>

## UE::UAF::FTransformArraySoAConstView::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 153 · function

```
int32 UE::UAF::FTransformArraySoAConstView::Num() const
```

Возвращает результат Rotations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Rotations.Num()
```

<a id="sym-338230"></a>

## UE::UAF::FTransformArraySoAConstView::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 155 · function

```
const FTransformSoAAdapterConst UE::UAF::FTransformArraySoAConstView::operator [](int32 Index) const
```

Возвращает результат FTransformSoAAdapterConst с аргументами Rotations[Index], Translations[Index], Scales3D[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FTransformSoAAdapterConst(Rotations[Index], Translations[Index], Scales3D[Index])
```

<a id="sym-338231"></a>

## UE::UAF::FTransformArraySoAConstView::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/TransformArrayView.h, строка 160 · function

```
bool UE::UAF::FTransformArraySoAConstView::IsValid() const
```

AST · строки 160–187

```
162 Перебор — for (const FQuat& Rotation : Rotations)
164   Если (Rotation.ContainsNaN() || !Rotation.IsNormalized())
166     Возвращает false
170 Перебор — for (const FVector& Translation : Translations)
172   Если (Translation.ContainsNaN())
174     Возвращает false
178 Перебор — for (const FVector& Scale3D : Scales3D)
180   Если (Scale3D.ContainsNaN())
182     Возвращает false
186 Возвращает true
```

<a id="sym-338232"></a>

## UAbstractSkeletonLabelBinding::BindBoneToLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 36 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::BindBoneToLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName BoneName,const FName Label)
```

[Разбор связанной реализации](symbols-0337.md#sym-336879)

<a id="sym-338233"></a>

## UAbstractSkeletonLabelBinding::UnbindBoneFromLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 38 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::UnbindBoneFromLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName BoneName,const FName Label)
```

[Разбор связанной реализации](symbols-0337.md#sym-336880)

<a id="sym-338234"></a>

## UAbstractSkeletonLabelBinding::AddLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 40 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::AddLabelCollection(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection)
```

[Разбор связанной реализации](symbols-0337.md#sym-336882)

<a id="sym-338235"></a>

## UAbstractSkeletonLabelBinding::RemoveLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 42 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::RemoveLabelCollection(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection)
```

[Разбор связанной реализации](symbols-0337.md#sym-336883)

<a id="sym-338236"></a>

## UAbstractSkeletonLabelBinding::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 44 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::SetSkeleton(const TObjectPtr<USkeleton> InSkeleton)
```

[Разбор связанной реализации](symbols-0337.md#sym-336885)

<a id="sym-338237"></a>

## UAbstractSkeletonLabelBinding::IsLabelBound

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 48 · prototype

```
UE_API bool UAbstractSkeletonLabelBinding::IsLabelBound(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName LabelName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336886)

<a id="sym-338238"></a>

## UAbstractSkeletonLabelBinding::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 50 · prototype

```
UE_API FName UAbstractSkeletonLabelBinding::GetLabelBinding(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName LabelName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336888)

<a id="sym-338239"></a>

## UAbstractSkeletonLabelBinding::GetLabelBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 52 · prototype

```
UE_API TConstArrayView<FAbstractSkeleton_LabelBinding> UAbstractSkeletonLabelBinding::GetLabelBindings() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336890)

<a id="sym-338240"></a>

## UAbstractSkeletonLabelBinding::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 54 · prototype

```
UE_API TObjectPtr<USkeleton> UAbstractSkeletonLabelBinding::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336891)

<a id="sym-338241"></a>

## UAbstractSkeletonLabelBinding::GetLabelCollections

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.h, строка 56 · prototype

```
UE_API TConstArrayView<TObjectPtr<const UAbstractSkeletonLabelCollection>> UAbstractSkeletonLabelBinding::GetLabelCollections() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336892)

<a id="sym-338242"></a>

## UAbstractSkeletonLabelCollection::AddLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 18 · prototype

```
UE_API bool UAbstractSkeletonLabelCollection::AddLabel(const FName InLabel)
```

[Разбор связанной реализации](symbols-0337.md#sym-336893)

<a id="sym-338243"></a>

## UAbstractSkeletonLabelCollection::RenameLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 20 · prototype

```
UE_API bool UAbstractSkeletonLabelCollection::RenameLabel(const FName InOldLabel,const FName InNewLabel)
```

[Разбор связанной реализации](symbols-0337.md#sym-336894)

<a id="sym-338244"></a>

## UAbstractSkeletonLabelCollection::RemoveLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 22 · prototype

```
UE_API bool UAbstractSkeletonLabelCollection::RemoveLabel(const FName InLabel)
```

[Разбор связанной реализации](symbols-0337.md#sym-336895)

<a id="sym-338245"></a>

## UAbstractSkeletonLabelCollection::GetMutableLabels

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 24 · prototype

```
UE_API TArray<FName> & UAbstractSkeletonLabelCollection::GetMutableLabels()
```

[Разбор связанной реализации](symbols-0337.md#sym-336896)

<a id="sym-338246"></a>

## UAbstractSkeletonLabelCollection::HasLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 27 · prototype

```
UE_API bool UAbstractSkeletonLabelCollection::HasLabel(const FName InLabel) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336897)

<a id="sym-338247"></a>

## UAbstractSkeletonLabelCollection::GetLabels

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.h, строка 29 · prototype

```
UE_API TConstArrayView<FName> UAbstractSkeletonLabelCollection::GetLabels() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336898)

<a id="sym-338248"></a>

## UAbstractSkeletonSetBinding::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 51 · prototype

```
void UAbstractSkeletonSetBinding::PostLoad()
```

[Разбор связанной реализации](symbols-0337.md#sym-336899)

Комментарий исходника

```
UObject implementation
```

<a id="sym-338249"></a>

## UAbstractSkeletonSetBinding::GetPreloadDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 52 · prototype

```
void UAbstractSkeletonSetBinding::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0337.md#sym-336900)

<a id="sym-338250"></a>

## UAbstractSkeletonSetBinding::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 54 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::SetSkeleton(const TObjectPtr<USkeleton> InSkeleton)
```

[Разбор связанной реализации](symbols-0337.md#sym-336931)

<a id="sym-338251"></a>

## UAbstractSkeletonSetBinding::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 56 · prototype

```
UE_API TObjectPtr<USkeleton> UAbstractSkeletonSetBinding::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336932)

<a id="sym-338252"></a>

## UAbstractSkeletonSetBinding::SetSetCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 58 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::SetSetCollection(const TObjectPtr<UAbstractSkeletonSetCollection> InSetCollection)
```

[Разбор связанной реализации](symbols-0337.md#sym-336933)

<a id="sym-338253"></a>

## UAbstractSkeletonSetBinding::GetSetCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 60 · prototype

```
UE_API TObjectPtr<const UAbstractSkeletonSetCollection> UAbstractSkeletonSetBinding::GetSetCollection() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336934)

<a id="sym-338254"></a>

## UAbstractSkeletonSetBinding::AddBoneToSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 64 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::AddBoneToSet(const FName BoneName,const FName SetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336901)

<a id="sym-338255"></a>

## UAbstractSkeletonSetBinding::RemoveBoneFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 66 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::RemoveBoneFromSet(const FName BoneName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336902)

<a id="sym-338256"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 68 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::IsBoneInSet(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336904)

<a id="sym-338257"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 70 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::IsBoneInSet(const FName BoneName,const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336906)

<a id="sym-338258"></a>

## UAbstractSkeletonSetBinding::GetBoneSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 73 · prototype

```
UE_API FName UAbstractSkeletonSetBinding::GetBoneSet(const FName BoneName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336908)

Комментарий исходника

```
Returns the name of the set that the provided bone is in or NAME_None if bone is unbound.
```

<a id="sym-338259"></a>

## UAbstractSkeletonSetBinding::GetBoneBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 75 · prototype

```
UE_API const TConstArrayView<FAbstractSkeleton_BoneBinding> UAbstractSkeletonSetBinding::GetBoneBindings() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336910)

<a id="sym-338260"></a>

## UAbstractSkeletonSetBinding::AddDefaultAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 80 · prototype

```
UE_API void UAbstractSkeletonSetBinding::AddDefaultAttributes()
```

[Разбор связанной реализации](symbols-0337.md#sym-336911)

Комментарий исходника

```
Adds all the default attributes that should always be present
```

<a id="sym-338261"></a>

## UAbstractSkeletonSetBinding::AddAttributeToSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 82 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::AddAttributeToSet(const FAnimationAttributeIdentifier Attribute,const FName SetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336912)

<a id="sym-338262"></a>

## UAbstractSkeletonSetBinding::RemoveAttributeFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 89 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::RemoveAttributeFromSet(const FAnimationAttributeIdentifier Attribute)
```

[Разбор связанной реализации](symbols-0337.md#sym-336914)

Комментарий исходника

```
Note this function does two different things depending on the type of attribute provided.
If the attribute is bound then it is unbound from its set. This does not remove it from the
set binding and instead just assigns it to the NANE_None set.
If the attribute is unbound then it is completely removed from the set binding.
TODO: This function needs to be changed to avoid confusion
```

<a id="sym-338263"></a>

## UAbstractSkeletonSetBinding::RemoveAllFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 92 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::RemoveAllFromSet(const FName SetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336916)

Комментарий исходника

```
Unbinds all attributes bound to a set. Returns whether or not any attributes were removed.
```

<a id="sym-338264"></a>

## UAbstractSkeletonSetBinding::ContainsAttribute

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 96 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::ContainsAttribute(const FName AttributeName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336919)

Комментарий исходника

```
Returns if an attribute with the given name is currently stored in this set binding.
Note that an attribute existing does not mean it is bound to a set.
```

<a id="sym-338265"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 99 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::IsAttributeInSet(const FAnimationAttributeIdentifier Attribute) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336921)

Комментарий исходника

```
Returns true if the provided attribute is in ANY set
```

<a id="sym-338266"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 102 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::IsAttributeInSet(const FAnimationAttributeIdentifier Attribute,const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336923)

Комментарий исходника

```
Returns true if the provided attribute is in the provided set
```

<a id="sym-338267"></a>

## UAbstractSkeletonSetBinding::GetAttributeBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 104 · prototype

```
UE_API const TConstArrayView<FAbstractSkeleton_AttributeBinding> UAbstractSkeletonSetBinding::GetAttributeBindings() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336925)

<a id="sym-338268"></a>

## UAbstractSkeletonSetBinding::RegisterOnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 107 · prototype

```
UE_API FDelegateHandle UAbstractSkeletonSetBinding::RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate && InDelegate)
```

[Разбор связанной реализации](symbols-0337.md#sym-336937)

<a id="sym-338269"></a>

## UAbstractSkeletonSetBinding::UnregisterOnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 108 · prototype

```
UE_API bool UAbstractSkeletonSetBinding::UnregisterOnBindingsChanged(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0337.md#sym-336938)

<a id="sym-338270"></a>

## UAbstractSkeletonSetBinding::OnSkeletonChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 113 · prototype

```
void UAbstractSkeletonSetBinding::OnSkeletonChanged()
```

[Разбор связанной реализации](symbols-0337.md#sym-336935)

<a id="sym-338271"></a>

## UAbstractSkeletonSetBinding::OnSetCollectionChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 115 · prototype

```
void UAbstractSkeletonSetBinding::OnSetCollectionChanged()
```

[Разбор связанной реализации](symbols-0337.md#sym-336936)

<a id="sym-338272"></a>

## UAbstractSkeletonSetBinding::FilterOrphanedBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 119 · prototype

```
void UAbstractSkeletonSetBinding::FilterOrphanedBindings()
```

[Разбор связанной реализации](symbols-0337.md#sym-336928)

Комментарий исходника

```
If a change is made to the set collection while we are loaded/unloaded we need
to remove any bindings that are bound to invalid sets
```

<a id="sym-338273"></a>

## UAbstractSkeletonSetBinding::OnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 123 · prototype

```
void UAbstractSkeletonSetBinding::OnBindingsChanged()
```

[Разбор связанной реализации](symbols-0337.md#sym-336926)

Комментарий исходника

```
Called internally whenever a change is made to the attribute bindings (bones + attributes)
```

<a id="sym-338274"></a>

## UAbstractSkeletonSetBinding::RebuildBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.h, строка 125 · prototype

```
void UAbstractSkeletonSetBinding::RebuildBindingData()
```

[Разбор связанной реализации](symbols-0337.md#sym-336927)

<a id="sym-338275"></a>

## UAbstractSkeletonSetCollection::AddSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 29 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::AddSet(const FName SetName,const FName ParentSetName=NAME_None)
```

[Разбор связанной реализации](symbols-0337.md#sym-336939)

<a id="sym-338276"></a>

## UAbstractSkeletonSetCollection::HasSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 31 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::HasSet(const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336940)

<a id="sym-338277"></a>

## UAbstractSkeletonSetCollection::RenameSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 33 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::RenameSet(const FName OldSetName,const FName NewSetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336941)

<a id="sym-338278"></a>

## UAbstractSkeletonSetCollection::RemoveSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 36 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::RemoveSet(const FName SetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336942)

Комментарий исходника

```
Removes this set and moves its children to this set's parent
```

<a id="sym-338279"></a>

## UAbstractSkeletonSetCollection::ReparentSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 38 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::ReparentSet(const FName SetName,const FName NewParentName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336943)

<a id="sym-338280"></a>

## UAbstractSkeletonSetCollection::GetSetHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 41 · prototype

```
UE_API const TArrayView<const FAbstractSkeletonSet> UAbstractSkeletonSetCollection::GetSetHierarchy() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336945)

Комментарий исходника

```
Returns the sets in this set collection sorted topologically
```

<a id="sym-338281"></a>

## UAbstractSkeletonSetCollection::GetParentSetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 43 · prototype

```
FName UAbstractSkeletonSetCollection::GetParentSetName(const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336944)

<a id="sym-338282"></a>

## UAbstractSkeletonSetCollection::IsDescendantOf

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 47 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::IsDescendantOf(const FName SetName,const FName AncestorSetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336948)

Комментарий исходника

```
Returns true if SetName is a descendant of AncestorSetName.
This is for strict descendants, i.e. a set is not a descendant of itself.
```

<a id="sym-338283"></a>

## UAbstractSkeletonSetCollection::RegisterOnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 50 · prototype

```
UE_API FDelegateHandle UAbstractSkeletonSetCollection::RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate && InDelegate)
```

[Разбор связанной реализации](symbols-0337.md#sym-336952)

<a id="sym-338284"></a>

## UAbstractSkeletonSetCollection::UnregisterOnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 51 · prototype

```
UE_API bool UAbstractSkeletonSetCollection::UnregisterOnSetsChanged(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0337.md#sym-336953)

<a id="sym-338285"></a>

## UAbstractSkeletonSetCollection::IsValidSetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 55 · prototype

```
bool UAbstractSkeletonSetCollection::IsValidSetName(const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336946)

<a id="sym-338286"></a>

## UAbstractSkeletonSetCollection::GetSetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 57 · prototype

```
int32 UAbstractSkeletonSetCollection::GetSetIndex(const FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336947)

<a id="sym-338287"></a>

## UAbstractSkeletonSetCollection::SortSetHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 59 · prototype

```
void UAbstractSkeletonSetCollection::SortSetHierarchy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336949)

<a id="sym-338288"></a>

## UAbstractSkeletonSetCollection::GetSetRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.h, строка 61 · prototype

```
FAbstractSkeletonSet & UAbstractSkeletonSetCollection::GetSetRef(const FName SetName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336951)

<a id="sym-338289"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::FNamedSetIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 31 · function

```
UE_FORCEINLINE_HINT UE::UAF::FAttributeBindingData::FNamedSetIterator::FNamedSetIterator(const NamedSetMapType & NamedSetMap)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-338290"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 36 · function

```
UE_FORCEINLINE_HINT FNamedSetIterator & UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ++()
```

Границы Ctags · строки 36–40

```
38 Операция — ++Iterator
39 Возвращает *this
```

<a id="sym-338291"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 43 · function

```
UE_FORCEINLINE_HINT UE::UAF::FAttributeBindingData::FNamedSetIterator::operator bool() const
```

Границы Ctags · строки 43–46

```
45 Возвращает !!Iterator
```

<a id="sym-338292"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 48 · function

```
UE_FORCEINLINE_HINT bool UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ==(const FNamedSetIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Iterator и правого операнда Rhs.Iterator.

AST · строки 48–51

```
50 Возвращает Iterator == Rhs.Iterator
```

<a id="sym-338293"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 52 · function

```
UE_FORCEINLINE_HINT bool UE::UAF::FAttributeBindingData::FNamedSetIterator::operator !=(const FNamedSetIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Iterator и правого операнда Rhs.Iterator.

AST · строки 52–55

```
54 Возвращает Iterator != Rhs.Iterator
```

<a id="sym-338294"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator *

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 57 · function

```
UE_FORCEINLINE_HINT FAttributeNamedSetPtr UE::UAF::FAttributeBindingData::FNamedSetIterator::operator *() const
```

AST · строки 57–60

```
59 Возвращает FAttributeNamedSetPtr(Iterator.Value(), true)
```

<a id="sym-338295"></a>

## UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ->

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 62 · function

```
UE_FORCEINLINE_HINT const FAttributeNamedSet * UE::UAF::FAttributeBindingData::FNamedSetIterator::operator ->() const
```

Возвращает результат Iterator.Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Iterator.Value()
```

<a id="sym-338296"></a>

## UE::UAF::FAttributeBindingData::NumNamedSets

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 72 · prototype

```
UE_API int32 UE::UAF::FAttributeBindingData::NumNamedSets() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336961)

Комментарий исходника

```
Returns the number of named sets, O(1)
```

<a id="sym-338297"></a>

## UE::UAF::FAttributeBindingData::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 75 · prototype

```
UE_API int32 UE::UAF::FAttributeBindingData::NumLODs() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336962)

Комментарий исходника

```
Returns the number of LODs, O(1)
```

<a id="sym-338298"></a>

## UE::UAF::FAttributeBindingData::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 78 · prototype

```
UE_API bool UE::UAF::FAttributeBindingData::IsEmpty() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336963)

Комментарий исходника

```
Returns whether or not this binding is empty, O(1)
```

<a id="sym-338299"></a>

## UE::UAF::FAttributeBindingData::NumAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 82 · prototype

```
UE_API int32 UE::UAF::FAttributeBindingData::NumAttributes(UScriptStruct * AttributeType) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336964)

Комментарий исходника

```
Returns the number of attributes of the specified type, O(1)
Note that some attributes might not be part of any named/typed sets
```

<a id="sym-338300"></a>

## UE::UAF::FAttributeBindingData::FindNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 86 · prototype

```
UE_API FAttributeNamedSetPtr UE::UAF::FAttributeBindingData::FindNamedSet(FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336965)

Комментарий исходника

```
Returns the named set with the specified name, O(logN)
Returns null if no set with that name is found
```

<a id="sym-338301"></a>

## UE::UAF::FAttributeBindingData::CreateNamedSetIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 89 · function

```
UE_FORCEINLINE_HINT FNamedSetIterator UE::UAF::FAttributeBindingData::CreateNamedSetIterator() const
```

Возвращает результат FNamedSetIterator с аргументами NamedSetMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает FNamedSetIterator(NamedSetMap)
```

<a id="sym-338302"></a>

## UE::UAF::FAttributeBindingData::FindBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 93 · prototype

```
UE_API FAttributeBindingIndex UE::UAF::FAttributeBindingData::FindBindingIndex(FName AttributeName,UScriptStruct * AttributeType) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336966)

Комментарий исходника

```
Returns the attribute binding index for the specified attribute, O(N)
Returns an invalid index if the attribute isn't found
```

<a id="sym-338303"></a>

## UE::UAF::FAttributeBindingData::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 96 · prototype

```
UE_API FPoseValueBundlePtr UE::UAF::FAttributeBindingData::GetDefaultAttributeValues(FName SetName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336967)

Комментарий исходника

```
Returns a collection of the default attribute values for the specified named set
```

<a id="sym-338304"></a>

## UE::UAF::FAttributeBindingData::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 99 · prototype

```
UE_API uint32 UE::UAF::FAttributeBindingData::Release() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336968)

Комментарий исходника

```
UE::Private::FQueryableRefCountedObject API
```

<a id="sym-338305"></a>

## UE::UAF::FAttributeBindingData::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 102 · prototype

```
UE::UAF::FAttributeBindingData::UE_NONCOPYABLE(FAttributeBindingData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338306"></a>

## UE::UAF::FAttributeBindingData::FAttributeBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 104 · prototype

```
UE::UAF::FAttributeBindingData::FAttributeBindingData(TNonNullPtr<const UAbstractSkeletonSetBinding> Binding,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336960)

<a id="sym-338307"></a>

## UE::UAF::FAttributeBindingData::ResetInternalReferences

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 105 · prototype

```
void UE::UAF::FAttributeBindingData::ResetInternalReferences()
```

[Разбор связанной реализации](symbols-0337.md#sym-336969)

<a id="sym-338308"></a>

## UE::UAF::MakeAttributeBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingData.h, строка 143 · prototype

```
UE_API FAttributeBindingDataPtr UE::UAF::MakeAttributeBindingData(TNonNullPtr<const UAbstractSkeletonSetBinding> Binding,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336970)

Комментарий исходника

```
Creates a new attribute binding data instance from the specified binding
Returns null if the binding isn't valid
```

<a id="sym-338309"></a>

## UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 19 · prototype

```
UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-338310"></a>

## UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 20 · prototype

```
UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding)
```

[Разбор связанной реализации](symbols-0337.md#sym-336972)

<a id="sym-338311"></a>

## UE::UAF::Private::FSetBindingAttributeBindingDataCache::GetOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 22 · prototype

```
FAttributeBindingDataPtr UE::UAF::Private::FSetBindingAttributeBindingDataCache::GetOrAdd(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336973)

<a id="sym-338312"></a>

## UE::UAF::FAttributeBindingDataCache::GetOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 39 · prototype

```
UE_API FAttributeBindingDataPtr UE::UAF::FAttributeBindingDataCache::GetOrAdd(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336974)

<a id="sym-338313"></a>

## UE::UAF::FAttributeBindingDataCache::ResetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 41 · prototype

```
UE_API void UE::UAF::FAttributeBindingDataCache::ResetSetBinding(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding)
```

[Разбор связанной реализации](symbols-0337.md#sym-336975)

<a id="sym-338314"></a>

## UE::UAF::FAttributeBindingDataCache::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingDataCache.h, строка 42 · prototype

```
UE_API void UE::UAF::FAttributeBindingDataCache::Reset()
```

[Разбор связанной реализации](symbols-0337.md#sym-336976)

<a id="sym-338315"></a>

## UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingIndex.h, строка 15 · prototype

```
UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338316"></a>

## UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingIndex.h, строка 18 · function

```
UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex(int32 InAttributeBindingIndex)
```

Выполняет присваивание BoneIndex из InAttributeBindingIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–18

```
18 Записывает в BoneIndex значение InAttributeBindingIndex
```

<a id="sym-338317"></a>

## UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingIndex.h, строка 21 · function

```
UE::UAF::FAttributeBindingIndex::FAttributeBindingIndex(FSkeletonPoseBoneIndex SkeletonBoneIndex)
```

AST · строки 21–25

```
24 Записывает в BoneIndex значение SkeletonBoneIndex.GetInt()
```

<a id="sym-338318"></a>

## UE::UAF::FAttributeBindingIndex::GetSkeletonBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingIndex.h, строка 28 · function

```
FSkeletonPoseBoneIndex UE::UAF::FAttributeBindingIndex::GetSkeletonBoneIndex() const
```

Возвращает результат FSkeletonPoseBoneIndex с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–32

```
31 Возвращает FSkeletonPoseBoneIndex(BoneIndex)
```

<a id="sym-338319"></a>

## UE::UAF::FAttributeBindingIndex::operator FSkeletonPoseBoneIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeBindingIndex.h, строка 35 · function

```
UE::UAF::FAttributeBindingIndex::operator FSkeletonPoseBoneIndex() const
```

Возвращает результат FSkeletonPoseBoneIndex с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–39

```
38 Возвращает FSkeletonPoseBoneIndex(BoneIndex)
```

<a id="sym-338320"></a>

## UE::UAF::FAttributeDescription::FAttributeDescription

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeDescription.h, строка 24 · prototype

```
UE::UAF::FAttributeDescription::FAttributeDescription()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338321"></a>

## UE::UAF::FAttributeDescription::FAttributeDescription

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeDescription.h, строка 26 · function

```
UE::UAF::FAttributeDescription::FAttributeDescription(FName InName,FName InParentName,UScriptStruct * InType,int32 InLOD)
```

AST · строки 26–32

```
27 Инициализирует — : Name(InName) , ParentName(InParentName) , Type(InType) , LOD(InLOD)
31 Пустое тело функции.
```

<a id="sym-338322"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::FTypedSetIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 27 · function

```
UE_FORCEINLINE_HINT UE::UAF::FAttributeNamedSet::FTypedSetIterator::FTypedSetIterator(const TypedSetMapType & TypedSetMap)
```

Границы Ctags · строки 27–30

```
29 Пустое тело функции.
```

<a id="sym-338323"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 32 · function

```
UE_FORCEINLINE_HINT FTypedSetIterator & UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ++()
```

Границы Ctags · строки 32–36

```
34 Операция — ++Iterator
35 Возвращает *this
```

<a id="sym-338324"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 39 · function

```
UE_FORCEINLINE_HINT UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator bool() const
```

Границы Ctags · строки 39–42

```
41 Возвращает !!Iterator
```

<a id="sym-338325"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 44 · function

```
UE_FORCEINLINE_HINT bool UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ==(const FTypedSetIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Iterator и правого операнда Rhs.Iterator.

AST · строки 44–47

```
46 Возвращает Iterator == Rhs.Iterator
```

<a id="sym-338326"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 48 · function

```
UE_FORCEINLINE_HINT bool UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator !=(const FTypedSetIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Iterator и правого операнда Rhs.Iterator.

AST · строки 48–51

```
50 Возвращает Iterator != Rhs.Iterator
```

<a id="sym-338327"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator *

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 53 · function

```
UE_FORCEINLINE_HINT FAttributeTypedSetPtr UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator *() const
```

AST · строки 53–56

```
55 Возвращает FAttributeTypedSetPtr(Iterator.Value(), true)
```

<a id="sym-338328"></a>

## UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ->

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 58 · function

```
UE_FORCEINLINE_HINT const FAttributeTypedSet * UE::UAF::FAttributeNamedSet::FTypedSetIterator::operator ->() const
```

Возвращает результат Iterator.Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Iterator.Value()
```

<a id="sym-338329"></a>

## UE::UAF::FAttributeNamedSet::GetBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 68 · prototype

```
UE_API FAttributeBindingDataPtr UE::UAF::FAttributeNamedSet::GetBindingData() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336978)

Комментарий исходника

```
Returns the owning binding data this named set is part of
```

<a id="sym-338330"></a>

## UE::UAF::FAttributeNamedSet::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 71 · prototype

```
UE_API FName UE::UAF::FAttributeNamedSet::GetName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336979)

Комментарий исходника

```
Returns the name of this set, O(1)
```

<a id="sym-338331"></a>

## UE::UAF::FAttributeNamedSet::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 74 · prototype

```
UE_API int32 UE::UAF::FAttributeNamedSet::GetLOD() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336980)

Комментарий исходника

```
Returns the LOD of this set, O(1)
```

<a id="sym-338332"></a>

## UE::UAF::FAttributeNamedSet::NumTypedSets

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 77 · prototype

```
UE_API int32 UE::UAF::FAttributeNamedSet::NumTypedSets() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336981)

Комментарий исходника

```
Returns the number of typed sets within this set, O(1)
```

<a id="sym-338333"></a>

## UE::UAF::FAttributeNamedSet::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 80 · prototype

```
UE_API int32 UE::UAF::FAttributeNamedSet::NumLODs() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336982)

Комментарий исходника

```
Returns the number of distinct LODs in this set, O(1)
```

<a id="sym-338334"></a>

## UE::UAF::FAttributeNamedSet::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 83 · prototype

```
UE_API bool UE::UAF::FAttributeNamedSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336983)

Комментарий исходника

```
Returns whether or not this set is empty, O(1)
```

<a id="sym-338335"></a>

## UE::UAF::FAttributeNamedSet::FindTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 87 · prototype

```
FAttributeTypedSetPtr UE::UAF::FAttributeNamedSet::FindTypedSet() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338345)

Комментарий исходника

```
Returns the typed set associated with the specified type, O(logN)
```

<a id="sym-338336"></a>

## UE::UAF::FAttributeNamedSet::FindTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 90 · prototype

```
UE_API FAttributeTypedSetPtr UE::UAF::FAttributeNamedSet::FindTypedSet(UScriptStruct * Type) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336984)

Комментарий исходника

```
Returns the typed set associated with the specified type, O(logN)
```

<a id="sym-338337"></a>

## UE::UAF::FAttributeNamedSet::AtLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 94 · prototype

```
UE_API FAttributeNamedSetPtr UE::UAF::FAttributeNamedSet::AtLOD(int32 LOD) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336985)

Комментарий исходника

```
Returns this named set at the specified LOD, O(1)
Returns null if the LOD specified is invalid
```

<a id="sym-338338"></a>

## UE::UAF::FAttributeNamedSet::CreateTypedSetIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 97 · function

```
UE_FORCEINLINE_HINT FTypedSetIterator UE::UAF::FAttributeNamedSet::CreateTypedSetIterator() const
```

Возвращает результат FTypedSetIterator с аргументами TypedSetMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FTypedSetIterator(TypedSetMap)
```

<a id="sym-338339"></a>

## UE::UAF::FAttributeNamedSet::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 100 · prototype

```
UE_API FPoseValueBundlePtr UE::UAF::FAttributeNamedSet::GetDefaultAttributeValues() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336986)

Комментарий исходника

```
Returns a collection of the default attribute values for this named set
```

<a id="sym-338340"></a>

## UE::UAF::FAttributeNamedSet::AddRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 103 · prototype

```
UE_API void UE::UAF::FAttributeNamedSet::AddRef() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336987)

Комментарий исходника

```
Reference counting API
```

<a id="sym-338341"></a>

## UE::UAF::FAttributeNamedSet::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 104 · prototype

```
UE_API uint32 UE::UAF::FAttributeNamedSet::Release() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336988)

<a id="sym-338342"></a>

## UE::UAF::FAttributeNamedSet::GetRefCount

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 105 · prototype

```
UE_API uint32 UE::UAF::FAttributeNamedSet::GetRefCount() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336989)

<a id="sym-338343"></a>

## UE::UAF::FAttributeNamedSet::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 108 · prototype

```
UE::UAF::FAttributeNamedSet::UE_NONCOPYABLE(FAttributeNamedSet)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338344"></a>

## UE::UAF::FAttributeNamedSet::FAttributeNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 110 · prototype

```
UE::UAF::FAttributeNamedSet::FAttributeNamedSet()
```

[Разбор связанной реализации](symbols-0337.md#sym-336977)

<a id="sym-338345"></a>

## UE::UAF::FAttributeNamedSet::FindTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeNamedSet.h, строка 135 · function

```
FAttributeTypedSetPtr UE::UAF::FAttributeNamedSet::FindTypedSet() const
```

AST · строки 135–138

```
137 Возвращает FindTypedSet(AttributeType::StaticStruct())
```

<a id="sym-338346"></a>

## UE::UAF::FAttributeSetIndex::FAttributeSetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetIndex.h, строка 15 · prototype

```
UE::UAF::FAttributeSetIndex::FAttributeSetIndex()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338347"></a>

## UE::UAF::FAttributeSetIndex::FAttributeSetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetIndex.h, строка 18 · function

```
UE::UAF::FAttributeSetIndex::FAttributeSetIndex(int32 InAttributeIndex)
```

Выполняет присваивание BoneIndex из InAttributeIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–18

```
18 Записывает в BoneIndex значение InAttributeIndex
```

<a id="sym-338348"></a>

## UE::UAF::FAttributeSetKey::FAttributeSetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 26 · prototype

```
UE::UAF::FAttributeSetKey::FAttributeSetKey()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338349"></a>

## UE::UAF::FAttributeSetKey::FAttributeSetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 27 · function

```
UE::UAF::FAttributeSetKey::FAttributeSetKey(const FAttributeSetKey & Other)
```

AST · строки 27–27

```
27 Инициализирует — : Value(Other.Value)
27 Пустое тело функции.
```

<a id="sym-338350"></a>

## UE::UAF::FAttributeSetKey::FAttributeSetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 28 · function

```
UE::UAF::FAttributeSetKey::FAttributeSetKey(FAttributeSetKey && Other)
```

AST · строки 28–28

```
28 Инициализирует — : Value(Other.Value)
28 Пустое тело функции.
```

<a id="sym-338351"></a>

## UE::UAF::FAttributeSetKey::FAttributeSetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 30 · prototype

```
UE_API UE::UAF::FAttributeSetKey::FAttributeSetKey(FAttributeBindingIndex BindingIndex,FAttributeBindingIndex ParentBindingIndex,int32 LOD)
```

[Разбор связанной реализации](symbols-0337.md#sym-336990)

<a id="sym-338352"></a>

## UE::UAF::FAttributeSetKey::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 32 · function

```
bool UE::UAF::FAttributeSetKey::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 32–32

```
32 Возвращает Value != 0
```

<a id="sym-338353"></a>

## UE::UAF::FAttributeSetKey::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 34 · function

```
int32 UE::UAF::FAttributeSetKey::GetLOD() const
```

AST · строки 34–34

```
34 Возвращает static_cast<int32>((Value >> kLODShift) & kLODMask)
```

<a id="sym-338354"></a>

## UE::UAF::FAttributeSetKey::GetBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 35 · function

```
FAttributeBindingIndex UE::UAF::FAttributeSetKey::GetBindingIndex() const
```

AST · строки 35–35

```
35 Возвращает FAttributeBindingIndex(static_cast<uint32>(Value & kIndexMask) - 1)
```

<a id="sym-338355"></a>

## UE::UAF::FAttributeSetKey::GetParentBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 36 · function

```
FAttributeBindingIndex UE::UAF::FAttributeSetKey::GetParentBindingIndex() const
```

AST · строки 36–36

```
36 Возвращает FAttributeBindingIndex(static_cast<uint32>((Value >> kParentIndexShift) & kIndexMask) - 1)
```

<a id="sym-338356"></a>

## UE::UAF::FAttributeSetKey::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 38 · function

```
FAttributeSetKey & UE::UAF::FAttributeSetKey::operator =(const FAttributeSetKey & Rhs)
```

Границы Ctags · строки 38–38

```
38 Записывает в Value значение Rhs.Value
38 Возвращает *this
```

<a id="sym-338357"></a>

## UE::UAF::FAttributeSetKey::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 39 · function

```
FAttributeSetKey & UE::UAF::FAttributeSetKey::operator =(FAttributeSetKey && Rhs)
```

Границы Ctags · строки 39–39

```
39 Записывает в Value значение Rhs.Value
39 Возвращает *this
```

<a id="sym-338358"></a>

## UE::UAF::FAttributeSetKey::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 41 · function

```
UE::UAF::FAttributeSetKey::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает IsValid()
```

<a id="sym-338359"></a>

## UE::UAF::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 43 · function

```
uint32 UE::UAF::GetTypeHash(FAttributeSetKey SetKey)
```

Возвращает результат GetTypeHash с аргументами SetKey.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает GetTypeHash(SetKey.Value)
```

<a id="sym-338360"></a>

## UE::UAF::FAttributeSetKey::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 46 · function

```
bool UE::UAF::FAttributeSetKey::operator ==(FAttributeSetKey Rhs) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Rhs.Value.

AST · строки 46–46

```
46 Возвращает Value == Rhs.Value
```

<a id="sym-338361"></a>

## UE::UAF::FAttributeSetKey::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 47 · function

```
bool UE::UAF::FAttributeSetKey::operator !=(FAttributeSetKey Rhs) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Rhs.Value.

AST · строки 47–47

```
47 Возвращает Value != Rhs.Value
```

<a id="sym-338362"></a>

## UE::UAF::FAttributeSetKey::operator >

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 48 · function

```
bool UE::UAF::FAttributeSetKey::operator >(FAttributeSetKey Rhs) const
```

Результат определяет оператор > для левого операнда Value и правого операнда Rhs.Value.

AST · строки 48–48

```
48 Возвращает Value > Rhs.Value
```

<a id="sym-338363"></a>

## UE::UAF::FAttributeSetKey::operator >=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 49 · function

```
bool UE::UAF::FAttributeSetKey::operator >=(FAttributeSetKey Rhs) const
```

Результат определяет оператор >= для левого операнда Value и правого операнда Rhs.Value.

AST · строки 49–49

```
49 Возвращает Value >= Rhs.Value
```

<a id="sym-338364"></a>

## UE::UAF::FAttributeSetKey::operator <

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 50 · function

```
bool UE::UAF::FAttributeSetKey::operator <(FAttributeSetKey Rhs) const
```

Результат определяет оператор < для левого операнда Value и правого операнда Rhs.Value.

AST · строки 50–50

```
50 Возвращает Value < Rhs.Value
```

<a id="sym-338365"></a>

## UE::UAF::FAttributeSetKey::operator <=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeSetKey.h, строка 51 · function

```
bool UE::UAF::FAttributeSetKey::operator <=(FAttributeSetKey Rhs) const
```

Результат определяет оператор <= для левого операнда Value и правого операнда Rhs.Value.

AST · строки 51–51

```
51 Возвращает Value <= Rhs.Value
```

<a id="sym-338366"></a>

## UE::UAF::FAttributeTypedSet::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 26 · prototype

```
UE::UAF::FAttributeTypedSet::UE_NONCOPYABLE(FAttributeTypedSet)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338367"></a>

## UE::UAF::FAttributeTypedSet::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 29 · prototype

```
UE_API FAttributeNamedSetPtr UE::UAF::FAttributeTypedSet::GetNamedSet() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336992)

Комментарий исходника

```
Returns the named set this typed set is part of
```

<a id="sym-338368"></a>

## UE::UAF::FAttributeTypedSet::GetBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 32 · prototype

```
UE_API FAttributeBindingDataPtr UE::UAF::FAttributeTypedSet::GetBindingData() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336993)

Комментарий исходника

```
Returns the owning binding data this typed set is part of
```

<a id="sym-338369"></a>

## UE::UAF::FAttributeTypedSet::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 35 · prototype

```
UE_API UScriptStruct * UE::UAF::FAttributeTypedSet::GetType() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336994)

Комментарий исходника

```
Returns the type of attributes held in this set, O(1)
```

<a id="sym-338370"></a>

## UE::UAF::FAttributeTypedSet::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 38 · prototype

```
UE_API int32 UE::UAF::FAttributeTypedSet::GetLOD() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336995)

Комментарий исходника

```
Returns the LOD of this set, O(1)
```

<a id="sym-338371"></a>

## UE::UAF::FAttributeTypedSet::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 41 · prototype

```
UE_API int32 UE::UAF::FAttributeTypedSet::Num() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336996)

Комментарий исходника

```
Returns the number of attributes in this set, O(1)
```

<a id="sym-338372"></a>

## UE::UAF::FAttributeTypedSet::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 44 · prototype

```
UE_API int32 UE::UAF::FAttributeTypedSet::NumLODs() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336997)

Комментарий исходника

```
Returns the number of distinct LODs in this set, O(1)
```

<a id="sym-338373"></a>

## UE::UAF::FAttributeTypedSet::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 47 · prototype

```
UE_API bool UE::UAF::FAttributeTypedSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336998)

Комментарий исходника

```
Returns whether or not this set is empty, O(1)
```

<a id="sym-338374"></a>

## UE::UAF::FAttributeTypedSet::AtLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 51 · prototype

```
UE_API FAttributeTypedSetPtr UE::UAF::FAttributeTypedSet::AtLOD(int32 LOD) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336999)

Комментарий исходника

```
Returns the typed set of the same type at the specified LOD, O(1)
Returns null if the LOD specified is invalid
```

<a id="sym-338375"></a>

## UE::UAF::FAttributeTypedSet::FindKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 55 · prototype

```
UE_API FAttributeSetKey UE::UAF::FAttributeTypedSet::FindKey(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-337000)

Комментарий исходника

```
Searches for an attribute set key using an attribute name, O(logN)
Returns an invalid key if the attribute isn't found within the set
```

<a id="sym-338376"></a>

## UE::UAF::FAttributeTypedSet::FindName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 59 · prototype

```
UE_API FName UE::UAF::FAttributeTypedSet::FindName(FAttributeSetKey AttributeKey) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337002)

Комментарий исходника

```
Searches for an attribute name using an attribute set key, O(logN)
Returns None if the attribute isn't found within the set
```

<a id="sym-338377"></a>

## UE::UAF::FAttributeTypedSet::FindIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 63 · prototype

```
UE_API FAttributeSetIndex UE::UAF::FAttributeTypedSet::FindIndex(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337003)

Комментарий исходника

```
Searches for an attribute set index using an attribute name, O(logN)
Returns an invalid index if the attribute isn't found within the set
```

<a id="sym-338378"></a>

## UE::UAF::FAttributeTypedSet::FindIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 67 · prototype

```
UE_API FAttributeSetIndex UE::UAF::FAttributeTypedSet::FindIndex(FAttributeSetKey AttributeKey) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337005)

Комментарий исходника

```
Searches for an attribute set index using an attribute set key, O(logN)
Returns an invalid index if the attribute isn't found within the set
```

<a id="sym-338379"></a>

## UE::UAF::FAttributeTypedSet::FindBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 71 · prototype

```
UE_API FAttributeBindingIndex UE::UAF::FAttributeTypedSet::FindBindingIndex(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337006)

Комментарий исходника

```
Searches for an attribute binding index using an attribute name, O(N)
Returns an invalid index if the attribute isn't found within the binding
```

<a id="sym-338380"></a>

## UE::UAF::FAttributeTypedSet::GetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 75 · prototype

```
UE_API FAttributeSetIndex UE::UAF::FAttributeTypedSet::GetIndex(FAttributeBindingIndex BindingIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337007)

Комментарий исходника

```
Retrieve an attribute set index using an attribute binding index, O(1)
Returns an invalid index if the attribute isn't found within the set
```

<a id="sym-338381"></a>

## UE::UAF::FAttributeTypedSet::GetBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 79 · prototype

```
UE_API FAttributeBindingIndex UE::UAF::FAttributeTypedSet::GetBindingIndex(FAttributeSetIndex AttributeIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337008)

Комментарий исходника

```
Retrieve an attribute binding index using an attribute set index, O(1)
Returns an invalid index if the attribute set index is invalid
```

<a id="sym-338382"></a>

## UE::UAF::FAttributeTypedSet::GetParentIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 83 · prototype

```
UE_API FAttributeSetIndex UE::UAF::FAttributeTypedSet::GetParentIndex(FAttributeSetIndex AttributeIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337009)

Комментарий исходника

```
Retrieves the parent attribute index of the specified attribute, O(1)
Returns an invalid index if the child attribute index is invalid or the parent isn't within this set
```

<a id="sym-338383"></a>

## UE::UAF::FAttributeTypedSet::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 87 · prototype

```
UE_API FName UE::UAF::FAttributeTypedSet::GetName(FAttributeSetIndex AttributeIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337010)

Комментарий исходника

```
Retrieve the name of the specified attribute, O(1)
Returns None if the attribute set index is invalid
```

<a id="sym-338384"></a>

## UE::UAF::FAttributeTypedSet::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 91 · prototype

```
UE_API FAttributeSetKey UE::UAF::FAttributeTypedSet::GetKey(FAttributeSetIndex AttributeIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337011)

Комментарий исходника

```
Retrieves the set key of the specified attribute, O(1)
Returns an invalid set key if the attribute set index is invalid
```

<a id="sym-338385"></a>

## UE::UAF::FAttributeTypedSet::AddRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 94 · prototype

```
UE_API void UE::UAF::FAttributeTypedSet::AddRef() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337012)

Комментарий исходника

```
Reference counting API
```

<a id="sym-338386"></a>

## UE::UAF::FAttributeTypedSet::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 95 · prototype

```
UE_API uint32 UE::UAF::FAttributeTypedSet::Release() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337013)

<a id="sym-338387"></a>

## UE::UAF::FAttributeTypedSet::GetRefCount

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 96 · prototype

```
UE_API uint32 UE::UAF::FAttributeTypedSet::GetRefCount() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337014)

<a id="sym-338388"></a>

## UE::UAF::FAttributeTypedSet::FAttributeTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 99 · prototype

```
UE::UAF::FAttributeTypedSet::FAttributeTypedSet()
```

[Разбор связанной реализации](symbols-0337.md#sym-336991)

<a id="sym-338389"></a>

## UE::UAF::FAttributeTypedSet::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 100 · prototype

```
void UE::UAF::FAttributeTypedSet::Init(TConstArrayView<FAttributeDescription> SetAttributes,TConstArrayView<FName> BindingAttributes)
```

[Разбор связанной реализации](symbols-0338.md#sym-337015)

<a id="sym-338390"></a>

## UE::UAF::FAttributeTypedSet::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/AttributeTypedSet.h, строка 101 · prototype

```
void UE::UAF::FAttributeTypedSet::Reset()
```

[Разбор связанной реализации](symbols-0338.md#sym-337018)

<a id="sym-338391"></a>

## UE::UAF::RegisterEngineAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/Attributes/EngineAttributes.h, строка 34 · prototype

```
UE_API void UE::UAF::RegisterEngineAttributes()
```

[Разбор связанной реализации](symbols-0338.md#sym-337019)

Комментарий исходника

```
Handles registration for built-in engine attributes and value types
```

<a id="sym-338392"></a>

## UUAFBlendMask::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 31 · prototype

```
UE_API void UUAFBlendMask::PostLoad()
```

[Разбор связанной реализации](symbols-0338.md#sym-337025)

Комментарий исходника

```
Begin UObject
```

<a id="sym-338393"></a>

## UUAFBlendMask::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 33 · prototype

```
UE_API void UUAFBlendMask::BeginDestroy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337020)

<a id="sym-338394"></a>

## UUAFBlendMask::PreSave

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 34 · prototype

```
UE_API void UUAFBlendMask::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0338.md#sym-337026)

<a id="sym-338395"></a>

## UUAFBlendMask::UpdateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 39 · prototype

```
UE_API void UUAFBlendMask::UpdateHierarchy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337022)

<a id="sym-338396"></a>

## UUAFBlendMask::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 41 · prototype

```
UE_API void UUAFBlendMask::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0338.md#sym-337023)

<a id="sym-338397"></a>

## UUAFBlendMask::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 44 · prototype

```
UE_API TObjectPtr<USkeleton> UUAFBlendMask::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337024)

<a id="sym-338398"></a>

## UUAFBlendMask::GetSkeletonBoneWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 46 · prototype

```
UE_API const FSkeletonBoneWeightArray & UUAFBlendMask::GetSkeletonBoneWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338399"></a>

## UUAFBlendMask::GetSkeletonCurveWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 47 · prototype

```
UE_API const FSkeletonCurveWeightArray & UUAFBlendMask::GetSkeletonCurveWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338400"></a>

## UUAFBlendMask::GetSkeletonAttributeWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 48 · prototype

```
UE_API const FSkeletonAttributeWeightArray & UUAFBlendMask::GetSkeletonAttributeWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338401"></a>

## UUAFBlendMask::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 63 · prototype

```
void UUAFBlendMask::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

[Разбор связанной реализации](symbols-0338.md#sym-337027)

<a id="sym-338402"></a>

## UUAFBlendMask::HandleSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendMask/UAFBlendMask.h, строка 65 · prototype

```
void UUAFBlendMask::HandleSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0338.md#sym-337021)

<a id="sym-338403"></a>

## UUAFBlendProfile::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 42 · prototype

```
UE_API void UUAFBlendProfile::PostLoad()
```

[Разбор связанной реализации](symbols-0338.md#sym-337038)

Комментарий исходника

```
Begin UObject
```

<a id="sym-338404"></a>

## UUAFBlendProfile::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 44 · prototype

```
UE_API void UUAFBlendProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337031)

<a id="sym-338405"></a>

## UUAFBlendProfile::PreSave

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 45 · prototype

```
UE_API void UUAFBlendProfile::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0338.md#sym-337039)

<a id="sym-338406"></a>

## UUAFBlendProfile::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 46 · prototype

```
UE_API void UUAFBlendProfile::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337040)

<a id="sym-338407"></a>

## UUAFBlendProfile::UpdateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 51 · prototype

```
UE_API void UUAFBlendProfile::UpdateHierarchy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337033)

<a id="sym-338408"></a>

## UUAFBlendProfile::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 53 · prototype

```
UE_API void UUAFBlendProfile::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0338.md#sym-337034)

<a id="sym-338409"></a>

## UUAFBlendProfile::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 56 · prototype

```
UE_API TObjectPtr<USkeleton> UUAFBlendProfile::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337035)

<a id="sym-338410"></a>

## UUAFBlendProfile::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 59 · prototype

```
UE_API EUAFBlendProfileType UUAFBlendProfile::GetType() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337036)

Комментарий исходника

```
Returns whether this blend profile is a time-based or weight-based time profile.
```

<a id="sym-338411"></a>

## UUAFBlendProfile::GetEngineType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 64 · prototype

```
UE_API EBlendProfileMode UUAFBlendProfile::GetEngineType() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337037)

Комментарий исходника

```
Similar to GetType but returns the value in terms of the engine blend profile mode.
Used for reusing UBlendProfile engine code for UAF blend profiles.
Will never return EBlendProfileMode::BlendMask.
```

<a id="sym-338412"></a>

## UUAFBlendProfile::GetSkeletonBoneWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 66 · prototype

```
UE_API const FSkeletonBoneWeightArray & UUAFBlendProfile::GetSkeletonBoneWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338413"></a>

## UUAFBlendProfile::GetSkeletonCurveWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 67 · prototype

```
UE_API const FSkeletonCurveWeightArray & UUAFBlendProfile::GetSkeletonCurveWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338414"></a>

## UUAFBlendProfile::GetSkeletonAttributeWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 68 · prototype

```
UE_API const FSkeletonAttributeWeightArray & UUAFBlendProfile::GetSkeletonAttributeWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-338415"></a>

## UUAFBlendProfile::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 86 · prototype

```
void UUAFBlendProfile::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

[Разбор связанной реализации](symbols-0338.md#sym-337041)

<a id="sym-338416"></a>

## UUAFBlendProfile::HandleSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/BlendProfile/UAFBlendProfile.h, строка 88 · prototype

```
void UUAFBlendProfile::HandleSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0338.md#sym-337032)

<a id="sym-338417"></a>

## FUAFAssetData::~FUAFAssetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 24 · function

```
FUAFAssetData::~FUAFAssetData()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-338418"></a>

## FUAFAssetData::Validate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 27 · function

```
bool FUAFAssetData::Validate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-338419"></a>

## FUAFAssetData::GetObjectReferences

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 29 · function

```
void FUAFAssetData::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-338420"></a>

## FUAFAssetData::CompareAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 31 · function

```
bool FUAFAssetData::CompareAsset(const TConstStructView<FUAFAssetData> & Other) const
```

AST · строки 31–31

```
31 Вызывает unimplemented()
31 Возвращает false
```

<a id="sym-338421"></a>

## FUAFAssetData::GetAssetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 33 · function

```
uint32 FUAFAssetData::GetAssetTypeHash() const
```

AST · строки 33–33

```
33 Вызывает unimplemented()
33 Возвращает 0
```

<a id="sym-338422"></a>

## FUAFAssetData::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetData.h, строка 36 · prototype

```
FString FUAFAssetData::GetName() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337045)

<a id="sym-338423"></a>

## UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 27 · prototype

```
TInstancedStruct<FUAFAssetData> UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-0337.md#sym-336408)

Комментарий исходника

```
Create a UAFAssetData object from the supplied Object
```

<a id="sym-338424"></a>

## UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 32 · function

```
TInstancedStruct<TAssetDataType> UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject(const UObject * Object)
```

AST · строки 32–54

```
34 Вызывает check(Object != nullptr)
36 Объявляет — const FInitializerInfo* InitializerInfo = FindAssetInitializer(Object->GetClass());
37 Если (ensureMsgf(InitializerInfo != nullptr, TEXT("Unsupported object type (%s) passed to UAF::FAssetFactory"), *Object->GetClass()->GetFullName()))
40   Если (InitializerInfo->AssetDataType->IsChildOf(TAssetDataType::StaticStruct()))
42     Объявляет — TInstancedStruct<FUAFAssetData> BaseAssetData = InitializerInfo->Initializer(Object);
43     Объявляет — TInstancedStruct<TAssetDataType> DerivedType;
47     Записывает в DerivedType значение MoveTemp(*reinterpret_cast<TInstancedStruct<TAssetDataType>*>(&BaseAssetData))
49     Возвращает DerivedType
53 Возвращает TInstancedStruct<TAssetDataType>()
```

<a id="sym-338425"></a>

## UE::UAF::FAssetDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 64 · function

```
FTopLevelAssetPath UE::UAF::FAssetDataFactory::RegisterAsset(TAssetInitializer<TAssetDataType,TObjectType> && Initializer)
```

AST · строки 64–71

```
66 Операция — static_assert(std::is_base_of_v<FUAFAssetData, TAssetDataType>);
67 Возвращает RegisterAsset(TAssetDataType::StaticStruct(), TObjectType::StaticClass(), [Initializer](const UObject* ObjectIn)->TInstancedStruct<FUAFAssetData> { return TInstancedStruct<TAssetDataType>::Make(Initializer(Cast<TObjectType>(ObjectIn))); })
```

<a id="sym-338426"></a>

## UE::UAF::FAssetDataFactory::RegisterAsset::__anon0f4a78d70102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 68 · function

```
TInstancedStruct<FUAFAssetData> UE::UAF::FAssetDataFactory::RegisterAsset::__anon0f4a78d70102(const UObject* ObjectIn)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [Initializer]
69 Возвращает TInstancedStruct<TAssetDataType>::Make(Initializer(Cast<TObjectType>(ObjectIn)))
```

<a id="sym-338427"></a>

## UE::UAF::FAssetDataFactory::UnregisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 74 · prototype

```
void UE::UAF::FAssetDataFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

[Разбор связанной реализации](symbols-0337.md#sym-336409)

Комментарий исходника

```
Unregister an UAF asset with the factory
```

<a id="sym-338428"></a>

## UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 77 · prototype

```
TArray<UClass * > UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses()
```

[Разбор связанной реализации](symbols-0337.md#sym-336410)

Комментарий исходника

```
Get all registered UClass types
```

<a id="sym-338429"></a>

## UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 80 · prototype

```
TArray<UClass * > UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses(TSubScriptStructOf<FUAFAssetData> BaseAssetType)
```

[Разбор связанной реализации](symbols-0337.md#sym-336411)

Комментарий исходника

```
Get registered UClass types that correspond to a specific baseclass of FUUAFAssetData
```

<a id="sym-338430"></a>

## UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 83 · function

```
TArray<UClass * > UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses()
```

AST · строки 83–87

```
85 Операция — static_assert(std::is_base_of_v<FUAFAssetData, TAssetDataType>);
86 Возвращает GetRegisteredObjectClasses(TAssetDataType::StaticStruct())
```

<a id="sym-338431"></a>

## UE::UAF::FAssetDataFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 95 · function

```
UE::UAF::FAssetDataFactory::FInitializerInfo::FInitializerInfo(TSubScriptStructOf<FUAFAssetData> Type,FAssetInitializer Initializer)
```

AST · строки 95–96

```
96 Инициализирует — : AssetDataType(Type), Initializer(Initializer)
96 Пустое тело функции.
```

<a id="sym-338432"></a>

## UE::UAF::FAssetDataFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 98 · prototype

```
UE::UAF::FAssetDataFactory::FInitializerInfo::FInitializerInfo()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338433"></a>

## UE::UAF::FAssetDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 106 · prototype

```
FTopLevelAssetPath UE::UAF::FAssetDataFactory::RegisterAsset(TSubScriptStructOf<FUAFAssetData> AssetDataType,UClass * ObjectClass,FAssetInitializer && Initializer)
```

[Разбор связанной реализации](symbols-0337.md#sym-336407)

Комментарий исходника

```
Register how to create a FUAFAssetReference from a ObjectClass
```

<a id="sym-338434"></a>

## UE::UAF::FAssetDataFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 107 · prototype

```
const FInitializerInfo * UE::UAF::FAssetDataFactory::FindAssetInitializer(const UClass * Class)
```

Реализация для этой записи пока не установлена.

<a id="sym-338435"></a>

## UE::UAF::FAssetDataFactory::GatherDerivedCompatibleObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFAssetFactory.h, строка 114 · prototype

```
void UE::UAF::FAssetDataFactory::GatherDerivedCompatibleObjectClasses(const UClass * SuperClass,TArray<UClass * > & InOutCompatibleClasses)
```

[Разбор связанной реализации](symbols-0337.md#sym-336412)

Комментарий исходника

```
Helper function to recursively gather all valid non-registered subclasses of SuperClass and add them into InOutCompatibleClasses
Stops each branch at the first subclass that has its own registered initializer in AssetInitializers to avoid adding subclasses that have their
own or closer related registered initializer already
```

<a id="sym-338436"></a>

## UUAFSkeletonUserData::FromSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFSkeletonUserData.h, строка 25 · prototype

```
UE_API UUAFSkeletonUserData * UUAFSkeletonUserData::FromSkeleton(TNonNullPtr<USkeleton> Skeleton)
```

[Разбор связанной реализации](symbols-0338.md#sym-337052)

Комментарий исходника

```
Returns the UAF skeleton user data associated with the specified skeleton
If one isn't set by the user, a new one is allocated on demand and cached
```

<a id="sym-338437"></a>

## UUAFSkeletonUserData::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFSkeletonUserData.h, строка 28 · prototype

```
UE_API UAbstractSkeletonLabelBinding * UUAFSkeletonUserData::GetLabelBinding() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337053)

Комментарий исходника

```
The default abstract skeleton label binding asset to use
```

<a id="sym-338438"></a>

## UUAFSkeletonUserData::GetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/UAFSkeletonUserData.h, строка 31 · prototype

```
UE_API UAbstractSkeletonSetBinding * UUAFSkeletonUserData::GetSetBinding() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337054)

Комментарий исходника

```
The default abstract skeleton set binding asset to use
```

<a id="sym-338439"></a>

## UE::UAF::FAttributeMappingKey::FAttributeMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 24 · prototype

```
UE::UAF::FAttributeMappingKey::FAttributeMappingKey()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338440"></a>

## UE::UAF::FAttributeMappingKey::FAttributeMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 27 · prototype

```
UE::UAF::FAttributeMappingKey::FAttributeMappingKey(UScriptStruct * AttributeAndValueType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338458)

Комментарий исходника

```
Creates a mapping key from the specified type which maps onto itself
```

<a id="sym-338441"></a>

## UE::UAF::FAttributeMappingKey::FAttributeMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 30 · prototype

```
UE::UAF::FAttributeMappingKey::FAttributeMappingKey(UScriptStruct * AttributeType,UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338459)

Комментарий исходника

```
Creates a mapping key from the specified values
```

<a id="sym-338442"></a>

## UE::UAF::FAttributeMappingKey::MakeFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 34 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFrom()
```

[Разбор связанной реализации](symbols-0339.md#sym-338460)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type to nothing
```

<a id="sym-338443"></a>

## UE::UAF::FAttributeMappingKey::MakeFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 37 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFrom(UScriptStruct * AttributeType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338461)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type to nothing
```

<a id="sym-338444"></a>

## UE::UAF::FAttributeMappingKey::MakeTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 41 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeTo()
```

[Разбор связанной реализации](symbols-0339.md#sym-338462)

Комментарий исходника

```
Returns a new mapping key where we map from nothing to the specified value type
```

<a id="sym-338445"></a>

## UE::UAF::FAttributeMappingKey::MakeTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 44 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeTo(UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338463)

Комментарий исходника

```
Returns a new mapping key where we map from nothing to the specified value type
```

<a id="sym-338446"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 48 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0339.md#sym-338464) · [вариант 2](symbols-0339.md#sym-338466)

Комментарий исходника

```
Returns a new mapping key where we map onto itself
```

<a id="sym-338447"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 51 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo(UScriptStruct * AttributeAndValueType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338465)

Комментарий исходника

```
Returns a new mapping key where we map onto itself
```

<a id="sym-338448"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 55 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0339.md#sym-338464) · [вариант 2](symbols-0339.md#sym-338466)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type to the specified value type
```

<a id="sym-338449"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 58 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo(UScriptStruct * FromAttributeType,UScriptStruct * ToValueType)
```

[Разбор связанной реализации](symbols-0339.md#sym-338467)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type to the specified value type
```

<a id="sym-338450"></a>

## UE::UAF::FAttributeMappingKey::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 62 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::From() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338468)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type
```

<a id="sym-338451"></a>

## UE::UAF::FAttributeMappingKey::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 65 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::From(UScriptStruct * FromAttributeType) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338469)

Комментарий исходника

```
Returns a new mapping key where we map from the specified attribute type
```

<a id="sym-338452"></a>

## UE::UAF::FAttributeMappingKey::To

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 69 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::To() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338470)

Комментарий исходника

```
Returns a new mapping key where we map to the specified value type
```

<a id="sym-338453"></a>

## UE::UAF::FAttributeMappingKey::To

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 72 · prototype

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::To(UScriptStruct * ToValueType) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338471)

Комментарий исходника

```
Returns a new mapping key where we map to the specified value type
```

<a id="sym-338454"></a>

## UE::UAF::FAttributeMappingKey::GetAttributeType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 75 · function

```
UScriptStruct * UE::UAF::FAttributeMappingKey::GetAttributeType() const
```

AST · строки 75–75

```
75 Возвращает AttributeType
```

<a id="sym-338455"></a>

## UE::UAF::FAttributeMappingKey::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 78 · function

```
UScriptStruct * UE::UAF::FAttributeMappingKey::GetValueType() const
```

AST · строки 78–78

```
78 Возвращает ValueType
```

<a id="sym-338456"></a>

## UE::UAF::FAttributeMappingKey::operator <

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 81 · prototype

```
bool UE::UAF::FAttributeMappingKey::operator <(const FAttributeMappingKey & Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338472)

Комментарий исходника

```
LessThan operator for sorting and searching operations
```

<a id="sym-338457"></a>

## UE::UAF::FAttributeMappingKey::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 84 · prototype

```
bool UE::UAF::FAttributeMappingKey::operator ==(const FAttributeMappingKey & Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338473)

Комментарий исходника

```
Equality operator
```

<a id="sym-338458"></a>

## UE::UAF::FAttributeMappingKey::FAttributeMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 97 · function

```
UE::UAF::FAttributeMappingKey::FAttributeMappingKey(UScriptStruct * AttributeAndValueType)
```

AST · строки 97–101

```
98 Инициализирует — : AttributeType(AttributeAndValueType) , ValueType(AttributeAndValueType)
100 Пустое тело функции.
```

<a id="sym-338459"></a>

## UE::UAF::FAttributeMappingKey::FAttributeMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 103 · function

```
UE::UAF::FAttributeMappingKey::FAttributeMappingKey(UScriptStruct * InAttributeType,UScriptStruct * InValueType)
```

AST · строки 103–107

```
104 Инициализирует — : AttributeType(InAttributeType) , ValueType(InValueType)
106 Пустое тело функции.
```

<a id="sym-338460"></a>

## UE::UAF::FAttributeMappingKey::MakeFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 110 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFrom()
```

AST · строки 110–113

```
112 Возвращает FAttributeMappingKey(AttributeType::StaticStruct(), nullptr)
```

<a id="sym-338461"></a>

## UE::UAF::FAttributeMappingKey::MakeFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 115 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFrom(UScriptStruct * AttributeType)
```

Возвращает результат FAttributeMappingKey с аргументами AttributeType, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FAttributeMappingKey(AttributeType, nullptr)
```

<a id="sym-338462"></a>

## UE::UAF::FAttributeMappingKey::MakeTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 121 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeTo()
```

AST · строки 121–124

```
123 Возвращает FAttributeMappingKey(nullptr, ValueType::StaticStruct())
```

<a id="sym-338463"></a>

## UE::UAF::FAttributeMappingKey::MakeTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 126 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeTo(UScriptStruct * ValueType)
```

Возвращает результат FAttributeMappingKey с аргументами nullptr, ValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FAttributeMappingKey(nullptr, ValueType)
```

<a id="sym-338464"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 132 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo()
```

AST · строки 132–135

```
134 Возвращает FAttributeMappingKey(AttributeAndValueType::StaticStruct(), AttributeAndValueType::StaticStruct())
```

<a id="sym-338465"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 137 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo(UScriptStruct * AttributeAndValueType)
```

Возвращает результат FAttributeMappingKey с аргументами AttributeAndValueType, AttributeAndValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FAttributeMappingKey(AttributeAndValueType, AttributeAndValueType)
```

<a id="sym-338466"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 143 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo()
```

AST · строки 143–146

```
145 Возвращает FAttributeMappingKey(FromAttributeType::StaticStruct(), ToValueType::StaticStruct())
```

<a id="sym-338467"></a>

## UE::UAF::FAttributeMappingKey::MakeFromTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 148 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::MakeFromTo(UScriptStruct * FromAttributeType,UScriptStruct * ToValueType)
```

Возвращает результат FAttributeMappingKey с аргументами FromAttributeType, ToValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FAttributeMappingKey(FromAttributeType, ToValueType)
```

<a id="sym-338468"></a>

## UE::UAF::FAttributeMappingKey::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 154 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::From() const
```

AST · строки 154–157

```
156 Возвращает FAttributeMappingKey(FromAttributeType::StaticStruct(), ValueType)
```

<a id="sym-338469"></a>

## UE::UAF::FAttributeMappingKey::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 159 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::From(UScriptStruct * FromAttributeType) const
```

Возвращает результат FAttributeMappingKey с аргументами FromAttributeType, ValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FAttributeMappingKey(FromAttributeType, ValueType)
```

<a id="sym-338470"></a>

## UE::UAF::FAttributeMappingKey::To

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 165 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::To() const
```

AST · строки 165–168

```
167 Возвращает FAttributeMappingKey(AttributeType, ToValueType::StaticStruct())
```

<a id="sym-338471"></a>

## UE::UAF::FAttributeMappingKey::To

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 170 · function

```
FAttributeMappingKey UE::UAF::FAttributeMappingKey::To(UScriptStruct * ToValueType) const
```

Возвращает результат FAttributeMappingKey с аргументами AttributeType, ToValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FAttributeMappingKey(AttributeType, ToValueType)
```

<a id="sym-338472"></a>

## UE::UAF::FAttributeMappingKey::operator <

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 175 · function

```
bool UE::UAF::FAttributeMappingKey::operator <(const FAttributeMappingKey & Other) const
```

AST · строки 175–184

```
178 Объявляет — const ptrdiff_t AttributeTypeDelta = reinterpret_cast<intptr_t>(AttributeType) - reinterpret_cast<intptr_t>(Other.AttributeType);
179 Объявляет — const ptrdiff_t ValueTypeDelta = reinterpret_cast<intptr_t>(ValueType) - reinterpret_cast<intptr_t>(Other.ValueType);
182 Объявляет — const ptrdiff_t SortDelta = ValueTypeDelta != 0 ? ValueTypeDelta : AttributeTypeDelta;
183 Возвращает SortDelta < 0
```

<a id="sym-338473"></a>

## UE::UAF::FAttributeMappingKey::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/AttributeMappingKey.h, строка 186 · function

```
bool UE::UAF::FAttributeMappingKey::operator ==(const FAttributeMappingKey & Other) const
```

AST · строки 186–190

```
189 Возвращает (AttributeType == Other.AttributeType) & (ValueType == Other.ValueType)
```

<a id="sym-338474"></a>

## UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 26 · prototype

```
UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338475"></a>

## UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 29 · prototype

```
UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator(ContainerType & Collection)
```

[Разбор связанной реализации](symbols-0339.md#sym-338528)

Комментарий исходника

```
Creates an iterator over the map entries within the specified collection
```

<a id="sym-338476"></a>

## UE::UAF::TBoundMapCollectionIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 32 · prototype

```
TBoundMapCollectionIterator & UE::UAF::TBoundMapCollectionIterator::operator ++()
```

Комментарий исходника

```
Increments and moves the iterator to the next map entry
```

<a id="sym-338477"></a>

## UE::UAF::TBoundMapCollectionIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 35 · prototype

```
UE::UAF::TBoundMapCollectionIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338530)

Комментарий исходника

```
Returns whether or not the iterator still contains values
```

<a id="sym-338478"></a>

## UE::UAF::TBoundMapCollectionIterator::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 38 · prototype

```
const FAttributeMappingKey & UE::UAF::TBoundMapCollectionIterator::GetKey() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338531)

Комментарий исходника

```
Returns the mapping key of the current map entry
```

<a id="sym-338479"></a>

## UE::UAF::TBoundMapCollectionIterator::GetAttributeType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 41 · prototype

```
UScriptStruct * UE::UAF::TBoundMapCollectionIterator::GetAttributeType() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338532)

Комментарий исходника

```
Returns the attribute type of the current map entry
```

<a id="sym-338480"></a>

## UE::UAF::TBoundMapCollectionIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 44 · prototype

```
UScriptStruct * UE::UAF::TBoundMapCollectionIterator::GetValueType() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338533)

Комментарий исходника

```
Returns the value type of the current map entry
```

<a id="sym-338481"></a>

## UE::UAF::TBoundMapCollectionIterator::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 47 · prototype

```
MapType UE::UAF::TBoundMapCollectionIterator::GetMap() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338534)

Комментарий исходника

```
Returns the map from the current entry
```

<a id="sym-338482"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 76 · prototype

```
UE_API UE::UAF::FBoundMapCollection::FBoundMapCollection(const FAttributeNamedSetPtr & NamedSet,FReallocFun InReallocFun)
```

[Разбор связанной реализации](symbols-0338.md#sym-337057)

<a id="sym-338483"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 77 · prototype

```
UE_API UE::UAF::FBoundMapCollection::FBoundMapCollection(const FBoundMapCollection & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337055)

<a id="sym-338484"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 78 · prototype

```
UE_API UE::UAF::FBoundMapCollection::FBoundMapCollection(FBoundMapCollection && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337056)

<a id="sym-338485"></a>

## UE::UAF::FBoundMapCollection::~FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 79 · prototype

```
UE_API UE::UAF::FBoundMapCollection::~FBoundMapCollection()
```

[Разбор связанной реализации](symbols-0338.md#sym-337058)

<a id="sym-338486"></a>

## UE::UAF::FBoundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 81 · prototype

```
UE_API FBoundMapCollection & UE::UAF::FBoundMapCollection::operator =(const FBoundMapCollection & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337059)

<a id="sym-338487"></a>

## UE::UAF::FBoundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 82 · prototype

```
UE_API FBoundMapCollection & UE::UAF::FBoundMapCollection::operator =(FBoundMapCollection && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337060)

<a id="sym-338488"></a>

## UE::UAF::FBoundMapCollection::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 85 · prototype

```
UE_API bool UE::UAF::FBoundMapCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337061)

Комментарий исходника

```
Returns whether or not we are empty
```

<a id="sym-338489"></a>

## UE::UAF::FBoundMapCollection::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 88 · prototype

```
UE_API const FAttributeNamedSetPtr & UE::UAF::FBoundMapCollection::GetNamedSet() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337062)

Комментарий исходника

```
Returns the named set this collection maps to
```

<a id="sym-338490"></a>

## UE::UAF::FBoundMapCollection::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 91 · prototype

```
UE_API void UE::UAF::FBoundMapCollection::Reset(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0338.md#sym-337063)

Комментарий исходника

```
Resets the collection with the specified named set
```

<a id="sym-338491"></a>

## UE::UAF::FBoundMapCollection::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 94 · prototype

```
UE_API void UE::UAF::FBoundMapCollection::Empty()
```

[Разбор связанной реализации](symbols-0338.md#sym-337064)

Комментарий исходника

```
Clears the collection of any content
```

<a id="sym-338492"></a>

## UE::UAF::FBoundMapCollection::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 97 · prototype

```
UE_API FReallocFun UE::UAF::FBoundMapCollection::GetAllocator() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337065)

Комментарий исходника

```
Returns the allocator function this collection was initialized with
```

<a id="sym-338493"></a>

## UE::UAF::FBoundMapCollection::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 100 · prototype

```
UE_API int32 UE::UAF::FBoundMapCollection::Num() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337066)

Комментарий исходника

```
Returns the number of maps contained within
```

<a id="sym-338494"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 104 · prototype

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Add(const FAttributeMappingKey & MappingKey,TArgs...Args)
```

[Разбор связанной реализации](symbols-0339.md#sym-338518)

Комментарий исходника

```
Constructs and adds a new bound value map with the specified mapping (attribute -> value type).
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338495"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 108 · prototype

```
UE_API FBoundValueMap * UE::UAF::FBoundMapCollection::Add(const FAttributeMappingKey & MappingKey)
```

[Разбор связанной реализации](symbols-0338.md#sym-337067)

Комментарий исходника

```
Constructs and adds a new bound value map with the specified mapping (attribute -> value type).
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338496"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 112 · prototype

```
UE_API bool UE::UAF::FBoundMapCollection::Add(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337070)

Комментарий исходника

```
Adds a map to this collection.
Returns false if we fail to add an entry (e.g. duplicate, mismatched allocator)
```

<a id="sym-338497"></a>

## UE::UAF::FBoundMapCollection::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 116 · prototype

```
UE_API bool UE::UAF::FBoundMapCollection::Append(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337072)

Комментарий исходника

```
Appends a new map to this collection (the input must belong at the end of the sorted map list).
Returns false if we fail to add an entry (e.g. duplicate, mismatched allocator, not sorted)
```

<a id="sym-338498"></a>

## UE::UAF::FBoundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 120 · prototype

```
UE_API bool UE::UAF::FBoundMapCollection::Remove(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337073)

Комментарий исходника

```
Removes the specified map from this collection
Returns whether or not the entry was successfully removed
```

<a id="sym-338499"></a>

## UE::UAF::FBoundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 124 · prototype

```
UE_API bool UE::UAF::FBoundMapCollection::Remove(const FAttributeMappingKey & MappingKey)
```

[Разбор связанной реализации](symbols-0338.md#sym-337074)

Комментарий исходника

```
Removes the specified mapping from this collection
Returns whether or not the entry was successfully removed
```

<a id="sym-338500"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 128 · prototype

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey)
```

[Разбор связанной реализации](symbols-0339.md#sym-338519)

Комментарий исходника

```
Finds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338501"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 132 · prototype

```
const TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338520)

Комментарий исходника

```
Finds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338502"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 136 · prototype

```
UE_API FBoundValueMap * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey)
```

[Разбор связанной реализации](symbols-0338.md#sym-337076)

Комментарий исходника

```
Finds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338503"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 140 · prototype

```
UE_API const FBoundValueMap * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337078)

Комментарий исходника

```
Finds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338504"></a>

## UE::UAF::FBoundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 144 · prototype

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::FindOrAdd(const FAttributeMappingKey & MappingKey,TArgs...Args)
```

[Разбор связанной реализации](symbols-0339.md#sym-338521)

Комментарий исходника

```
Finds or adds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338505"></a>

## UE::UAF::FBoundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 148 · prototype

```
UE_API FBoundValueMap * UE::UAF::FBoundMapCollection::FindOrAdd(const FAttributeMappingKey & MappingKey)
```

[Разбор связанной реализации](symbols-0338.md#sym-337080)

Комментарий исходника

```
Finds or adds a map of ValueType to a set of AttributeType in this collection
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338506"></a>

## UE::UAF::FBoundMapCollection::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 155 · prototype

```
FIterator UE::UAF::FBoundMapCollection::CreateIterator()
```

[Разбор связанной реализации](symbols-0339.md#sym-338522)

Комментарий исходника

```
Returns an iterator over all maps contained within, sorted by their key (value type first, then attribute type)
```

<a id="sym-338507"></a>

## UE::UAF::FBoundMapCollection::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 156 · prototype

```
FConstIterator UE::UAF::FBoundMapCollection::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338523)

Комментарий исходника

```
Returns an iterator over all maps contained within, sorted by their key (value type first, then attribute type)
```

<a id="sym-338508"></a>

## UE::UAF::FBoundMapCollection::AddImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 159 · prototype

```
UE_API FBoundValueMap ** UE::UAF::FBoundMapCollection::AddImpl(const FBoundValueMap::FConstructArgs & Args,bool bConstructMap)
```

[Разбор связанной реализации](symbols-0338.md#sym-337068)

<a id="sym-338509"></a>

## UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 185 · prototype

```
UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap()
```

[Разбор связанной реализации](symbols-0339.md#sym-338524)

Комментарий исходника

```
Constructs an empty collection
```

<a id="sym-338510"></a>

## UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 188 · prototype

```
UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338525)

Комментарий исходника

```
Constructs an empty collection based on the specified named set
```

<a id="sym-338511"></a>

## UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 198 · prototype

```
UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack()
```

[Разбор связанной реализации](symbols-0339.md#sym-338526)

Комментарий исходника

```
Constructs an empty collection
```

<a id="sym-338512"></a>

## UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 201 · prototype

```
UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338527)

Комментарий исходника

```
Constructs an empty collection based on the specified named set
```

<a id="sym-338513"></a>

## UE::UAF::FBoundMapCollectionJoinOp::GetLargestKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 209 · function

```
const FAttributeMappingKey & UE::UAF::FBoundMapCollectionJoinOp::GetLargestKey() const
```

Границы Ctags · строки 209–209

```
209 Возвращает FAttributeMappingKey::LARGEST_VALUE
```

<a id="sym-338514"></a>

## UE::UAF::FBoundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 211 · function

```
const FAttributeMappingKey & UE::UAF::FBoundMapCollectionJoinOp::GetKey(const FBoundMapCollection::FIterator & It) const
```

Возвращает результат It.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–211

```
211 Возвращает It.GetKey()
```

<a id="sym-338515"></a>

## UE::UAF::FBoundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 212 · function

```
const FAttributeMappingKey & UE::UAF::FBoundMapCollectionJoinOp::GetKey(const FBoundMapCollection::FConstIterator & It) const
```

Возвращает результат It.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–212

```
212 Возвращает It.GetKey()
```

<a id="sym-338516"></a>

## UE::UAF::FBoundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 214 · function

```
FBoundValueMap * UE::UAF::FBoundMapCollectionJoinOp::GetValue(const FBoundMapCollection::FIterator & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает It.GetMap()
```

<a id="sym-338517"></a>

## UE::UAF::FBoundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 215 · function

```
const FBoundValueMap * UE::UAF::FBoundMapCollectionJoinOp::GetValue(const FBoundMapCollection::FConstIterator & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает It.GetMap()
```

<a id="sym-338518"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 225 · function

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Add(const FAttributeMappingKey & MappingKey,TArgs...Args)
```

AST · строки 225–264

```
227 Если (!NamedSet)
230   Возвращает nullptr
233 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
234 Если (!ensureMsgf(ValueTypeStruct == MappingKey.GetValueType(), TEXT("Mismatch between the return value type and mapping key value type")))
236   Возвращает nullptr
239 Объявляет — FAttributeTypedSetPtr TypedSet = NamedSet->FindTypedSet(MappingKey.GetAttributeType());
240 Если (!TypedSet)
243   Возвращает nullptr
247 Объявляет — typename TBoundValueMap<ValueType>::FConstructArgs ConstructArgs(TypedSet, ValueTypeStruct, ReallocFun, Args...);
250 Объявляет — constexpr bool bConstructMap = false;
252 Объявляет — FBoundValueMap** MapPtr = AddImpl(ConstructArgs, bConstructMap);
253 Если (MapPtr == nullptr)
255   Возвращает nullptr
258 Объявляет — TBoundValueMap<ValueType>* Map = MakeBoundValueMap<ValueType>(ConstructArgs);
260 Вызывает check(*MapPtr == nullptr)
261 Записывает в *MapPtr значение Map
263 Возвращает Map
```

<a id="sym-338519"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 267 · function

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey)
```

AST · строки 267–276

```
269 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
270 Если (!ensureMsgf(ValueTypeStruct == MappingKey.GetValueType(), TEXT("Mismatch between the return value type and mapping key value type")))
272   Возвращает nullptr
275 Возвращает Cast<ValueType>(Find(MappingKey))
```

<a id="sym-338520"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 279 · function

```
const TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey) const
```

AST · строки 279–288

```
281 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
282 Если (!ensureMsgf(ValueTypeStruct == MappingKey.GetValueType(), TEXT("Mismatch between the return value type and mapping key value type")))
284   Возвращает nullptr
287 Возвращает Cast<ValueType>(Find(MappingKey))
```

<a id="sym-338521"></a>

## UE::UAF::FBoundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 291 · function

```
TBoundValueMap<ValueType> * UE::UAF::FBoundMapCollection::FindOrAdd(const FAttributeMappingKey & MappingKey,TArgs...Args)
```

AST · строки 291–305

```
293 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
294 Если (!ensureMsgf(ValueTypeStruct == MappingKey.GetValueType(), TEXT("Mismatch between the return value type and mapping key value type")))
296   Возвращает nullptr
299 Если (FBoundValueMap* Map = Find(MappingKey))
301   Возвращает Cast<ValueType>(Map)
304 Возвращает Add<ValueType>(MappingKey, Args...)
```

<a id="sym-338522"></a>

## UE::UAF::FBoundMapCollection::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 307 · function

```
FBoundMapCollection::FIterator UE::UAF::FBoundMapCollection::CreateIterator()
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FIterator(*this)
```

<a id="sym-338523"></a>

## UE::UAF::FBoundMapCollection::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 312 · function

```
FBoundMapCollection::FConstIterator UE::UAF::FBoundMapCollection::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает FConstIterator(*this)
```

<a id="sym-338524"></a>

## UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 317 · function

```
UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap()
```

AST · строки 317–320

```
318 Инициализирует — : FBoundMapCollection(nullptr, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
319 Пустое тело функции.
```

<a id="sym-338525"></a>

## UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 322 · function

```
UE::UAF::FBoundMapCollectionHeap::FBoundMapCollectionHeap(const FAttributeNamedSetPtr & InNamedSet)
```

AST · строки 322–325

```
323 Инициализирует — : FBoundMapCollection(InNamedSet, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
324 Пустое тело функции.
```

<a id="sym-338526"></a>

## UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 327 · function

```
UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack()
```

AST · строки 327–330

```
328 Инициализирует — : FBoundMapCollection(nullptr, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
329 Пустое тело функции.
```

<a id="sym-338527"></a>

## UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 332 · function

```
UE::UAF::FBoundMapCollectionStack::FBoundMapCollectionStack(const FAttributeNamedSetPtr & InNamedSet)
```

AST · строки 332–335

```
333 Инициализирует — : FBoundMapCollection(InNamedSet, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
334 Пустое тело функции.
```

<a id="sym-338528"></a>

## UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 338 · function

```
UE::UAF::TBoundMapCollectionIterator::TBoundMapCollectionIterator(ContainerType & Collection)
```

AST · строки 338–342

```
339 Инициализирует — : EntryPtr(Collection.Maps) , EntryEndPtr(Collection.Maps + Collection.MapCount)
341 Пустое тело функции.
```

<a id="sym-338529"></a>

## UE::UAF::TBoundMapCollectionIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 345 · function

```
TBoundMapCollectionIterator<ContainerType> & UE::UAF::TBoundMapCollectionIterator::operator ++()
```

Границы Ctags · строки 345–349

```
347 Операция — ++EntryPtr
348 Возвращает *this
```

<a id="sym-338530"></a>

## UE::UAF::TBoundMapCollectionIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 352 · function

```
UE::UAF::TBoundMapCollectionIterator::operator bool() const
```

Результат определяет оператор != для левого операнда EntryPtr и правого операнда EntryEndPtr.

Границы Ctags · строки 352–355

```
354 Возвращает EntryPtr != EntryEndPtr
```

<a id="sym-338531"></a>

## UE::UAF::TBoundMapCollectionIterator::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 358 · function

```
const FAttributeMappingKey & UE::UAF::TBoundMapCollectionIterator::GetKey() const
```

Границы Ctags · строки 358–361

```
360 Возвращает EntryPtr->Key
```

<a id="sym-338532"></a>

## UE::UAF::TBoundMapCollectionIterator::GetAttributeType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 364 · function

```
UScriptStruct * UE::UAF::TBoundMapCollectionIterator::GetAttributeType() const
```

Возвращает результат EntryPtr->Key.GetAttributeType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает EntryPtr->Key.GetAttributeType()
```

<a id="sym-338533"></a>

## UE::UAF::TBoundMapCollectionIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 370 · function

```
UScriptStruct * UE::UAF::TBoundMapCollectionIterator::GetValueType() const
```

Возвращает результат EntryPtr->Key.GetValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает EntryPtr->Key.GetValueType()
```

<a id="sym-338534"></a>

## UE::UAF::TBoundMapCollectionIterator::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundMapCollection.h, строка 376 · function

```
TBoundMapCollectionIterator<ContainerType>::MapType UE::UAF::TBoundMapCollectionIterator::GetMap() const
```

AST · строки 376–379

```
378 Возвращает EntryPtr->Map
```

<a id="sym-338535"></a>

## UE::UAF::FBoundValueMap::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 20 · prototype

```
UE::UAF::FBoundValueMap::UE_NONCOPYABLE(FBoundValueMap)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338536"></a>

## UE::UAF::FBoundValueMap::FDefaultConstructArgs::FDefaultConstructArgs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 28 · function

```
UE::UAF::FBoundValueMap::FDefaultConstructArgs::FDefaultConstructArgs(const FAttributeTypedSetPtr & InTypedSet,UScriptStruct * InValueType,FReallocFun InReallocFun)
```

AST · строки 28–33

```
29 Инициализирует — : TypedSet(InTypedSet) , ValueType(InValueType) , ReallocFun(InReallocFun)
32 Пустое тело функции.
```

<a id="sym-338537"></a>

## UE::UAF::FBoundValueMap::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 39 · prototype

```
UE_API bool UE::UAF::FBoundValueMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337084)

Комментарий исходника

```
Returns whether or not this map has any values
```

<a id="sym-338538"></a>

## UE::UAF::FBoundValueMap::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 42 · prototype

```
UE_API int32 UE::UAF::FBoundValueMap::Num() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337085)

Комментарий исходника

```
Returns the number of mapped values
```

<a id="sym-338539"></a>

## UE::UAF::FBoundValueMap::GetTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 45 · prototype

```
UE_API const FAttributeTypedSetPtr & UE::UAF::FBoundValueMap::GetTypedSet() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337086)

Комментарий исходника

```
Returns the attribute typed set we map to
```

<a id="sym-338540"></a>

## UE::UAF::FBoundValueMap::GetAttributeType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 48 · prototype

```
UE_API UScriptStruct * UE::UAF::FBoundValueMap::GetAttributeType() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337087)

Комментарий исходника

```
Returns the attribute type we map to
```

<a id="sym-338541"></a>

## UE::UAF::FBoundValueMap::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 51 · prototype

```
UE_API UScriptStruct * UE::UAF::FBoundValueMap::GetValueType() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337088)

Комментарий исходника

```
Returns the mapped value type
```

<a id="sym-338542"></a>

## UE::UAF::FBoundValueMap::GetMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 54 · prototype

```
UE_API FAttributeMappingKey UE::UAF::FBoundValueMap::GetMappingKey() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337089)

Комментарий исходника

```
Returns the mapping key represented by this map
```

<a id="sym-338543"></a>

## UE::UAF::FBoundValueMap::GetAllocatedSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 57 · prototype

```
UE_API int32 UE::UAF::FBoundValueMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337090)

Комментарий исходника

```
Returns the total allocated size for this map
```

<a id="sym-338544"></a>

## UE::UAF::FBoundValueMap::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 60 · prototype

```
UE_API FReallocFun UE::UAF::FBoundValueMap::GetAllocator() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337091)

Комментарий исходника

```
Returns the allocator function this map was initialized with
```

<a id="sym-338545"></a>

## UE::UAF::FBoundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 63 · prototype

```
FBoundValueMap * UE::UAF::FBoundValueMap::Duplicate(FReallocFun InReallocFun) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338546"></a>

## UE::UAF::FBoundValueMap::FillWithIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 66 · prototype

```
void UE::UAF::FBoundValueMap::FillWithIdentity(bool bIsAdditive)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338547"></a>

## UE::UAF::FBoundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 70 · prototype

```
void UE::UAF::FBoundValueMap::CopyTo(FBoundValueMap & Other) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338548"></a>

## UE::UAF::FBoundValueMap::SetValueWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 74 · prototype

```
void UE::UAF::FBoundValueMap::SetValueWithSetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338549"></a>

## UE::UAF::FBoundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 78 · prototype

```
void UE::UAF::FBoundValueMap::GetValueWithGetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338550"></a>

## UE::UAF::FBoundValueMap::SetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 83 · prototype

```
void UE::UAF::FBoundValueMap::SetValue(FAttributeSetIndex Index,const ValueType & Value)
```

[Разбор связанной реализации](symbols-0339.md#sym-338579)

Комментарий исходника

```
Sets a value at the specified index
The called is responsible for validating the value type matches the one contained within this map
```

<a id="sym-338551"></a>

## UE::UAF::FBoundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 88 · prototype

```
ValueType UE::UAF::FBoundValueMap::GetValue(FAttributeSetIndex Index) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338580)

Комментарий исходника

```
Gets a value from the specified index
The called is responsible for validating the value type matches the one contained within this map
```

<a id="sym-338552"></a>

## UE::UAF::FBoundValueMap::FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 92 · prototype

```
UE_API UE::UAF::FBoundValueMap::FBoundValueMap()
```

[Разбор связанной реализации](symbols-0338.md#sym-337081)

Комментарий исходника

```
Default construction for an empty map
```

<a id="sym-338553"></a>

## UE::UAF::FBoundValueMap::FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 95 · prototype

```
UE_API UE::UAF::FBoundValueMap::FBoundValueMap(const FConstructArgs & Args,int32 AllocatedSize)
```

[Разбор связанной реализации](symbols-0338.md#sym-337082)

Комментарий исходника

```
Constructs a map but does not allocate its memory, derived types are responsible for it
```

<a id="sym-338554"></a>

## UE::UAF::FBoundValueMap::~FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 98 · prototype

```
UE_API UE::UAF::FBoundValueMap::~FBoundValueMap()
```

[Разбор связанной реализации](symbols-0338.md#sym-337083)

Комментарий исходника

```
Destroys the map and frees its memory
```

<a id="sym-338555"></a>

## UE::UAF::FBoundValueMap::SetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 101 · prototype

```
void UE::UAF::FBoundValueMap::SetValueImpl(FAttributeSetIndex Index,const void * ValuePtr)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338556"></a>

## UE::UAF::FBoundValueMap::GetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 104 · prototype

```
void UE::UAF::FBoundValueMap::GetValueImpl(FAttributeSetIndex Index,void * OutValuePtr) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338557"></a>

## UE::UAF::TBoundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 141 · prototype

```
FBoundValueMap * UE::UAF::TBoundValueMap::Duplicate(FReallocFun InReallocFun) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338583)

Комментарий исходника

```
Returns a copy of this map using the specified allocator
```

<a id="sym-338558"></a>

## UE::UAF::TBoundValueMap::FillWithValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 144 · prototype

```
void UE::UAF::TBoundValueMap::FillWithValue(InValueType Value)
```

[Разбор связанной реализации](symbols-0339.md#sym-338584)

Комментарий исходника

```
Initializes every value to the specified one
```

<a id="sym-338559"></a>

## UE::UAF::TBoundValueMap::FillWithIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 147 · prototype

```
void UE::UAF::TBoundValueMap::FillWithIdentity(bool bIsAdditive)
```

[Разбор связанной реализации](symbols-0339.md#sym-338585)

Комментарий исходника

```
Initializes every value to its identity, optionally additive
```

<a id="sym-338560"></a>

## UE::UAF::TBoundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 151 · prototype

```
void UE::UAF::TBoundValueMap::CopyTo(FBoundValueMap & Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338586)

Комментарий исходника

```
Copies the content of this map into another
Both must have matching typed sets and value types
```

<a id="sym-338561"></a>

## UE::UAF::TBoundValueMap::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 154 · prototype

```
InValueType & UE::UAF::TBoundValueMap::operator [](FAttributeSetIndex Index)
```

[Разбор связанной реализации](symbols-0339.md#sym-338587)

Комментарий исходника

```
Value accessors by index
```

<a id="sym-338562"></a>

## UE::UAF::TBoundValueMap::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 157 · prototype

```
const InValueType & UE::UAF::TBoundValueMap::operator [](FAttributeSetIndex Index) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338588)

Комментарий исходника

```
Value accessors by index
```

<a id="sym-338563"></a>

## UE::UAF::TBoundValueMap::GetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 160 · prototype

```
InValueType * UE::UAF::TBoundValueMap::GetData()
```

[Разбор связанной реализации](symbols-0339.md#sym-338589)

Комментарий исходника

```
Returns a pointer to the contiguous values held within
```

<a id="sym-338564"></a>

## UE::UAF::TBoundValueMap::GetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 163 · prototype

```
const InValueType * UE::UAF::TBoundValueMap::GetData() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338590)

Комментарий исходника

```
Returns a pointer to the contiguous values held within
```

<a id="sym-338565"></a>

## UE::UAF::TBoundValueMap::CalculateAllocationSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 166 · prototype

```
int32 UE::UAF::TBoundValueMap::CalculateAllocationSize(int32 NumAttributes)
```

[Разбор связанной реализации](symbols-0339.md#sym-338595)

Комментарий исходника

```
Returns the total size required for an instance of a map of this type
```

<a id="sym-338566"></a>

## UE::UAF::TBoundValueMap::SetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 169 · function

```
void UE::UAF::TBoundValueMap::SetValue(FAttributeSetIndex Index,const InValueType & Value)
```

AST · строки 169–172

```
171 Вызывает FBoundValueMap::SetValue<InValueType>(Index, Value)
```

<a id="sym-338567"></a>

## UE::UAF::TBoundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 175 · function

```
InValueType UE::UAF::TBoundValueMap::GetValue(FAttributeSetIndex Index) const
```

AST · строки 175–178

```
177 Возвращает FBoundValueMap::GetValue<InValueType>(Index)
```

<a id="sym-338568"></a>

## UE::UAF::TBoundValueMap::TBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 182 · prototype

```
UE::UAF::TBoundValueMap::TBoundValueMap(const FConstructArgs & Args,int32 AllocatedSize)
```

[Разбор связанной реализации](symbols-0339.md#sym-338581)

Комментарий исходника

```
Constructs a map
```

<a id="sym-338569"></a>

## UE::UAF::TBoundValueMap::SetValueWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 187 · prototype

```
void UE::UAF::TBoundValueMap::SetValueWithSetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

[Разбор связанной реализации](symbols-0339.md#sym-338591)

<a id="sym-338570"></a>

## UE::UAF::TBoundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 188 · prototype

```
void UE::UAF::TBoundValueMap::GetValueWithGetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338592)

<a id="sym-338571"></a>

## UE::UAF::TBoundValueMap::SetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 189 · prototype

```
void UE::UAF::TBoundValueMap::SetValueImpl(FAttributeSetIndex Index,const void * ValuePtr)
```

[Разбор связанной реализации](symbols-0339.md#sym-338593)

<a id="sym-338572"></a>

## UE::UAF::TBoundValueMap::GetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 190 · prototype

```
void UE::UAF::TBoundValueMap::GetValueImpl(FAttributeSetIndex Index,void * OutValuePtr) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338594)

<a id="sym-338573"></a>

## UE::UAF::MakeBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 199 · prototype

```
TBoundValueMap<ValueType> * UE::UAF::MakeBoundValueMap(const typename TBoundValueMap<ValueType>::FConstructArgs & Args)
```

[Разбор связанной реализации](symbols-0339.md#sym-338596)

Комментарий исходника

```
Allocates and constructs a new bound value map for the specified value type
Bound value maps and their values are contiguous in memory
```

<a id="sym-338574"></a>

## UE::UAF::ReleaseBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 202 · prototype

```
void UE::UAF::ReleaseBoundValueMap(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0339.md#sym-338597)

Комментарий исходника

```
Releases and destroys the specified bound value map
```

<a id="sym-338575"></a>

## UE::UAF::Cast

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 206 · function

```
UE_FORCEINLINE_HINT TBoundValueMap<ValueType> * UE::UAF::Cast(FBoundValueMap * Src)
```

Границы Ctags · строки 206–209

```
208 Возвращает Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<TBoundValueMap<ValueType>*>(Src) : nullptr
```

<a id="sym-338576"></a>

## UE::UAF::Cast

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 213 · function

```
UE_FORCEINLINE_HINT const TBoundValueMap<ValueType> * UE::UAF::Cast(const FBoundValueMap * Src)
```

Границы Ctags · строки 213–216

```
215 Возвращает Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<const TBoundValueMap<ValueType>*>(Src) : nullptr
```

<a id="sym-338577"></a>

## UE::UAF::CastChecked

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 220 · function

```
TBoundValueMap<ValueType> * UE::UAF::CastChecked(FBoundValueMap * Src)
```

AST · строки 220–225

```
222 Объявляет — TBoundValueMap<ValueType>* CastResult = Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<TBoundValueMap<ValueType>*>(Src) : nullptr;
223 Вызывает check(CastResult)
224 Возвращает CastResult
```

<a id="sym-338578"></a>

## UE::UAF::CastChecked

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 229 · function

```
const TBoundValueMap<ValueType> * UE::UAF::CastChecked(const FBoundValueMap * Src)
```

AST · строки 229–234

```
231 Объявляет — const TBoundValueMap<ValueType>* CastResult = Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<const TBoundValueMap<ValueType>*>(Src) : nullptr;
232 Вызывает check(CastResult)
233 Возвращает CastResult
```

<a id="sym-338579"></a>

## UE::UAF::FBoundValueMap::SetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 240 · function

```
void UE::UAF::FBoundValueMap::SetValue(FAttributeSetIndex Index,const ValueType & Value)
```

AST · строки 240–244

```
242 Вызывает checkf(ValueType::StaticStruct() == ValueTypeStruct, TEXT("Value type does not match the map"))
243 Вызывает SetValueImpl(Index, &Value)
```

<a id="sym-338580"></a>

## UE::UAF::FBoundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 247 · function

```
ValueType UE::UAF::FBoundValueMap::GetValue(FAttributeSetIndex Index) const
```

AST · строки 247–255

```
249 Вызывает checkf(ValueType::StaticStruct() == ValueTypeStruct, TEXT("Value type does not match the map"))
251 Объявляет — ValueType Result;
252 Вызывает GetValueImpl(Index, &Result)
254 Возвращает Result
```

<a id="sym-338581"></a>

## UE::UAF::TBoundValueMap::TBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 258 · function

```
UE::UAF::TBoundValueMap::TBoundValueMap(const FConstructArgs & Args,int32 InAllocatedSize)
```

AST · строки 258–272

```
259 Инициализирует — : FBoundValueMap(Args, InAllocatedSize)
261 Объявляет — const int32 NumAttributes = Args.TypedSet->Num();
263 Вызывает check(InAllocatedSize == TBoundValueMap<InValueType>::CalculateAllocationSize(NumAttributes))
265 Если (NumAttributes != 0)
267   Записывает в ValuesPtr значение Align(reinterpret_cast<uint8*>(this) + sizeof(TBoundValueMap<InValueType>), alignof(InValueType))
268   Записывает в NumValues значение NumAttributes
270   Вызывает DefaultConstructItems<InValueType>(ValuesPtr, NumAttributes)
```

<a id="sym-338582"></a>

## UE::UAF::TBoundValueMap::~TBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 275 · function

```
UE::UAF::TBoundValueMap::~TBoundValueMap()
```

AST · строки 275–284

```
277 Если (ValuesPtr != nullptr)
279   Вызывает DestructItems<InValueType>(GetData(), NumValues)
281   Записывает в ValuesPtr значение nullptr
282   Записывает в NumValues значение 0
```

<a id="sym-338583"></a>

## UE::UAF::TBoundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 287 · function

```
FBoundValueMap * UE::UAF::TBoundValueMap::Duplicate(FReallocFun InReallocFun) const
```

AST · строки 287–297

```
289 Объявляет — TBoundValueMap<InValueType>* Copy = MakeBoundValueMap<InValueType>(FConstructArgs(TypedSet, ValueTypeStruct, InReallocFun));
291 Если (NumValues != 0)
293   Вызывает ConstructItems<InValueType>(Copy->GetData(), GetData(), NumValues)
296 Возвращает Copy
```

<a id="sym-338584"></a>

## UE::UAF::TBoundValueMap::FillWithValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 300 · function

```
void UE::UAF::TBoundValueMap::FillWithValue(InValueType Value)
```

AST · строки 300–315

```
302 Если (NumValues == 0)
304   Завершает вызов без значения
307 Объявляет — InValueType* ValuePtr = GetData();
308 Объявляет — InValueType* ValuePtrEnd = ValuePtr + NumValues;
309 Цикл с условием — while (ValuePtr < ValuePtrEnd)
311   Записывает в *ValuePtr значение Value
313   Операция — ValuePtr++
```

<a id="sym-338585"></a>

## UE::UAF::TBoundValueMap::FillWithIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 318 · function

```
void UE::UAF::TBoundValueMap::FillWithIdentity(bool bIsAdditive)
```

AST · строки 318–340

```
320 Объявляет — InValueType Identity{};
322 Если (std::is_base_of_v<FTransformAnimationAttribute, InValueType>)
325   Если (bIsAdditive)
327     Записывает в Identity значение FTransformAnimationAttribute{ FTransform(FQuat::Identity, FVector::ZeroVector, FVector::ZeroVector) }
329   Иначе
331     Записывает в Identity значение FTransformAnimationAttribute{ FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector) }
334 Иначе
339 Вызывает FillWithValue(Identity)
```

<a id="sym-338586"></a>

## UE::UAF::TBoundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 343 · function

```
void UE::UAF::TBoundValueMap::CopyTo(FBoundValueMap & Other) const
```

AST · строки 343–351

```
345 Вызывает checkf(TypedSet == Other.GetTypedSet() && ValueTypeStruct == Other.GetValueType(), TEXT("Typed set and value type must match to allow copying"))
346 Вызывает check(Other.Num() == Num())
348 Объявляет — TBoundValueMap<InValueType>& Copy = reinterpret_cast<TBoundValueMap<InValueType>&>(Other);
350 Вызывает CopyAssignItems<InValueType>(Copy.GetData(), GetData(), NumValues)
```

<a id="sym-338587"></a>

## UE::UAF::TBoundValueMap::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 354 · function

```
InValueType & UE::UAF::TBoundValueMap::operator [](FAttributeSetIndex Index)
```

Границы Ctags · строки 354–358

```
356 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
357 Возвращает GetData()[Index.GetInt()]
```

<a id="sym-338588"></a>

## UE::UAF::TBoundValueMap::operator []

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 361 · function

```
const InValueType & UE::UAF::TBoundValueMap::operator [](FAttributeSetIndex Index) const
```

Границы Ctags · строки 361–365

```
363 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
364 Возвращает GetData()[Index.GetInt()]
```

<a id="sym-338589"></a>

## UE::UAF::TBoundValueMap::GetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 368 · function

```
InValueType * UE::UAF::TBoundValueMap::GetData()
```

AST · строки 368–371

```
370 Возвращает reinterpret_cast<InValueType*>(ValuesPtr)
```

<a id="sym-338590"></a>

## UE::UAF::TBoundValueMap::GetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 374 · function

```
const InValueType * UE::UAF::TBoundValueMap::GetData() const
```

AST · строки 374–377

```
376 Возвращает reinterpret_cast<const InValueType*>(ValuesPtr)
```

<a id="sym-338591"></a>

## UE::UAF::TBoundValueMap::SetValueWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 380 · function

```
void UE::UAF::TBoundValueMap::SetValueWithSetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

AST · строки 380–385

```
382 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
383 Объявляет — InValueType* ValuePtr = GetData() + Index.GetInt();
384 Вызывает ValueSetter(ValueTypeStruct, reinterpret_cast<uint8*>(ValuePtr))
```

<a id="sym-338592"></a>

## UE::UAF::TBoundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 388 · function

```
void UE::UAF::TBoundValueMap::GetValueWithGetter(FAttributeSetIndex Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

AST · строки 388–393

```
390 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
391 Объявляет — const InValueType* ValuePtr = GetData() + Index.GetInt();
392 Вызывает ValueGetter(ValueTypeStruct, reinterpret_cast<const uint8*>(ValuePtr))
```

<a id="sym-338593"></a>

## UE::UAF::TBoundValueMap::SetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 396 · function

```
void UE::UAF::TBoundValueMap::SetValueImpl(FAttributeSetIndex Index,const void * ValuePtr)
```

AST · строки 396–401

```
398 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
399 Объявляет — const InValueType* Value = reinterpret_cast<const InValueType*>(ValuePtr);
400 Записывает в GetData()[Index.GetInt()] значение *Value
```

<a id="sym-338594"></a>

## UE::UAF::TBoundValueMap::GetValueImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 404 · function

```
void UE::UAF::TBoundValueMap::GetValueImpl(FAttributeSetIndex Index,void * OutValuePtr) const
```

AST · строки 404–409

```
406 Вызывает checkf((Index.GetInt() >= 0) & (Index.GetInt() < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index.GetInt(), (long long)NumValues)
407 Объявляет — InValueType* OutValue = reinterpret_cast<InValueType*>(OutValuePtr);
408 Записывает в *OutValue значение GetData()[Index.GetInt()]
```

<a id="sym-338595"></a>

## UE::UAF::TBoundValueMap::CalculateAllocationSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 412 · function

```
int32 UE::UAF::TBoundValueMap::CalculateAllocationSize(int32 NumAttributes)
```

AST · строки 412–415

```
414 Возвращает Align(sizeof(TBoundValueMap<InValueType>), alignof(InValueType)) + sizeof(InValueType) * NumAttributes
```

<a id="sym-338596"></a>

## UE::UAF::MakeBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 418 · function

```
TBoundValueMap<ValueType> * UE::UAF::MakeBoundValueMap(const typename TBoundValueMap<ValueType>::FConstructArgs & Args)
```

AST · строки 418–429

```
422 Объявляет — const int32 AllocationSize = TBoundValueMap<ValueType>::CalculateAllocationSize(Args.TypedSet->Num());
425 Объявляет — uint8* Ptr = (*Args.ReallocFun)(nullptr, 0, AllocationSize);
428 Возвращает new(Ptr) TBoundValueMap<ValueType>(Args, AllocationSize)
```

<a id="sym-338597"></a>

## UE::UAF::ReleaseBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/BoundValueMap.h, строка 431 · function

```
void UE::UAF::ReleaseBoundValueMap(FBoundValueMap * Map)
```

AST · строки 431–444

```
433 Если (Map == nullptr)
435   Завершает вызов без значения
438 Объявляет — const int32 AllocationSize = Map->AllocatedSize;
439 Объявляет — const FReallocFun ReallocFun = Map->ReallocFun;
441 Вызывает Map->~FBoundValueMap()
443 Вызывает (*ReallocFun)(reinterpret_cast<uint8*>(Map), AllocationSize, 0)
```

<a id="sym-338598"></a>

## UE::UAF::FAllocatorTypeTrait::Realloc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IndirectAllocator.h, строка 28 · prototype

```
uint8 * UE::UAF::FAllocatorTypeTrait::Realloc(uint8 * OldPtr,size_t OldSize,size_t NewSize)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-338599"></a>

## UE::UAF::FAllocatorTypeTrait::Realloc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IndirectAllocator.h, строка 34 · function

```
uint8 * UE::UAF::FAllocatorTypeTrait::Realloc(uint8 * OldPtr,size_t OldSize,size_t NewSize)
```

AST · строки 34–43

```
36 Если (OldPtr == nullptr && NewSize == 0)
39   Возвращает nullptr
42 Возвращает (uint8*)FMemory::Realloc(OldPtr, NewSize)
```

<a id="sym-338600"></a>

## UE::UAF::FAllocatorTypeTrait::Realloc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IndirectAllocator.h, строка 49 · function

```
uint8 * UE::UAF::FAllocatorTypeTrait::Realloc(uint8 * OldPtr,size_t OldSize,size_t NewSize)
```

AST · строки 49–68

```
51 Если (NewSize == 0)
54   Возвращает nullptr
58 Объявляет — uint8* NewPtr = FMemStack::Get().PushBytes(NewSize, Alignment);
61 Если (OldPtr != nullptr)
63   Объявляет — const uint32 NumToCopy = FMath::Min(NewSize, OldSize);
64   Вызывает FMemory::Memcpy(NewPtr, OldPtr, NumToCopy)
67 Возвращает NewPtr
```

<a id="sym-338601"></a>

## UE::UAF::InnerJoinBy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 57 · prototype

```
void UE::UAF::InnerJoinBy(JoinOpType && JoinOp,PredicateType && Predicate,IteratorTypes &&...Iterators)
```

[Разбор связанной реализации](symbols-0339.md#sym-338615)

Комментарий исходника

```
An inner join will call the predicate for the union of all iterators
When an entry is missing from an iterator, it is skipped
This assumes that each iterator is sorted
The JoinOpType is used to control which key is used and what value is produced for the predicate
e.g. InnerJoinBy(.., A, B)
Where:
- A: [(123, 'foo'), (456, 'bar')]
- B: [(456, 'bar'), (888, 'wow')]
Predicate is invoked with:
- [(456, 'bar'), (456, 'bar')]		(Both entries matching)

See [Join Operators] above for details on the Join Operator argument.
```

<a id="sym-338602"></a>

## UE::UAF::OuterJoinBy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 74 · prototype

```
void UE::UAF::OuterJoinBy(JoinOpType && JoinOp,PredicateType && Predicate,IteratorTypes &&...Iterators)
```

[Разбор связанной реализации](symbols-0339.md#sym-338616)

Комментарий исходника

```
An outer join will call the predicate for the union of all iterators
When an entry is missing from an iterator, it is replaced by nullptr
This assumes that each iterator is sorted
The JoinOpType is used to control which key is used and what value is produced for the predicate
e.g. OuterJoinBy(.., A, B)
Where:
- A: [(123, 'foo'), (456, 'bar')]
- B: [(456, 'bar'), (888, 'wow')]
Predicate is invoked with:
- [(123, 'foo'), null]				(No matching entry in B)
- [(456, 'bar'), (456, 'bar')]		(Both entries matching)
- [null, (888, 'wow')]				(No matching entry in A)

See [Join Operators] above for details on the Join Operator argument.
```

<a id="sym-338603"></a>

## UE::UAF::Private::CHasFuzzyMatching::Requires

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 85 · prototype

```
decltype(Val.IsMatch ({},{})) UE::UAF::Private::CHasFuzzyMatching::Requires(T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-338604"></a>

## UE::UAF::Private::CHasCustomLessThan::Requires

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 94 · prototype

```
decltype(Val.IsLessThan ({},{})) UE::UAF::Private::CHasCustomLessThan::Requires(T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-338605"></a>

## UE::UAF::Private::CHasPredicateWithKey::Requires

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 103 · prototype

```
decltype(Val.HasPredicateWithKey ()) UE::UAF::Private::CHasPredicateWithKey::Requires(T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-338606"></a>

## UE::UAF::Private::HasPredicateWithKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 110 · function

```
bool UE::UAF::Private::HasPredicateWithKey()
```

AST · строки 110–120

```
112 Если (TModels_V<CHasPredicateWithKey, JoinOpType>)
114   Возвращает JoinOpType::HasPredicateWithKey()
116 Иначе
118   Возвращает false
```

<a id="sym-338607"></a>

## UE::UAF::Private::AnyIteratorEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 124 · function

```
bool UE::UAF::Private::AnyIteratorEmpty(const IteratorTypes &...Iterators)
```

AST · строки 124–127

```
126 Возвращает (... || !Iterators)
```

<a id="sym-338608"></a>

## UE::UAF::Private::AllIteratorsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 131 · function

```
bool UE::UAF::Private::AllIteratorsEmpty(const IteratorTypes &...Iterators)
```

AST · строки 131–134

```
133 Возвращает (... && !Iterators)
```

<a id="sym-338609"></a>

## UE::UAF::Private::AllIteratorEqual

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 138 · function

```
bool UE::UAF::Private::AllIteratorEqual(JoinOpType & JoinOp,KeyType Key,const IteratorTypes &...Iterators)
```

AST · строки 138–148

```
140 Если (TModels_V<CHasFuzzyMatching, JoinOpType>)
142   Возвращает (... && (JoinOp.IsMatch(Key, JoinOp.GetKey(Iterators))))
144 Иначе
146   Возвращает (... && (Key == JoinOp.GetKey(Iterators)))
```

<a id="sym-338610"></a>

## UE::UAF::Private::IteratorMin

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 155 · function

```
auto UE::UAF::Private::IteratorMin(JoinOpType & JoinOp,const HeadIteratorType & HeadIterator)
```

AST · строки 155–168

```
157 Если (bTestIfEmpty)
159   Если (!HeadIterator)
162     Возвращает JoinOp.GetLargestKey()
166 Вызывает checkf(HeadIterator, TEXT("Iterator should have remaining values"))
167 Возвращает JoinOp.GetKey(HeadIterator)
```

<a id="sym-338611"></a>

## UE::UAF::Private::IteratorMin

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 175 · function

```
auto UE::UAF::Private::IteratorMin(JoinOpType & JoinOp,const HeadIteratorType & HeadIterator,const TailIteratorTypes &...TailIterators)
```

AST · строки 175–198

```
177 Если (bTestIfEmpty)
179   Если (!HeadIterator)
182     Возвращает IteratorMin<bTestIfEmpty>(JoinOp, TailIterators...)
186 Вызывает checkf(HeadIterator, TEXT("Iterator should have remaining values"))
187 Объявляет — auto HeadKey = JoinOp.GetKey(HeadIterator);
188 Объявляет — auto TailKey = IteratorMin<bTestIfEmpty>(JoinOp, TailIterators...);
190 Если (TModels_V<Private::CHasCustomLessThan, JoinOpType>)
192   Возвращает JoinOp.IsLessThan(HeadKey, TailKey) ? HeadKey : TailKey
194 Иначе
196   Возвращает HeadKey < TailKey ? HeadKey : TailKey
```

<a id="sym-338612"></a>

## UE::UAF::Private::ConditionalIncrement

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 204 · function

```
uint32 UE::UAF::Private::ConditionalIncrement(JoinOpType & JoinOp,KeyType Key,HeadIteratorType & HeadIterator)
```

AST · строки 204–226

```
206 Если (bTestIfEmpty)
209   Если (!HeadIterator)
212     Возвращает 1
217 Вызывает checkf(HeadIterator, TEXT("Iterator should have remaining values"))
218 Если (Key == JoinOp.GetKey(HeadIterator))
220   Операция — ++HeadIterator
221   Возвращает !HeadIterator ? 1 : 0
225 Возвращает 0
```

<a id="sym-338613"></a>

## UE::UAF::Private::ConditionalIncrement

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 231 · function

```
uint32 UE::UAF::Private::ConditionalIncrement(JoinOpType & JoinOp,KeyType Key,HeadIteratorType & HeadIterator,TailIteratorTypes &...TailIterators)
```

AST · строки 231–258

```
233 Если (bTestIfEmpty)
236   Если (!HeadIterator)
239     Объявляет — uint32 NumEmptyIterators = 1;
240     Обновляет NumEmptyIterators операцией += с ConditionalIncrement<bTestIfEmpty>(JoinOp, Key, TailIterators...)
242     Возвращает NumEmptyIterators
246 Объявляет — uint32 NumEmptyIterators = 0;
249 Вызывает checkf(HeadIterator, TEXT("Iterator should have remaining values"))
250 Если (Key == JoinOp.GetKey(HeadIterator))
252   Операция — ++HeadIterator
253   Записывает в NumEmptyIterators значение !HeadIterator ? 1 : 0
256 Обновляет NumEmptyIterators операцией += с ConditionalIncrement<bTestIfEmpty>(JoinOp, Key, TailIterators...)
257 Возвращает NumEmptyIterators
```

<a id="sym-338614"></a>

## UE::UAF::Private::ConditionalGetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 264 · function

```
auto UE::UAF::Private::ConditionalGetValue(JoinOpType & JoinOp,KeyType Key,IteratorType & Iterator)
```

AST · строки 264–270

```
266 Если (TModels_V<Private::CHasFuzzyMatching, JoinOpType>)
267   Возвращает Iterator && JoinOp.IsMatch(Key, JoinOp.GetKey(Iterator)) ? JoinOp.GetValue(Iterator) : nullptr
268 Иначе
269   Возвращает Iterator && Key == JoinOp.GetKey(Iterator) ? JoinOp.GetValue(Iterator) : nullptr
```

<a id="sym-338615"></a>

## UE::UAF::InnerJoinBy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 274 · function

```
void UE::UAF::InnerJoinBy(JoinOpType && JoinOp,PredicateType && Predicate,IteratorTypes &&...Iterators)
```

AST · строки 274–329

```
276 Операция — static_assert(sizeof...(Iterators) >= 2, "To perform an InnerJoin, at least 2 iterators must be provided");
279 Объявляет — constexpr bool bTestIfEmpty = false;
282 Объявляет — constexpr bool bWithPredicateKey = Private::HasPredicateWithKey<JoinOpType>();
285 Объявляет — bool bAnyIteratorEmpty = Private::AnyIteratorEmpty(Iterators...);
286 Цикл с условием — while (!bAnyIteratorEmpty)
289   Объявляет — auto MinKey = Private::IteratorMin<bTestIfEmpty>(JoinOp, Iterators...);
291   Если (Private::AllIteratorEqual(JoinOp, MinKey, Iterators...))
295     Если (bWithPredicateKey)
297       Вызывает Predicate(MinKey, JoinOp.GetValue(Iterators)...)
299     Иначе
301       Вызывает Predicate(JoinOp.GetValue(Iterators)...)
305     Если (TModels_V<Private::CHasFuzzyMatching, JoinOpType>)
309       Объявляет — const uint32 NumEmptyIterators = Private::ConditionalIncrement<bTestIfEmpty>(JoinOp, MinKey, Iterators...);
310       Записывает в bAnyIteratorEmpty значение NumEmptyIterators != 0
312     Иначе
314       Операция — (++Iterators, ...)
317       Записывает в bAnyIteratorEmpty значение Private::AnyIteratorEmpty(Iterators...)
320   Иначе
323     Объявляет — const uint32 NumEmptyIterators = Private::ConditionalIncrement<bTestIfEmpty>(JoinOp, MinKey, Iterators...);
324     Записывает в bAnyIteratorEmpty значение NumEmptyIterators != 0
```

<a id="sym-338616"></a>

## UE::UAF::OuterJoinBy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/IteratorUtils.h, строка 332 · function

```
void UE::UAF::OuterJoinBy(JoinOpType && JoinOp,PredicateType && Predicate,IteratorTypes &&...Iterators)
```

AST · строки 332–364

```
334 Операция — static_assert(sizeof...(Iterators) >= 2, "To perform an OuterJoin, at least 2 iterators must be provided");
337 Объявляет — constexpr bool bTestIfEmpty = true;
340 Объявляет — constexpr bool bWithPredicateKey = Private::HasPredicateWithKey<JoinOpType>();
343 Объявляет — bool bAllIteratorsEmpty = Private::AllIteratorsEmpty(Iterators...);
344 Цикл с условием — while (!bAllIteratorsEmpty)
347   Объявляет — auto MinKey = Private::IteratorMin<bTestIfEmpty>(JoinOp, Iterators...);
351   Если (bWithPredicateKey)
353     Вызывает Predicate(MinKey, Private::ConditionalGetValue(JoinOp, MinKey, Iterators)...)
355   Иначе
357     Вызывает Predicate(Private::ConditionalGetValue(JoinOp, MinKey, Iterators)...)
361   Объявляет — const uint32 NumEmptyIterators = Private::ConditionalIncrement<bTestIfEmpty>(JoinOp, MinKey, Iterators...);
362   Записывает в bAllIteratorsEmpty значение NumEmptyIterators == sizeof...(Iterators)
```

<a id="sym-338617"></a>

## UE::UAF::FPoseValueBundle::FPoseValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 24 · prototype

```
UE::UAF::FPoseValueBundle::FPoseValueBundle(const FAttributeNamedSetPtr & NamedSet,FReallocFun ReallocFun)
```

[Разбор связанной реализации](symbols-0339.md#sym-338632)

Комментарий исходника

```
A helper which forwards the arguments to FValueBundle
```

<a id="sym-338618"></a>

## UE::UAF::FPoseValueBundle::FindBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 69 · prototype

```
TBoundValueMap<FBoneTransformAnimationAttribute> * UE::UAF::FPoseValueBundle::FindBoneTransforms()
```

[Разбор связанной реализации](symbols-0339.md#sym-338633)

Комментарий исходника

```
Returns the bone transform map, or nullptr if this bundle doesn't contain bone transforms.

Example: Read/write a single bone by index
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();

  // Read
  FTransform CurrentTransform = (*BoneTransforms)[Mapping.BoneIndex].Value;

  // Write
  (*BoneTransforms)[Mapping.BoneIndex].Value = NewTransform;
@endcode

Example: Look up a bone by name
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();
  FAttributeTypedSetPtr BoneTypedSet = BoneTransforms->GetTypedSet();
  FAttributeSetIndex HeadIndex = BoneTypedSet->FindIndex(FName("head"));
  if (HeadIndex.IsValid())
  {
      FTransform HeadTransform = (*BoneTransforms)[HeadIndex].Value;
  }
@endcode

Example: Iterate through all bones:
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();
  const int32 NumBones = BoneTransforms->Num();
  FBoneTransformAnimationAttribute* BoneData = BoneTransforms->GetData();
  for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
  {
      FTransform& BoneTransform = BoneData[BoneIndex].Value;
      // Read or modify BoneTransform
  }
@endcode
```

<a id="sym-338619"></a>

## UE::UAF::FPoseValueBundle::FindBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 70 · prototype

```
const TBoundValueMap<FBoneTransformAnimationAttribute> * UE::UAF::FPoseValueBundle::FindBoneTransforms() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338634)

Комментарий исходника

```
Returns the bone transform map, or nullptr if this bundle doesn't contain bone transforms.

Example: Read/write a single bone by index
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();

  // Read
  FTransform CurrentTransform = (*BoneTransforms)[Mapping.BoneIndex].Value;

  // Write
  (*BoneTransforms)[Mapping.BoneIndex].Value = NewTransform;
@endcode

Example: Look up a bone by name
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();
  FAttributeTypedSetPtr BoneTypedSet = BoneTransforms->GetTypedSet();
  FAttributeSetIndex HeadIndex = BoneTypedSet->FindIndex(FName("head"));
  if (HeadIndex.IsValid())
  {
      FTransform HeadTransform = (*BoneTransforms)[HeadIndex].Value;
  }
@endcode

Example: Iterate through all bones:
@code
  TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose->FindBoneTransforms();
  const int32 NumBones = BoneTransforms->Num();
  FBoneTransformAnimationAttribute* BoneData = BoneTransforms->GetData();
  for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
  {
      FTransform& BoneTransform = BoneData[BoneIndex].Value;
      // Read or modify BoneTransform
  }
@endcode
```

<a id="sym-338620"></a>

## UE::UAF::FPoseValueBundle::FindFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 99 · prototype

```
TBoundValueMap<FFloatAnimationAttribute> * UE::UAF::FPoseValueBundle::FindFloatCurves()
```

[Разбор связанной реализации](symbols-0339.md#sym-338635)

Комментарий исходника

```
Returns the float curve map (morph targets, control curves, material params), or nullptr if not present.
To look up curves by name, use GetTypedSet() on the returned map for the name-to-index mapping.

Example: Read/write a curve by name
@code
  TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Pose->FindFloatCurves();
  FAttributeTypedSetPtr FloatTypedSet = FloatCurves->GetTypedSet();
  FAttributeSetIndex Index = FloatTypedSet->FindIndex(FName("smile_left"));
  if (Index.IsValid())
  {
      float Value = (*FloatCurves)[Index].Value;        // Read
      (*FloatCurves)[Index].Value = 0.75f;              // Write
  }
@endcode

Example: Iterate all curves and scale them:
@code
  TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Pose->FindFloatCurves();
  const int32 NumCurves = FloatCurves->Num();
  FFloatAnimationAttribute* CurveData = FloatCurves->GetData();
  for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
  {
      CurveData[CurveIndex].Value *= 0.5f;
  }
@endcode
```

<a id="sym-338621"></a>

## UE::UAF::FPoseValueBundle::FindFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 100 · prototype

```
const TBoundValueMap<FFloatAnimationAttribute> * UE::UAF::FPoseValueBundle::FindFloatCurves() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338636)

Комментарий исходника

```
Returns the float curve map (morph targets, control curves, material params), or nullptr if not present.
To look up curves by name, use GetTypedSet() on the returned map for the name-to-index mapping.

Example: Read/write a curve by name
@code
  TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Pose->FindFloatCurves();
  FAttributeTypedSetPtr FloatTypedSet = FloatCurves->GetTypedSet();
  FAttributeSetIndex Index = FloatTypedSet->FindIndex(FName("smile_left"));
  if (Index.IsValid())
  {
      float Value = (*FloatCurves)[Index].Value;        // Read
      (*FloatCurves)[Index].Value = 0.75f;              // Write
  }
@endcode

Example: Iterate all curves and scale them:
@code
  TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Pose->FindFloatCurves();
  const int32 NumCurves = FloatCurves->Num();
  FFloatAnimationAttribute* CurveData = FloatCurves->GetData();
  for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
  {
      CurveData[CurveIndex].Value *= 0.5f;
  }
@endcode
```

<a id="sym-338622"></a>

## UE::UAF::FPoseValueBundle::HasBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 107 · prototype

```
bool UE::UAF::FPoseValueBundle::HasBoneTransforms() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338637)

Комментарий исходника

```
Returns whether this bundle contains bone transforms.
@note Performs a map lookup internally (O(log N) where N is the number of bound value maps, typically very small).
	 Cache the result rather than calling per-iteration in tight loops.
```

<a id="sym-338623"></a>

## UE::UAF::FPoseValueBundle::HasFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 114 · prototype

```
bool UE::UAF::FPoseValueBundle::HasFloatCurves() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338638)

Комментарий исходника

```
Returns whether this bundle contains float curves.
@note Performs a map lookup internally (O(log N) where N is the number of bound value maps, typically very small).
	 Cache the result rather than calling per-iteration in tight loops.
```

<a id="sym-338624"></a>

## UE::UAF::FPoseValueBundle::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 124 · prototype

```
FPoseValueBundle & UE::UAF::FPoseValueBundle::From(FValueBundle & Bundle)
```

[Разбор связанной реализации](symbols-0339.md#sym-338639)

Комментарий исходника

```
Reinterpret a FValueBundle reference as a FPoseValueBundle.
Safe because FPoseValueBundle adds no data members and FValueBundle has no vtable.
```

<a id="sym-338625"></a>

## UE::UAF::FPoseValueBundle::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 127 · prototype

```
const FPoseValueBundle & UE::UAF::FPoseValueBundle::From(const FValueBundle & Bundle)
```

[Разбор связанной реализации](symbols-0339.md#sym-338640)

Комментарий исходника

```
@copydoc From(FValueBundle&)
```

<a id="sym-338626"></a>

## UE::UAF::FPoseValueBundle::AsMutable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 140 · prototype

```
FPoseValueBundle * UE::UAF::FPoseValueBundle::AsMutable(CoWRefType & Ref)
```

[Разбор связанной реализации](symbols-0339.md#sym-338641)

Комментарий исходника

```
Cast a CoW reference to a mutable FPoseValueBundle, returning nullptr if the bundle is empty.
Checks mutability internally so the caller doesn't have to.

Typical usage:
@code
  FValueBundleCoWRef InputRef = Evaluator.GetEvaluationStack().Pop();
  FPoseValueBundle* Pose = FPoseValueBundle::AsMutable(InputRef);
@endcode
```

<a id="sym-338627"></a>

## UE::UAF::FPoseValueBundle::AsConst

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 146 · prototype

```
const FPoseValueBundle * UE::UAF::FPoseValueBundle::AsConst(const CoWRefType & Ref)
```

[Разбор связанной реализации](symbols-0339.md#sym-338642)

Комментарий исходника

```
Cast a CoW reference to a const FPoseValueBundle, returning nullptr if the bundle is empty.
```

<a id="sym-338628"></a>

## UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 156 · prototype

```
UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap()
```

[Разбор связанной реализации](symbols-0339.md#sym-338643)

Комментарий исходника

```
Constructs an empty pose bundle
```

<a id="sym-338629"></a>

## UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 159 · prototype

```
UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338644)

Комментарий исходника

```
Constructs an empty pose bundle based on the specified named set
```

<a id="sym-338630"></a>

## UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 169 · prototype

```
UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack()
```

[Разбор связанной реализации](symbols-0339.md#sym-338645)

Комментарий исходника

```
Constructs an empty pose bundle
```

<a id="sym-338631"></a>

## UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 172 · prototype

```
UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338646)

Комментарий исходника

```
Constructs an empty pose bundle based on the specified named set
```

<a id="sym-338632"></a>

## UE::UAF::FPoseValueBundle::FPoseValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 182 · function

```
UE::UAF::FPoseValueBundle::FPoseValueBundle(const FAttributeNamedSetPtr & InNamedSet,FReallocFun InReallocFun)
```

AST · строки 182–185

```
183 Инициализирует — : FValueBundle(InNamedSet, InReallocFun)
184 Пустое тело функции.
```

<a id="sym-338633"></a>

## UE::UAF::FPoseValueBundle::FindBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 187 · function

```
TBoundValueMap<FBoneTransformAnimationAttribute> * UE::UAF::FPoseValueBundle::FindBoneTransforms()
```

AST · строки 187–191

```
189 Возвращает GetBoundValueMaps().Find<FBoneTransformAnimationAttribute>( FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute>())
```

<a id="sym-338634"></a>

## UE::UAF::FPoseValueBundle::FindBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 193 · function

```
const TBoundValueMap<FBoneTransformAnimationAttribute> * UE::UAF::FPoseValueBundle::FindBoneTransforms() const
```

AST · строки 193–197

```
195 Возвращает GetBoundValueMaps().Find<FBoneTransformAnimationAttribute>( FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute>())
```

<a id="sym-338635"></a>

## UE::UAF::FPoseValueBundle::FindFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 199 · function

```
TBoundValueMap<FFloatAnimationAttribute> * UE::UAF::FPoseValueBundle::FindFloatCurves()
```

AST · строки 199–203

```
201 Возвращает GetBoundValueMaps().Find<FFloatAnimationAttribute>( FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>())
```

<a id="sym-338636"></a>

## UE::UAF::FPoseValueBundle::FindFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 205 · function

```
const TBoundValueMap<FFloatAnimationAttribute> * UE::UAF::FPoseValueBundle::FindFloatCurves() const
```

AST · строки 205–209

```
207 Возвращает GetBoundValueMaps().Find<FFloatAnimationAttribute>( FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>())
```

<a id="sym-338637"></a>

## UE::UAF::FPoseValueBundle::HasBoneTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 211 · function

```
bool UE::UAF::FPoseValueBundle::HasBoneTransforms() const
```

AST · строки 211–214

```
213 Возвращает FindBoneTransforms() != nullptr
```

<a id="sym-338638"></a>

## UE::UAF::FPoseValueBundle::HasFloatCurves

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 216 · function

```
bool UE::UAF::FPoseValueBundle::HasFloatCurves() const
```

AST · строки 216–219

```
218 Возвращает FindFloatCurves() != nullptr
```

<a id="sym-338639"></a>

## UE::UAF::FPoseValueBundle::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 221 · function

```
FPoseValueBundle & UE::UAF::FPoseValueBundle::From(FValueBundle & Bundle)
```

Границы Ctags · строки 221–224

```
223 Возвращает static_cast<FPoseValueBundle&>(Bundle)
```

<a id="sym-338640"></a>

## UE::UAF::FPoseValueBundle::From

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 226 · function

```
const FPoseValueBundle & UE::UAF::FPoseValueBundle::From(const FValueBundle & Bundle)
```

Границы Ctags · строки 226–229

```
228 Возвращает static_cast<const FPoseValueBundle&>(Bundle)
```

<a id="sym-338641"></a>

## UE::UAF::FPoseValueBundle::AsMutable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 232 · function

```
FPoseValueBundle * UE::UAF::FPoseValueBundle::AsMutable(CoWRefType & Ref)
```

AST · строки 232–236

```
234 Вызывает check(Ref.IsMutable())
235 Возвращает &From(Ref.GetMutable())
```

<a id="sym-338642"></a>

## UE::UAF::FPoseValueBundle::AsConst

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 239 · function

```
const FPoseValueBundle * UE::UAF::FPoseValueBundle::AsConst(const CoWRefType & Ref)
```

AST · строки 239–242

```
241 Возвращает &From(Ref.Get())
```

<a id="sym-338643"></a>

## UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 244 · function

```
UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap()
```

AST · строки 244–247

```
245 Инициализирует — : FPoseValueBundle(nullptr, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
246 Пустое тело функции.
```

<a id="sym-338644"></a>

## UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 249 · function

```
UE::UAF::FPoseValueBundleHeap::FPoseValueBundleHeap(const FAttributeNamedSetPtr & NamedSet)
```

AST · строки 249–252

```
250 Инициализирует — : FPoseValueBundle(NamedSet, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
251 Пустое тело функции.
```

<a id="sym-338645"></a>

## UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 254 · function

```
UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack()
```

AST · строки 254–257

```
255 Инициализирует — : FPoseValueBundle(nullptr, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
256 Пустое тело функции.
```

<a id="sym-338646"></a>

## UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/PoseValueBundle.h, строка 259 · function

```
UE::UAF::FPoseValueBundleStack::FPoseValueBundleStack(const FAttributeNamedSetPtr & NamedSet)
```

AST · строки 259–262

```
260 Инициализирует — : FPoseValueBundle(NamedSet, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
261 Пустое тело функции.
```

<a id="sym-338647"></a>

## UE::UAF::Transformers::FAccumulate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 30 · prototype

```
UE_API void UE::UAF::Transformers::FAccumulate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,float WeightB,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337092)

Комментарий исходника

```
Accumulate attribute values
Output = A + (B * WeightB)
This function supports outputting to either input
```

<a id="sym-338648"></a>

## UE::UAF::Transformers::FAccumulate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 36 · prototype

```
UE_API void UE::UAF::Transformers::FAccumulate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,const FValueBundle & PerValueWeightsB,float DefaultWeightB,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337093)

Комментарий исходника

```
Accumulate attribute values
If a weight isn't specified, the default weight will be used
Output = A + (B * (HasValueWeightB ? ValueWeightB : DefaultWeightB))
This function supports outputting to either input
```

<a id="sym-338649"></a>

## UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 49 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337098)

<a id="sym-338650"></a>

## UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 50 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337099)

<a id="sym-338651"></a>

## UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 58 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337101)

<a id="sym-338652"></a>

## UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 59 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337102)

<a id="sym-338653"></a>

## UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 67 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337104)

<a id="sym-338654"></a>

## UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 68 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337105)

<a id="sym-338655"></a>

## UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 76 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337107)

<a id="sym-338656"></a>

## UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 77 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337108)

<a id="sym-338657"></a>

## UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 85 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337110)

<a id="sym-338658"></a>

## UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 86 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337111)

<a id="sym-338659"></a>

## UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 94 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337113)

<a id="sym-338660"></a>

## UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Accumulate.h, строка 95 · prototype

```
void UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337114)

<a id="sym-338661"></a>

## UE::UAF::Transformers::FMakeAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 25 · prototype

```
UE_API void UE::UAF::Transformers::FMakeAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Input,FValueBundle & AdditiveOutput)
```

[Разбор связанной реализации](symbols-0338.md#sym-337116)

Комментарий исходника

```
Creates a new additive collection by subtracting the base from the specified Input
```

<a id="sym-338662"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 47 · prototype

```
UE_API void UE::UAF::Transformers::FApplyAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Additive,float AdditiveWeight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337119)

Комментарий исходника

```
Applies an additive collection onto a base by adding it
Output = Base + Lerp(Identity, Additive, Weight)
This function supports outputting to either input
```

<a id="sym-338663"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 58 · prototype

```
UE_API void UE::UAF::Transformers::FApplyAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Additive,const FValueBundle & PerValueWeights,float DefaultWeight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337120)

Комментарий исходника

```
Applies an additive collection onto a base by adding it using per value weights (must be of type FFloatAnimationAttribute)
If a weight isn't specified, the default weight will be used
Output = Base + Lerp(Identity, Additive, HasValueWeight ? ValueWeight : DefaultWeight)
This function supports outputting to either input
```

<a id="sym-338664"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 77 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337125)

<a id="sym-338665"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 78 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337126)

<a id="sym-338666"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 86 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337128)

<a id="sym-338667"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 87 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337129)

<a id="sym-338668"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 95 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337131)

<a id="sym-338669"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 96 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337132)

<a id="sym-338670"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 104 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337134)

<a id="sym-338671"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 105 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337135)

<a id="sym-338672"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 113 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337137)

<a id="sym-338673"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 114 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337138)

<a id="sym-338674"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 122 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337140)

<a id="sym-338675"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 123 · prototype

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337141)

<a id="sym-338676"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 131 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337143)

<a id="sym-338677"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 132 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337144)

<a id="sym-338678"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 140 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337147)

<a id="sym-338679"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 141 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337148)

<a id="sym-338680"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 149 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337150)

<a id="sym-338681"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 150 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337151)

<a id="sym-338682"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 158 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337153)

<a id="sym-338683"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 159 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337154)

<a id="sym-338684"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 167 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337157)

<a id="sym-338685"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 168 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337158)

<a id="sym-338686"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 176 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337160)

<a id="sym-338687"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/AdditiveSpace.h, строка 177 · prototype

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337161)

<a id="sym-338688"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 22 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::LocalToComponent(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337163)

Комментарий исходника

```
Converts bone transforms between Local Space and Component Space
These functions support outputting to their input in place
```

<a id="sym-338689"></a>

## UE::UAF::Transformers::FBoneSpace::ComponentToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 23 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::ComponentToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337164)

<a id="sym-338690"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 30 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::LocalToMeshRotation(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337165)

Комментарий исходника

```
Converts bone transforms between Local Space and Mesh Rotation Space
Mesh Rotation Space assumes that bone transform scales are uniform and will yield incorrect results
if non-uniform (aka 3D) scale is used. It transforms the rotations into component space by ignoring
translation and scale. The output values will thus be in Mixed Space.
These functions support outputting to their input in place
```

<a id="sym-338691"></a>

## UE::UAF::Transformers::FBoneSpace::MeshRotationToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 31 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::MeshRotationToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337166)

<a id="sym-338692"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToRootRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 37 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::LocalToRootRotation(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337167)

Комментарий исходника

```
Converts bone transforms between Local Space and Root Rotation Space
Root Rotation Space is similar to Mesh Rotation space except that the root bone transform is ignored
and assumed to be the identity transform (root corrections are ignored).
These functions support outputting to their input in place
```

<a id="sym-338693"></a>

## UE::UAF::Transformers::FBoneSpace::RootRotationToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 38 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::RootRotationToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337168)

<a id="sym-338694"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToMeshScale

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 45 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::LocalToMeshScale(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337169)

Комментарий исходника

```
Converts bone transforms between Local Space and Mesh Scale Space
Mesh Scale Space assumes that bone transform scales are uniform and will yield incorrect results
if non-uniform (aka 3D) scale is used. It transforms the scales into component space by ignoring
rotation and translation. The output values will thus be in a Mixed Space.
These functions support outputting to their input in place
```

<a id="sym-338695"></a>

## UE::UAF::Transformers::FBoneSpace::MeshScaleToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/BoneSpace.h, строка 46 · prototype

```
UE_API void UE::UAF::Transformers::FBoneSpace::MeshScaleToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

[Разбор связанной реализации](symbols-0338.md#sym-337170)

<a id="sym-338696"></a>

## UE::UAF::Transformers::FInterpolate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 31 · prototype

```
UE_API void UE::UAF::Transformers::FInterpolate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,float WeightB,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337171)

Комментарий исходника

```
Interpolate attribute values
Output = lerp(A, B, WeightB)
Output = (A * (1.0 - WeightB)) + (B * WeightB)
This function supports outputting to either input
```

<a id="sym-338697"></a>

## UE::UAF::Transformers::FInterpolate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 37 · prototype

```
UE_API void UE::UAF::Transformers::FInterpolate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,const FValueBundle & PerValueWeightsB,float DefaultWeightB,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337172)

Комментарий исходника

```
Interpolate attribute values
If a weight isn't specified, the default weight will be used
Output = lerp(A, B, HasValueWeightB ? ValueWeightB : DefaultWeightB)
This function supports outputting to either input
```

<a id="sym-338698"></a>

## UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 50 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337177)

<a id="sym-338699"></a>

## UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 51 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337178)

<a id="sym-338700"></a>

## UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 59 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337180)

<a id="sym-338701"></a>

## UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 60 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337181)

<a id="sym-338702"></a>

## UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 68 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337183)

<a id="sym-338703"></a>

## UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 69 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337184)

<a id="sym-338704"></a>

## UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 77 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337186)

<a id="sym-338705"></a>

## UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 78 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337187)

<a id="sym-338706"></a>

## UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 86 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337189)

<a id="sym-338707"></a>

## UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 87 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337190)

<a id="sym-338708"></a>

## UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 95 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337192)

<a id="sym-338709"></a>

## UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Interpolate.h, строка 96 · prototype

```
void UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337193)

<a id="sym-338710"></a>

## UE::UAF::Transformers::FLayer::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 31 · prototype

```
UE_API void UE::UAF::Transformers::FLayer::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Layer,float LayerWeight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337195)

Комментарий исходника

```
Layer values onto a base
Output = layer(Base, Layer, LayerWeight)
Output = ValueInLayer ? lerp(BaseValue, LayerValue, LayerWeight) : BaseValue
Layer values do not have to be present in the Base and extra values are dropped
This function supports outputting to either input
```

<a id="sym-338711"></a>

## UE::UAF::Transformers::FLayer::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 42 · prototype

```
UE_API void UE::UAF::Transformers::FLayer::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Layer,const FValueBundle & PerValueLayerWeights,float DefaultLayerWeight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337196)

Комментарий исходника

```
Layer values onto a base
Output = ValueInLayer ? lerp(BaseValue, LayerValue, HasLayerValueWeight ? LayerValueWeight : DefaultLayerWeight) : BaseValue
Layer values do not have to be present in the Base and extra values are dropped
This function supports outputting to either input
```

<a id="sym-338712"></a>

## UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 61 · prototype

```
void UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337201)

<a id="sym-338713"></a>

## UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 62 · prototype

```
void UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337202)

<a id="sym-338714"></a>

## UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 70 · prototype

```
void UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337204)

<a id="sym-338715"></a>

## UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 71 · prototype

```
void UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337205)

<a id="sym-338716"></a>

## UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 79 · prototype

```
void UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337207)

<a id="sym-338717"></a>

## UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 80 · prototype

```
void UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337208)

<a id="sym-338718"></a>

## UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 88 · prototype

```
void UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337210)

<a id="sym-338719"></a>

## UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 89 · prototype

```
void UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337211)

<a id="sym-338720"></a>

## UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 97 · prototype

```
void UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337213)

<a id="sym-338721"></a>

## UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 98 · prototype

```
void UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337214)

<a id="sym-338722"></a>

## UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 106 · prototype

```
void UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337216)

<a id="sym-338723"></a>

## UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Layer.h, строка 107 · prototype

```
void UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337217)

<a id="sym-338724"></a>

## UE::UAF::Transformers::FOverwrite::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 31 · prototype

```
UE_API void UE::UAF::Transformers::FOverwrite::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Input,float Weight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337219)

Комментарий исходника

```
Overwrite attribute values
Output = (A * Weight)
This function supports outputting to its input
```

<a id="sym-338725"></a>

## UE::UAF::Transformers::FOverwrite::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 37 · prototype

```
UE_API void UE::UAF::Transformers::FOverwrite::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Input,const FValueBundle & PerValueWeights,float DefaultWeight,FValueBundle & Output)
```

[Разбор связанной реализации](symbols-0338.md#sym-337220)

Комментарий исходника

```
Overwrite attribute values using per value weights (must be of type FFloatAnimationAttribute)
If a weight isn't specified, the default weight will be used
Output = A * (HasValueWeight ? ValueWeight : DefaultWeight)
This function supports outputting to its input
```

<a id="sym-338726"></a>

## UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 50 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337225)

<a id="sym-338727"></a>

## UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 51 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337226)

<a id="sym-338728"></a>

## UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 59 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337227)

<a id="sym-338729"></a>

## UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 60 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337228)

<a id="sym-338730"></a>

## UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 68 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337229)

<a id="sym-338731"></a>

## UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 69 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337230)

<a id="sym-338732"></a>

## UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 77 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337231)

<a id="sym-338733"></a>

## UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 78 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337232)

<a id="sym-338734"></a>

## UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 86 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337233)

<a id="sym-338735"></a>

## UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 87 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337234)

<a id="sym-338736"></a>

## UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 95 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337235)

<a id="sym-338737"></a>

## UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Overwrite.h, строка 96 · prototype

```
void UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

[Разбор связанной реализации](symbols-0338.md#sym-337236)

<a id="sym-338738"></a>

## UE::UAF::Transformers::FSanitize::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 28 · prototype

```
UE_API void UE::UAF::Transformers::FSanitize::Apply(const FValueTransformerMapPtr & TransformerMap,FValueBundle & Collection)
```

[Разбор связанной реализации](symbols-0338.md#sym-337237)

Комментарий исходника

```
Sanitize attribute values
This can be used to normalize rotations (and other like values) as well as check for NaN/Inf values
```

<a id="sym-338739"></a>

## UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 42 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337242)

<a id="sym-338740"></a>

## UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 43 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337243)

<a id="sym-338741"></a>

## UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 53 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337244)

<a id="sym-338742"></a>

## UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 54 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337245)

<a id="sym-338743"></a>

## UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 63 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337246)

<a id="sym-338744"></a>

## UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 64 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337247)

<a id="sym-338745"></a>

## UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 72 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337248)

<a id="sym-338746"></a>

## UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Sanitize.h, строка 73 · prototype

```
void UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337249)

<a id="sym-338747"></a>

## UE::UAF::FValueTransformerListIterator::FValueTransformerListIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 37 · prototype

```
UE::UAF::FValueTransformerListIterator::FValueTransformerListIterator(const FValueTransformerList & TransformerList,int32 StartOffset,int32 Count)
```

[Разбор связанной реализации](symbols-0339.md#sym-338774)

<a id="sym-338748"></a>

## UE::UAF::FValueTransformerListIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 40 · prototype

```
FValueTransformerListIterator & UE::UAF::FValueTransformerListIterator::operator ++()
```

[Разбор связанной реализации](symbols-0339.md#sym-338775)

Комментарий исходника

```
Increments and moves the iterator to the next transformer entry
```

<a id="sym-338749"></a>

## UE::UAF::FValueTransformerListIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 43 · prototype

```
UE::UAF::FValueTransformerListIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338776)

Комментарий исходника

```
Returns whether or not the iterator still contains values
```

<a id="sym-338750"></a>

## UE::UAF::FValueTransformerListIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 46 · prototype

```
UScriptStruct * UE::UAF::FValueTransformerListIterator::GetValueType() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338777)

Комментарий исходника

```
Returns the value type that the transformer operates on for the current entry
```

<a id="sym-338751"></a>

## UE::UAF::FValueTransformerListIterator::GetTransformerFunc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 49 · prototype

```
FRawTransformerFunc UE::UAF::FValueTransformerListIterator::GetTransformerFunc() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338778)

Комментарий исходника

```
Returns the transformer for the current entry
```

<a id="sym-338752"></a>

## UE::UAF::FValueTransformerList::FValueTransformerList

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 65 · prototype

```
UE_API UE::UAF::FValueTransformerList::FValueTransformerList()
```

[Разбор связанной реализации](symbols-0338.md#sym-337250)

Комментарий исходника

```
Creates an empty transformer list
```

<a id="sym-338753"></a>

## UE::UAF::FValueTransformerList::FValueTransformerList

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 68 · prototype

```
UE_API UE::UAF::FValueTransformerList::FValueTransformerList(FName TransformerName)
```

[Разбор связанной реализации](symbols-0338.md#sym-337251)

Комментарий исходника

```
Creates a transformer list for the specified transformer type
```

<a id="sym-338754"></a>

## UE::UAF::FValueTransformerList::GetTransformerName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 71 · prototype

```
UE_API FName UE::UAF::FValueTransformerList::GetTransformerName() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337252)

Комментарий исходника

```
Returns the transformer name
```

<a id="sym-338755"></a>

## UE::UAF::FValueTransformerList::NumBoundValueMapTransformers

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 74 · function

```
int32 UE::UAF::FValueTransformerList::NumBoundValueMapTransformers() const
```

AST · строки 74–74

```
74 Возвращает BoundValueMapTransformerCount
```

<a id="sym-338756"></a>

## UE::UAF::FValueTransformerList::NumUnboundValueMapTransformers

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 77 · function

```
int32 UE::UAF::FValueTransformerList::NumUnboundValueMapTransformers() const
```

AST · строки 77–77

```
77 Возвращает ValueTypes.Num() - BoundValueMapTransformerCount
```

<a id="sym-338757"></a>

## UE::UAF::FValueTransformerList::AddBoundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 80 · prototype

```
UE_API bool UE::UAF::FValueTransformerList::AddBoundValueMapTransformer(UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

[Разбор связанной реализации](symbols-0338.md#sym-337253)

Комментарий исходника

```
Adds a new bound value map transformer entry
```

<a id="sym-338758"></a>

## UE::UAF::FValueTransformerList::AddUnboundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 83 · prototype

```
UE_API bool UE::UAF::FValueTransformerList::AddUnboundValueMapTransformer(UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

[Разбор связанной реализации](symbols-0338.md#sym-337254)

Комментарий исходника

```
Adds a new unbound value map transformer entry
```

<a id="sym-338759"></a>

## UE::UAF::FValueTransformerList::CreateBoundValueMapTransformerIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 86 · function

```
FValueTransformerListIterator UE::UAF::FValueTransformerList::CreateBoundValueMapTransformerIterator() const
```

AST · строки 86–86

```
86 Возвращает FValueTransformerListIterator(*this, 0, NumBoundValueMapTransformers())
```

<a id="sym-338760"></a>

## UE::UAF::FValueTransformerList::CreateUnboundValueMapTransformerIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 89 · function

```
FValueTransformerListIterator UE::UAF::FValueTransformerList::CreateUnboundValueMapTransformerIterator() const
```

AST · строки 89–89

```
89 Возвращает FValueTransformerListIterator(*this, NumBoundValueMapTransformers(), NumUnboundValueMapTransformers())
```

<a id="sym-338761"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::IsMatch

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 122 · function

```
bool UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::IsMatch(FAttributeMappingKey ReferenceKey,FAttributeMappingKey TestKey) const
```

AST · строки 122–134

```
126 Если (reinterpret_cast<intptr_t>(TestKey.GetAttributeType()) == WILDCARD_ATTRIBUTE_TYPE_VALUE)
129   Возвращает ReferenceKey.GetValueType() == TestKey.GetValueType()
133 Возвращает ReferenceKey == TestKey
```

<a id="sym-338762"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetLargestKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 136 · function

```
FAttributeMappingKey UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetLargestKey() const
```

AST · строки 136–136

```
136 Возвращает FAttributeMappingKey::LARGEST_VALUE
```

<a id="sym-338763"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 139 · function

```
FAttributeMappingKey UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetKey(const FValueTransformerListIterator & It) const
```

AST · строки 139–143

```
142 Возвращает FAttributeMappingKey(reinterpret_cast<UScriptStruct*>(WILDCARD_ATTRIBUTE_TYPE_VALUE), It.GetValueType())
```

<a id="sym-338764"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 145 · function

```
FRawTransformerFunc UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetValue(const FValueTransformerListIterator & It) const
```

Возвращает результат It.GetTransformerFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает It.GetTransformerFunc()
```

<a id="sym-338765"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 149 · function

```
FAttributeMappingKey UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetKey(const IteratorType & It) const
```

Возвращает результат It.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает It.GetKey()
```

<a id="sym-338766"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 152 · prototype

```
It. UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-338767"></a>

## UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 153 · function

```
IteratorType::MapType UE::UAF::FValueTransformerListWithBoundMapCollectionJoinOp::GetValue(const IteratorType & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает It.GetMap()
```

<a id="sym-338768"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetLargestKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 163 · function

```
UScriptStruct * UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetLargestKey() const
```

AST · строки 163–163

```
163 Возвращает reinterpret_cast<UScriptStruct*>(KEY_LARGEST_VALUE)
```

<a id="sym-338769"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 166 · function

```
UScriptStruct * UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetKey(const FValueTransformerListIterator & It) const
```

Возвращает результат It.GetValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает It.GetValueType()
```

<a id="sym-338770"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 167 · function

```
FRawTransformerFunc UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetValue(const FValueTransformerListIterator & It) const
```

Возвращает результат It.GetTransformerFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает It.GetTransformerFunc()
```

<a id="sym-338771"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 171 · function

```
UScriptStruct * UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetKey(const IteratorType & It) const
```

Возвращает результат It.GetValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает It.GetValueType()
```

<a id="sym-338772"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 174 · prototype

```
It. UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-338773"></a>

## UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 175 · function

```
IteratorType::MapType UE::UAF::FValueTransformerListWithUnboundMapCollectionJoinOp::GetValue(const IteratorType & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает It.GetMap()
```

<a id="sym-338774"></a>

## UE::UAF::FValueTransformerListIterator::FValueTransformerListIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 181 · function

```
UE::UAF::FValueTransformerListIterator::FValueTransformerListIterator(const FValueTransformerList & TransformerList,int32 StartOffset,int32 Count)
```

AST · строки 181–186

```
182 Инициализирует — : ValueTypePtr(TransformerList.ValueTypes.GetData() + StartOffset) , TransformerFuncPtr(TransformerList.Transformers.GetData() + StartOffset) , ValueTypeEndPtr(ValueTypePtr + Count)
185 Пустое тело функции.
```

<a id="sym-338775"></a>

## UE::UAF::FValueTransformerListIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 188 · function

```
FValueTransformerListIterator & UE::UAF::FValueTransformerListIterator::operator ++()
```

Границы Ctags · строки 188–194

```
190 Операция — ++ValueTypePtr
191 Операция — ++TransformerFuncPtr
193 Возвращает *this
```

<a id="sym-338776"></a>

## UE::UAF::FValueTransformerListIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 196 · function

```
UE::UAF::FValueTransformerListIterator::operator bool() const
```

Результат определяет оператор < для левого операнда ValueTypePtr и правого операнда ValueTypeEndPtr.

Границы Ctags · строки 196–199

```
198 Возвращает ValueTypePtr < ValueTypeEndPtr
```

<a id="sym-338777"></a>

## UE::UAF::FValueTransformerListIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 201 · function

```
UScriptStruct * UE::UAF::FValueTransformerListIterator::GetValueType() const
```

AST · строки 201–204

```
203 Возвращает *ValueTypePtr
```

<a id="sym-338778"></a>

## UE::UAF::FValueTransformerListIterator::GetTransformerFunc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/Transformers/Transformer.h, строка 206 · function

```
FRawTransformerFunc UE::UAF::FValueTransformerListIterator::GetTransformerFunc() const
```

AST · строки 206–209

```
208 Возвращает *TransformerFuncPtr
```

<a id="sym-338779"></a>

## UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 24 · prototype

```
UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338780"></a>

## UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 27 · prototype

```
UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator(ContainerType & Collection)
```

[Разбор связанной реализации](symbols-0339.md#sym-338826)

Комментарий исходника

```
Creates an iterator over the map entries within the specified collection
```

<a id="sym-338781"></a>

## UE::UAF::TUnboundMapCollectionIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 30 · prototype

```
TUnboundMapCollectionIterator & UE::UAF::TUnboundMapCollectionIterator::operator ++()
```

Комментарий исходника

```
Increments and moves the iterator to the next map entry
```

<a id="sym-338782"></a>

## UE::UAF::TUnboundMapCollectionIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 33 · prototype

```
UE::UAF::TUnboundMapCollectionIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338828)

Комментарий исходника

```
Returns whether or not the iterator still contains values
```

<a id="sym-338783"></a>

## UE::UAF::TUnboundMapCollectionIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 36 · prototype

```
UScriptStruct * UE::UAF::TUnboundMapCollectionIterator::GetValueType() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338829)

Комментарий исходника

```
Returns the value type of the current map entry
```

<a id="sym-338784"></a>

## UE::UAF::TUnboundMapCollectionIterator::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 39 · prototype

```
MapType UE::UAF::TUnboundMapCollectionIterator::GetMap() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338830)

Комментарий исходника

```
Returns the map from the current entry
```

<a id="sym-338785"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 68 · prototype

```
UE_API UE::UAF::FUnboundMapCollection::FUnboundMapCollection(FReallocFun InReallocFun)
```

[Разбор связанной реализации](symbols-0338.md#sym-337257)

<a id="sym-338786"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 69 · prototype

```
UE_API UE::UAF::FUnboundMapCollection::FUnboundMapCollection(const FUnboundMapCollection & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337255)

<a id="sym-338787"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 70 · prototype

```
UE_API UE::UAF::FUnboundMapCollection::FUnboundMapCollection(FUnboundMapCollection && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337256)

<a id="sym-338788"></a>

## UE::UAF::FUnboundMapCollection::~FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 71 · prototype

```
UE_API UE::UAF::FUnboundMapCollection::~FUnboundMapCollection()
```

[Разбор связанной реализации](symbols-0338.md#sym-337258)

<a id="sym-338789"></a>

## UE::UAF::FUnboundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 73 · prototype

```
UE_API FUnboundMapCollection & UE::UAF::FUnboundMapCollection::operator =(const FUnboundMapCollection & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337259)

<a id="sym-338790"></a>

## UE::UAF::FUnboundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 74 · prototype

```
UE_API FUnboundMapCollection & UE::UAF::FUnboundMapCollection::operator =(FUnboundMapCollection && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337260)

<a id="sym-338791"></a>

## UE::UAF::FUnboundMapCollection::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 77 · prototype

```
UE_API bool UE::UAF::FUnboundMapCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337261)

Комментарий исходника

```
Returns whether or not we are empty
```

<a id="sym-338792"></a>

## UE::UAF::FUnboundMapCollection::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 80 · prototype

```
UE_API void UE::UAF::FUnboundMapCollection::Reset()
```

[Разбор связанной реализации](symbols-0338.md#sym-337262)

Комментарий исходника

```
Resets the collection while retaining our capacity
```

<a id="sym-338793"></a>

## UE::UAF::FUnboundMapCollection::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 83 · prototype

```
UE_API void UE::UAF::FUnboundMapCollection::Empty()
```

[Разбор связанной реализации](symbols-0338.md#sym-337263)

Комментарий исходника

```
Clears the collection of any content
```

<a id="sym-338794"></a>

## UE::UAF::FUnboundMapCollection::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 86 · prototype

```
UE_API FReallocFun UE::UAF::FUnboundMapCollection::GetAllocator() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337264)

Комментарий исходника

```
Returns the allocator function this collection was initialized with
```

<a id="sym-338795"></a>

## UE::UAF::FUnboundMapCollection::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 89 · prototype

```
UE_API int32 UE::UAF::FUnboundMapCollection::Num() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337265)

Комментарий исходника

```
Returns the number of maps contained within
```

<a id="sym-338796"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 93 · prototype

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Add()
```

[Разбор связанной реализации](symbols-0339.md#sym-338818)

Комментарий исходника

```
Constructs and adds a new map to this collection.
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338797"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 97 · prototype

```
UE_API FUnboundValueMap * UE::UAF::FUnboundMapCollection::Add(UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0338.md#sym-337266)

Комментарий исходника

```
Constructs and adds a new map to this collection.
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338798"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 101 · prototype

```
UE_API bool UE::UAF::FUnboundMapCollection::Add(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337269)

Комментарий исходника

```
Adds a new map to this collection.
Returns false if we fail to add an entry (e.g. duplicate, mismatched allocator)
```

<a id="sym-338799"></a>

## UE::UAF::FUnboundMapCollection::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 105 · prototype

```
UE_API bool UE::UAF::FUnboundMapCollection::Append(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337271)

Комментарий исходника

```
Appends a new map to this collection (the input must belong at the end of the sorted map list).
Returns false if we fail to add an entry (e.g. duplicate, mismatched allocator, not sorted)
```

<a id="sym-338800"></a>

## UE::UAF::FUnboundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 109 · prototype

```
UE_API bool UE::UAF::FUnboundMapCollection::Remove(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0338.md#sym-337272)

Комментарий исходника

```
Removes the specified map from this collection
Returns whether or not the entry was successfully removed
```

<a id="sym-338801"></a>

## UE::UAF::FUnboundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 113 · prototype

```
UE_API bool UE::UAF::FUnboundMapCollection::Remove(UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0338.md#sym-337273)

Комментарий исходника

```
Removes the specified map from this collection
Returns whether or not the entry was successfully removed
```

<a id="sym-338802"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 117 · prototype

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Find()
```

[Разбор связанной реализации](symbols-0339.md#sym-338819)

Комментарий исходника

```
Finds a map of the specified ValueType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338803"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 121 · prototype

```
const TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Find() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338820)

Комментарий исходника

```
Finds a map of the specified ValueType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338804"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 125 · prototype

```
UE_API FUnboundValueMap * UE::UAF::FUnboundMapCollection::Find(UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0338.md#sym-337275)

Комментарий исходника

```
Finds a map of the specified ValueType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338805"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 129 · prototype

```
UE_API const FUnboundValueMap * UE::UAF::FUnboundMapCollection::Find(UScriptStruct * ValueType) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337277)

Комментарий исходника

```
Finds a map of the specified ValueType in this collection
Returns nullptr if this collection does not contain such a mapping
```

<a id="sym-338806"></a>

## UE::UAF::FUnboundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 133 · prototype

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::FindOrAdd()
```

[Разбор связанной реализации](symbols-0339.md#sym-338821)

Комментарий исходника

```
Finds or adds a map of the specified ValueType in this collection
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338807"></a>

## UE::UAF::FUnboundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 137 · prototype

```
UE_API FUnboundValueMap * UE::UAF::FUnboundMapCollection::FindOrAdd(UScriptStruct * ValueType)
```

[Разбор связанной реализации](symbols-0338.md#sym-337279)

Комментарий исходника

```
Finds or adds a map of the specified ValueType in this collection
Returns nullptr if we fail to add an entry (e.g. duplicate)
```

<a id="sym-338808"></a>

## UE::UAF::FUnboundMapCollection::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 144 · prototype

```
FIterator UE::UAF::FUnboundMapCollection::CreateIterator()
```

[Разбор связанной реализации](symbols-0339.md#sym-338822)

Комментарий исходника

```
Returns an iterator over all maps contained within, sorted by their key (value type)
```

<a id="sym-338809"></a>

## UE::UAF::FUnboundMapCollection::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 145 · prototype

```
FConstIterator UE::UAF::FUnboundMapCollection::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338823)

Комментарий исходника

```
Returns an iterator over all maps contained within, sorted by their key (value type)
```

<a id="sym-338810"></a>

## UE::UAF::FUnboundMapCollection::AddImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 148 · prototype

```
UE_API FUnboundValueMap ** UE::UAF::FUnboundMapCollection::AddImpl(UScriptStruct * ValueType,bool bConstructMap)
```

[Разбор связанной реализации](symbols-0338.md#sym-337267)

<a id="sym-338811"></a>

## UE::UAF::FUnboundMapCollectionHeap::FUnboundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 171 · prototype

```
UE::UAF::FUnboundMapCollectionHeap::FUnboundMapCollectionHeap()
```

[Разбор связанной реализации](symbols-0339.md#sym-338824)

Комментарий исходника

```
Constructs an empty collection
```

<a id="sym-338812"></a>

## UE::UAF::FUnboundMapCollectionStack::FUnboundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 181 · prototype

```
UE::UAF::FUnboundMapCollectionStack::FUnboundMapCollectionStack()
```

[Разбор связанной реализации](symbols-0339.md#sym-338825)

Комментарий исходника

```
Constructs an empty collection
```

<a id="sym-338813"></a>

## UE::UAF::FUnboundMapCollectionJoinOp::GetLargestKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 192 · function

```
UScriptStruct * UE::UAF::FUnboundMapCollectionJoinOp::GetLargestKey() const
```

AST · строки 192–192

```
192 Возвращает reinterpret_cast<UScriptStruct*>(LARGEST_KEY_VALUE)
```

<a id="sym-338814"></a>

## UE::UAF::FUnboundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 194 · function

```
UScriptStruct * UE::UAF::FUnboundMapCollectionJoinOp::GetKey(const FUnboundMapCollection::FIterator & It) const
```

Возвращает результат It.GetValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает It.GetValueType()
```

<a id="sym-338815"></a>

## UE::UAF::FUnboundMapCollectionJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 195 · function

```
UScriptStruct * UE::UAF::FUnboundMapCollectionJoinOp::GetKey(const FUnboundMapCollection::FConstIterator & It) const
```

Возвращает результат It.GetValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает It.GetValueType()
```

<a id="sym-338816"></a>

## UE::UAF::FUnboundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 197 · function

```
FUnboundValueMap * UE::UAF::FUnboundMapCollectionJoinOp::GetValue(const FUnboundMapCollection::FIterator & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает It.GetMap()
```

<a id="sym-338817"></a>

## UE::UAF::FUnboundMapCollectionJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 198 · function

```
const FUnboundValueMap * UE::UAF::FUnboundMapCollectionJoinOp::GetValue(const FUnboundMapCollection::FConstIterator & It) const
```

Возвращает результат It.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает It.GetMap()
```

<a id="sym-338818"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 208 · function

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Add()
```

AST · строки 208–227

```
210 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
213 Объявляет — constexpr bool bConstructMap = false;
215 Объявляет — FUnboundValueMap** MapPtr = AddImpl(ValueTypeStruct, bConstructMap);
216 Если (MapPtr == nullptr)
218   Возвращает nullptr
221 Объявляет — TUnboundValueMap<ValueType>* Map = MakeUnboundValueMap<ValueType>(ReallocFun);
223 Вызывает check(*MapPtr == nullptr)
224 Записывает в *MapPtr значение Map
226 Возвращает Map
```

<a id="sym-338819"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 230 · function

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Find()
```

AST · строки 230–233

```
232 Возвращает Cast<ValueType>(Find(ValueType::StaticStruct()))
```

<a id="sym-338820"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 236 · function

```
const TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::Find() const
```

AST · строки 236–239

```
238 Возвращает Cast<ValueType>(Find(ValueType::StaticStruct()))
```

<a id="sym-338821"></a>

## UE::UAF::FUnboundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 242 · function

```
TUnboundValueMap<ValueType> * UE::UAF::FUnboundMapCollection::FindOrAdd()
```

AST · строки 242–250

```
244 Если (TUnboundValueMap<ValueType>* Map = Find<ValueType>())
246   Возвращает Map
249 Возвращает Add<ValueType>()
```

<a id="sym-338822"></a>

## UE::UAF::FUnboundMapCollection::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 252 · function

```
FUnboundMapCollection::FIterator UE::UAF::FUnboundMapCollection::CreateIterator()
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает FIterator(*this)
```

<a id="sym-338823"></a>

## UE::UAF::FUnboundMapCollection::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 257 · function

```
FUnboundMapCollection::FConstIterator UE::UAF::FUnboundMapCollection::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FConstIterator(*this)
```

<a id="sym-338824"></a>

## UE::UAF::FUnboundMapCollectionHeap::FUnboundMapCollectionHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 262 · function

```
UE::UAF::FUnboundMapCollectionHeap::FUnboundMapCollectionHeap()
```

AST · строки 262–265

```
263 Инициализирует — : FUnboundMapCollection(&FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
264 Пустое тело функции.
```

<a id="sym-338825"></a>

## UE::UAF::FUnboundMapCollectionStack::FUnboundMapCollectionStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 267 · function

```
UE::UAF::FUnboundMapCollectionStack::FUnboundMapCollectionStack()
```

AST · строки 267–270

```
268 Инициализирует — : FUnboundMapCollection(&FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
269 Пустое тело функции.
```

<a id="sym-338826"></a>

## UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 273 · function

```
UE::UAF::TUnboundMapCollectionIterator::TUnboundMapCollectionIterator(ContainerType & Collection)
```

AST · строки 273–277

```
274 Инициализирует — : EntryPtr(Collection.Maps) , EntryEndPtr(Collection.Maps + Collection.MapCount)
276 Пустое тело функции.
```

<a id="sym-338827"></a>

## UE::UAF::TUnboundMapCollectionIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 280 · function

```
TUnboundMapCollectionIterator<ContainerType> & UE::UAF::TUnboundMapCollectionIterator::operator ++()
```

Границы Ctags · строки 280–284

```
282 Операция — ++EntryPtr
283 Возвращает *this
```

<a id="sym-338828"></a>

## UE::UAF::TUnboundMapCollectionIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 287 · function

```
UE::UAF::TUnboundMapCollectionIterator::operator bool() const
```

Результат определяет оператор != для левого операнда EntryPtr и правого операнда EntryEndPtr.

Границы Ctags · строки 287–290

```
289 Возвращает EntryPtr != EntryEndPtr
```

<a id="sym-338829"></a>

## UE::UAF::TUnboundMapCollectionIterator::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 293 · function

```
UScriptStruct * UE::UAF::TUnboundMapCollectionIterator::GetValueType() const
```

AST · строки 293–296

```
295 Возвращает EntryPtr->ValueType
```

<a id="sym-338830"></a>

## UE::UAF::TUnboundMapCollectionIterator::GetMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundMapCollection.h, строка 299 · function

```
TUnboundMapCollectionIterator<ContainerType>::MapType UE::UAF::TUnboundMapCollectionIterator::GetMap() const
```

AST · строки 299–302

```
301 Возвращает EntryPtr->Map
```

<a id="sym-338831"></a>

## UE::UAF::FUnboundValueMap::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 19 · prototype

```
UE::UAF::FUnboundValueMap::UE_NONCOPYABLE(FUnboundValueMap)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338832"></a>

## UE::UAF::FUnboundValueMap::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 22 · prototype

```
UE_API bool UE::UAF::FUnboundValueMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337283)

Комментарий исходника

```
Returns whether or not this map has any values
```

<a id="sym-338833"></a>

## UE::UAF::FUnboundValueMap::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 25 · prototype

```
UE_API int32 UE::UAF::FUnboundValueMap::Num() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337284)

Комментарий исходника

```
Returns the number of mapped values
```

<a id="sym-338834"></a>

## UE::UAF::FUnboundValueMap::Max

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 28 · prototype

```
UE_API int32 UE::UAF::FUnboundValueMap::Max() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337285)

Комментарий исходника

```
Returns the maximum number of values we can map
```

<a id="sym-338835"></a>

## UE::UAF::FUnboundValueMap::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 31 · prototype

```
UE_API UScriptStruct * UE::UAF::FUnboundValueMap::GetValueType() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337286)

Комментарий исходника

```
Returns the mapped value type
```

<a id="sym-338836"></a>

## UE::UAF::FUnboundValueMap::GetAllocatedSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 34 · prototype

```
UE_API int32 UE::UAF::FUnboundValueMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337287)

Комментарий исходника

```
Returns the total allocated size for this map
```

<a id="sym-338837"></a>

## UE::UAF::FUnboundValueMap::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 37 · prototype

```
UE_API FReallocFun UE::UAF::FUnboundValueMap::GetAllocator() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337288)

Комментарий исходника

```
Returns the allocator function this map was initialized with
```

<a id="sym-338838"></a>

## UE::UAF::FUnboundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 40 · prototype

```
FUnboundValueMap * UE::UAF::FUnboundValueMap::Duplicate(FReallocFun InReallocFun) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338839"></a>

## UE::UAF::FUnboundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 44 · prototype

```
void UE::UAF::FUnboundValueMap::CopyTo(FUnboundValueMap & Other) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338840"></a>

## UE::UAF::FUnboundValueMap::MoveTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 49 · prototype

```
UE_API void UE::UAF::FUnboundValueMap::MoveTo(FUnboundValueMap & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337289)

Комментарий исходника

```
Moves the content of this map to another
Both must have matching value types
The content of this map after the move is undefined, just like with move assignment
```

<a id="sym-338841"></a>

## UE::UAF::FUnboundValueMap::IndexOf

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 52 · prototype

```
int32 UE::UAF::FUnboundValueMap::IndexOf(FName Name) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338888)

Комментарий исходника

```
Finds a mapping and returns its index or INDEX_NONE if not found, O(logN)
```

<a id="sym-338842"></a>

## UE::UAF::FUnboundValueMap::Contains

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 55 · prototype

```
bool UE::UAF::FUnboundValueMap::Contains(FName Name) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338889)

Комментарий исходника

```
Returns whether or not this map contains the specified mapped value, O(logN)
```

<a id="sym-338843"></a>

## UE::UAF::FUnboundValueMap::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 58 · prototype

```
FName UE::UAF::FUnboundValueMap::GetName(int32 Index) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338890)

Комментарий исходника

```
Retrieves a mapping name by index, O(1)
```

<a id="sym-338844"></a>

## UE::UAF::FUnboundValueMap::AddWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 63 · prototype

```
bool UE::UAF::FUnboundValueMap::AddWithSetter(FName Name,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338845"></a>

## UE::UAF::FUnboundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 67 · prototype

```
void UE::UAF::FUnboundValueMap::GetValueWithGetter(int32 Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-338846"></a>

## UE::UAF::FUnboundValueMap::FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 71 · prototype

```
UE_API UE::UAF::FUnboundValueMap::FUnboundValueMap()
```

[Разбор связанной реализации](symbols-0338.md#sym-337280)

Комментарий исходника

```
Default construction for an empty map
```

<a id="sym-338847"></a>

## UE::UAF::FUnboundValueMap::FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 74 · prototype

```
UE_API UE::UAF::FUnboundValueMap::FUnboundValueMap(UScriptStruct * ValueType,FReallocFun ReallocFun,int32 ContainerSize)
```

[Разбор связанной реализации](symbols-0338.md#sym-337281)

Комментарий исходника

```
Constructs a map but does not allocate its memory, derived types are responsible for it
```

<a id="sym-338848"></a>

## UE::UAF::FUnboundValueMap::~FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 77 · prototype

```
UE_API UE::UAF::FUnboundValueMap::~FUnboundValueMap()
```

[Разбор связанной реализации](symbols-0338.md#sym-337282)

Комментарий исходника

```
Destroys the map and frees its memory
```

<a id="sym-338849"></a>

## UE::UAF::FUnboundValueMap::GetNames

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 80 · prototype

```
FName * UE::UAF::FUnboundValueMap::GetNames()
```

[Разбор связанной реализации](symbols-0339.md#sym-338891)

Комментарий исходника

```
Returns a pointer to the start of the names
```

<a id="sym-338850"></a>

## UE::UAF::FUnboundValueMap::GetNames

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 81 · prototype

```
const FName * UE::UAF::FUnboundValueMap::GetNames() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338892)

Комментарий исходника

```
Returns a pointer to the start of the names
```

<a id="sym-338851"></a>

## UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 119 · prototype

```
UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338852"></a>

## UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 122 · prototype

```
UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator(ContainerType & Map)
```

[Разбор связанной реализации](symbols-0339.md#sym-338915)

Комментарий исходника

```
Creates an iterator over the name/value map entries within the specified unbound value map
```

<a id="sym-338853"></a>

## UE::UAF::TUnboundValueMapIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 125 · prototype

```
TUnboundValueMapIterator & UE::UAF::TUnboundValueMapIterator::operator ++()
```

Комментарий исходника

```
Increments and moves the iterator to the next name/value pair
```

<a id="sym-338854"></a>

## UE::UAF::TUnboundValueMapIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 128 · prototype

```
UE::UAF::TUnboundValueMapIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338917)

Комментарий исходника

```
Returns whether or not the iterator still contains values
```

<a id="sym-338855"></a>

## UE::UAF::TUnboundValueMapIterator::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 131 · prototype

```
FName UE::UAF::TUnboundValueMapIterator::GetName() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338918)

Комментарий исходника

```
Returns the name of the current name/value pair
```

<a id="sym-338856"></a>

## UE::UAF::TUnboundValueMapIterator::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 134 · prototype

```
ValuePtrType UE::UAF::TUnboundValueMapIterator::GetValue() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338919)

Комментарий исходника

```
Returns the value of the current name/value pair
```

<a id="sym-338857"></a>

## UE::UAF::TUnboundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 155 · prototype

```
FUnboundValueMap * UE::UAF::TUnboundValueMap::Duplicate(FReallocFun InReallocFun) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338895)

Комментарий исходника

```
Returns a copy of this map using the specified allocator
```

<a id="sym-338858"></a>

## UE::UAF::TUnboundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 159 · prototype

```
void UE::UAF::TUnboundValueMap::CopyTo(FUnboundValueMap & Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338896)

Комментарий исходника

```
Copies the content of this map into another
Both must have matching value types
```

<a id="sym-338859"></a>

## UE::UAF::TUnboundValueMap::AddWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 164 · prototype

```
bool UE::UAF::TUnboundValueMap::AddWithSetter(FName Name,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

[Разбор связанной реализации](symbols-0339.md#sym-338897)

Комментарий исходника

```
Adds a new mapping, sets the value using the provided setter, O(logN)
Returns whether or not we inserted (we can fail if a value with that name already exists)
The value setter (and/or caller) is responsible for validating the value type
```

<a id="sym-338860"></a>

## UE::UAF::TUnboundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 168 · prototype

```
void UE::UAF::TUnboundValueMap::GetValueWithGetter(int32 Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338898)

Комментарий исходника

```
Gets a value at the specified index using a value getter function, O(1)
The value getter (and/or caller) is responsible for validating the value type
```

<a id="sym-338861"></a>

## UE::UAF::TUnboundValueMap::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 172 · prototype

```
bool UE::UAF::TUnboundValueMap::Add(FName Name,const InValueType & Value)
```

[Разбор связанной реализации](symbols-0339.md#sym-338899)

Комментарий исходника

```
Adds a new mapping, O(logN)
Returns whether or not we inserted (we can fail if a value with that name already exists)
```

<a id="sym-338862"></a>

## UE::UAF::TUnboundValueMap::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 176 · prototype

```
bool UE::UAF::TUnboundValueMap::Append(FName Name,const InValueType & Value)
```

[Разбор связанной реализации](symbols-0339.md#sym-338900)

Комментарий исходника

```
Adds a new mapping at the end of the map, must be sorted, O(1)
Returns whether or not we inserted (we can fail if the value isn't sorted to land at the end of the map)
```

<a id="sym-338863"></a>

## UE::UAF::TUnboundValueMap::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 180 · prototype

```
bool UE::UAF::TUnboundValueMap::Remove(FName Name)
```

[Разбор связанной реализации](symbols-0339.md#sym-338901)

Комментарий исходника

```
Removes a mapping, O(logN)
Returns whether or not we removed the value (we can fail if the name isn't found)
```

<a id="sym-338864"></a>

## UE::UAF::TUnboundValueMap::RemoveAt

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 183 · prototype

```
void UE::UAF::TUnboundValueMap::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-0339.md#sym-338902)

Комментарий исходника

```
Removes a mapping, O(1)
```

<a id="sym-338865"></a>

## UE::UAF::TUnboundValueMap::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 186 · prototype

```
InValueType * UE::UAF::TUnboundValueMap::Find(FName Name)
```

[Разбор связанной реализации](symbols-0339.md#sym-338903)

Комментарий исходника

```
Finds a mapping and returns a pointer to it or nullptr if not found, O(logN)
```

<a id="sym-338866"></a>

## UE::UAF::TUnboundValueMap::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 187 · prototype

```
const InValueType * UE::UAF::TUnboundValueMap::Find(FName Name) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338904)

Комментарий исходника

```
Finds a mapping and returns a pointer to it or nullptr if not found, O(logN)
```

<a id="sym-338867"></a>

## UE::UAF::TUnboundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 190 · prototype

```
InValueType & UE::UAF::TUnboundValueMap::GetValue(int32 Index)
```

[Разбор связанной реализации](symbols-0339.md#sym-338905)

Комментарий исходника

```
Retrieves a mapping value by index, O(1)
```

<a id="sym-338868"></a>

## UE::UAF::TUnboundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 191 · prototype

```
const InValueType & UE::UAF::TUnboundValueMap::GetValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338906)

Комментарий исходника

```
Retrieves a mapping value by index, O(1)
```

<a id="sym-338869"></a>

## UE::UAF::TUnboundValueMap::SetSorted

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 195 · prototype

```
void UE::UAF::TUnboundValueMap::SetSorted(int32 NumValues,GetNamePredicateType GetNamePredicate,GetValuePredicateType GetValuePredicate)
```

[Разбор связанной реализации](symbols-0339.md#sym-338907)

Комментарий исходника

```
Initializes the mapping using sorted inputs, O(N)
```

<a id="sym-338870"></a>

## UE::UAF::TUnboundValueMap::SetUnsorted

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 199 · prototype

```
void UE::UAF::TUnboundValueMap::SetUnsorted(int32 NumValues,GetNamePredicateType GetNamePredicate,GetValuePredicateType GetValuePredicate)
```

[Разбор связанной реализации](symbols-0339.md#sym-338908)

Комментарий исходника

```
Initializes the mapping using unsorted inputs, O(NlogN)
```

<a id="sym-338871"></a>

## UE::UAF::TUnboundValueMap::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 206 · prototype

```
FIterator UE::UAF::TUnboundValueMap::CreateIterator()
```

[Разбор связанной реализации](symbols-0339.md#sym-338910)

Комментарий исходника

```
Returns an iterator over all name/value pairs contained within, sorted by their name
```

<a id="sym-338872"></a>

## UE::UAF::TUnboundValueMap::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 207 · prototype

```
FConstIterator UE::UAF::TUnboundValueMap::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338911)

Комментарий исходника

```
Returns an iterator over all name/value pairs contained within, sorted by their name
```

<a id="sym-338873"></a>

## UE::UAF::TUnboundValueMap::TUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 213 · prototype

```
UE::UAF::TUnboundValueMap::TUnboundValueMap(UScriptStruct * ValueType,FReallocFun ReallocFun,int32 ContainerSize)
```

[Разбор связанной реализации](symbols-0339.md#sym-338893)

Комментарий исходника

```
Constructs a map
```

<a id="sym-338874"></a>

## UE::UAF::TUnboundValueMap::Grow

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 218 · prototype

```
void UE::UAF::TUnboundValueMap::Grow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 420](symbols-0339.md#sym-338897) · [строка 461](symbols-0339.md#sym-338899) · [строка 493](symbols-0339.md#sym-338900)

<a id="sym-338875"></a>

## UE::UAF::TUnboundValueMap::GetValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 221 · prototype

```
InValueType * UE::UAF::TUnboundValueMap::GetValues()
```

[Разбор связанной реализации](symbols-0339.md#sym-338913)

Комментарий исходника

```
Returns a pointer to the start of the values
```

<a id="sym-338876"></a>

## UE::UAF::TUnboundValueMap::GetValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 222 · prototype

```
const InValueType * UE::UAF::TUnboundValueMap::GetValues() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338914)

<a id="sym-338877"></a>

## UE::UAF::FUnboundValueMapJoinOp::HasPredicateWithKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 234 · function

```
bool UE::UAF::FUnboundValueMapJoinOp::HasPredicateWithKey()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-338878"></a>

## UE::UAF::FUnboundValueMapJoinOp::IsLessThan

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 236 · function

```
bool UE::UAF::FUnboundValueMapJoinOp::IsLessThan(FName LHS,FName RHS) const
```

Возвращает результат LHS.FastLess с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает LHS.FastLess(RHS)
```

<a id="sym-338879"></a>

## UE::UAF::FUnboundValueMapJoinOp::GetLargestKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 242 · function

```
FName UE::UAF::FUnboundValueMapJoinOp::GetLargestKey() const
```

AST · строки 242–242

```
242 Возвращает FName(FNameEntryId::FromUnstableInt(MAX_int32), FNameEntryId::FromUnstableInt(MAX_int32), MAX_int32)
```

<a id="sym-338880"></a>

## UE::UAF::FUnboundValueMapJoinOp::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 245 · function

```
FName UE::UAF::FUnboundValueMapJoinOp::GetKey(const IteratorType & It) const
```

Возвращает результат It.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает It.GetName()
```

<a id="sym-338881"></a>

## UE::UAF::FUnboundValueMapJoinOp::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 248 · function

```
IteratorType::ValuePtrType UE::UAF::FUnboundValueMapJoinOp::GetValue(const IteratorType & It) const
```

Возвращает результат It.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает It.GetValue()
```

<a id="sym-338882"></a>

## UE::UAF::MakeUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 253 · prototype

```
TUnboundValueMap<ValueType> * UE::UAF::MakeUnboundValueMap(FReallocFun ReallocFun)
```

[Разбор связанной реализации](symbols-0339.md#sym-338920)

Комментарий исходника

```
Allocates and constructs a new unbound value map for the specified value type
```

<a id="sym-338883"></a>

## UE::UAF::ReleaseUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 256 · prototype

```
void UE::UAF::ReleaseUnboundValueMap(FUnboundValueMap * Map)
```

[Разбор связанной реализации](symbols-0339.md#sym-338921)

Комментарий исходника

```
Releases and destroys the specified unbound value map
```

<a id="sym-338884"></a>

## UE::UAF::Cast

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 260 · function

```
UE_FORCEINLINE_HINT TUnboundValueMap<ValueType> * UE::UAF::Cast(FUnboundValueMap * Src)
```

Границы Ctags · строки 260–263

```
262 Возвращает Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<TUnboundValueMap<ValueType>*>(Src) : nullptr
```

<a id="sym-338885"></a>

## UE::UAF::Cast

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 267 · function

```
UE_FORCEINLINE_HINT const TUnboundValueMap<ValueType> * UE::UAF::Cast(const FUnboundValueMap * Src)
```

Границы Ctags · строки 267–270

```
269 Возвращает Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<const TUnboundValueMap<ValueType>*>(Src) : nullptr
```

<a id="sym-338886"></a>

## UE::UAF::CastChecked

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 274 · function

```
TUnboundValueMap<ValueType> * UE::UAF::CastChecked(FUnboundValueMap * Src)
```

AST · строки 274–279

```
276 Объявляет — TUnboundValueMap<ValueType>* CastResult = Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<TUnboundValueMap<ValueType>*>(Src) : nullptr;
277 Вызывает check(CastResult)
278 Возвращает CastResult
```

<a id="sym-338887"></a>

## UE::UAF::CastChecked

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 283 · function

```
const TUnboundValueMap<ValueType> * UE::UAF::CastChecked(const FUnboundValueMap * Src)
```

AST · строки 283–288

```
285 Объявляет — const TUnboundValueMap<ValueType>* CastResult = Src != nullptr && ValueType::StaticStruct() == Src->GetValueType() ? static_cast<const TUnboundValueMap<ValueType>*>(Src) : nullptr;
286 Вызывает check(CastResult)
287 Возвращает CastResult
```

<a id="sym-338888"></a>

## UE::UAF::FUnboundValueMap::IndexOf

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 293 · function

```
int32 UE::UAF::FUnboundValueMap::IndexOf(FName Name) const
```

AST · строки 293–305

```
295 Объявляет — const FName* Names = GetNames();
297 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
298 Если (Index >= NumValues || Names[Index] != Name)
301   Возвращает INDEX_NONE
304 Возвращает Index
```

<a id="sym-338889"></a>

## UE::UAF::FUnboundValueMap::Contains

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 307 · function

```
bool UE::UAF::FUnboundValueMap::Contains(FName Name) const
```

AST · строки 307–310

```
309 Возвращает IndexOf(Name) != INDEX_NONE
```

<a id="sym-338890"></a>

## UE::UAF::FUnboundValueMap::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 312 · function

```
FName UE::UAF::FUnboundValueMap::GetName(int32 Index) const
```

AST · строки 312–316

```
314 Вызывает checkf((Index >= 0) & (Index < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index, (long long)NumValues)
315 Возвращает GetNames()[Index]
```

<a id="sym-338891"></a>

## UE::UAF::FUnboundValueMap::GetNames

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 318 · function

```
FName * UE::UAF::FUnboundValueMap::GetNames()
```

AST · строки 318–321

```
320 Возвращает reinterpret_cast<FName*>(DataPtr)
```

<a id="sym-338892"></a>

## UE::UAF::FUnboundValueMap::GetNames

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 323 · function

```
const FName * UE::UAF::FUnboundValueMap::GetNames() const
```

AST · строки 323–326

```
325 Возвращает reinterpret_cast<const FName*>(DataPtr)
```

<a id="sym-338893"></a>

## UE::UAF::TUnboundValueMap::TUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 329 · function

```
UE::UAF::TUnboundValueMap::TUnboundValueMap(UScriptStruct * ValueTypeStruct,FReallocFun InReallocFun,int32 InContainerSize)
```

AST · строки 329–334

```
330 Инициализирует — : FUnboundValueMap(ValueTypeStruct, InReallocFun, InContainerSize)
332 Вызывает check(ValueTypeStruct == InValueType::StaticStruct())
333 Вызывает check(InContainerSize == sizeof(TUnboundValueMap<InValueType>))
```

<a id="sym-338894"></a>

## UE::UAF::TUnboundValueMap::~TUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 337 · function

```
UE::UAF::TUnboundValueMap::~TUnboundValueMap()
```

AST · строки 337–347

```
339 Если (DataPtr != nullptr)
342   Вызывает DestructItems<InValueType>(GetValues(), NumValues)
344   Записывает в DataPtr значение nullptr
345   Записывает в NumValues значение MaxValues = 0
```

<a id="sym-338895"></a>

## UE::UAF::TUnboundValueMap::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 350 · function

```
FUnboundValueMap * UE::UAF::TUnboundValueMap::Duplicate(FReallocFun InReallocFun) const
```

AST · строки 350–369

```
352 Объявляет — TUnboundValueMap<InValueType>* Copy = MakeUnboundValueMap<InValueType>(InReallocFun);
354 Если (NumValues != 0)
356   Вызывает check(Copy->MaxValues == 0 && Copy->DataPtr == nullptr)
358   Объявляет — const int32 NewSize = Align(sizeof(FName) * NumValues, ValueTypeAlignment) + (sizeof(InValueType) * NumValues);
360   Записывает в Copy->DataPtr значение (*InReallocFun)(nullptr, 0, NewSize)
361   Записывает в Copy->NumValues значение NumValues
362   Записывает в Copy->MaxValues значение NumValues
364   Вызывает ConstructItems<FName>(Copy->GetNames(), GetNames(), NumValues)
365   Вызывает ConstructItems<InValueType>(Copy->GetValues(), GetValues(), NumValues)
368 Возвращает Copy
```

<a id="sym-338896"></a>

## UE::UAF::TUnboundValueMap::CopyTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 372 · function

```
void UE::UAF::TUnboundValueMap::CopyTo(FUnboundValueMap & Other) const
```

AST · строки 372–403

```
374 Вызывает checkf(ValueTypeStruct == Other.GetValueType(), TEXT("Value types must match to allow copying"))
376 Объявляет — TUnboundValueMap<InValueType>& Copy = reinterpret_cast<TUnboundValueMap<InValueType>&>(Other);
379 Если (Copy.NumValues != 0)
382   Вызывает DestructItems<InValueType>(Copy.GetValues(), Copy.NumValues)
386 Если (Copy.MaxValues != NumValues)
388   Объявляет — const int32 OldSize = Align(sizeof(FName) * Copy.MaxValues, ValueTypeAlignment) + (sizeof(InValueType) * Copy.MaxValues);
389   Объявляет — const int32 NewSize = Align(sizeof(FName) * NumValues, ValueTypeAlignment) + (sizeof(InValueType) * NumValues);
391   Записывает в Copy.DataPtr значение (*Copy.ReallocFun)(Copy.DataPtr, OldSize, NewSize)
392   Записывает в Copy.MaxValues значение NumValues
396 Если (NumValues != 0)
398   Вызывает ConstructItems<FName>(Copy.GetNames(), GetNames(), NumValues)
399   Вызывает ConstructItems<InValueType>(Copy.GetValues(), GetValues(), NumValues)
402 Записывает в Copy.NumValues значение NumValues
```

<a id="sym-338897"></a>

## UE::UAF::TUnboundValueMap::AddWithSetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 406 · function

```
bool UE::UAF::TUnboundValueMap::AddWithSetter(FName Name,const TFunctionRef<void (UScriptStruct * ValueType,uint8 * OutValuePtr)> & ValueSetter)
```

AST · строки 406–436

```
408 Объявляет — FName* Names = GetNames();
410 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
411 Если (Index < NumValues && Names[Index] == Name)
414   Возвращает false
417 Если (NumValues >= MaxValues)
420   Вызывает Grow()
422   Записывает в Names значение GetNames()
425 Объявляет — InValueType* Values = GetValues();
428 Объявляет — const int32 NumToMove = NumValues - Index;
429 Вызывает RelocateConstructItems<FName>(Names + Index + 1, Names + Index, NumToMove)
430 Вызывает RelocateConstructItems<InValueType>(Values + Index + 1, Values + Index, NumToMove)
431 Операция — new(Names + Index) FName(Name)
432 Вызывает ValueSetter(ValueTypeStruct, reinterpret_cast<uint8*>(Values + Index))
433 Операция — NumValues++
435 Возвращает true
```

<a id="sym-338898"></a>

## UE::UAF::TUnboundValueMap::GetValueWithGetter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 439 · function

```
void UE::UAF::TUnboundValueMap::GetValueWithGetter(int32 Index,const TFunctionRef<void (UScriptStruct * ValueType,const uint8 * ValuePtr)> & ValueGetter) const
```

AST · строки 439–444

```
441 Вызывает checkf((Index >= 0) & (Index < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index, (long long)NumValues)
442 Объявляет — const InValueType* ValuePtr = GetValues() + Index;
443 Вызывает ValueGetter(ValueTypeStruct, reinterpret_cast<const uint8*>(ValuePtr))
```

<a id="sym-338899"></a>

## UE::UAF::TUnboundValueMap::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 447 · function

```
bool UE::UAF::TUnboundValueMap::Add(FName Name,const InValueType & Value)
```

AST · строки 447–477

```
449 Объявляет — FName* Names = GetNames();
451 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
452 Если (Index < NumValues && Names[Index] == Name)
455   Возвращает false
458 Если (NumValues >= MaxValues)
461   Вызывает Grow()
463   Записывает в Names значение GetNames()
466 Объявляет — InValueType* Values = GetValues();
469 Объявляет — const int32 NumToMove = NumValues - Index;
470 Вызывает RelocateConstructItems<FName>(Names + Index + 1, Names + Index, NumToMove)
471 Вызывает RelocateConstructItems<InValueType>(Values + Index + 1, Values + Index, NumToMove)
472 Операция — new(Names + Index) FName(Name)
473 Операция — new(Values + Index) InValueType(Value)
474 Операция — NumValues++
476 Возвращает true
```

<a id="sym-338900"></a>

## UE::UAF::TUnboundValueMap::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 480 · function

```
bool UE::UAF::TUnboundValueMap::Append(FName Name,const InValueType & Value)
```

AST · строки 480–506

```
482 Объявляет — FName* Names = GetNames();
484 Если (NumValues != 0 && !Names[NumValues - 1].FastLess(Name))
487   Возвращает false
490 Если (NumValues >= MaxValues)
493   Вызывает Grow()
495   Записывает в Names значение GetNames()
498 Объявляет — InValueType* Values = GetValues();
501 Операция — new(Names + NumValues) FName(Name)
502 Операция — new(Values + NumValues) InValueType(Value)
503 Операция — NumValues++
505 Возвращает true
```

<a id="sym-338901"></a>

## UE::UAF::TUnboundValueMap::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 509 · function

```
bool UE::UAF::TUnboundValueMap::Remove(FName Name)
```

AST · строки 509–523

```
511 Объявляет — const FName* Names = GetNames();
513 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
514 Если (Index >= NumValues || Names[Index] != Name)
517   Возвращает false
520 Вызывает RemoveAt(Index)
522 Возвращает true
```

<a id="sym-338902"></a>

## UE::UAF::TUnboundValueMap::RemoveAt

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 526 · function

```
void UE::UAF::TUnboundValueMap::RemoveAt(int32 Index)
```

AST · строки 526–540

```
528 Вызывает checkf((Index >= 0) & (Index < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index, (long long)NumValues)
530 Объявляет — FName* Names = GetNames();
531 Объявляет — InValueType* Values = GetValues();
534 Вызывает DestructItem<InValueType>(Values + Index)
536 Объявляет — const int32 NumToMove = NumValues - Index - 1;
537 Вызывает RelocateConstructItems<FName>(Names + Index, Names + Index + 1, NumToMove)
538 Вызывает RelocateConstructItems<InValueType>(Values + Index, Values + Index + 1, NumToMove)
539 Операция — NumValues--
```

<a id="sym-338903"></a>

## UE::UAF::TUnboundValueMap::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 543 · function

```
InValueType * UE::UAF::TUnboundValueMap::Find(FName Name)
```

AST · строки 543–555

```
545 Объявляет — const FName* Names = GetNames();
547 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
548 Если (Index >= NumValues || Names[Index] != Name)
551   Возвращает nullptr
554 Возвращает GetValues() + Index
```

<a id="sym-338904"></a>

## UE::UAF::TUnboundValueMap::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 558 · function

```
const InValueType * UE::UAF::TUnboundValueMap::Find(FName Name) const
```

AST · строки 558–570

```
560 Объявляет — const FName* Names = GetNames();
562 Объявляет — const int32 Index = Algo::LowerBound(TArrayView<const FName>(Names, NumValues), Name, FNameFastLess());
563 Если (Index >= NumValues || Names[Index] != Name)
566   Возвращает nullptr
569 Возвращает GetValues() + Index
```

<a id="sym-338905"></a>

## UE::UAF::TUnboundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 573 · function

```
InValueType & UE::UAF::TUnboundValueMap::GetValue(int32 Index)
```

Границы Ctags · строки 573–578

```
575 Вызывает checkf((Index >= 0) & (Index < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index, (long long)NumValues)
577 Возвращает GetValues()[Index]
```

<a id="sym-338906"></a>

## UE::UAF::TUnboundValueMap::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 581 · function

```
const InValueType & UE::UAF::TUnboundValueMap::GetValue(int32 Index) const
```

Границы Ctags · строки 581–586

```
583 Вызывает checkf((Index >= 0) & (Index < NumValues), TEXT("Map index out of bounds: %lld into an map of size %lld"), (long long)Index, (long long)NumValues)
585 Возвращает GetValues()[Index]
```

<a id="sym-338907"></a>

## UE::UAF::TUnboundValueMap::SetSorted

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 590 · function

```
void UE::UAF::TUnboundValueMap::SetSorted(int32 InNumValues,GetNamePredicateType GetNamePredicate,GetValuePredicateType GetValuePredicate)
```

AST · строки 590–624

```
593 Если (NumValues != 0)
596   Вызывает DestructItems<InValueType>(GetValues(), NumValues)
600 Если (MaxValues != InNumValues)
602   Объявляет — const int32 OldSize = Align(sizeof(FName) * MaxValues, ValueTypeAlignment) + (sizeof(InValueType) * MaxValues);
603   Объявляет — const int32 NewSize = Align(sizeof(FName) * InNumValues, ValueTypeAlignment) + (sizeof(InValueType) * InNumValues);
605   Записывает в DataPtr значение (*ReallocFun)(DataPtr, OldSize, NewSize)
606   Записывает в MaxValues значение InNumValues
609 Объявляет — FName* Names = GetNames();
610 Объявляет — InValueType* Values = GetValues();
613 Записывает в NumValues значение InNumValues
616 Цикл — for (int32 Index = 0; Index < InNumValues; ++Index)
618   Объявляет — const FName Name = GetNamePredicate(Index);
619   Вызывает checkf(Index == 0 || Names[Index - 1].FastLess(Name), TEXT("Attempting to initialize an unbound value map from unsorted data"))
621   Операция — new(Names + Index) FName(Name)
622   Операция — new(Values + Index) InValueType(GetValuePredicate(Index))
```

<a id="sym-338908"></a>

## UE::UAF::TUnboundValueMap::SetUnsorted

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 628 · function

```
void UE::UAF::TUnboundValueMap::SetUnsorted(int32 InNumValues,GetNamePredicateType GetNamePredicate,GetValuePredicateType GetValuePredicate)
```

AST · строки 628–686

```
631 Если (NumValues != 0)
634   Вызывает DestructItems<InValueType>(GetValues(), NumValues)
638 Если (MaxValues != InNumValues)
640   Объявляет — const int32 OldSize = Align(sizeof(FName) * MaxValues, ValueTypeAlignment) + (sizeof(InValueType) * MaxValues);
641   Объявляет — const int32 NewSize = Align(sizeof(FName) * InNumValues, ValueTypeAlignment) + (sizeof(InValueType) * InNumValues);
643   Записывает в DataPtr значение (*ReallocFun)(DataPtr, OldSize, NewSize)
644   Записывает в MaxValues значение InNumValues
647 Объявляет — FName* Names = GetNames();
648 Объявляет — InValueType* Values = GetValues();
651 Записывает в NumValues значение InNumValues
653 Ветка препроцессора — #if 1
656   Операция — using FTmpElementType = TPair<FName, InValueType>;
657   Объявляет — TArray<FTmpElementType> TmpElements;
658   Вызывает TmpElements.Reserve(InNumValues)
659   Цикл — for (int32 Index = 0; Index < InNumValues; ++Index)
661     Вызывает TmpElements.Emplace(FTmpElementType{ FName(GetNamePredicate(Index)), InValueType(GetValuePredicate(Index)) })
665   Вызывает Algo::Sort(TmpElements, [](const FTmpElementType& LHS, const FTmpElementType& RHS) { return LHS.Key.FastLess(RHS.Key); })
668   Цикл — for (int32 Index = 0; Index < InNumValues; ++Index)
670     Объявляет — const FTmpElementType& Element = TmpElements[Index];
672     Операция — new(Names + Index) FName(Element.Key)
673     Операция — new(Values + Index) InValueType(Element.Value)
675   Ветка препроцессора — #else
677     Цикл — for (int32 Index = 0; Index < InNumValues; ++Index)
679       Операция — new(Names + Index) FName(GetNamePredicate(Index))
680       Операция — new(Values + Index) InValueType(GetValuePredicate(Index))
```

<a id="sym-338909"></a>

## UE::UAF::TUnboundValueMap::SetUnsorted::__anonb0d091290102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 665 · function

```
UE::UAF::TUnboundValueMap::SetUnsorted::__anonb0d091290102(const FTmpElementType& LHS, const FTmpElementType& RHS)
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — []
665 Возвращает LHS.Key.FastLess(RHS.Key)
```

<a id="sym-338910"></a>

## UE::UAF::TUnboundValueMap::CreateIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 689 · function

```
TUnboundValueMap<InValueType>::FIterator UE::UAF::TUnboundValueMap::CreateIterator()
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает FIterator(*this)
```

<a id="sym-338911"></a>

## UE::UAF::TUnboundValueMap::CreateConstIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 695 · function

```
TUnboundValueMap<InValueType>::FConstIterator UE::UAF::TUnboundValueMap::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает FConstIterator(*this)
```

<a id="sym-338912"></a>

## UE::UAF::TUnboundValueMap::Grow

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 701 · function

```
FORCENOINLINE void UE::UAF::TUnboundValueMap::Grow()
```

AST · строки 701–737

```
703 Объявляет — const bool bAllowQuantize = false;
704 Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(MaxValues + 1, MaxValues, 1, bAllowQuantize);
706 Объявляет — const int32 OldValuesOffset = Align(sizeof(FName) * MaxValues, ValueTypeAlignment);
707 Объявляет — const int32 NewValuesOffset = Align(sizeof(FName) * NewCapacity, ValueTypeAlignment);
708 Объявляет — const int32 OldSize = OldValuesOffset + (sizeof(InValueType) * MaxValues);
709 Объявляет — const int32 NewSize = NewValuesOffset + (sizeof(InValueType) * NewCapacity);
716 Объявляет — FName* OldNames = GetNames();
717 Объявляет — InValueType* OldValues = GetValues();
720 Объявляет — uint8* NewDataPtr = (*ReallocFun)(nullptr, 0, NewSize);
723 Объявляет — FName* NewNames = reinterpret_cast<FName*>(NewDataPtr);
724 Объявляет — InValueType* NewValues = reinterpret_cast<InValueType*>(NewDataPtr + NewValuesOffset);
727 Вызывает RelocateConstructItems<FName>(NewNames, OldNames, NumValues)
728 Вызывает RelocateConstructItems<InValueType>(NewValues, OldValues, NumValues)
731 Вызывает (*ReallocFun)(DataPtr, OldSize, 0)
734 Записывает в DataPtr значение NewDataPtr
736 Записывает в MaxValues значение NewCapacity
```

<a id="sym-338913"></a>

## UE::UAF::TUnboundValueMap::GetValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 740 · function

```
InValueType * UE::UAF::TUnboundValueMap::GetValues()
```

AST · строки 740–744

```
742 Объявляет — const int32 ValuesOffset = Align(MaxValues * sizeof(FName), ValueTypeAlignment);
743 Возвращает reinterpret_cast<InValueType*>(DataPtr + ValuesOffset)
```

<a id="sym-338914"></a>

## UE::UAF::TUnboundValueMap::GetValues

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 747 · function

```
const InValueType * UE::UAF::TUnboundValueMap::GetValues() const
```

AST · строки 747–751

```
749 Объявляет — const int32 ValuesOffset = Align(MaxValues * sizeof(FName), ValueTypeAlignment);
750 Возвращает reinterpret_cast<const InValueType*>(DataPtr + ValuesOffset)
```

<a id="sym-338915"></a>

## UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 754 · function

```
UE::UAF::TUnboundValueMapIterator::TUnboundValueMapIterator(ContainerType & Map)
```

AST · строки 754–759

```
755 Инициализирует — : NamePtr(Map.GetNames()) , ValuePtr(Map.GetValues()) , NameEndPtr(NamePtr + Map.Num())
758 Пустое тело функции.
```

<a id="sym-338916"></a>

## UE::UAF::TUnboundValueMapIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 762 · function

```
TUnboundValueMapIterator<ContainerType> & UE::UAF::TUnboundValueMapIterator::operator ++()
```

Границы Ctags · строки 762–767

```
764 Операция — ++NamePtr
765 Операция — ++ValuePtr
766 Возвращает *this
```

<a id="sym-338917"></a>

## UE::UAF::TUnboundValueMapIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 770 · function

```
UE::UAF::TUnboundValueMapIterator::operator bool() const
```

Результат определяет оператор != для левого операнда NamePtr и правого операнда NameEndPtr.

Границы Ctags · строки 770–773

```
772 Возвращает NamePtr != NameEndPtr
```

<a id="sym-338918"></a>

## UE::UAF::TUnboundValueMapIterator::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 776 · function

```
FName UE::UAF::TUnboundValueMapIterator::GetName() const
```

AST · строки 776–779

```
778 Возвращает *NamePtr
```

<a id="sym-338919"></a>

## UE::UAF::TUnboundValueMapIterator::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 782 · function

```
TUnboundValueMapIterator<ContainerType>::ValuePtrType UE::UAF::TUnboundValueMapIterator::GetValue() const
```

AST · строки 782–785

```
784 Возвращает ValuePtr
```

<a id="sym-338920"></a>

## UE::UAF::MakeUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 788 · function

```
TUnboundValueMap<ValueType> * UE::UAF::MakeUnboundValueMap(FReallocFun ReallocFun)
```

AST · строки 788–797

```
790 Объявляет — const int32 ContainerSize = sizeof(TUnboundValueMap<ValueType>);
793 Объявляет — uint8* Ptr = (*ReallocFun)(nullptr, 0, ContainerSize);
796 Возвращает new(Ptr) TUnboundValueMap<ValueType>(ValueType::StaticStruct(), ReallocFun, ContainerSize)
```

<a id="sym-338921"></a>

## UE::UAF::ReleaseUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/UnboundValueMap.h, строка 799 · function

```
void UE::UAF::ReleaseUnboundValueMap(FUnboundValueMap * Map)
```

AST · строки 799–812

```
801 Если (Map == nullptr)
803   Завершает вызов без значения
806 Объявляет — const int32 ContainerSize = Map->ContainerSize;
807 Объявляет — const FReallocFun ReallocFun = Map->ReallocFun;
809 Вызывает Map->~FUnboundValueMap()
811 Вызывает (*ReallocFun)(reinterpret_cast<uint8*>(Map), ContainerSize, 0)
```

<a id="sym-338922"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 35 · prototype

```
UE_API UE::UAF::FValueBundle::FValueBundle(const FAttributeNamedSetPtr & NamedSet,FReallocFun InReallocFun)
```

[Разбор связанной реализации](symbols-0338.md#sym-337292)

<a id="sym-338923"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 36 · prototype

```
UE_API UE::UAF::FValueBundle::FValueBundle(const FValueBundle & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337290)

<a id="sym-338924"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 37 · prototype

```
UE_API UE::UAF::FValueBundle::FValueBundle(FValueBundle && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337291)

<a id="sym-338925"></a>

## UE::UAF::FValueBundle::~FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 38 · prototype

```
UE_API UE::UAF::FValueBundle::~FValueBundle()
```

[Разбор связанной реализации](symbols-0338.md#sym-337293)

<a id="sym-338926"></a>

## UE::UAF::FValueBundle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 40 · prototype

```
UE_API FValueBundle & UE::UAF::FValueBundle::operator =(const FValueBundle & Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337294)

<a id="sym-338927"></a>

## UE::UAF::FValueBundle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 41 · prototype

```
UE_API FValueBundle & UE::UAF::FValueBundle::operator =(FValueBundle && Other)
```

[Разбор связанной реализации](symbols-0338.md#sym-337295)

<a id="sym-338928"></a>

## UE::UAF::FValueBundle::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 44 · prototype

```
UE_API bool UE::UAF::FValueBundle::IsEmpty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337296)

Комментарий исходника

```
Returns whether or not we are empty
```

<a id="sym-338929"></a>

## UE::UAF::FValueBundle::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 47 · prototype

```
UE_API const FAttributeNamedSetPtr & UE::UAF::FValueBundle::GetNamedSet() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337297)

Комментарий исходника

```
Returns the named set this collection maps to
```

<a id="sym-338930"></a>

## UE::UAF::FValueBundle::GetValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 50 · prototype

```
UE_API FValueSpace UE::UAF::FValueBundle::GetValueSpace() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337298)

Комментарий исходника

```
Returns the space our values live in
```

<a id="sym-338931"></a>

## UE::UAF::FValueBundle::SetValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 54 · prototype

```
UE_API void UE::UAF::FValueBundle::SetValueSpace(FValueSpace ValueSpace)
```

[Разбор связанной реализации](symbols-0338.md#sym-337299)

Комментарий исходника

```
Sets the space our values live in
Note that care must be taken when changing the value space as all values within the collection must be migrated accordingly
```

<a id="sym-338932"></a>

## UE::UAF::FValueBundle::InitWithValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 61 · prototype

```
UE_API void UE::UAF::FValueBundle::InitWithValueSpace(FValueSpace ValueSpace)
```

[Разбор связанной реализации](symbols-0338.md#sym-337300)

Комментарий исходника

```
Sets the space our values line in and default initializes this collection
For local/component space, we initialize with the reference pose
For additive space, we initialize with the additive identity
Other spaces initialize to their identity
Note that only bound values are default initialized
```

<a id="sym-338933"></a>

## UE::UAF::FValueBundle::IsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 64 · prototype

```
UE_API bool UE::UAF::FValueBundle::IsAdditive() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337301)

Комментарий исходника

```
Returns whether or not the space our values live in is additive
```

<a id="sym-338934"></a>

## UE::UAF::FValueBundle::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 67 · prototype

```
UE_API void UE::UAF::FValueBundle::Reset(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0338.md#sym-337302)

Комментарий исходника

```
Resets the collection with the specified named set
```

<a id="sym-338935"></a>

## UE::UAF::FValueBundle::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 70 · prototype

```
UE_API void UE::UAF::FValueBundle::Empty()
```

[Разбор связанной реализации](symbols-0338.md#sym-337303)

Комментарий исходника

```
Clears the collection of any content
```

<a id="sym-338936"></a>

## UE::UAF::FValueBundle::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 73 · prototype

```
UE_API FReallocFun UE::UAF::FValueBundle::GetAllocator() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337304)

Комментарий исходника

```
Returns the allocator function this collection was initialized with
```

<a id="sym-338937"></a>

## UE::UAF::FValueBundle::GetBoundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 76 · prototype

```
UE_API FBoundMapCollection & UE::UAF::FValueBundle::GetBoundValueMaps()
```

[Разбор связанной реализации](symbols-0338.md#sym-337305)

Комментарий исходника

```
Returns a collection of bound value maps
```

<a id="sym-338938"></a>

## UE::UAF::FValueBundle::GetBoundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 77 · prototype

```
UE_API const FBoundMapCollection & UE::UAF::FValueBundle::GetBoundValueMaps() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337306)

Комментарий исходника

```
Returns a collection of bound value maps
```

<a id="sym-338939"></a>

## UE::UAF::FValueBundle::GetUnboundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 80 · prototype

```
UE_API FUnboundMapCollection & UE::UAF::FValueBundle::GetUnboundValueMaps()
```

[Разбор связанной реализации](symbols-0338.md#sym-337307)

Комментарий исходника

```
Returns a collection of unbound value maps
```

<a id="sym-338940"></a>

## UE::UAF::FValueBundle::GetUnboundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 81 · prototype

```
UE_API const FUnboundMapCollection & UE::UAF::FValueBundle::GetUnboundValueMaps() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337308)

Комментарий исходника

```
Returns a collection of unbound value maps
```

<a id="sym-338941"></a>

## UE::UAF::FValueBundleHeap::FValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 105 · prototype

```
UE::UAF::FValueBundleHeap::FValueBundleHeap()
```

[Разбор связанной реализации](symbols-0339.md#sym-338950)

Комментарий исходника

```
Constructs an empty bundle
```

<a id="sym-338942"></a>

## UE::UAF::FValueBundleHeap::FValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 108 · prototype

```
UE::UAF::FValueBundleHeap::FValueBundleHeap(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338951)

Комментарий исходника

```
Constructs an empty bundle based on the specified named set
```

<a id="sym-338943"></a>

## UE::UAF::FValueBundleStack::FValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 118 · prototype

```
UE::UAF::FValueBundleStack::FValueBundleStack()
```

[Разбор связанной реализации](symbols-0339.md#sym-338952)

Комментарий исходника

```
Constructs an empty bundle
```

<a id="sym-338944"></a>

## UE::UAF::FValueBundleStack::FValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 121 · prototype

```
UE::UAF::FValueBundleStack::FValueBundleStack(const FAttributeNamedSetPtr & NamedSet)
```

[Разбор связанной реализации](symbols-0339.md#sym-338953)

Комментарий исходника

```
Constructs an empty bundle based on the specified named set
```

<a id="sym-338945"></a>

## FUAFValueBundle::SetAsRefPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 144 · function

```
void FUAFValueBundle::SetAsRefPose()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Impl.Reset()
```

<a id="sym-338946"></a>

## FUAFValueBundle::IsRefPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 150 · function

```
bool FUAFValueBundle::IsRefPose() const
```

AST · строки 150–153

```
152 Возвращает !Impl.IsValid()
```

<a id="sym-338947"></a>

## FUAFValueBundle::SetAs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 157 · function

```
void FUAFValueBundle::SetAs(ArgsType &&...InArgs)
```

AST · строки 157–161

```
159 Операция — static_assert(std::is_base_of_v<UE::UAF::IVirtualValueBundle, ImplType>, "Value Bundle Implementation must be a child of UE::UAF::IVirtualValueBundle");
160 Записывает в Impl значение MakeShared<ImplType>(Forward<ArgsType>(InArgs)...)
```

<a id="sym-338948"></a>

## FUAFValueBundle::GetImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 164 · function

```
const UE::UAF::IVirtualValueBundle * FUAFValueBundle::GetImpl() const
```

Возвращает результат Impl.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Impl.Get()
```

<a id="sym-338949"></a>

## FUAFValueBundle::GetImplChecked

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 170 · function

```
UE::UAF::IVirtualValueBundle & FUAFValueBundle::GetImplChecked() const
```

Границы Ctags · строки 170–174

```
172 Вызывает check(Impl.IsValid())
173 Возвращает *Impl.Get()
```

<a id="sym-338950"></a>

## UE::UAF::FValueBundleHeap::FValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 186 · function

```
UE::UAF::FValueBundleHeap::FValueBundleHeap()
```

AST · строки 186–189

```
187 Инициализирует — : FValueBundle(nullptr, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
188 Пустое тело функции.
```

<a id="sym-338951"></a>

## UE::UAF::FValueBundleHeap::FValueBundleHeap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 191 · function

```
UE::UAF::FValueBundleHeap::FValueBundleHeap(const FAttributeNamedSetPtr & NamedSet)
```

AST · строки 191–194

```
192 Инициализирует — : FValueBundle(NamedSet, &FAllocatorTypeTrait<FDefaultAllocator>::Realloc)
193 Пустое тело функции.
```

<a id="sym-338952"></a>

## UE::UAF::FValueBundleStack::FValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 196 · function

```
UE::UAF::FValueBundleStack::FValueBundleStack()
```

AST · строки 196–199

```
197 Инициализирует — : FValueBundle(nullptr, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
198 Пустое тело функции.
```

<a id="sym-338953"></a>

## UE::UAF::FValueBundleStack::FValueBundleStack

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueBundle.h, строка 201 · function

```
UE::UAF::FValueBundleStack::FValueBundleStack(const FAttributeNamedSetPtr & NamedSet)
```

AST · строки 201–204

```
202 Инициализирует — : FValueBundle(NamedSet, &FAllocatorTypeTrait<TMemStackAllocator<>>::Realloc)
203 Пустое тело функции.
```

<a id="sym-338954"></a>

## UE::UAF::FValueRuntimeRegistry::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 19 · prototype

```
UE::UAF::FValueRuntimeRegistry::UE_NONCOPYABLE(FValueRuntimeRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-338955"></a>

## UE::UAF::FValueRuntimeRegistry::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 25 · prototype

```
UE_API FValueRuntimeRegistry & UE::UAF::FValueRuntimeRegistry::Get()
```

[Разбор связанной реализации](symbols-0338.md#sym-337311)

Комментарий исходника

```
Returns the value runtime registry instance
```

<a id="sym-338956"></a>

## UE::UAF::FValueRuntimeRegistry::ConstructBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 28 · prototype

```
UE_API FBoundValueMap * UE::UAF::FValueRuntimeRegistry::ConstructBoundValueMap(const FBoundValueMap::FConstructArgs & Args) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337313)

Комментарий исходника

```
Constructs a bound value map from its UStruct value type
```

<a id="sym-338957"></a>

## UE::UAF::FValueRuntimeRegistry::ConstructUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 31 · prototype

```
UE_API FUnboundValueMap * UE::UAF::FValueRuntimeRegistry::ConstructUnboundValueMap(UScriptStruct * ValueType,FReallocFun ReallocFun) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337314)

Комментарий исходника

```
Constructs a name/value map from its UStruct value type
```

<a id="sym-338958"></a>

## UE::UAF::FValueRuntimeRegistry::GetTransformerMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 34 · prototype

```
UE_API FValueTransformerMapPtr UE::UAF::FValueRuntimeRegistry::GetTransformerMap() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337315)

Комментарий исходника

```
Returns the map of known value transformers
```

<a id="sym-338959"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 38 · prototype

```
void UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer()
```

[Разбор связанной реализации](symbols-0339.md#sym-338969)

Комментарий исходника

```
Registers a bound value map of the specified value type
```

<a id="sym-338960"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 42 · prototype

```
void UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer()
```

[Разбор связанной реализации](symbols-0339.md#sym-338971)

Комментарий исходника

```
Registers a name/value map of the specified value type
```

<a id="sym-338961"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterValueTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 45 · prototype

```
bool UE::UAF::FValueRuntimeRegistry::RegisterValueTransformer()
```

[Разбор связанной реализации](symbols-0339.md#sym-338973)

<a id="sym-338962"></a>

## UE::UAF::FValueRuntimeRegistry::FValueRuntimeRegistry

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 48 · prototype

```
UE_API UE::UAF::FValueRuntimeRegistry::FValueRuntimeRegistry()
```

[Разбор связанной реализации](symbols-0338.md#sym-337312)

<a id="sym-338963"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 49 · prototype

```
UE_API void UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer(UScriptStruct * ValueType,BoundValueMapConstructorFun Initializer)
```

[Разбор связанной реализации](symbols-0338.md#sym-337316)

<a id="sym-338964"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 50 · prototype

```
UE_API void UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer(UScriptStruct * ValueType,UnboundValueMapConstructorFun Initializer)
```

[Разбор связанной реализации](symbols-0338.md#sym-337317)

<a id="sym-338965"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBouneValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 51 · prototype

```
UE_API bool UE::UAF::FValueRuntimeRegistry::RegisterBouneValueMapTransformer(FName TransformerName,UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

[Разбор связанной реализации](symbols-0338.md#sym-337318)

<a id="sym-338966"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 52 · prototype

```
UE_API bool UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapTransformer(FName TransformerName,UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

[Разбор связанной реализации](symbols-0338.md#sym-337319)

<a id="sym-338967"></a>

## UE::UAF::FValueRuntimeRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 55 · prototype

```
UE_API void UE::UAF::FValueRuntimeRegistry::Init()
```

[Разбор связанной реализации](symbols-0338.md#sym-337309)

Комментарий исходника

```
Initialize/destroy the global registry
```

<a id="sym-338968"></a>

## UE::UAF::FValueRuntimeRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 56 · prototype

```
UE_API void UE::UAF::FValueRuntimeRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337310)

<a id="sym-338969"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 79 · function

```
void UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer()
```

AST · строки 79–87

```
81 Вызывает RegisterBoundValueMapInitializer(ValueType::StaticStruct(), [](const FBoundValueMap::FConstructArgs& Args) { typename TBoundValueMap<ValueType>::FConstructArgs TypedArgs(Args.TypedSet, Args.ValueType, Args.ReallocFun); return MakeBoundValueMap<ValueType>(Args); })
```

<a id="sym-338970"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer::__anon56ce314d0102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 82 · function

```
UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer::__anon56ce314d0102(const FBoundValueMap::FConstructArgs& Args)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — []
83 Объявляет — typename TBoundValueMap<ValueType>::FConstructArgs TypedArgs(Args.TypedSet, Args.ValueType, Args.ReallocFun);
85 Возвращает MakeBoundValueMap<ValueType>(Args)
```

<a id="sym-338971"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 90 · function

```
void UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer()
```

AST · строки 90–96

```
92 Вызывает RegisterUnboundValueMapInitializer(ValueType::StaticStruct(), [](FReallocFun ReallocFun) { return MakeUnboundValueMap<ValueType>(ReallocFun); })
```

<a id="sym-338972"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer::__anon56ce314d0202

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 93 · function

```
UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer::__anon56ce314d0202(FReallocFun ReallocFun)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает MakeUnboundValueMap<ValueType>(ReallocFun)
```

<a id="sym-338973"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterValueTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueRuntimeRegistry.h, строка 99 · function

```
bool UE::UAF::FValueRuntimeRegistry::RegisterValueTransformer()
```

AST с фрагментами · строки 99–147

```
101 Операция — using TransformerCppType = typename TransformerSpecializationType::TransformerType;
102 Операция — using ValueType = typename TransformerSpecializationType::ValueType;
104 Операция — static_assert(std::is_base_of_v<FValueTransformer, TransformerCppType>, "Specified transformer must derive from FValueTransformer and provide the necessary API");
106 Объявляет — const FName TransformerName = TransformerCppType::TransformerName;
107 Объявляет — UScriptStruct* ValueTypeStruct = ValueType::StaticStruct();
109 Объявляет — bool bSuccess = false;
111 Если (requires { &TransformerSpecializationType::TransformBoundValueMap; })
114   Операция — using FTransformBoundValueMapFunc = typename TransformerCppType::FTransformBoundValueMapFunc;
115   Объявляет — FTransformBoundValueMapFunc SpecializedTransformFunc = &TransformerSpecializationType::TransformBoundValueMap;
117   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // Cast to a raw dummy function pointer type that we exclusively use for storage // The transformer is responsible for casting it back to the original type it specifies auto RawSpecializedTransformFunc = reinterpret_cast<FRawTransformerFunc>(SpecializedTransformFunc);
123   Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS bSuccess |= RegisterBouneValueMapTransformer(TransformerName, ValueTypeStruct, RawSpecializedTransformFunc);
128 Если (requires { &TransformerSpecializationType::TransformUnboundValueMap; })
131   Операция — using FTransformUnboundValueMapFunc = typename TransformerCppType::FTransformUnboundValueMapFunc;
132   Объявляет — FTransformUnboundValueMapFunc SpecializedTransformFunc = &TransformerSpecializationType::TransformUnboundValueMap;
134   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // Cast to a raw dummy function pointer type that we exclusively use for storage // The transformer is responsible for casting it back to the original type it specifies auto RawSpecializedTransformFunc = reinterpret_cast<FRawTransformerFunc>(SpecializedTransformFunc);
140   Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS bSuccess |= RegisterUnboundValueMapTransformer(TransformerName, ValueTypeStruct, RawSpecializedTransformFunc);
146 Возвращает bSuccess
```

<a id="sym-338974"></a>

## UE::UAF::ENUM_CLASS_FLAGS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 54 · prototype

```
UE::UAF::ENUM_CLASS_FLAGS(EMixedSpaceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-338975"></a>

## UE::UAF::FValueSpace::FValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 61 · prototype

```
UE::UAF::FValueSpace::FValueSpace()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338976"></a>

## UE::UAF::FValueSpace::FValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 64 · prototype

```
UE::UAF::FValueSpace::FValueSpace(EValueSpaceType Type,bool bIsAdditive=false)
```

[Разбор связанной реализации](symbols-0339.md#sym-338987)

Комментарий исходника

```
Constructs with the specified space type and additive flag
```

<a id="sym-338977"></a>

## UE::UAF::FValueSpace::FValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 67 · prototype

```
UE::UAF::FValueSpace::FValueSpace(EMixedSpaceFlags Flags,bool bIsAdditive=false)
```

[Разбор связанной реализации](symbols-0339.md#sym-338988)

Комментарий исходника

```
Constructs a mixed space with the specified flags and additive flag
```

<a id="sym-338978"></a>

## UE::UAF::FValueSpace::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 70 · prototype

```
EValueSpaceType UE::UAF::FValueSpace::GetType() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338989)

Комментарий исходника

```
Returns the value space type
```

<a id="sym-338979"></a>

## UE::UAF::FValueSpace::SetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 73 · prototype

```
void UE::UAF::FValueSpace::SetType(EValueSpaceType Type)
```

[Разбор связанной реализации](symbols-0339.md#sym-338990)

Комментарий исходника

```
Sets the value space type, preserving whether we are additive or not
```

<a id="sym-338980"></a>

## UE::UAF::FValueSpace::GetMixedSpaceFlags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 76 · prototype

```
EMixedSpaceFlags UE::UAF::FValueSpace::GetMixedSpaceFlags() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338991)

Комментарий исходника

```
Returns the mixed space flags
```

<a id="sym-338981"></a>

## UE::UAF::FValueSpace::SetMixedSpaceFlags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 79 · prototype

```
void UE::UAF::FValueSpace::SetMixedSpaceFlags(EMixedSpaceFlags Flags)
```

[Разбор связанной реализации](symbols-0339.md#sym-338992)

Комментарий исходника

```
Sets the value space type to mixed along with the specified flags, preserving whether we are additive or not
```

<a id="sym-338982"></a>

## UE::UAF::FValueSpace::IsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 82 · prototype

```
bool UE::UAF::FValueSpace::IsAdditive() const
```

[Разбор связанной реализации](symbols-0339.md#sym-338993)

Комментарий исходника

```
Returns whether we are additive or not
```

<a id="sym-338983"></a>

## UE::UAF::FValueSpace::SetIsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 85 · prototype

```
void UE::UAF::FValueSpace::SetIsAdditive(bool bIsAdditive)
```

[Разбор связанной реализации](symbols-0339.md#sym-338994)

Комментарий исходника

```
Sets whether we are additive or not, preserving the type and mixed flags
```

<a id="sym-338984"></a>

## UE::UAF::FValueSpace::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 88 · prototype

```
bool UE::UAF::FValueSpace::operator ==(FValueSpace Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338995)

Комментарий исходника

```
Equality operators
```

<a id="sym-338985"></a>

## UE::UAF::FValueSpace::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 89 · prototype

```
bool UE::UAF::FValueSpace::operator !=(FValueSpace Other) const
```

[Разбор связанной реализации](symbols-0339.md#sym-338996)

<a id="sym-338986"></a>

## UE::UAF::FValueSpace::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 92 · prototype

```
UE_API FString UE::UAF::FValueSpace::ToString() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337322)

Комментарий исходника

```
Converts this value space into a string representation
```

<a id="sym-338987"></a>

## UE::UAF::FValueSpace::FValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 106 · function

```
UE::UAF::FValueSpace::FValueSpace(EValueSpaceType Type,bool bIsAdditive)
```

AST · строки 106–109

```
107 Инициализирует — : Packed(static_cast<uint16>(Type) | (bIsAdditive ? IS_ADDITIVE_MASK : 0))
108 Пустое тело функции.
```

<a id="sym-338988"></a>

## UE::UAF::FValueSpace::FValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 111 · function

```
UE::UAF::FValueSpace::FValueSpace(EMixedSpaceFlags Flags,bool bIsAdditive)
```

AST · строки 111–114

```
112 Инициализирует — : Packed(static_cast<uint16>(EValueSpaceType::Mixed) | static_cast<uint16>(Flags) | (bIsAdditive ? IS_ADDITIVE_MASK : 0))
113 Пустое тело функции.
```

<a id="sym-338989"></a>

## UE::UAF::FValueSpace::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 116 · function

```
EValueSpaceType UE::UAF::FValueSpace::GetType() const
```

AST · строки 116–119

```
118 Возвращает static_cast<EValueSpaceType>(Packed & SPACE_CATEGORY_MASK)
```

<a id="sym-338990"></a>

## UE::UAF::FValueSpace::SetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 121 · function

```
void UE::UAF::FValueSpace::SetType(EValueSpaceType Type)
```

AST · строки 121–125

```
124 Записывает в Packed значение (Packed & IS_ADDITIVE_MASK) | static_cast<uint16>(Type)
```

<a id="sym-338991"></a>

## UE::UAF::FValueSpace::GetMixedSpaceFlags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 127 · function

```
EMixedSpaceFlags UE::UAF::FValueSpace::GetMixedSpaceFlags() const
```

AST · строки 127–130

```
129 Возвращает static_cast<EMixedSpaceFlags>(Packed & MIXED_SPACE_FLAGS_MASK)
```

<a id="sym-338992"></a>

## UE::UAF::FValueSpace::SetMixedSpaceFlags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 132 · function

```
void UE::UAF::FValueSpace::SetMixedSpaceFlags(EMixedSpaceFlags Flags)
```

AST · строки 132–136

```
135 Записывает в Packed значение (Packed & IS_ADDITIVE_MASK) | static_cast<uint16>(EValueSpaceType::Mixed) | static_cast<uint16>(Flags)
```

<a id="sym-338993"></a>

## UE::UAF::FValueSpace::IsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 138 · function

```
bool UE::UAF::FValueSpace::IsAdditive() const
```

AST · строки 138–141

```
140 Возвращает (Packed & IS_ADDITIVE_MASK) != 0
```

<a id="sym-338994"></a>

## UE::UAF::FValueSpace::SetIsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 143 · function

```
void UE::UAF::FValueSpace::SetIsAdditive(bool bIsAdditive)
```

AST · строки 143–147

```
146 Записывает в Packed значение (Packed & ~IS_ADDITIVE_MASK) | (bIsAdditive ? IS_ADDITIVE_MASK : 0)
```

<a id="sym-338995"></a>

## UE::UAF::FValueSpace::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 149 · function

```
bool UE::UAF::FValueSpace::operator ==(FValueSpace Other) const
```

Результат определяет оператор == для левого операнда Packed и правого операнда Other.Packed.

AST · строки 149–152

```
151 Возвращает Packed == Other.Packed
```

<a id="sym-338996"></a>

## UE::UAF::FValueSpace::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAF/ValueRuntime/ValueSpace.h, строка 154 · function

```
bool UE::UAF::FValueSpace::operator !=(FValueSpace Other) const
```

Результат определяет оператор != для левого операнда Packed и правого операнда Other.Packed.

AST · строки 154–157

```
156 Возвращает Packed != Other.Packed
```

<a id="sym-338997"></a>

## FUAFAssetInstance::FUAFAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 44 · prototype

```
FUAFAssetInstance::FUAFAssetInstance()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-338998"></a>

## FUAFAssetInstance::FUAFAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 46 · prototype

```
UE_API FUAFAssetInstance::FUAFAssetInstance(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337344)

<a id="sym-338999"></a>

## FUAFAssetInstance::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 50 · function

```
const AssetType * FUAFAssetInstance::GetAsset() const
```

AST · строки 50–53

```
52 Возвращает CastChecked<AssetType>(Asset)
```

<a id="sym-339000"></a>

## FUAFAssetInstance::GetAssetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 56 · function

```
FName FUAFAssetInstance::GetAssetName() const
```

AST · строки 56–59

```
58 Возвращает Asset ? Asset->GetFName() : NAME_None
```

