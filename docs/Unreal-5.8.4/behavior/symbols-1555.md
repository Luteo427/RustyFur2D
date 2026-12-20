# Записи 1554001–1555000

[По модулям](README.md) · [Предыдущий том](symbols-1554.md) · [Следующий том](symbols-1556.md)

<a id="sym-1554001"></a>

## FSkeletalMeshAttributesShared::GetNumSourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 203 · prototype

```
int32 FSkeletalMeshAttributesShared::GetNumSourceGeometryParts() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553903)

<a id="sym-1554002"></a>

## FSkeletalMeshAttributesShared::IsSourceGeometryPartValid

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 205 · prototype

```
bool FSkeletalMeshAttributesShared::IsSourceGeometryPartValid(const FSourceGeometryPartID InSourceGeometryPartID) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553904)

<a id="sym-1554003"></a>

## FSkeletalMeshAttributesShared::GetSourceGeometryPartNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 207 · prototype

```
FSourceGeometryPartNameConstRef FSkeletalMeshAttributesShared::GetSourceGeometryPartNames() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553905)

<a id="sym-1554004"></a>

## FSkeletalMeshAttributesShared::GetSourceGeometryPartVertexOffsetAndCounts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 209 · prototype

```
FSourceGeometryPartVertexOffsetAndCountConstRef FSkeletalMeshAttributesShared::GetSourceGeometryPartVertexOffsetAndCounts() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553906)

<a id="sym-1554005"></a>

## FSkeletalMeshAttributesShared::CreateSkinWeightAttributeName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 215 · prototype

```
FName FSkeletalMeshAttributesShared::CreateSkinWeightAttributeName(const FName InProfileName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553880)

Комментарий исходника

```
Construct a name for a skin weight attribute with the given skin weight profile name.
Each mesh description can hold different skin weight profiles, although the default
is always present.
```

<a id="sym-1554006"></a>

## FSkeletalMeshAttributesShared::CreateMorphTargetAttributeName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 218 · prototype

```
FName FSkeletalMeshAttributesShared::CreateMorphTargetAttributeName(const FName InMorphTargetName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553881)

Комментарий исходника

```
Construct a name for a morph target attribute with the given a user-visible morph target name.
```

<a id="sym-1554007"></a>

## FSkeletalMeshAttributes::FSkeletalMeshAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 234 · prototype

```
FSkeletalMeshAttributes::FSkeletalMeshAttributes(FMeshDescription & InMeshDescription)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553841)

<a id="sym-1554008"></a>

## FSkeletalMeshAttributes::Register

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 236 · prototype

```
void FSkeletalMeshAttributes::Register(bool bKeepExistingAttribute=false)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553842)

<a id="sym-1554009"></a>

## FSkeletalMeshAttributes::IsReservedAttributeName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 241 · function

```
bool FSkeletalMeshAttributes::IsReservedAttributeName(const FName InAttributeName)
```

AST · строки 241–252

```
243 Возвращает FStaticMeshAttributes::IsReservedAttributeName(InAttributeName) || IsSkinWeightAttribute(InAttributeName) || IsMorphTargetAttribute(InAttributeName) || InAttributeName == MeshAttribute::Vertex::ImportPointIndex || InAttributeName == MeshAttribute::PolygonGroup::ParentPolygonGroup || InAttributeName == MeshAttribute::Bone::Name || InAttributeName == MeshAttribute::Bone::ParentIndex || InAttributeName == MeshAttribute::Bone::Pose || InAttributeName == MeshAttribute::Bone::Color
```

<a id="sym-1554010"></a>

## FSkeletalMeshAttributes::RegisterImportPointIndexAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 259 · prototype

```
bool FSkeletalMeshAttributes::RegisterImportPointIndexAttribute()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553844)

Комментарий исходника

```
Register an attribute that can be used to maintain a relationship between a given vertex and the point it originated from
 on the original imported mesh. This can be useful when trying to match the stored mesh to the import mesh as stored in the import file
 (e.g. FBX, Alembic, glTF, etc).
```

<a id="sym-1554011"></a>

## FSkeletalMeshAttributes::UnregisterImportPointIndexAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 265 · prototype

```
void FSkeletalMeshAttributes::UnregisterImportPointIndexAttribute()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553845)

Комментарий исходника

```
Convenience function to unregister the attribute that maintains the relationship between a given vertex and the originating point
 on the import mesh. Use if updating the mesh description but no longer maintaining this relationship (e.g. the topology changed and
 so this map cannot possibly be accurate).
```

<a id="sym-1554012"></a>

## FSkeletalMeshAttributes::RegisterPolygonGroupParentAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 272 · prototype

```
bool FSkeletalMeshAttributes::RegisterPolygonGroupParentAttribute()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553846)

Комментарий исходника

```
Register an attribute on the polygon group that can be used for polygon groups that have been split to indicate which
group they got split off from.
@see FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount
```

<a id="sym-1554013"></a>

## FSkeletalMeshAttributes::GetPolygonGroupParents

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 277 · function

```
TPolygonGroupAttributesRef<int32> FSkeletalMeshAttributes::GetPolygonGroupParents()
```

AST · строки 277–277

```
277 Возвращает MeshDescription.PolygonGroupAttributes().GetAttributesRef<int32>(MeshAttribute::PolygonGroup::ParentPolygonGroup)
```

<a id="sym-1554014"></a>

## FSkeletalMeshAttributes::RegisterSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 286 · prototype

```
bool FSkeletalMeshAttributes::RegisterSkinWeightAttribute(const FName InProfileName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553847)

Комментарий исходника

```
Register a new skin weight profile with the given name. The attribute name will encode the profile name and
it will be listed in GetSkinWeightProfileNames(). Returns \c true if the profile was successfully registered.
Returns \c false if the attribute was already registered or if IsValidSkinWeightProfileName() returned false.
```

<a id="sym-1554015"></a>

## FSkeletalMeshAttributes::UnregisterSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 291 · prototype

```
bool FSkeletalMeshAttributes::UnregisterSkinWeightAttribute(const FName InProfileName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553848)

Комментарий исходника

```
Unregister an existing skin weight profile with the given name
Returns \c true if theprofile was successfully unregistered.
Returns \c false if the attribute wasn't registered or if \c InProfileName is empty.
```

<a id="sym-1554016"></a>

## FSkeletalMeshAttributes::GetVertexSkinWeights

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 294 · prototype

```
FSkinWeightsVertexAttributesRef FSkeletalMeshAttributes::GetVertexSkinWeights(const FName InProfileName=NAME_None)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553849)

Комментарий исходника

```
Returns the skin weight profile given by its name. NAME_None corresponds to the default profile.
```

<a id="sym-1554017"></a>

## FSkeletalMeshAttributes::GetVertexSkinWeightsFromAttributeName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 296 · prototype

```
FSkinWeightsVertexAttributesRef FSkeletalMeshAttributes::GetVertexSkinWeightsFromAttributeName(const FName InAttributeName=NAME_None)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553850)

<a id="sym-1554018"></a>

## FSkeletalMeshAttributes::RegisterMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 310 · prototype

```
bool FSkeletalMeshAttributes::RegisterMorphTargetAttribute(const FName InMorphTargetName,const bool bIncludeNormals)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553851)

Комментарий исходника

```
Register a new morph target with the given name. The attribute name will encode the user-defined morph target name and
it will be listed in GetMorphTargetNames(). Returns \c true if the morph target was successfully registered.
Returns \c false if the attribute was already registered or if \c InMorphTargetName is empty.
The position delta is stored as a vertex attributes, and the optional normal is stored as a vertex instance attribute to
allow for hard edges on morph targets.
\param InMorphTargetName The name of the morph target to add. Cannot be empty.
\param bIncludeNormals Set to \c true if per-vertex instance normals (Z-tangent) should be included. Otherwise the normals
will be automatically computed and only the position delta vertex attribute registered.
```

<a id="sym-1554019"></a>

## FSkeletalMeshAttributes::UnregisterMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 315 · prototype

```
bool FSkeletalMeshAttributes::UnregisterMorphTargetAttribute(const FName InMorphTargetName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553852)

Комментарий исходника

```
Unregister an existing morph target with the given name (as returned by GetMorphTargetNames()). Returns \c true if the morph target
was successfully unregistered.
Returns \c false if the attribute wasn't registered or if \c InMorphTargetName is empty.
```

<a id="sym-1554020"></a>

## FSkeletalMeshAttributes::GetVertexMorphPositionDelta

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 319 · prototype

```
TVertexAttributesRef<FVector3f> FSkeletalMeshAttributes::GetVertexMorphPositionDelta(const FName InMorphTargetName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553853)

Комментарий исходника

```
Returns a writable vertex position delta attribute for the given morph target. The delta is the difference between the point position of the
mesh and the point position of the morphed mesh. Adding this value to the point position of the mesh will return the morph point position.
```

<a id="sym-1554021"></a>

## FSkeletalMeshAttributes::GetVertexInstanceMorphNormalDelta

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 325 · prototype

```
TVertexInstanceAttributesRef<FVector3f> FSkeletalMeshAttributes::GetVertexInstanceMorphNormalDelta(const FName InMorphTargetName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553854)

Комментарий исходника

```
Returns a writable vertex instance normal delta attribute for the given morph target. The delta is the difference between the normal vector
of the mesh and the normal vector of the desired morphed mesh. Adding this value to the normal vector of the mesh will return the morph's
normal vector for this vertex instance.
If the morph was not registered to include normals, this will return an invalid attribute.
```

<a id="sym-1554022"></a>

## FSkeletalMeshAttributes::RegisterColorAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 332 · prototype

```
void FSkeletalMeshAttributes::RegisterColorAttribute()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553843)

Комментарий исходника

```
Register an optional color attribute for bones
```

<a id="sym-1554023"></a>

## FSkeletalMeshAttributes::Bones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 334 · prototype

```
FBoneArray & FSkeletalMeshAttributes::Bones()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553855)

<a id="sym-1554024"></a>

## FSkeletalMeshAttributes::BoneAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 336 · prototype

```
TAttributesSet<FBoneID> & FSkeletalMeshAttributes::BoneAttributes()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553856)

<a id="sym-1554025"></a>

## FSkeletalMeshAttributes::ReserveNewBones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 339 · prototype

```
void FSkeletalMeshAttributes::ReserveNewBones(const int InNumBones)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553857)

Комментарий исходника

```
Reserves space for this number of new bones
```

<a id="sym-1554026"></a>

## FSkeletalMeshAttributes::CreateBone

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 342 · prototype

```
FBoneID FSkeletalMeshAttributes::CreateBone()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553858)

Комментарий исходника

```
Adds a new bone and returns its ID
```

<a id="sym-1554027"></a>

## FSkeletalMeshAttributes::CreateBone

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 345 · prototype

```
void FSkeletalMeshAttributes::CreateBone(const FBoneID BoneID)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553859)

Комментарий исходника

```
Adds a new bone  with the given ID
```

<a id="sym-1554028"></a>

## FSkeletalMeshAttributes::DeleteBone

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 348 · prototype

```
void FSkeletalMeshAttributes::DeleteBone(const FBoneID BoneID)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553860)

Комментарий исходника

```
Deletes a bone with the given ID
```

<a id="sym-1554029"></a>

## FSkeletalMeshAttributes::GetBoneNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 350 · prototype

```
FBoneNameAttributesRef FSkeletalMeshAttributes::GetBoneNames()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553861)

<a id="sym-1554030"></a>

## FSkeletalMeshAttributes::GetBoneParentIndices

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 352 · prototype

```
FBoneParentIndexAttributesRef FSkeletalMeshAttributes::GetBoneParentIndices()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553862)

<a id="sym-1554031"></a>

## FSkeletalMeshAttributes::GetBonePoses

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 354 · prototype

```
FBonePoseAttributesRef FSkeletalMeshAttributes::GetBonePoses()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553863)

<a id="sym-1554032"></a>

## FSkeletalMeshAttributes::GetBoneColors

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 356 · prototype

```
FBoneColorAttributesRef FSkeletalMeshAttributes::GetBoneColors()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553864)

<a id="sym-1554033"></a>

## FSkeletalMeshAttributes::RegisterSourceGeometryPartsAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 364 · prototype

```
void FSkeletalMeshAttributes::RegisterSourceGeometryPartsAttributes()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553865)

Комментарий исходника

```
This will register the source geometry attributes and their element container on the mesh description so that
source geometry part information can be stored.
```

<a id="sym-1554034"></a>

## FSkeletalMeshAttributes::SourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 366 · prototype

```
FSourceGeometryPartArray & FSkeletalMeshAttributes::SourceGeometryParts()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553866)

<a id="sym-1554035"></a>

## FSkeletalMeshAttributes::SourceGeometryPartAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 368 · prototype

```
TAttributesSet<FSourceGeometryPartID> & FSkeletalMeshAttributes::SourceGeometryPartAttributes()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553867)

<a id="sym-1554036"></a>

## FSkeletalMeshAttributes::CreateSourceGeometryPart

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 370 · prototype

```
FSourceGeometryPartID FSkeletalMeshAttributes::CreateSourceGeometryPart()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553868)

<a id="sym-1554037"></a>

## FSkeletalMeshAttributes::DeleteSourceGeometryPart

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 372 · prototype

```
void FSkeletalMeshAttributes::DeleteSourceGeometryPart(FSourceGeometryPartID InSourceGeometryPartID)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553869)

<a id="sym-1554038"></a>

## FSkeletalMeshAttributes::GetSourceGeometryPartNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 374 · prototype

```
FSourceGeometryPartNameRef FSkeletalMeshAttributes::GetSourceGeometryPartNames()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553870)

<a id="sym-1554039"></a>

## FSkeletalMeshAttributes::GetSourceGeometryPartVertexOffsetAndCounts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 376 · prototype

```
FSourceGeometryPartVertexOffsetAndCountRef FSkeletalMeshAttributes::GetSourceGeometryPartVertexOffsetAndCounts()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553871)

<a id="sym-1554040"></a>

## FSkeletalMeshConstAttributes::FSkeletalMeshConstAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 392 · function

```
FSkeletalMeshConstAttributes::FSkeletalMeshConstAttributes(const FMeshDescription & InMeshDescription)
```

AST · строки 392–395

```
392 Инициализирует — : FStaticMeshConstAttributes(InMeshDescription), FSkeletalMeshAttributesShared(InMeshDescription)
395 Пустое тело функции.
```

<a id="sym-1554041"></a>

## USkeletalMeshDescription::RegisterAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshDescription.h, строка 17 · prototype

```
void USkeletalMeshDescription::RegisterAttributes()
```

[Разбор связанной реализации](symbols-1554.md#sym-1553907)

<a id="sym-1554042"></a>

## USkeletalMeshDescription::GetRequiredAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshDescription.h, строка 19 · function

```
FSkeletalMeshAttributes & USkeletalMeshDescription::GetRequiredAttributes()
```

Границы Ctags · строки 19–22

```
21 Возвращает static_cast<FSkeletalMeshAttributes&>(*RequiredAttributes)
```

<a id="sym-1554043"></a>

## USkeletalMeshDescription::GetRequiredAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshDescription.h, строка 24 · function

```
const FSkeletalMeshAttributes & USkeletalMeshDescription::GetRequiredAttributes() const
```

Границы Ctags · строки 24–27

```
26 Возвращает static_cast<const FSkeletalMeshAttributes&>(*RequiredAttributes)
```

<a id="sym-1554044"></a>

## FBoneID::FBoneID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 14 · function

```
FBoneID::FBoneID()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1554045"></a>

## FBoneID::FBoneID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 18 · function

```
FBoneID::FBoneID(const FElementID InitElementID)
```

AST · строки 18–21

```
19 Инициализирует — : FElementID( InitElementID.GetValue() )
20 Пустое тело функции.
```

<a id="sym-1554046"></a>

## FBoneID::FBoneID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 23 · function

```
FBoneID::FBoneID(const int32 InitIDValue)
```

AST · строки 23–26

```
24 Инициализирует — : FElementID( InitIDValue )
25 Пустое тело функции.
```

<a id="sym-1554047"></a>

## GetTypeHash

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 28 · function

```
uint32 GetTypeHash(const FBoneID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1554048"></a>

## FSourceGeometryPartID::FSourceGeometryPartID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 39 · prototype

```
FSourceGeometryPartID::FSourceGeometryPartID()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554049"></a>

## FSourceGeometryPartID::FSourceGeometryPartID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 41 · function

```
FSourceGeometryPartID::FSourceGeometryPartID(const FElementID InitElementID)
```

AST · строки 41–44

```
42 Инициализирует — : FElementID( InitElementID.GetValue() )
43 Пустое тело функции.
```

<a id="sym-1554050"></a>

## FSourceGeometryPartID::FSourceGeometryPartID

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 46 · function

```
FSourceGeometryPartID::FSourceGeometryPartID(const int32 InitIDValue)
```

AST · строки 46–49

```
47 Инициализирует — : FElementID( InitIDValue )
48 Пустое тело функции.
```

<a id="sym-1554051"></a>

## GetTypeHash

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshElementTypes.h, строка 51 · function

```
uint32 GetTypeHash(const FSourceGeometryPartID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1554052"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshOperations,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1554053"></a>

## FSkeletalMeshOperations::FSkeletalMeshAppendSettings::FSkeletalMeshAppendSettings

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 26 · function

```
FSkeletalMeshOperations::FSkeletalMeshAppendSettings::FSkeletalMeshAppendSettings()
```

AST · строки 26–28

```
27 Инициализирует — : SourceVertexIDOffset(0)
28 Пустое тело функции.
```

<a id="sym-1554054"></a>

## FSkeletalMeshOperations::AppendSkinWeight

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 35 · prototype

```
void FSkeletalMeshOperations::AppendSkinWeight(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,FSkeletalMeshAppendSettings & AppendSettings)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553917)

<a id="sym-1554055"></a>

## FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 48 · prototype

```
bool FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh(const FMeshDescription & InSourceMesh,FMeshDescription & InTargetMesh,const FName InSourceProfile,const FName InTargetProfile,const TMap<int32,int32> * SourceBoneIndexToTargetBoneIndexMap)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553918)

Комментарий исходника

```
Copies skin weight attribute from one mesh to another. Assumes the two geometries are identical or near-identical.
 Uses closest triangle on the target mesh to interpolate skin weights to each of the points on the target mesh.
 Attributes for the given profiles on both meshes should exist in order for this function to succeed. 
 @param InSourceMesh The mesh to copy skin weights from.
 @param InTargetMesh The mesh to copy skin weights to.
 @param InSourceProfile The name of the skin weight profile on the source mesh to read from.
 @param InTargetProfile The name of the skin weight profile on the target mesh to write to.
 @param SourceBoneIndexToTargetBoneIndexMap An optional mapping table to map bone indexes on the source mesh to the target mesh.
    The table needs to be complete for all the source bone indexes to valid target bone indexes, otherwise the behavior
    is undefined. If the table is not given, the bone indexes on the source and target meshes are assumed to be the same.
```

<a id="sym-1554056"></a>

## FSkeletalMeshOperations::RemapBoneIndicesOnSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 65 · prototype

```
bool FSkeletalMeshOperations::RemapBoneIndicesOnSkinWeightAttribute(FMeshDescription & InMesh,TConstArrayView<int32> InBoneIndexMapping)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553922)

Комментарий исходника

```
Remaps the bone indices on all skin weight attributes from one index to another. The array view should contain a full mapping of all the
 bone indices contained in the skin weights. The array is indexed by the current bone index and the value at that index is the new bone index.
 If the mapping is incomplete or if two entries map to the same bone, the result is undefined. No prior checking is performed.
 @param InMesh The mesh on which to modify all skin weight attributes to remap their bone indices.
 @param InBoneIndexMapping The mapping from one bone index to another. The old bone index is used to index into the array, the value at that
    position is the new bone index.
 @return true if the operation was successful. If the mapping array was incomplete then this will return false. If there are no skin weight
    attributes on the mesh, then the operation is still deemed successful.
```

<a id="sym-1554057"></a>

## FSkeletalMeshOperations::GetPosedMesh

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 81 · prototype

```
bool FSkeletalMeshOperations::GetPosedMesh(const FMeshDescription & InSourceMesh,FMeshDescription & OutTargetMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile=NAME_None,const TMap<FName,float> & InMorphTargetWeights={} )
```

[Разбор связанной реализации](symbols-1554.md#sym-1553931)

Комментарий исходника

```
Returns a mesh in the pose given by the component-space transforms passed in. The list of transforms should match exactly
 the list of bones stored on the mesh. If not, the function fails and returns \c false.
 If there are no skin weights on the mesh, or the named skin weight profile doesn't exist, the function also returns \c false.
 The resulting bones on the mesh will have their bone-space transforms updated so that the same mesh can be re-posed as needed.
 @param InSourceMesh The mesh to deform.
 @param OutTargetMesh The deformed mesh result.
 @param InComponentSpaceTransforms The component space transforms used to move the mesh joints for deforming, using linear-blend skinning.
 @param InSkinWeightProfile The skin weight profile to use as the source of skin weights for the deformation.
 @param InMorphTargetWeights Optional morph target weights to apply. Any morph target that doesn't exist is ignored.
 @return \c true if the operation succeeded.
```

<a id="sym-1554058"></a>

## FSkeletalMeshOperations::GetPosedMesh

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 101 · prototype

```
bool FSkeletalMeshOperations::GetPosedMesh(const FMeshDescription & InSourceMesh,FMeshDescription & OutTargetMesh,const TMap<FName,FTransform> & InBoneSpaceTransforms,const FName InSkinWeightProfile=NAME_None,const TMap<FName,float> & InMorphTargetWeights={} )
```

[Разбор связанной реализации](symbols-1554.md#sym-1553933)

Комментарий исходника

```
Returns a mesh in the pose given by the bone-space transforms passed in. The transforms simply replace the matching ref pose transforms
 stored in the bone data on the mesh. Any named transform, that does not match a bone on the mesh, is ignored.  
 If there are no skin weights on the mesh, or the named skin weight profile doesn't exist, the function also returns \c false.
 The resulting bones on the mesh will have their bone-space transforms updated so that the same mesh can be re-posed as needed.
 
 @param InSourceMesh The mesh to deform.
 @param OutTargetMesh The deformed mesh result.
 @param InBoneSpaceTransforms A map of named bone-space transforms.
 @param InSkinWeightProfile The skin weight profile to use as the source of skin weights for the deformation.
 @param InMorphTargetWeights Optional morph target weights to apply. Any morph target that doesn't exist is ignored.
 @return \c true if the operation succeeded.
```

<a id="sym-1554059"></a>

## FSkeletalMeshOperations::GetPosedMeshInPlace

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 121 · prototype

```
bool FSkeletalMeshOperations::GetPosedMeshInPlace(FMeshDescription & InOutTargetMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile=NAME_None,const TMap<FName,float> & InMorphTargetWeights={},bool bInSkipRecomputeNormalsTangents=false,bool bInWriteBonePose=false)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553932)

Комментарий исходника

```
Returns a mesh in the pose given by the component-space transforms passed in. The list of transforms should match exactly
 the list of bones stored on the mesh. If not, the function fails and returns \c false.
 If there are no skin weights on the mesh, or the named skin weight profile doesn't exist, the function also returns \c false.
 if bInWriteBonePose is true, the resulting bones on the mesh will have their bone-space transforms updated so that the same mesh can be re-posed as needed.
 @param InOutTargetMesh rest pose mesh to be deformed in place
 @param InComponentSpaceTransforms The component space transforms used to move the mesh joints for deforming, using linear-blend skinning.
 @param InSkinWeightProfile The skin weight profile to use as the source of skin weights for the deformation.
 @param InMorphTargetWeights Optional morph target weights to apply. Any morph target that doesn't exist is ignored.
 @param bInSkipRecomputeNormalsTangents skip recompute normals and tangents to improve performance
 @param bInWriteBonePose whether to write the current bone pose into the mesh description.
 @return \c true if the operation succeeded.
```

<a id="sym-1554060"></a>

## FSkeletalMeshOperations::GetUnposedMesh

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 141 · prototype

```
bool FSkeletalMeshOperations::GetUnposedMesh(const FMeshDescription & InPosedMesh,const FMeshDescription & InRefMesh,TArray<FTransform> & RefBoneTransforms,FMeshDescription & OutUnposedMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553934)

Комментарий исходника

```
Returns the unposed version of the provided posed mesh
 
 @param InPosedMesh The posed mesh,
 @param InRefMesh Ref mesh containing morph target deltas of existing morphs
 @param RefBoneTransforms Ref component space bone transforms
 @param OutUnposedMesh The mesh with pose reset to reference
 @param InComponentSpaceTransforms Current component space bone transforms
 @param InSkinWeightProfile The skin weight profile to use as the source of skin weights for the deformation.
 @param InMorphTargetWeights Active morph target weights producing the fully deformed mesh. Don't include the weight of the morph target you want to extract
 @return \c true if the operation succeeded.
```

<a id="sym-1554061"></a>

## FSkeletalMeshOperations::GetUnposedMeshInPlace

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 161 · prototype

```
bool FSkeletalMeshOperations::GetUnposedMeshInPlace(FMeshDescription & InOutTargetMesh,const FMeshDescription & InRefMesh,TArray<FTransform> & RefBoneTransforms,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights,bool bInWriteBonePose=false)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553935)

Комментарий исходника

```
Returns the unposed version of the provided posed mesh
 
 @param InOutTargetMesh input is the posed mesh, output is the mesh reset to ref pose
 @param InRefMesh Ref mesh containing morph target deltas of existing morphs
 @param RefBoneTransforms Ref component space bone transforms
 @param InComponentSpaceTransforms Current component space bone transforms
 @param InSkinWeightProfile The skin weight profile to use as the source of skin weights for the deformation.
 @param InMorphTargetWeights Active morph target weights producing the fully deformed mesh. Don't include the weight of the morph target you want to extract
 @return \c true if the operation succeeded.
```

<a id="sym-1554062"></a>

## FSkeletalMeshOperations::ConvertHardEdgesToSmoothMasks

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 174 · prototype

```
void FSkeletalMeshOperations::ConvertHardEdgesToSmoothMasks(const FMeshDescription & InMeshDescription,TArray<uint32> & OutSmoothMasks)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553936)

Комментарий исходника

```
A simpler variant of FStaticMeshOperations::ConvertHardEdgesToSmoothGroup that assumes that hard edges always form closed regions.
```

<a id="sym-1554063"></a>

## FSkeletalMeshOperations::FixVertexInstanceStructure

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 183 · prototype

```
void FSkeletalMeshOperations::FixVertexInstanceStructure(FMeshDescription & SourceMeshDescription,FMeshDescription & TargetMeshDescription,const TArray<uint32> & SourceSmoothingMasks,TArray<uint32> & TargetFaceSmoothingMasks)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553937)

Комментарий исходника

```
Helper function to follow behavior generated in FSkeletalMeshImportData::GetMeshDescription, just straight on FMeshDescriptions.
FSkeletalMeshImportData::GetMeshDescription makes the VertexInstances a single usage semantics.
It also re-orders the vertexInstances to be in a straight increasing sequence, which seems to affect the normal and tangent (FSkeletalMeshOperations::Compute..) generation.
	(Which means, we can't do the restructuring in place.)
For that reason we re-create the MeshDescription into the TargetMeshDescription which is expected to be empty.
```

<a id="sym-1554064"></a>

## FSkeletalMeshOperations::ValidateFixComputeMeshDescriptionData

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 194 · prototype

```
void FSkeletalMeshOperations::ValidateFixComputeMeshDescriptionData(FMeshDescription & MeshDescription,const TArray<uint32> & FaceSmoothingMasks,int32 LODIndex,const bool bComputeWeightedNormals,const FString & SkeletalMeshPath)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553940)

Комментарий исходника

```
Helper function to follow behavior generated in FSkeletalMeshImportData::GetMeshDescription, just straight on FMeshDescriptions
It will do the following steps:
	- ConvertSmoothGroupToHardEdges
	- ValidateAndFixData
	- HasInvalidVertexInstanceNormalsOrTangents -> ComputeTriangleTangentsAndNormals
	- (Re)BuildIndexers
```

<a id="sym-1554065"></a>

## FSkeletalMeshOperations::ValidateAndFixInfluences

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 204 · prototype

```
void FSkeletalMeshOperations::ValidateAndFixInfluences(FMeshDescription & MeshDescription,bool & bOutInfluenceCountLimitHit)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553941)

Комментарий исходника

```
Function will do the following steps on the MeshDescription (SkeletalMeshDescription) :
- Sort influences by weight and BoneIndex.
- Normalize influence weights.
- provide flag if InfluenceCount exceeds MAX_TOTAL_INFLUENCES
- Make sure all verts have influences set (if none exist bone 0 with weight 1)
```

<a id="sym-1554066"></a>

## FSkeletalMeshOperations::ApplyRigToGeo

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 215 · prototype

```
void FSkeletalMeshOperations::ApplyRigToGeo(FMeshDescription & RigMeshDescription,FMeshDescription & GeoMeshDescription)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553954)

Комментарий исходника

```
Applies the Rig / Skinning found in RigMeshDescription to the Geometry found in GeomeshDescription
Desired behavior of this function was targeting FSkeletalMeshImportData::ApplyRigToGeo.
Important distinction however: FSkeletalMeshImportData::ApplyRigToGeo seem to work based on VertexInstances,
									it also checks the VertexCandidate Normal and UVs and only finds the candidate legitimate if they match between Rig and Geo)
									As Influences (BoneIndex and BoneWeights) are Vertex (NOT VertexInstance) dependent.
									Whilst original implementation in FSkeletalMeshImportData::ApplyRigToGeo was checking and validating against normals and UVs for NearestWedges,
									with current implementation we try the NearestVertices with the same principle as the FindMatchingPositionVertexIndexes. (aka based on GetSmallestDeltaBetweenTriangleLists)
```

<a id="sym-1554067"></a>

## FSkeletalMeshOperations::PruneBoneWeights

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 224 · prototype

```
void FSkeletalMeshOperations::PruneBoneWeights(FMeshDescription & InOutMeshDescription,const UE::AnimationCore::FBoneWeightsSettings & InBoneWeightSettings,TConstArrayView<FName> InProfileNames={} )
```

[Разбор связанной реализации](symbols-1554.md#sym-1553955)

Комментарий исходника

```
Prune the skin weights on the given profiles to match the bone weight settings.
@param InOutMeshDescription The mesh description to modify.
@param InBoneWeightSettings The bone weight settings to use for controlling the pruning. 
@param InProfileNames The profile names to prune. If empty, will prune every profile. For only the default
  profile, use FSkeletalMeshAttributes::DefaultSkinWeightProfileName
```

<a id="sym-1554068"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 239 · prototype

```
void FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount(FMeshDescription & InOutMeshDescription,const int32 InMaxBoneCount,TConstArrayView<FName> InProfileNames={} )
```

[Разбор связанной реализации](symbols-1554.md#sym-1553958)

Комментарий исходника

```
Splits the mesh into further polygon groups if the number of unique bones being bound to by all the triangles
in that group exceeds the given maximum bone count. If a split happens, a new polygroup attribute is created 
("ParentPolygonGroup") that points to the polygon group ID that the split-off group got created from.
@param InOutMeshDescription The mesh to partition.
@param InMaxBoneCount The maximum number of unique bones in each group.
@param InProfileNames The skin weight profiles to consider. If empty, will consider every profile. For only the 
  default profile, use FSkeletalMeshAttributes::DefaultSkinWeightProfileName
```

<a id="sym-1554069"></a>

## FSkeletalMeshOperations::RemoveBones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 258 · prototype

```
void FSkeletalMeshOperations::RemoveBones(FMeshDescription & InOutMeshDescription,TConstArrayView<FName> InBoneNames,const UE::AnimationCore::FBoneWeightsSettings & InBoneWeightSettings,TConstArrayView<FName> InProfileNames={} )
```

[Разбор связанной реализации](symbols-1554.md#sym-1553964)

Комментарий исходника

```
Removes the specified bones, and its children, from the mesh on the given skin weight profiles. If the list of profiles
is empty, then the bones are removed from all profiles. Any bones to remove that don't exist on the mesh will be ignored.
All weights associated with removed bones are shifted to that bone's parent.
If the mesh has no bone attributes, this operation is a no-op and the mesh is left unchanged.
@note It is not allowed to remove the root bone.

@param InOutMeshDescription The skeletal mesh object to remove bones and bone bindings from.
@param InBoneNames The list of bone names to remove.
@param InBoneWeightSettings The settings to use when setting the new bone weights.
@param InProfileNames The list of skin weight profiles to operate on. If empty, all skin weight profiles will be
  processed.
```

<a id="sym-1554070"></a>

## FSkeletalMeshOperations::RemoveUnusedBones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshOperations.h, строка 271 · prototype

```
void FSkeletalMeshOperations::RemoveUnusedBones(FMeshDescription & InOutMeshDescription)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553967)

Комментарий исходника

```
Removes any unused bones from the bone attribute list and adjust the parent indices accordingly. All profiles are checked
for bones-in-use.

@param InOutMeshDescription The skeletal mesh object to remove unused bones from.
```

<a id="sym-1554071"></a>

## Internal::FAttributesRefAdapterConst::Num

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 17 · function

```
int32 Internal::FAttributesRefAdapterConst::Num(const ContainerType & InContainer)
```

Возвращает результат InContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает InContainer.Num()
```

<a id="sym-1554072"></a>

## Internal::FAttributesRefAdapterConst::Get

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 22 · function

```
FBoneWeight Internal::FAttributesRefAdapterConst::Get(const ContainerType & InContainer,int32 InIndex)
```

AST · строки 22–25

```
24 Возвращает FBoneWeight::FromInt32(InContainer.GetData()[InIndex])
```

<a id="sym-1554073"></a>

## Internal::FAttributesRefAdapterConst::IndexOf

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 28 · function

```
int32 Internal::FAttributesRefAdapterConst::IndexOf(const ContainerType & InContainer,Predicate InPredicate)
```

AST · строки 28–35

```
30 Объявляет — auto ProxyPredicate = [InPredicate](const int32 InV) -> bool { return InPredicate(FBoneWeight::FromInt32(InV)); };
34 Возвращает InContainer.IndexOfByPredicate(ProxyPredicate)
```

<a id="sym-1554074"></a>

## Internal::FAttributesRefAdapterConst::IndexOf::__anon94bfb7250102

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 31 · function

```
bool Internal::FAttributesRefAdapterConst::IndexOf::__anon94bfb7250102(const int32 InV)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [InPredicate]
32 Возвращает InPredicate(FBoneWeight::FromInt32(InV))
```

<a id="sym-1554075"></a>

## Internal::FAttributesRefAdapter::SetNum

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 44 · function

```
void Internal::FAttributesRefAdapter::SetNum(ContainerType & InContainer,int32 InNum)
```

Передаёт управление InContainer.SetNumUninitialized с аргументами InNum. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает InContainer.SetNumUninitialized(InNum)
```

<a id="sym-1554076"></a>

## Internal::FAttributesRefAdapter::Num

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 49 · function

```
int32 Internal::FAttributesRefAdapter::Num(const ContainerType & InContainer)
```

Возвращает результат InContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает InContainer.Num()
```

<a id="sym-1554077"></a>

## Internal::FAttributesRefAdapter::Get

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 54 · function

```
FBoneWeight Internal::FAttributesRefAdapter::Get(const ContainerType & InContainer,int32 InIndex)
```

AST · строки 54–57

```
56 Возвращает FBoneWeight::FromInt32(InContainer.GetData()[InIndex])
```

<a id="sym-1554078"></a>

## Internal::FAttributesRefAdapter::Set

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 59 · function

```
void Internal::FAttributesRefAdapter::Set(ContainerType & InContainer,int32 InIndex,FBoneWeight InBoneWeight)
```

AST · строки 59–62

```
61 Записывает в InContainer.GetData()[InIndex] значение InBoneWeight.ToInt32()
```

<a id="sym-1554079"></a>

## Internal::FAttributesRefAdapter::Add

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 64 · function

```
void Internal::FAttributesRefAdapter::Add(ContainerType & InContainer,FBoneWeight InBoneWeight)
```

AST · строки 64–67

```
66 Вызывает InContainer.Add(InBoneWeight.ToInt32())
```

<a id="sym-1554080"></a>

## Internal::FAttributesRefAdapter::Remove

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 69 · function

```
void Internal::FAttributesRefAdapter::Remove(ContainerType & InContainer,int32 InIndex)
```

Передаёт управление InContainer.RemoveAt с аргументами InIndex, 1. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает InContainer.RemoveAt(InIndex, 1)
```

<a id="sym-1554081"></a>

## Internal::FAttributesRefAdapter::Sort

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 75 · function

```
void Internal::FAttributesRefAdapter::Sort(ContainerType & InContainer,Predicate InPredicate)
```

AST · строки 75–82

```
77 Объявляет — auto ProxyPredicate = [InPredicate](const int32 InA, const int32 InB) -> bool { return InPredicate(FBoneWeight::FromInt32(InA), FBoneWeight::FromInt32(InB)); };
81 Вызывает InContainer.SortByPredicate(ProxyPredicate)
```

<a id="sym-1554082"></a>

## Internal::FAttributesRefAdapter::Sort::__anon94bfb7250202

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 78 · function

```
bool Internal::FAttributesRefAdapter::Sort::__anon94bfb7250202(const int32 InA, const int32 InB)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [InPredicate]
79 Возвращает InPredicate(FBoneWeight::FromInt32(InA), FBoneWeight::FromInt32(InB))
```

<a id="sym-1554083"></a>

## Internal::FAttributesRefAdapter::IndexOf

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 85 · function

```
int32 Internal::FAttributesRefAdapter::IndexOf(const ContainerType & InContainer,Predicate InPredicate)
```

AST · строки 85–92

```
87 Объявляет — auto ProxyPredicate = [InPredicate](const int32 InV) -> bool { return InPredicate(FBoneWeight::FromInt32(InV)); };
91 Возвращает InContainer.IndexOfByPredicate(ProxyPredicate)
```

<a id="sym-1554084"></a>

## Internal::FAttributesRefAdapter::IndexOf::__anon94bfb7250302

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 88 · function

```
bool Internal::FAttributesRefAdapter::IndexOf::__anon94bfb7250302(const int32 InV)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [InPredicate]
89 Возвращает InPredicate(FBoneWeight::FromInt32(InV))
```

<a id="sym-1554085"></a>

## Internal::TVertexBoneWeightsBase::TVertexBoneWeightsBase

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 102 · function

```
Internal::TVertexBoneWeightsBase::TVertexBoneWeightsBase(const TArrayAttribute<StorageType> InContainer)
```

AST · строки 102–105

```
102 Инициализирует — : Super(Container), Container(InContainer)
105 Пустое тело функции.
```

<a id="sym-1554086"></a>

## Internal::TVertexBoneWeightsBase::const_iterator::operator ++

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 111 · function

```
const_iterator & Internal::TVertexBoneWeightsBase::const_iterator::operator ++()
```

Границы Ctags · строки 111–115

```
113 Операция — ++Index
114 Возвращает *this
```

<a id="sym-1554087"></a>

## Internal::TVertexBoneWeightsBase::const_iterator::operator !=

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 117 · function

```
bool Internal::TVertexBoneWeightsBase::const_iterator::operator !=(const const_iterator & InOther) const
```

AST · строки 117–120

```
119 Возвращает Weights != InOther.Weights || Index != InOther.Index
```

<a id="sym-1554088"></a>

## Internal::TVertexBoneWeightsBase::const_iterator::operator *

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 122 · function

```
UE::AnimationCore::FBoneWeight Internal::TVertexBoneWeightsBase::const_iterator::operator *() const
```

Возвращает результат Weights->Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Weights->Get(Index)
```

<a id="sym-1554089"></a>

## Internal::TVertexBoneWeightsBase::const_iterator::const_iterator

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 130 · prototype

```
Internal::TVertexBoneWeightsBase::const_iterator::const_iterator()
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1554090"></a>

## Internal::TVertexBoneWeightsBase::const_iterator::const_iterator

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 132 · function

```
Internal::TVertexBoneWeightsBase::const_iterator::const_iterator(const TVertexBoneWeightsBase<AdaptorType,StorageType> * InWeights,int32 InIndex)
```

AST · строки 132–138

```
132 Инициализирует — : Weights(InWeights), Index(InIndex)
136 Вызывает check(InWeights)
137 Вызывает check(InIndex > INDEX_NONE && InIndex <= InWeights->Num())
```

<a id="sym-1554091"></a>

## Internal::TVertexBoneWeightsBase::begin

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 144 · function

```
const_iterator Internal::TVertexBoneWeightsBase::begin() const
```

Возвращает результат const_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает const_iterator(this, 0)
```

<a id="sym-1554092"></a>

## Internal::TVertexBoneWeightsBase::end

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 145 · function

```
const_iterator Internal::TVertexBoneWeightsBase::end() const
```

AST · строки 145–145

```
145 Возвращает const_iterator(this, this->Num())
```

<a id="sym-1554093"></a>

## FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 161 · prototype

```
FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554094"></a>

## FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 162 · prototype

```
FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef(const FSkinWeightsVertexAttributesRef &)
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554095"></a>

## FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 163 · prototype

```
FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef(FSkinWeightsVertexAttributesRef &&)
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554096"></a>

## FSkinWeightsVertexAttributesRef::operator =

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 164 · function

```
FSkinWeightsVertexAttributesRef & FSkinWeightsVertexAttributesRef::operator =(const FSkinWeightsVertexAttributesRef & InAttributesRef)
```

Границы Ctags · строки 164–168

```
166 Записывает в AttributesRef значение InAttributesRef.AttributesRef
167 Возвращает *this
```

<a id="sym-1554097"></a>

## FSkinWeightsVertexAttributesRef::operator =

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 170 · function

```
FSkinWeightsVertexAttributesRef & FSkinWeightsVertexAttributesRef::operator =(FSkinWeightsVertexAttributesRef && InAttributesRef)
```

Границы Ctags · строки 170–175

```
172 Записывает в AttributesRef значение MoveTemp(InAttributesRef.AttributesRef)
173 Записывает в InAttributesRef.AttributesRef значение TVertexAttributesRef<TArrayAttribute<int32>>()
174 Возвращает *this
```

<a id="sym-1554098"></a>

## FSkinWeightsVertexAttributesRef::IsValid

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 177 · function

```
bool FSkinWeightsVertexAttributesRef::IsValid() const
```

Возвращает результат AttributesRef.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает AttributesRef.IsValid()
```

<a id="sym-1554099"></a>

## FSkinWeightsVertexAttributesRef::Get

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 182 · function

```
FVertexBoneWeights FSkinWeightsVertexAttributesRef::Get(const FVertexID InVertexIndex) const
```

AST · строки 182–185

```
184 Возвращает FVertexBoneWeights(AttributesRef.Get(InVertexIndex))
```

<a id="sym-1554100"></a>

## FSkinWeightsVertexAttributesRef::Set

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 193 · function

```
void FSkinWeightsVertexAttributesRef::Set(const FVertexID InVertexIndex,const UE::AnimationCore::FBoneWeights & InWeights)
```

AST · строки 193–203

```
196 Объявляет — TArrayAttribute<int32> Weights = AttributesRef.Get(InVertexIndex);
198 Вызывает Weights.SetNumUninitialized(InWeights.Num())
199 Цикл — for (int32 Index = 0; Index < InWeights.Num(); Index++)
201   Записывает в Weights[Index] значение InWeights[Index].ToInt32()
```

<a id="sym-1554101"></a>

## FSkinWeightsVertexAttributesRef::Set

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 213 · function

```
void FSkinWeightsVertexAttributesRef::Set(const FVertexID InVertexIndex,TArrayView<const UE::AnimationCore::FBoneWeight> InWeights,const UE::AnimationCore::FBoneWeightsSettings & InSettings={} )
```

AST · строки 213–223

```
220 Объявляет — FVertexBoneWeights BoneWeights(AttributesRef.Get(InVertexIndex));
222 Вызывает BoneWeights.SetBoneWeights(InWeights, InSettings)
```

<a id="sym-1554102"></a>

## FSkinWeightsVertexAttributesRef::SetRaw

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 232 · function

```
void FSkinWeightsVertexAttributesRef::SetRaw(const FVertexID InVertexIndex,TArrayView<const UE::AnimationCore::FBoneWeight> InWeights)
```

AST · строки 232–245

```
237 Объявляет — TArray<int32, TInlineAllocator<UE::AnimationCore::MaxInlineBoneWeightCount>> RawWeights;
238 Вызывает RawWeights.Reserve(InWeights.Num())
240 Перебор — for (const UE::AnimationCore::FBoneWeight& Weight : InWeights)
242   Вызывает RawWeights.Add(Weight.ToInt32())
244 Вызывает AttributesRef.SetArrayView(InVertexIndex, RawWeights)
```

<a id="sym-1554103"></a>

## FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 250 · function

```
FSkinWeightsVertexAttributesRef::FSkinWeightsVertexAttributesRef(TVertexAttributesRef<TArrayAttribute<int32>> InAttributesRef)
```

AST · строки 250–252

```
251 Инициализирует — : AttributesRef(InAttributesRef)
252 Пустое тело функции.
```

<a id="sym-1554104"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 263 · prototype

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554105"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 264 · prototype

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef(const FSkinWeightsVertexAttributesConstRef &)
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554106"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 265 · prototype

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef(FSkinWeightsVertexAttributesConstRef &&)
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554107"></a>

## FSkinWeightsVertexAttributesConstRef::operator =

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 266 · function

```
FSkinWeightsVertexAttributesConstRef & FSkinWeightsVertexAttributesConstRef::operator =(const FSkinWeightsVertexAttributesConstRef & InAttributesRef)
```

Границы Ctags · строки 266–270

```
268 Записывает в AttributesConstRef значение InAttributesRef.AttributesConstRef
269 Возвращает *this
```

<a id="sym-1554108"></a>

## FSkinWeightsVertexAttributesConstRef::operator =

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 272 · function

```
FSkinWeightsVertexAttributesConstRef & FSkinWeightsVertexAttributesConstRef::operator =(FSkinWeightsVertexAttributesConstRef && InAttributesRef)
```

Границы Ctags · строки 272–277

```
274 Записывает в AttributesConstRef значение MoveTemp(InAttributesRef.AttributesConstRef)
275 Записывает в InAttributesRef.AttributesConstRef значение TVertexAttributesConstRef<TArrayAttribute<int32>>()
276 Возвращает *this
```

<a id="sym-1554109"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 280 · function

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef(const FSkinWeightsVertexAttributesRef & InAttribs)
```

AST · строки 280–282

```
280 Инициализирует — : AttributesConstRef(InAttribs.AttributesRef)
282 Пустое тело функции.
```

<a id="sym-1554110"></a>

## FSkinWeightsVertexAttributesConstRef::operator =

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 284 · function

```
FSkinWeightsVertexAttributesConstRef & FSkinWeightsVertexAttributesConstRef::operator =(const FSkinWeightsVertexAttributesRef & InAttribs)
```

Границы Ctags · строки 284–288

```
286 Записывает в AttributesConstRef значение InAttribs.AttributesRef
287 Возвращает *this
```

<a id="sym-1554111"></a>

## FSkinWeightsVertexAttributesConstRef::IsValid

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 290 · function

```
bool FSkinWeightsVertexAttributesConstRef::IsValid() const
```

Возвращает результат AttributesConstRef.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает AttributesConstRef.IsValid()
```

<a id="sym-1554112"></a>

## FSkinWeightsVertexAttributesConstRef::Get

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 295 · function

```
FVertexBoneWeightsConst FSkinWeightsVertexAttributesConstRef::Get(FVertexID InVertexIndex) const
```

AST · строки 295–298

```
297 Возвращает FVertexBoneWeightsConst(AttributesConstRef.Get(InVertexIndex))
```

<a id="sym-1554113"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 304 · function

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef(TVertexAttributesRef<TArrayAttribute<int32>> InAttributesConstRef)
```

AST · строки 304–306

```
305 Инициализирует — : AttributesConstRef(InAttributesConstRef)
306 Пустое тело функции.
```

<a id="sym-1554114"></a>

## FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef

Source/Runtime/SkeletalMeshDescription/Public/SkinWeightsAttributesRef.h, строка 308 · function

```
FSkinWeightsVertexAttributesConstRef::FSkinWeightsVertexAttributesConstRef(TVertexAttributesRef<TArrayAttribute<const int32>> InAttributesConstRef)
```

AST · строки 308–310

```
309 Инициализирует — : AttributesConstRef(InAttributesConstRef)
310 Пустое тело функции.
```

<a id="sym-1554115"></a>

## TAnimatedAttributeBase::TAnimatedAttributeBase

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 9 · function

```
TAnimatedAttributeBase::TAnimatedAttributeBase()
```

AST · строки 9–12

```
10 Инициализирует — : bIsRegistered(false)
11 Пустое тело функции.
```

<a id="sym-1554116"></a>

## TAnimatedAttributeBase::~TAnimatedAttributeBase

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 14 · function

```
TAnimatedAttributeBase::~TAnimatedAttributeBase()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1554117"></a>

## TAnimatedAttributeBase::Register

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 18 · function

```
void TAnimatedAttributeBase::Register()
```

AST · строки 18–25

```
20 Если (!bIsRegistered)
22   Вызывает FAnimatedAttributeManager::Get().RegisterAttribute(AsShared())
23   Записывает в bIsRegistered значение true
```

<a id="sym-1554118"></a>

## TAnimatedAttributeBase::Unregister

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 27 · function

```
void TAnimatedAttributeBase::Unregister()
```

AST · строки 27–34

```
29 Если (bIsRegistered)
31   Вызывает FAnimatedAttributeManager::Get().UnregisterAttribute(AsShared())
32   Записывает в bIsRegistered значение false
```

<a id="sym-1554119"></a>

## FAnimatedAttributeManager::FAnimatedAttributeManager

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 40 · function

```
FAnimatedAttributeManager::FAnimatedAttributeManager()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1554120"></a>

## FAnimatedAttributeManager::~FAnimatedAttributeManager

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 44 · function

```
FAnimatedAttributeManager::~FAnimatedAttributeManager()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1554121"></a>

## FAnimatedAttributeManager::Tick

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 48 · function

```
void FAnimatedAttributeManager::Tick(float InDeltaTime)
```

AST · строки 48–60

```
51 Вызывает Attributes.RemoveAll([](const TWeakPtr<TAnimatedAttributeBase>& Attribute) { return !Attribute.IsValid(); })
56 Перебор — for(const TWeakPtr<TAnimatedAttributeBase>& Attribute : Attributes)
58   Вызывает Attribute.Pin()->Tick(InDeltaTime)
```

<a id="sym-1554122"></a>

## FAnimatedAttributeManager::Tick::__anone98c5f990102

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 51 · function

```
FAnimatedAttributeManager::Tick::__anone98c5f990102(const TWeakPtr<TAnimatedAttributeBase>& Attribute)
```

Лямбда AST · строки 51–53

```
51 Захват лямбды — []
52 Возвращает !Attribute.IsValid()
```

<a id="sym-1554123"></a>

## FAnimatedAttributeManager::SetupTick

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 62 · function

```
void FAnimatedAttributeManager::SetupTick()
```

AST · строки 62–70

```
64 Если (FSlateApplication::IsInitialized() && !TickHandle.IsValid())
66   Объявляет — const FSlateApplication::FSlateTickEvent::FDelegate TickDelegate = FSlateApplication::FSlateTickEvent::FDelegate::CreateRaw(this, &FAnimatedAttributeManager::Tick);
68   Записывает в TickHandle значение FSlateApplication::Get().OnPreTick().Add(TickDelegate)
```

<a id="sym-1554124"></a>

## FAnimatedAttributeManager::TeardownTick

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 72 · function

```
void FAnimatedAttributeManager::TeardownTick()
```

AST · строки 72–79

```
74 Если (TickHandle.IsValid() && FSlateApplication::IsInitialized())
76   Вызывает FSlateApplication::Get().OnPreTick().Remove(TickHandle)
78 Вызывает TickHandle.Reset()
```

<a id="sym-1554125"></a>

## FAnimatedAttributeManager::RegisterAttribute

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 81 · function

```
void FAnimatedAttributeManager::RegisterAttribute(const TSharedRef<TAnimatedAttributeBase> & InAttribute)
```

AST · строки 81–85

```
83 Вызывает Attributes.Add(InAttribute.ToWeakPtr())
84 Вызывает SetupTick()
```

<a id="sym-1554126"></a>

## FAnimatedAttributeManager::UnregisterAttribute

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 87 · function

```
void FAnimatedAttributeManager::UnregisterAttribute(const TSharedRef<TAnimatedAttributeBase> & InAttribute)
```

AST · строки 87–90

```
89 Вызывает Attributes.Remove(InAttribute.ToWeakPtr())
```

<a id="sym-1554127"></a>

## FAnimatedAttributeManager::Get

Source/Runtime/Slate/Private/Framework/Animation/AnimatedAttributeManager.cpp, строка 92 · function

```
FAnimatedAttributeManager & FAnimatedAttributeManager::Get()
```

Границы Ctags · строки 92–96

```
94 Объявляет — static FAnimatedAttributeManager Manager;
95 Возвращает Manager
```

<a id="sym-1554128"></a>

## EaseInterpolatorRatio

Source/Runtime/Slate/Private/Framework/Animation/AttributeInterpolator.cpp, строка 6 · function

```
float EaseInterpolatorRatio(EEasingInterpolatorType InEasingType,float InRatio)
```

AST · строки 6–137

```
8 Выбор ветви — switch(InEasingType)
10   Ветка EEasingInterpolatorType::Linear
12     Возвращает FMath::Clamp<float>(InRatio, 0, 1)
14   Ветка EEasingInterpolatorType::QuadraticEaseIn
16     Возвращает QuadraticEaseIn(InRatio)
18   Ветка EEasingInterpolatorType::QuadraticEaseOut
20     Возвращает QuadraticEaseOut(InRatio)
22   Ветка EEasingInterpolatorType::QuadraticEaseInOut
24     Возвращает QuadraticEaseInOut(InRatio)
26   Ветка EEasingInterpolatorType::CubicEaseIn
28     Возвращает CubicEaseIn(InRatio)
30   Ветка EEasingInterpolatorType::CubicEaseOut
32     Возвращает CubicEaseOut(InRatio)
34   Ветка EEasingInterpolatorType::CubicEaseInOut
36     Возвращает CubicEaseInOut(InRatio)
38   Ветка EEasingInterpolatorType::QuarticEaseIn
40     Возвращает QuarticEaseIn(InRatio)
42   Ветка EEasingInterpolatorType::QuarticEaseOut
44     Возвращает QuarticEaseOut(InRatio)
46   Ветка EEasingInterpolatorType::QuarticEaseInOut
48     Возвращает QuarticEaseInOut(InRatio)
50   Ветка EEasingInterpolatorType::QuinticEaseIn
52     Возвращает QuinticEaseIn(InRatio)
54   Ветка EEasingInterpolatorType::QuinticEaseOut
56     Возвращает QuinticEaseOut(InRatio)
58   Ветка EEasingInterpolatorType::QuinticEaseInOut
60     Возвращает QuinticEaseInOut(InRatio)
62   Ветка EEasingInterpolatorType::SineEaseIn
64     Возвращает SineEaseIn(InRatio)
66   Ветка EEasingInterpolatorType::SineEaseOut
68     Возвращает SineEaseOut(InRatio)
70   Ветка EEasingInterpolatorType::SineEaseInOut
72     Возвращает SineEaseInOut(InRatio)
74   Ветка EEasingInterpolatorType::CircularEaseIn
76     Возвращает CircularEaseIn(InRatio)
78   Ветка EEasingInterpolatorType::CircularEaseOut
80     Возвращает CircularEaseOut(InRatio)
82   Ветка EEasingInterpolatorType::CircularEaseInOut
84     Возвращает CircularEaseInOut(InRatio)
86   Ветка EEasingInterpolatorType::ExponentialEaseIn
88     Возвращает ExponentialEaseIn(InRatio)
90   Ветка EEasingInterpolatorType::ExponentialEaseOut
92     Возвращает ExponentialEaseOut(InRatio)
94   Ветка EEasingInterpolatorType::ExponentialEaseInOut
96     Возвращает ExponentialEaseInOut(InRatio)
98   Ветка EEasingInterpolatorType::ElasticEaseIn
100     Возвращает ElasticEaseIn(InRatio)
102   Ветка EEasingInterpolatorType::ElasticEaseOut
104     Возвращает ElasticEaseOut(InRatio)
106   Ветка EEasingInterpolatorType::ElasticEaseInOut
108     Возвращает ElasticEaseInOut(InRatio)
110   Ветка EEasingInterpolatorType::BackEaseIn
112     Возвращает BackEaseIn(InRatio)
114   Ветка EEasingInterpolatorType::BackEaseOut
116     Возвращает BackEaseOut(InRatio)
118   Ветка EEasingInterpolatorType::BackEaseInOut
120     Возвращает BackEaseInOut(InRatio)
122   Ветка EEasingInterpolatorType::BounceEaseIn
124     Возвращает BounceEaseIn(InRatio)
126   Ветка EEasingInterpolatorType::BounceEaseOut
128     Возвращает BounceEaseOut(InRatio)
130   Ветка EEasingInterpolatorType::BounceEaseInOut
132     Возвращает BounceEaseInOut(InRatio)
136 Возвращает 0.f
```

<a id="sym-1554129"></a>

## FAnalogCursor::FAnalogCursor

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 13 · function

```
FAnalogCursor::FAnalogCursor()
```

AST · строки 13–24

```
14 Инициализирует — : CurrentSpeed(FVector2D::ZeroVector) , CurrentOffset(FVector2D::ZeroVector) , Acceleration(1000.0f) , MaxSpeed(1500.0f) , StickySlowdown(0.5f) , DeadZone(0.1f) , Mode(AnalogCursorMode::Accelerated)
22 Записывает в AnalogValues[ static_cast< uint8 >( EAnalogStick::Left ) ] значение FVector2D::ZeroVector
23 Записывает в AnalogValues[ static_cast< uint8 >( EAnalogStick::Right ) ] значение FVector2D::ZeroVector
```

<a id="sym-1554130"></a>

## FAnalogCursor::FAnalogCursor

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 26 · prototype

```
FAnalogCursor::FAnalogCursor(const FAnalogCursor &)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554131"></a>

## FAnalogCursor::~FAnalogCursor

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 27 · prototype

```
FAnalogCursor::~FAnalogCursor()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554132"></a>

## FAnalogCursor::Tick

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 29 · function

```
void FAnalogCursor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor>)
```

AST · строки 29–38

```
31 Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(GetOwnerUserIndex()))
33   Объявляет — const FVector2D NewPosition = CalculateTickedCursorPosition(DeltaTime, SlateApp, SlateUser);
36   Вызывает UpdateCursorPosition(SlateApp, SlateUser.ToSharedRef(), NewPosition)
```

<a id="sym-1554133"></a>

## FAnalogCursor::HandleKeyDownEvent

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 40 · function

```
bool FAnalogCursor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 40–83

```
42 Если (IsRelevantInput(InKeyEvent))
44   Объявляет — FKey Key = InKeyEvent.GetKey();
46   Если (Key == EKeys::Gamepad_LeftStick_Right || Key == EKeys::Gamepad_LeftStick_Left || Key == EKeys::Gamepad_LeftStick_Up || Key == EKeys::Gamepad_LeftStick_Down)
51     Возвращает true
55   Если (Key == EKeys::Virtual_Gamepad_Accept.GetVirtualKey())
57     Если (!InKeyEvent.IsRepeat())
59       Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(InKeyEvent))
61         Объявляет — const bool bIsPrimaryUser = FSlateApplication::CursorUserIndex == SlateUser->GetUserIndex();
62         Объявляет — FPointerEvent MouseEvent( SlateUser->GetUserIndex(), FSlateApplication::CursorPointerIndex, SlateUser->GetCursorPosition(), SlateUser->GetPreviousCursorPosition(), bIsPrimaryUser ? SlateApp.GetPressedMouseButtons() : FTouchKeySet::EmptySet, EKeys::LeftMouseButton, 0, bIsPrimaryUser ? SlateApp.GetModifierKeys() : FModifierKeysState() );
73         Объявляет — TSharedPtr<FGenericWindow> GenWindow;
74         Возвращает SlateApp.ProcessMouseButtonDownEvent(GenWindow, MouseEvent)
78     Возвращает true
82 Возвращает false
```

<a id="sym-1554134"></a>

## FAnalogCursor::HandleKeyUpEvent

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 85 · function

```
bool FAnalogCursor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 85–123

```
87 Если (IsRelevantInput(InKeyEvent))
89   Объявляет — FKey Key = InKeyEvent.GetKey();
92   Если (Key == EKeys::Gamepad_LeftStick_Right || Key == EKeys::Gamepad_LeftStick_Left || Key == EKeys::Gamepad_LeftStick_Up || Key == EKeys::Gamepad_LeftStick_Down)
97     Возвращает true
101   Если (Key == EKeys::Virtual_Gamepad_Accept.GetVirtualKey() && !InKeyEvent.IsRepeat())
103     Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(InKeyEvent))
105       Объявляет — const bool bIsPrimaryUser = FSlateApplication::CursorUserIndex == SlateUser->GetUserIndex();
107       Объявляет — FPointerEvent MouseEvent( SlateUser->GetUserIndex(), FSlateApplication::CursorPointerIndex, SlateUser->GetCursorPosition(), SlateUser->GetPreviousCursorPosition(), bIsPrimaryUser ? SlateApp.GetPressedMouseButtons() : FTouchKeySet::EmptySet, EKeys::LeftMouseButton, 0, bIsPrimaryUser ? SlateApp.GetModifierKeys() : FModifierKeysState() );
118       Возвращает SlateApp.ProcessMouseButtonUpEvent(MouseEvent)
122 Возвращает false
```

<a id="sym-1554135"></a>

## FAnalogCursor::HandleAnalogInputEvent

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 125 · function

```
bool FAnalogCursor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 125–158

```
127 Если (IsRelevantInput(InAnalogInputEvent))
129   Объявляет — FKey Key = InAnalogInputEvent.GetKey();
130   Объявляет — float AnalogValue = InAnalogInputEvent.GetAnalogValue();
132   Если (Key == EKeys::Gamepad_LeftX)
134     Объявляет — FVector2D& Value = GetAnalogValue(EAnalogStick::Left);
135     Записывает в Value.X значение AnalogValue
137   Иначе
137     Если (Key == EKeys::Gamepad_LeftY)
139       Объявляет — FVector2D& Value = GetAnalogValue(EAnalogStick::Left);
140       Записывает в Value.Y значение -AnalogValue
142     Иначе
142       Если (Key == EKeys::Gamepad_RightX)
144         Объявляет — FVector2D& Value = GetAnalogValue(EAnalogStick::Right);
145         Записывает в Value.X значение AnalogValue
147       Иначе
147         Если (Key == EKeys::Gamepad_RightY)
149           Объявляет — FVector2D& Value = GetAnalogValue(EAnalogStick::Right);
150           Записывает в Value.Y значение -AnalogValue
152         Иначе
154           Возвращает false
157 Возвращает true
```

<a id="sym-1554136"></a>

## FAnalogCursor::HandleMouseMoveEvent

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 160 · function

```
bool FAnalogCursor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–163

```
162 Возвращает false
```

<a id="sym-1554137"></a>

## FAnalogCursor::SetAcceleration

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 165 · function

```
void FAnalogCursor::SetAcceleration(float NewAcceleration)
```

Выполняет присваивание Acceleration из NewAcceleration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в Acceleration значение NewAcceleration
```

<a id="sym-1554138"></a>

## FAnalogCursor::SetMaxSpeed

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 170 · function

```
void FAnalogCursor::SetMaxSpeed(float NewMaxSpeed)
```

Выполняет присваивание MaxSpeed из NewMaxSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в MaxSpeed значение NewMaxSpeed
```

<a id="sym-1554139"></a>

## FAnalogCursor::SetStickySlowdown

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 175 · function

```
void FAnalogCursor::SetStickySlowdown(float NewStickySlowdown)
```

Выполняет присваивание StickySlowdown из NewStickySlowdown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в StickySlowdown значение NewStickySlowdown
```

<a id="sym-1554140"></a>

## FAnalogCursor::SetDeadZone

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 180 · function

```
void FAnalogCursor::SetDeadZone(float NewDeadZone)
```

Выполняет присваивание DeadZone из NewDeadZone. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в DeadZone значение NewDeadZone
```

<a id="sym-1554141"></a>

## FAnalogCursor::SetMode

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 185 · function

```
void FAnalogCursor::SetMode(AnalogCursorMode::Type NewMode)
```

AST · строки 185–190

```
187 Записывает в Mode значение NewMode
189 Записывает в CurrentSpeed значение FVector2D::ZeroVector
```

<a id="sym-1554142"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 192 · function

```
bool FAnalogCursor::IsRelevantInput(const FInputEvent & InputEvent) const
```

AST · строки 192–195

```
194 Возвращает GetOwnerUserIndex() == InputEvent.GetUserIndex()
```

<a id="sym-1554143"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 197 · function

```
bool FAnalogCursor::IsRelevantInput(const FKeyEvent & KeyEvent) const
```

AST · строки 197–200

```
199 Возвращает IsRelevantInput(static_cast<FInputEvent>(KeyEvent))
```

<a id="sym-1554144"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 202 · function

```
bool FAnalogCursor::IsRelevantInput(const FAnalogInputEvent & AnalogInputEvent) const
```

AST · строки 202–205

```
204 Возвращает IsRelevantInput(static_cast<FInputEvent>(AnalogInputEvent))
```

<a id="sym-1554145"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 207 · function

```
bool FAnalogCursor::IsRelevantInput(const FPointerEvent & MouseEvent) const
```

AST · строки 207–210

```
209 Возвращает IsRelevantInput(static_cast<FInputEvent>(MouseEvent))
```

<a id="sym-1554146"></a>

## FAnalogCursor::ClearAnalogValues

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 212 · function

```
void FAnalogCursor::ClearAnalogValues()
```

AST · строки 212–216

```
214 Записывает в AnalogValues[static_cast<uint8>(EAnalogStick::Left)] значение FVector2D::ZeroVector
215 Записывает в AnalogValues[static_cast<uint8>(EAnalogStick::Right)] значение FVector2D::ZeroVector
```

<a id="sym-1554147"></a>

## FAnalogCursor::UpdateCursorPosition

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 218 · function

```
void FAnalogCursor::UpdateCursorPosition(FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor,const FVector2D & NewPosition,bool bForce)
```

AST · строки 218–252

```
221 Объявляет — const FVector2D OldPosition = Cursor->GetPosition();
224 Объявляет — int32 NewIntPosX = NewPosition.X;
225 Объявляет — int32 NewIntPosY = NewPosition.Y;
226 Объявляет — int32 OldIntPosX = OldPosition.X;
227 Объявляет — int32 OldIntPosY = OldPosition.Y;
228 Если (bForce || OldIntPosX != NewIntPosX || OldIntPosY != NewIntPosY)
231   Вызывает Cursor->SetPosition(NewIntPosX, NewIntPosY)
234   Объявляет — const FVector2D UpdatedPosition = Cursor->GetPosition();
235   Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(GetOwnerUserIndex()))
238     Объявляет — const bool bIsPrimaryUser = FSlateApplication::CursorUserIndex == SlateUser->GetUserIndex();
239     Объявляет — FPointerEvent MouseEvent( SlateApp.CursorPointerIndex, UpdatedPosition, OldPosition, bIsPrimaryUser ? SlateApp.GetPressedMouseButtons() : FTouchKeySet::EmptySet, EKeys::Invalid, 0, bIsPrimaryUser ? SlateApp.GetModifierKeys() : FModifierKeysState() );
249     Вызывает SlateApp.ProcessMouseMoveEvent(MouseEvent)
```

<a id="sym-1554148"></a>

## FAnalogCursor::UpdateCursorPosition

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 254 · function

```
void FAnalogCursor::UpdateCursorPosition(FSlateApplication & SlateApp,TSharedRef<FSlateUser> SlateUser,const FVector2D & NewPosition,bool bForce)
```

AST · строки 254–287

```
257 Объявляет — const FVector2D OldPosition = SlateUser->GetCursorPosition();
260 Объявляет — int32 NewIntPosX = NewPosition.X;
261 Объявляет — int32 NewIntPosY = NewPosition.Y;
262 Объявляет — int32 OldIntPosX = OldPosition.X;
263 Объявляет — int32 OldIntPosY = OldPosition.Y;
264 Если (bForce || OldIntPosX != NewIntPosX || OldIntPosY != NewIntPosY)
267   Вызывает SlateUser->SetCursorPosition(NewIntPosX, NewIntPosY)
270   Объявляет — const FVector2D UpdatedPosition = SlateUser->GetCursorPosition();
272   Объявляет — const bool bIsPrimaryUser = FSlateApplication::CursorUserIndex == SlateUser->GetUserIndex();
273   Объявляет — FPointerEvent MouseEvent( SlateUser->GetUserIndex(), FSlateApplication::CursorPointerIndex, UpdatedPosition, OldPosition, bIsPrimaryUser ? SlateApp.GetPressedMouseButtons() : FTouchKeySet::EmptySet, EKeys::Invalid, 0, bIsPrimaryUser ? SlateApp.GetModifierKeys() : FModifierKeysState() );
285   Вызывает SlateApp.ProcessMouseMoveEvent(MouseEvent)
```

<a id="sym-1554149"></a>

## FAnalogCursor::CalculateTickedCursorPosition

Source/Runtime/Slate/Private/Framework/Application/AnalogCursor.cpp, строка 289 · function

```
FVector2D FAnalogCursor::CalculateTickedCursorPosition(const float DeltaTime,FSlateApplication & SlateApp,TSharedPtr<FSlateUser> SlateUser)
```

AST · строки 289–381

```
291 Объявляет — const FVector2D OldPosition = SlateUser->GetCursorPosition();
293 Объявляет — float SpeedMult = 1.0f;
294 Объявляет — FVector2D AdjAnalogVals = GetAnalogValue(EAnalogStick::Left);
297 Объявляет — const float AnalogValsSize = AdjAnalogVals.Size();
299 Если (AnalogValsSize > 0.0f)
301   Объявляет — const float TargetSize = FMath::Max(AnalogValsSize - DeadZone, 0.0f) / (1.0f - DeadZone);
302   Обновляет AdjAnalogVals операцией /= с AnalogValsSize
303   Обновляет AdjAnalogVals операцией *= с TargetSize
308 Объявляет — FWidgetPath WidgetPath = SlateApp.LocateWindowUnderMouse(OldPosition, SlateApp.GetInteractiveTopLevelWindows(), false, SlateUser->GetUserIndex());
309 Если (WidgetPath.IsValid())
311   Объявляет — const FArrangedChildren::FArrangedWidgetArray& AllArrangedWidgets = WidgetPath.Widgets.GetInternalArray();
312   Перебор — for (const FArrangedWidget& ArrangedWidget : AllArrangedWidgets)
314     Объявляет — TSharedRef<SWidget> Widget = ArrangedWidget.Widget;
315     Если (Widget->IsInteractable())
317       Записывает в SpeedMult значение StickySlowdown
319       Выходит из ближайшего цикла или switch — break;
324 Выбор ветви — switch (Mode)
326   Ветка AnalogCursorMode::Accelerated
329     Объявляет — float CurrentMinSpeedX = 0.0f;
330     Объявляет — float CurrentMaxSpeedX = 0.0f;
331     Если (AdjAnalogVals.X > 0.0f)
333       Записывает в CurrentMaxSpeedX значение AdjAnalogVals.X * MaxSpeed
335     Иначе
337       Записывает в CurrentMinSpeedX значение AdjAnalogVals.X * MaxSpeed
341     Объявляет — float CurrentMinSpeedY = 0.0f;
342     Объявляет — float CurrentMaxSpeedY = 0.0f;
343     Если (AdjAnalogVals.Y > 0.0f)
345       Записывает в CurrentMaxSpeedY значение AdjAnalogVals.Y * MaxSpeed
347     Иначе
349       Записывает в CurrentMinSpeedY значение AdjAnalogVals.Y * MaxSpeed
353     Объявляет — FVector2D ExpAcceleration = AdjAnalogVals * AdjAnalogVals * AdjAnalogVals * Acceleration;
358     Обновляет CurrentSpeed операцией += с ExpAcceleration * DeltaTime
360     Записывает в CurrentSpeed.X значение FMath::Clamp(CurrentSpeed.X, CurrentMinSpeedX, CurrentMaxSpeedX)
361     Записывает в CurrentSpeed.Y значение FMath::Clamp(CurrentSpeed.Y, CurrentMinSpeedY, CurrentMaxSpeedY)
363     Выходит из ближайшего цикла или switch — break;
366   Ветка AnalogCursorMode::Direct
368     Записывает в CurrentSpeed значение AdjAnalogVals * MaxSpeed
370     Выходит из ближайшего цикла или switch — break;
373 Обновляет CurrentOffset операцией += с CurrentSpeed * DeltaTime * SpeedMult
374 Объявляет — const FVector2D NewPosition = OldPosition + CurrentOffset;
377 Записывает в CurrentOffset.X значение FGenericPlatformMath::Frac(NewPosition.X)
378 Записывает в CurrentOffset.Y значение FGenericPlatformMath::Frac(NewPosition.Y)
380 Возвращает NewPosition
```

<a id="sym-1554150"></a>

## FGestureDetector::IsGestureSupported

Source/Runtime/Slate/Private/Framework/Application/GestureDetector.cpp, строка 8 · function

```
bool FGestureDetector::IsGestureSupported(EGestureEvent Gesture)
```

AST · строки 8–17

```
10 Выбор ветви — switch ( Gesture )
12   Ветка EGestureEvent::LongPress
13     Возвращает true
14   Ветка default
15     Возвращает false
```

<a id="sym-1554151"></a>

## FGestureDetector::OnTouchStarted

Source/Runtime/Slate/Private/Framework/Application/GestureDetector.cpp, строка 19 · function

```
void FGestureDetector::OnTouchStarted(int32 TouchIndex,const FVector2D & Location)
```

AST · строки 19–27

```
21 Если ( TouchIndex < EKeys::NUM_TOUCH_KEYS )
23   Вызывает LongPressTrack[TouchIndex].Reset()
24   Записывает в LongPressTrack[TouchIndex].Time значение FPlatformTime::Seconds()
25   Записывает в LongPressTrack[TouchIndex].Location значение Location
```

<a id="sym-1554152"></a>

## FGestureDetector::OnTouchEnded

Source/Runtime/Slate/Private/Framework/Application/GestureDetector.cpp, строка 29 · function

```
void FGestureDetector::OnTouchEnded(int32 TouchIndex,const FVector2D & Location)
```

AST · строки 29–35

```
31 Если ( TouchIndex < EKeys::NUM_TOUCH_KEYS )
33   Вызывает LongPressTrack[TouchIndex].Reset()
```

<a id="sym-1554153"></a>

## FGestureDetector::OnTouchMoved

Source/Runtime/Slate/Private/Framework/Application/GestureDetector.cpp, строка 37 · function

```
void FGestureDetector::OnTouchMoved(int32 TouchIndex,const FVector2D & Location)
```

AST · строки 37–47

```
39 Если ( TouchIndex < EKeys::NUM_TOUCH_KEYS )
41   Объявляет — FVector2D Delta = ( Location - LongPressTrack[TouchIndex].Location );
42   Если ( Delta.Size() >= FGestureDetector::LongPressAllowedMovement )
44     Вызывает LongPressTrack[TouchIndex].Reset()
```

<a id="sym-1554154"></a>

## FGestureDetector::GenerateGestures

Source/Runtime/Slate/Private/Framework/Application/GestureDetector.cpp, строка 49 · function

```
void FGestureDetector::GenerateGestures(FGenericApplicationMessageHandler & MessageHandler,const TBitArray<FDefaultBitArrayAllocator> & EnabledGestures)
```

AST · строки 49–68

```
51 Если ( EnabledGestures[(uint8)EGestureEvent::LongPress] )
53   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
55   Цикл — for ( int32 TouchIndex = 0; TouchIndex < EKeys::NUM_TOUCH_KEYS; TouchIndex++ )
57     Если ( LongPressTrack[TouchIndex].Time.IsSet() )
59       Объявляет — const double DeltaTime = CurrentTime - LongPressTrack[TouchIndex].Time.GetValue();
60       Если ( DeltaTime >= FGestureDetector::LongPressSeconds )
62         Вызывает MessageHandler.OnTouchGesture(EGestureEvent::LongPress, FVector2D(0, 0), 0, false)
63         Вызывает LongPressTrack[TouchIndex].Reset()
```

<a id="sym-1554155"></a>

## IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect

Source/Runtime/Slate/Private/Framework/Application/IPlatformTextField.cpp, строка 10 · function

```
bool IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect(TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

AST · строки 10–91

```
12 Объявляет — bool bUseAutocorrect = false;
14 Если (TextEntryWidget.IsValid() && TextEntryWidget->GetVirtualKeyboardOptions().bEnableAutocorrect)
16   Выбор ветви — switch (TextEntryWidget->GetVirtualKeyboardType())
18     Ветка EKeyboardType::Keyboard_Password
21       Записывает в bUseAutocorrect значение false
23       Выходит из ближайшего цикла или switch — break;
25     Ветка EKeyboardType::Keyboard_Email
26     Ветка EKeyboardType::Keyboard_Web
27     Ветка EKeyboardType::Keyboard_Number
28     Ветка EKeyboardType::Keyboard_AlphaNumeric
29     Ветка EKeyboardType::Keyboard_Default
30     Ветка default
33       Записывает в bUseAutocorrect значение GConfig->GetBool(TEXT("/Script/Engine.InputSettings"), TEXT("bUseAutocorrect"), bUseAutocorrect, GInputIni)
35       Выходит из ближайшего цикла или switch — break;
38   Если (bUseAutocorrect)
40     Объявляет — static FString PlatformVersion;
42     Если (PlatformVersion.IsEmpty())
44       Объявляет — FString OSVersion;
45       Объявляет — FString OSSubVersion;
47       Вызывает FPlatformMisc::GetOSVersions(OSVersion, OSSubVersion)
49       Записывает в PlatformVersion значение OSVersion + " " + OSSubVersion
55     Объявляет — TArray<FString> ExcludedOSVersions;
56     Вызывает GConfig->GetArray(TEXT("/Script/Engine.InputSettings"), TEXT("ExcludedAutocorrectOS"), ExcludedOSVersions, GInputIni)
58     Перебор — for (const FString& ExcludedVersion : ExcludedOSVersions)
60       Если (PlatformVersion.StartsWith(ExcludedVersion))
62         Записывает в bUseAutocorrect значение false
63         Выходит из ближайшего цикла или switch — break;
70     Если (bUseAutocorrect && FInternationalization::IsAvailable())
72       Объявляет — FInternationalization& I18N = FInternationalization::Get();
73       Объявляет — TArray<FString> PrioritizedCultureNames = I18N.GetPrioritizedCultureNames(I18N.GetCurrentCulture()->GetName());
75       Объявляет — TArray<FString> ExcludedCultures;
76       Вызывает GConfig->GetArray(TEXT("/Script/Engine.InputSettings"), TEXT("ExcludedAutocorrectCultures"), ExcludedCultures, GInputIni)
78       Перебор — for (const FString& CultureName : PrioritizedCultureNames)
80         Если (ExcludedCultures.Contains(CultureName))
82           Записывает в bUseAutocorrect значение false
83           Выходит из ближайшего цикла или switch — break;
90 Возвращает bUseAutocorrect
```

<a id="sym-1554156"></a>

## IPlatformTextFieldFactory::TryCreateInstance

Source/Runtime/Slate/Private/Framework/Application/IPlatformTextField.cpp, строка 97 · function

```
TUniquePtr<IPlatformTextField> IPlatformTextFieldFactory::TryCreateInstance()
```

AST · строки 97–112

```
99 Объявляет — TUniquePtr<IPlatformTextField> Result;
101 Объявляет — TArray<IPlatformTextFieldFactory*> TextFieldFactories = IModularFeatures::Get().GetModularFeatureImplementations<IPlatformTextFieldFactory>(IPlatformTextFieldFactory::FeatureName);
102 Перебор — for (IPlatformTextFieldFactory* TextFieldFactory : TextFieldFactories)
104   Записывает в Result значение TextFieldFactory->CreateInstance()
105   Если (Result.IsValid())
107     Выходит из ближайшего цикла или switch — break;
111 Возвращает MoveTemp(Result)
```

<a id="sym-1554157"></a>

## FMenuBase::FMenuBase

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 8 · function

```
FMenuBase::FMenuBase(TSharedRef<SWidget> InContent,const bool bCollapsedByParent)
```

AST · строки 8–13

```
9 Инициализирует — : Content(InContent) , bDismissing(false) , bIsCollapsedByParent(bCollapsedByParent)
12 Пустое тело функции.
```

<a id="sym-1554158"></a>

## FMenuInWindow::FMenuInWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 15 · function

```
FMenuInWindow::FMenuInWindow(TSharedRef<SWindow> InWindow,TSharedRef<SWidget> InContent,const bool bIsCollapsedByParent)
```

AST · строки 15–19

```
16 Инициализирует — : FMenuBase(InContent, bIsCollapsedByParent) , Window(InWindow)
18 Пустое тело функции.
```

<a id="sym-1554159"></a>

## FMenuInWindow::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 21 · function

```
TSharedPtr<SWindow> FMenuInWindow::GetParentWindow() const
```

Возвращает результат Window.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–25

```
24 Возвращает Window.Pin()
```

<a id="sym-1554160"></a>

## FMenuInWindow::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 27 · function

```
void FMenuInWindow::Dismiss()
```

AST · строки 27–42

```
29 Если (!bDismissing)
31   Записывает в bDismissing значение true
32   Вызывает OnMenuDismissed.Broadcast(AsShared())
36   Объявляет — TSharedPtr<SWindow> WindowPinned = Window.Pin();
37   Если (WindowPinned.IsValid())
39     Вызывает WindowPinned->RequestDestroyWindow()
```

<a id="sym-1554161"></a>

## FMenuInPopup::FMenuInPopup

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 45 · function

```
FMenuInPopup::FMenuInPopup(TSharedRef<SWidget> InContent,const bool bIsCollapsedByParent)
```

AST · строки 45–48

```
46 Инициализирует — : FMenuBase(InContent, bIsCollapsedByParent)
47 Пустое тело функции.
```

<a id="sym-1554162"></a>

## FMenuInPopup::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 50 · function

```
TSharedPtr<SWindow> FMenuInPopup::GetParentWindow() const
```

AST · строки 50–54

```
53 Возвращает FSlateApplication::Get().GetVisibleMenuWindow()
```

<a id="sym-1554163"></a>

## FMenuInPopup::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 56 · function

```
void FMenuInPopup::Dismiss()
```

AST · строки 56–63

```
58 Если (!bDismissing)
60   Записывает в bDismissing значение true
61   Вызывает OnMenuDismissed.Broadcast(AsShared())
```

<a id="sym-1554164"></a>

## FMenuInHostWidget::FMenuInHostWidget

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 66 · function

```
FMenuInHostWidget::FMenuInHostWidget(TSharedRef<IMenuHost> InHost,const TSharedRef<SWidget> & InContent,const bool bIsCollapsedByParent)
```

AST · строки 66–70

```
67 Инициализирует — : FMenuBase(InContent, bIsCollapsedByParent) , MenuHost(InHost)
69 Пустое тело функции.
```

<a id="sym-1554165"></a>

## FMenuInHostWidget::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 72 · function

```
TSharedPtr<SWindow> FMenuInHostWidget::GetParentWindow() const
```

AST · строки 72–81

```
75 Объявляет — TSharedPtr<IMenuHost> HostPinned = MenuHost.Pin();
76 Если (HostPinned.IsValid())
78   Возвращает HostPinned->GetMenuWindow()
80 Возвращает TSharedPtr<SWindow>()
```

<a id="sym-1554166"></a>

## FMenuInHostWidget::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 83 · function

```
void FMenuInHostWidget::Dismiss()
```

AST · строки 83–95

```
85 Если (!bDismissing)
87   Записывает в bDismissing значение true
88   Объявляет — TSharedPtr<IMenuHost> HostPinned = MenuHost.Pin();
89   Если (HostPinned.IsValid())
91     Вызывает HostPinned->OnMenuDismissed()
93   Вызывает OnMenuDismissed.Broadcast(AsShared())
```

<a id="sym-1554167"></a>

## FMenuInHostWidget::UsingApplicationMenuStack

Source/Runtime/Slate/Private/Framework/Application/Menu.cpp, строка 97 · function

```
bool FMenuInHostWidget::UsingApplicationMenuStack() const
```

AST · строки 97–105

```
99 Объявляет — TSharedPtr<IMenuHost> HostPinned = MenuHost.Pin();
100 Если (HostPinned.IsValid())
102   Возвращает HostPinned->UsingApplicationMenuStack()
104 Возвращает true
```

<a id="sym-1554168"></a>

## FMenuBase::GetOnMenuDismissed

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 18 · function

```
FOnMenuDismissed & FMenuBase::GetOnMenuDismissed()
```

Границы Ctags · строки 18–18

```
18 Возвращает OnMenuDismissed
```

<a id="sym-1554169"></a>

## FMenuBase::GetContent

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 19 · function

```
TSharedPtr<SWidget> FMenuBase::GetContent() const
```

AST · строки 19–19

```
19 Возвращает Content
```

<a id="sym-1554170"></a>

## FMenuBase::IsCollapsedByParent

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 20 · function

```
bool FMenuBase::IsCollapsedByParent() const
```

AST · строки 20–20

```
20 Возвращает bIsCollapsedByParent
```

<a id="sym-1554171"></a>

## FMenuBase::UsingApplicationMenuStack

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 21 · function

```
bool FMenuBase::UsingApplicationMenuStack() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1554172"></a>

## FMenuBase::FMenuBase

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 24 · prototype

```
FMenuBase::FMenuBase(TSharedRef<SWidget> InContent,const bool bCollapsedByParent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554157)

<a id="sym-1554173"></a>

## FMenuInWindow::FMenuInWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 38 · prototype

```
FMenuInWindow::FMenuInWindow(TSharedRef<SWindow> InWindow,TSharedRef<SWidget> InContent,const bool bIsCollapsedByParent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554158)

<a id="sym-1554174"></a>

## FMenuInWindow::~FMenuInWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 39 · prototype

```
FMenuInWindow::~FMenuInWindow()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554175"></a>

## FMenuInWindow::GetPopupMethod

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 41 · function

```
EPopupMethod FMenuInWindow::GetPopupMethod() const
```

AST · строки 41–41

```
41 Возвращает EPopupMethod::CreateNewWindow
```

<a id="sym-1554176"></a>

## FMenuInWindow::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 42 · prototype

```
TSharedPtr<SWindow> FMenuInWindow::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554159)

<a id="sym-1554177"></a>

## FMenuInWindow::GetOwnedWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 43 · function

```
TSharedPtr<SWindow> FMenuInWindow::GetOwnedWindow() const
```

Возвращает результат GetParentWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает GetParentWindow()
```

<a id="sym-1554178"></a>

## FMenuInWindow::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 44 · prototype

```
void FMenuInWindow::Dismiss()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554160)

<a id="sym-1554179"></a>

## FMenuInPopup::FMenuInPopup

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 56 · prototype

```
FMenuInPopup::FMenuInPopup(TSharedRef<SWidget> InContent,const bool bIsCollapsedByParent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554161)

<a id="sym-1554180"></a>

## FMenuInPopup::~FMenuInPopup

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 57 · prototype

```
FMenuInPopup::~FMenuInPopup()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554181"></a>

## FMenuInPopup::GetPopupMethod

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 59 · function

```
EPopupMethod FMenuInPopup::GetPopupMethod() const
```

AST · строки 59–59

```
59 Возвращает EPopupMethod::UseCurrentWindow
```

<a id="sym-1554182"></a>

## FMenuInPopup::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 60 · prototype

```
TSharedPtr<SWindow> FMenuInPopup::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554162)

<a id="sym-1554183"></a>

## FMenuInPopup::GetOwnedWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 61 · function

```
TSharedPtr<SWindow> FMenuInPopup::GetOwnedWindow() const
```

AST · строки 61–61

```
61 Возвращает TSharedPtr<SWindow>()
```

<a id="sym-1554184"></a>

## FMenuInPopup::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 62 · prototype

```
void FMenuInPopup::Dismiss()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554163)

<a id="sym-1554185"></a>

## FMenuInHostWidget::FMenuInHostWidget

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 71 · prototype

```
FMenuInHostWidget::FMenuInHostWidget(TSharedRef<IMenuHost> InHost,const TSharedRef<SWidget> & InContent,const bool bIsCollapsedByParent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554164)

<a id="sym-1554186"></a>

## FMenuInHostWidget::~FMenuInHostWidget

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 72 · prototype

```
FMenuInHostWidget::~FMenuInHostWidget()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1554187"></a>

## FMenuInHostWidget::GetPopupMethod

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 74 · function

```
EPopupMethod FMenuInHostWidget::GetPopupMethod() const
```

AST · строки 74–74

```
74 Возвращает EPopupMethod::UseCurrentWindow
```

<a id="sym-1554188"></a>

## FMenuInHostWidget::GetParentWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 75 · prototype

```
TSharedPtr<SWindow> FMenuInHostWidget::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554165)

<a id="sym-1554189"></a>

## FMenuInHostWidget::GetOwnedWindow

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 76 · function

```
TSharedPtr<SWindow> FMenuInHostWidget::GetOwnedWindow() const
```

AST · строки 76–76

```
76 Возвращает TSharedPtr<SWindow>()
```

<a id="sym-1554190"></a>

## FMenuInHostWidget::Dismiss

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 77 · prototype

```
void FMenuInHostWidget::Dismiss()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554166)

<a id="sym-1554191"></a>

## FMenuInHostWidget::UsingApplicationMenuStack

Source/Runtime/Slate/Private/Framework/Application/Menu.h, строка 78 · prototype

```
bool FMenuInHostWidget::UsingApplicationMenuStack() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554167)

<a id="sym-1554192"></a>

## SMenuPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 35 · function

```
SMenuPanel::SLATE_BEGIN_ARGS(SMenuPanel)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1554193"></a>

## SMenuPanel::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 40 · function

```
SMenuPanel::SLATE_END_ARGS()
```

Границы Ctags · строки 40–45

```
44 Вызывает SOverlay::Construct(SOverlay::FArguments())
```

<a id="sym-1554194"></a>

## SMenuPanel::PushMenu

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 47 · function

```
void SMenuPanel::PushMenu(TSharedRef<FMenuBase> InMenu,const FVector2f & InLocation)
```

AST · строки 47–71

```
49 Вызывает check(InMenu->GetContent().IsValid())
51 Объявляет — TSharedPtr<SWindow> ParentWindow = InMenu->GetParentWindow();
52 Вызывает check(ParentWindow.IsValid())
55 Объявляет — FVector2f PanelInScreen = ParentWindow->GetRectInScreen().GetTopLeft();
56 Объявляет — FVector2f PanelInWindow = ParentWindow->GetLocalToScreenTransform().Inverse().TransformPoint(PanelInScreen);
57 Объявляет — FVector2f LocationInWindow = ParentWindow->GetLocalToScreenTransform().Inverse().TransformPoint(InLocation);
58 Объявляет — FVector2f LocationInPanel = LocationInWindow - PanelInWindow;
61 Операция — AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(LocationInPanel.X, LocationInPanel.Y, 0, 0) [ InMenu->GetContent().ToSharedRef() ]
70 Вызывает InMenu->GetOnMenuDismissed().AddSP(this, &SMenuPanel::OnMenuClosed)
```

<a id="sym-1554195"></a>

## SMenuPanel::OnMenuClosed

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 73 · function

```
void SMenuPanel::OnMenuClosed(TSharedRef<IMenu> InMenu)
```

AST · строки 73–76

```
75 Вызывает RemoveSlot(InMenu->GetContent().ToSharedRef())
```

<a id="sym-1554196"></a>

## MenuStackInternal::SMenuContentWrapper::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 88 · function

```
MenuStackInternal::SMenuContentWrapper::SLATE_BEGIN_ARGS(SMenuContentWrapper)
```

AST · строки 88–94

```
89 Инициализирует — : _MenuContent() , _OnKeyDown() , _OptionalMinMenuWidth() , _OptionalMinMenuHeight() , _bShowBackground(true)
94 Пустое тело функции.
```

<a id="sym-1554197"></a>

## MenuStackInternal::SMenuContentWrapper::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 96 · function

```
MenuStackInternal::SMenuContentWrapper::SLATE_DEFAULT_SLOT(FArguments,MenuContent)
```

Границы Ctags · строки 96–163

```
108 Вызывает SetVisibility(AccessWidgetVisibilityAttribute(InArgs._MenuContent.Widget))
110 Записывает в OnKeyDownDelegate значение InArgs._OnKeyDown
111 Записывает в OnMenuLostFocus значение InArgs._OnMenuLostFocus
113 Объявляет — TSharedPtr<SWidget> ChildContent;
114 Если (InArgs._bShowBackground)
117   Записывает в ChildContent значение SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Menu.Background")) ] + SOverlay::Slot() [ SNew(SImage) .Image(FCoreStyle::Get().GetOptionalBrush("Menu.Outline", nullptr)) ] + SOverlay::Slot() [ SNew(SBorder) .Padding(0.f) .BorderImage(FStyleDefaults::GetNoBrush()) .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) [ InArgs._MenuContent.Widget ] ]
139 Иначе
141   Записывает в ChildContent значение SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Padding(0.f) .BorderImage(FStyleDefaults::GetNoBrush()) .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) [ InArgs._MenuContent.Widget ] ]
154 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(InArgs._OptionalMinMenuWidth) .MaxDesiredHeight(InArgs._OptionalMinMenuHeight) [ ChildContent.ToSharedRef() ] ]
```

<a id="sym-1554198"></a>

## MenuStackInternal::SMenuContentWrapper::OnFocusChanging

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 165 · function

```
void MenuStackInternal::SMenuContentWrapper::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 165–172

```
168 Если (OnMenuLostFocus.IsBound() && PreviousFocusPath.ContainsWidget(this))
170   Возвращает OnMenuLostFocus.Execute(NewWidgetPath)
```

<a id="sym-1554199"></a>

## MenuStackInternal::SMenuContentWrapper::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 177 · function

```
bool MenuStackInternal::SMenuContentWrapper::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–180

```
179 Возвращает true
```

<a id="sym-1554200"></a>

## MenuStackInternal::SMenuContentWrapper::OnKeyDown

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 182 · function

```
FReply MenuStackInternal::SMenuContentWrapper::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 182–190

```
184 Если (OnKeyDownDelegate.IsBound())
186   Возвращает OnKeyDownDelegate.Execute(InKeyEvent.GetKey())
189 Возвращает FReply::Unhandled()
```

<a id="sym-1554201"></a>

## MenuStackInternal::OnMenuKeyDown

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 201 · function

```
FReply MenuStackInternal::OnMenuKeyDown(const FKey Key)
```

AST · строки 201–210

```
203 Если (Key == EKeys::Escape)
205   Вызывает FSlateApplication::Get().DismissAllMenus()
206   Возвращает FReply::Handled().ClearUserFocus()
209 Возвращает FReply::Unhandled()
```

<a id="sym-1554202"></a>

## FMenuStack::Push

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 215 · function

```
TSharedRef<IMenu> FMenuStack::Push(const FWidgetPath & InOwnerPath,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize,TOptional<EPopupMethod> InMethod,const bool bIsCollapsedByParent,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex)
```

AST · строки 215–273

```
219 Объявляет — TSharedPtr<SWidget> FocusedWidget = (FocusUserIndex == INDEX_NONE) ? FSlateApplication::Get().GetKeyboardFocusedWidget() : FSlateApplication::Get().GetUserFocusedWidget(FocusUserIndex);
220 Если (FocusedWidget.IsValid())
222   Вызывает InOwnerPath.GetWindow()->SetWidgetToFocusOnActivate(FocusedWidget)
225 Объявляет — FSlateRect Anchor(SummonLocation, SummonLocation + SummonLocationSize);
226 Объявляет — TSharedPtr<IMenu> ParentMenu;
228 Если (HasMenus())
231   Записывает в ParentMenu значение FindMenuInWidgetPath(InOwnerPath)
232   Вызывает check(HostWindow.IsValid())
235 Если (!ParentMenu.IsValid())
240   Записывает в ActiveMethod значение InMethod.IsSet() ? FPopupMethodReply::UseMethod(InMethod.GetValue()) : QueryPopupMethod(InOwnerPath)
244   Вызывает SetHostPath(InOwnerPath)
247 Вызывает MenuStackInternal::MenuStackPushDebuggingInfo.Unbind()
249 Ветка препроцессора — #if WITH_EDITOR
251   Если (InOwnerPath.Widgets.Num() > 0)
254     Объявляет — TArray<FName> DebugSourceFilenames;
255     Вызывает DebugSourceFilenames.Reserve(InOwnerPath.Widgets.Num())
256     Цикл — for (int32 i=0; i < InOwnerPath.Widgets.Num(); ++i)
258       Вызывает DebugSourceFilenames.Add(InOwnerPath.Widgets[i].Widget->GetCreatedInLocation())
261     Вызывает MenuStackInternal::MenuStackPushDebuggingInfo.BindLambda([DebugSourceFilenames]() { for (const FName SourceFilename : DebugSourceFilenames) { UE_LOGF(LogSlate, Warning, "  WidgetSourceFile: %ls", *SourceFilename.ToString()); } })
271 Объявляет — TGuardValue<bool> Guard(bHostWindowGuard, true);
272 Возвращает PushInternal(ParentMenu, InContent, Anchor, TransitionEffect, bFocusImmediately, ActiveMethod.GetShouldThrottle(), bIsCollapsedByParent, bEnablePerPixelTransparency, FocusUserIndex)
```

<a id="sym-1554203"></a>

## FMenuStack::Push::__anon5525b0660102

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 262 · function

```
FMenuStack::Push::__anon5525b0660102()
```

Лямбда AST · строки 262–267

```
261 Захват лямбды — [DebugSourceFilenames]
263 Перебор — for (const FName SourceFilename : DebugSourceFilenames)
265   Вызывает UE_LOGF(LogSlate, Warning, "  WidgetSourceFile: %ls", *SourceFilename.ToString())
```

<a id="sym-1554204"></a>

## FMenuStack::Push

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 275 · function

```
TSharedRef<IMenu> FMenuStack::Push(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize,const bool bIsCollapsedByParent,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex)
```

AST · строки 275–283

```
277 Вызывает check(Stack.Contains(InParentMenu))
278 Вызывает check(HostWindow.IsValid())
280 Объявляет — FSlateRect Anchor(SummonLocation, SummonLocation + SummonLocationSize);
282 Возвращает PushInternal(InParentMenu, InContent, Anchor, TransitionEffect, bFocusImmediately, EShouldThrottle::Yes, bIsCollapsedByParent, bEnablePerPixelTransparency, FocusUserIndex)
```

<a id="sym-1554205"></a>

## FMenuStack::PushHosted

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 285 · function

```
TSharedRef<IMenu> FMenuStack::PushHosted(const FWidgetPath & InOwnerPath,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent)
```

AST · строки 285–308

```
287 Объявляет — TSharedPtr<IMenu> ParentMenu;
289 Если (HasMenus())
292   Записывает в ParentMenu значение FindMenuInWidgetPath(InOwnerPath)
293   Вызывает check(HostWindow.IsValid())
296 Если (!ParentMenu.IsValid())
301   Записывает в ActiveMethod значение FPopupMethodReply::UseMethod(EPopupMethod::UseCurrentWindow)
304   Вызывает SetHostPath(InOwnerPath)
307 Возвращает PushHosted(ParentMenu, InMenuHost, InContent, OutWrappedContent, TransitionEffect, ShouldThrottle)
```

<a id="sym-1554206"></a>

## FMenuStack::PushHosted

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 310 · function

```
TSharedRef<IMenu> FMenuStack::PushHosted(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent)
```

AST · строки 310–330

```
312 Вызывает check(HostWindow.IsValid())
315 Объявляет — TSharedRef<SWidget> WrappedContent = WrapContent(InContent, FOptionalSize(), FOptionalSize(), InMenuHost->bShowMenuBackground);
316 Объявляет — TSharedRef<FMenuInHostWidget> OutMenu = MakeShareable(new FMenuInHostWidget(InMenuHost, WrappedContent, bIsCollapsedByParent));
317 Записывает в PendingNewMenu значение OutMenu
320 Записывает в OutWrappedContent значение WrappedContent
323 Вызывает OutMenu->GetOnMenuDismissed().AddRaw(this, &FMenuStack::OnMenuDestroyed)
325 Вызывает PostPush(InParentMenu, OutMenu, ShouldThrottle)
327 Вызывает PendingNewMenu.Reset()
329 Возвращает OutMenu
```

<a id="sym-1554207"></a>

## FMenuStack::PushInternal

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 332 · function

```
TSharedRef<IMenu> FMenuStack::PushInternal(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,FSlateRect Anchor,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex)
```

AST · строки 332–361

```
334 Объявляет — FPrePushArgs PrePushArgs;
335 Записывает в PrePushArgs.Content значение InContent
336 Записывает в PrePushArgs.Anchor значение Anchor
337 Записывает в PrePushArgs.TransitionEffect значение TransitionEffect
338 Записывает в PrePushArgs.FocusUserIndex значение FocusUserIndex
339 Записывает в PrePushArgs.bFocusImmediately значение bFocusImmediately
340 Записывает в PrePushArgs.bIsCollapsedByParent значение bIsCollapsedByParent
346 Объявляет — const FPrePushResults PrePushResults = PrePush(PrePushArgs);
349 Объявляет — TSharedRef<FMenuBase> OutMenu = ActiveMethod.GetPopupMethod() == EPopupMethod::CreateNewWindow ? PushNewWindow(InParentMenu, PrePushResults, bEnablePerPixelTransparency, FocusUserIndex) : PushPopup(InParentMenu, PrePushResults, FocusUserIndex);
355 Объявляет — const bool bInInsertAfterDismiss = ActiveMethod.GetPopupMethod() == EPopupMethod::CreateNewWindow;
356 Вызывает PostPush(InParentMenu, OutMenu, ShouldThrottle, bInInsertAfterDismiss)
358 Вызывает PendingNewMenu.Reset()
360 Возвращает OutMenu
```

<a id="sym-1554208"></a>

## FMenuStack::PrePush

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 363 · function

```
FMenuStack::FPrePushResults FMenuStack::PrePush(const FPrePushArgs & InArgs)
```

AST · строки 363–477

```
365 Объявляет — FPrePushResults OutResults;
366 Записывает в OutResults.bIsCollapsedByParent значение InArgs.bIsCollapsedByParent
367 Записывает в OutResults.bFocusImmediately значение InArgs.bFocusImmediately
368 Если (InArgs.bFocusImmediately)
370   Записывает в OutResults.WidgetToFocus значение InArgs.Content
374 Записывает в OutResults.bAllowAnimations значение FSlateApplication::Get().AreMenuAnimationsEnabled() && FSlateApplication::Get().IsRunningAtTargetFrameRate()
377 Объявляет — float MaxHeight;
378 Объявляет — const float ApplicationScale = FSlateApplication::Get().GetApplicationScale() * HostWindow->GetNativeWindow()->GetDPIScaleFactor();
379 Если (ActiveMethod.GetPopupMethod() == EPopupMethod::CreateNewWindow)
381   Объявляет — FSlateRect WorkArea = FSlateApplication::Get().GetWorkArea(InArgs.Anchor);
382   Записывает в MaxHeight значение FMenuStackDefs::MaxMenuScreenHeightFraction * WorkArea.GetSize().Y / ApplicationScale
384 Иначе
386   Записывает в MaxHeight значение FMenuStackDefs::MaxMenuScreenHeightFraction * HostWindow->GetClientSizeInScreen().Y / ApplicationScale
389 Объявляет — bool bAnchorSetsMinWidth = InArgs.TransitionEffect.SlideDirection == FPopupTransitionEffect::ComboButton;
392 Объявляет — FOptionalSize OptionalMinWidth = bAnchorSetsMinWidth ? InArgs.Anchor.GetSize().X : FOptionalSize();
393 Объявляет — FOptionalSize OptionalMinHeight = MaxHeight;
396 Объявляет — TSharedRef<SWidget> TempContent = SNew(SPopup)[InArgs.Content.ToSharedRef()];
398 Записывает в OutResults.WrappedContent значение WrapContent(TempContent, OptionalMinWidth, OptionalMinHeight)
400 Вызывает OutResults.WrappedContent->SlatePrepass(ApplicationScale)
402 Записывает в OutResults.ExpectedSize значение OutResults.WrappedContent->GetDesiredSize() * ApplicationScale
404 Объявляет — EOrientation Orientation = (InArgs.TransitionEffect.SlideDirection == FPopupTransitionEffect::SubMenu) ? Orient_Horizontal : Orient_Vertical;
407 Если (ActiveMethod.GetPopupMethod() == EPopupMethod::CreateNewWindow)
410   Объявляет — const bool bAutoAdjustForDPIScale = false;
412   Записывает в OutResults.AnimStartLocation значение OutResults.AnimFinalLocation = FSlateApplication::Get().CalculatePopupWindowPosition(InArgs.Anchor, OutResults.ExpectedSize, bAutoAdjustForDPIScale, FVector2f::ZeroVector, Orientation)
414 Иначе
417   Объявляет — const FVector2f ProposedPlacement( Orientation == Orient_Horizontal ? InArgs.Anchor.Right : InArgs.Anchor.Left, Orientation == Orient_Horizontal ? InArgs.Anchor.Top : InArgs.Anchor.Bottom);
421   Записывает в OutResults.AnimStartLocation значение OutResults.AnimFinalLocation = ComputePopupFitInRect(InArgs.Anchor, FSlateRect(ProposedPlacement, ProposedPlacement + OutResults.ExpectedSize), Orientation, HostWindow->GetClientRectInScreen())
427 Если (OutResults.bAllowAnimations)
429   Объявляет — const bool bSummonRight = OutResults.AnimFinalLocation.X >= OutResults.AnimStartLocation.X;
430   Объявляет — const bool bSummonBelow = OutResults.AnimFinalLocation.Y >= OutResults.AnimStartLocation.Y;
431   Объявляет — const int32 SummonDirectionX = bSummonRight ? 1 : -1;
432   Объявляет — const int32 SummonDirectionY = bSummonBelow ? 1 : -1;
434   Выбор ветви — switch (InArgs.TransitionEffect.SlideDirection)
436     Ветка FPopupTransitionEffect::None
438       Выходит из ближайшего цикла или switch — break;
440     Ветка FPopupTransitionEffect::ComboButton
441       Записывает в OutResults.AnimStartLocation.Y значение FMath::Max(OutResults.AnimStartLocation.Y + 30.0f * SummonDirectionY, 0.0f)
442       Выходит из ближайшего цикла или switch — break;
444     Ветка FPopupTransitionEffect::TopMenu
445       Записывает в OutResults.AnimStartLocation.Y значение FMath::Max(OutResults.AnimStartLocation.Y + 60.0f * SummonDirectionY, 0.0f)
446       Выходит из ближайшего цикла или switch — break;
448     Ветка FPopupTransitionEffect::SubMenu
449       Обновляет OutResults.AnimStartLocation.X операцией += с 60.0f * SummonDirectionX
450       Выходит из ближайшего цикла или switch — break;
452     Ветка FPopupTransitionEffect::TypeInPopup
453       Записывает в OutResults.AnimStartLocation.Y значение FMath::Max(OutResults.AnimStartLocation.Y + 30.0f * SummonDirectionY, 0.0f)
454       Выходит из ближайшего цикла или switch — break;
456     Ветка FPopupTransitionEffect::ContextMenu
457       Обновляет OutResults.AnimStartLocation.X операцией += с 30.0f * SummonDirectionX
458       Обновляет OutResults.AnimStartLocation.Y операцией += с 50.0f * SummonDirectionY
459       Выходит из ближайшего цикла или switch — break;
464 Если (InArgs.bFocusImmediately)
466   Если (InArgs.FocusUserIndex == INDEX_NONE)
468     Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
470   Иначе
472     Вызывает FSlateApplication::Get().ReleaseAllPointerCapture(InArgs.FocusUserIndex)
476 Возвращает OutResults
```

<a id="sym-1554209"></a>

## FMenuStack::PushNewWindow

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 479 · function

```
TSharedRef<FMenuBase> FMenuStack::PushNewWindow(TSharedPtr<IMenu> InParentMenu,const FPrePushResults & InPrePushResults,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex)
```

AST · строки 479–546

```
481 Вызывает check(ActiveMethod.GetPopupMethod() == EPopupMethod::CreateNewWindow)
484 Ветка препроцессора — #if ALPHA_BLENDED_WINDOWS
485   Объявляет — const EWindowTransparency Transparency(bEnablePerPixelTransparency ? EWindowTransparency::PerPixel : InPrePushResults.bAllowAnimations ? EWindowTransparency::PerWindow : EWindowTransparency::None);
486   Ветка препроцессора — #else
487     Объявляет — const EWindowTransparency Transparency(InPrePushResults.bAllowAnimations ? EWindowTransparency::PerWindow : EWindowTransparency::None);
490 Объявляет — const float InitialWindowOpacity = InPrePushResults.bAllowAnimations ? 0.0f : 1.0f;
491 Объявляет — const float TargetWindowOpacity = 1.0f;
494 Объявляет — TSharedRef<SWindow> NewMenuWindow = SNew(SWindow) .Type(EWindowType::Menu) .IsPopupWindow(true) .SizingRule(ESizingRule::Autosized) .ScreenPosition(InPrePushResults.AnimStartLocation) .AutoCenter(EAutoCenter::None) .ClientSize(InPrePushResults.ExpectedSize) .AdjustInitialSizeAndPositionForDPIScale(false) .InitialOpacity(InitialWindowOpacity) .SupportsTransparency(Transparency) .FocusWhenFirstShown(InPrePushResults.bFocusImmediately) .FocusUserIndex(FocusUserIndex) .ActivationPolicy(InPrePushResults.bFocusImmediately ? EWindowActivationPolicy::Always : EWindowActivationPolicy::Never) [ InPrePushResults.WrappedContent.ToSharedRef() ];
511 Записывает в PendingNewWindow значение NewMenuWindow
513 Если (InPrePushResults.bFocusImmediately && InPrePushResults.WidgetToFocus.IsValid())
516   Вызывает NewMenuWindow->SetWidgetToFocusOnActivate(InPrePushResults.WidgetToFocus)
519 Объявляет — TSharedRef<FMenuInWindow> Menu = MakeShareable(new FMenuInWindow(NewMenuWindow, InPrePushResults.WrappedContent.ToSharedRef(), InPrePushResults.bIsCollapsedByParent));
520 Записывает в PendingNewMenu значение Menu
522 Объявляет — TSharedPtr<SWindow> ParentWindow;
523 Если (InParentMenu.IsValid())
525   Записывает в ParentWindow значение InParentMenu->GetParentWindow()
527 Иначе
529   Записывает в ParentWindow значение HostWindow
532 Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewMenuWindow, ParentWindow.ToSharedRef(), true)
536 Если (InPrePushResults.bAllowAnimations)
538   Объявляет — FCurveSequence Sequence;
539   Вызывает Sequence.AddCurve(0, FMenuStackDefs::AnimationDuration, ECurveEaseFunction::CubicOut)
540   Вызывает NewMenuWindow->MorphToPosition(Sequence, TargetWindowOpacity, InPrePushResults.AnimFinalLocation)
543 Вызывает PendingNewWindow.Reset()
545 Возвращает Menu
```

<a id="sym-1554210"></a>

## FMenuStack::PushPopup

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 548 · function

```
TSharedRef<FMenuBase> FMenuStack::PushPopup(TSharedPtr<IMenu> InParentMenu,const FPrePushResults & InPrePushResults,const int32 FocusUserIndex)
```

AST · строки 548–576

```
550 Вызывает check(ActiveMethod.GetPopupMethod() == EPopupMethod::UseCurrentWindow)
553 Вызывает check(InPrePushResults.WrappedContent.IsValid())
554 Объявляет — TSharedRef<FMenuInPopup> Menu = MakeShareable(new FMenuInPopup(InPrePushResults.WrappedContent.ToSharedRef(), InPrePushResults.bIsCollapsedByParent));
555 Записывает в PendingNewMenu значение Menu
558 Вызывает Menu->GetOnMenuDismissed().AddRaw(this, &FMenuStack::OnMenuDestroyed)
561 Вызывает HostWindowPopupPanel->PushMenu(Menu, InPrePushResults.AnimFinalLocation)
563 Если (InPrePushResults.bFocusImmediately && InPrePushResults.WidgetToFocus.IsValid())
565   Если (FocusUserIndex == INDEX_NONE)
567     Вызывает FSlateApplication::Get().SetKeyboardFocus(InPrePushResults.WidgetToFocus, EFocusCause::SetDirectly)
569   Иначе
571     Вызывает FSlateApplication::Get().SetUserFocus(FocusUserIndex, InPrePushResults.WidgetToFocus, EFocusCause::SetDirectly)
575 Возвращает Menu
```

<a id="sym-1554211"></a>

## FMenuStack::PostPush

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 578 · function

```
void FMenuStack::PostPush(TSharedPtr<IMenu> InParentMenu,TSharedRef<FMenuBase> InMenu,EShouldThrottle ShouldThrottle,bool bInInsertAfterDismiss)
```

AST · строки 578–636

```
581 Объявляет — int32 InsertIndex = 0;
582 Если (InParentMenu.IsValid())
584   Объявляет — int32 ParentIndex = Stack.IndexOfByKey(InParentMenu);
585   Вызывает check(ParentIndex != INDEX_NONE)
587   Записывает в InsertIndex значение ParentIndex + 1
592 Объявляет — int32 RemovingAtIndex = InsertIndex;
593 Если (!bInInsertAfterDismiss)
595   Вызывает Stack.Insert(InMenu, InsertIndex)
596   Вызывает CachedContentMap.Add(InMenu->GetContent(), InMenu)
597   Записывает в RemovingAtIndex значение InsertIndex + 1
601 Если (Stack.Num() > RemovingAtIndex)
604   Вызывает DismissFrom(Stack[RemovingAtIndex])
607   Цикл — for (int32 StackIndex = Stack.Num() - 1; StackIndex >= RemovingAtIndex; --StackIndex)
609     Вызывает CachedContentMap.Remove(Stack[StackIndex]->GetContent())
610     Вызывает Stack.RemoveAt(StackIndex)
616 Если (bInInsertAfterDismiss)
618   Если (InsertIndex != Stack.Num())
620     Вызывает MenuStackInternal::MenuStackPushDebuggingInfo.ExecuteIfBound()
623     Вызывает UE_LOGF(LogSlate, Warning, "A menu was unexpectedly removed or added. InsertIndex:%d, Stack.Num:%d, InParentMenu.IsValid:%d", InsertIndex, Stack.Num(), InParentMenu.IsValid())
626   Вызывает Stack.Add(InMenu)
627   Вызывает CachedContentMap.Add(InMenu->GetContent(), InMenu)
632 Если (!ThrottleHandle.IsValid() && ShouldThrottle == EShouldThrottle::Yes)
634   Записывает в ThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
```

<a id="sym-1554212"></a>

## FMenuStack::QueryPopupMethod

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 638 · function

```
FPopupMethodReply FMenuStack::QueryPopupMethod(const FWidgetPath & PathToQuery)
```

AST · строки 638–650

```
640 Цикл — for (int32 WidgetIndex = PathToQuery.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
642   Объявляет — FPopupMethodReply PopupMethod = PathToQuery.Widgets[WidgetIndex].Widget->OnQueryPopupMethod();
643   Если (PopupMethod.IsEventHandled())
645     Возвращает PopupMethod
649 Возвращает FPopupMethodReply::UseMethod(EPopupMethod::CreateNewWindow)
```

<a id="sym-1554213"></a>

## FMenuStack::DismissFrom

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 652 · function

```
void FMenuStack::DismissFrom(const TSharedPtr<IMenu> & InFromMenu)
```

AST · строки 652–659

```
654 Объявляет — int32 Index = Stack.IndexOfByKey(InFromMenu);
655 Если (Index != INDEX_NONE)
657   Вызывает DismissInternal(Index)
```

<a id="sym-1554214"></a>

## FMenuStack::DismissAll

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 661 · function

```
void FMenuStack::DismissAll()
```

AST · строки 661–665

```
663 Объявляет — const int32 TopLevel = 0;
664 Вызывает DismissInternal(TopLevel)
```

<a id="sym-1554215"></a>

## FMenuStack::DismissInternal

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 667 · function

```
void FMenuStack::DismissInternal(int32 FirstStackIndexToRemove)
```

AST · строки 667–677

```
670 Цикл — for ( int32 StackIndex = Stack.Num() - 1; StackIndex >= FirstStackIndexToRemove; --StackIndex )
672   Если ( Stack.IsValidIndex(StackIndex) )
674     Вызывает Stack[StackIndex]->Dismiss()
```

<a id="sym-1554216"></a>

## FMenuStack::SetHostPath

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 679 · function

```
void FMenuStack::SetHostPath(const FWidgetPath & InOwnerPath)
```

AST · строки 679–714

```
681 Если (bHostWindowGuard)
683   Завершает вызов без значения
686 Если ( HostPopupLayer.IsValid() )
688   Если ( !InOwnerPath.ContainsWidget(&HostPopupLayer->GetHost().Get()) )
690     Вызывает HostPopupLayer->Remove()
691     Вызывает HostPopupLayer.Reset()
692     Вызывает HostWindowPopupPanel.Reset()
696 Записывает в HostWindow значение InOwnerPath.IsValid() ? InOwnerPath.GetWindow() : TSharedPtr<SWindow>()
698 Записывает в HostWidget значение InOwnerPath.IsValid() ? InOwnerPath.GetLastWidget() : TWeakPtr<SWidget>()
700 Если ( HostWindow.IsValid() && !HostWindowPopupPanel.IsValid() )
702   Объявляет — TSharedRef<SMenuPanel> NewHostWindowPopupPanel = SNew(SMenuPanel);
703   Цикл — for ( int i = InOwnerPath.Widgets.Num() - 1; i >= 0; i-- )
705     Объявляет — const TSharedRef<SWidget>& CurrentWidget = InOwnerPath.Widgets[i].Widget;
706     Записывает в HostPopupLayer значение CurrentWidget->OnVisualizePopup(NewHostWindowPopupPanel)
707     Если ( HostPopupLayer.IsValid() )
709       Записывает в HostWindowPopupPanel значение NewHostWindowPopupPanel
710       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1554217"></a>

## FMenuStack::OnMenuDestroyed

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 716 · function

```
void FMenuStack::OnMenuDestroyed(TSharedRef<IMenu> InMenu)
```

AST · строки 716–750

```
718 Объявляет — int32 Index = Stack.IndexOfByKey(InMenu);
719 Если (Index != INDEX_NONE)
722   Цикл — for (int32 StackIndex = Stack.Num() - 1; StackIndex > Index; --StackIndex)
724     Вызывает Stack[StackIndex]->Dismiss()
727   Если (MenuDestroyedEvent.IsBound())
729     Вызывает MenuDestroyedEvent.Broadcast(InMenu)
733   Цикл — for (int32 StackIndex = Stack.Num() - 1; StackIndex >= Index; --StackIndex)
735     Вызывает CachedContentMap.Remove(Stack[StackIndex]->GetContent())
736     Вызывает Stack.RemoveAt(StackIndex)
740   Если (Stack.Num() == 0)
742     Если (ThrottleHandle.IsValid())
744       Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ThrottleHandle)
747     Вызывает SetHostPath(FWidgetPath())
```

<a id="sym-1554218"></a>

## FMenuStack::OnMenuContentLostFocus

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 752 · function

```
void FMenuStack::OnMenuContentLostFocus(const FWidgetPath & InFocussedPath)
```

AST · строки 752–791

```
758 Если (HasMenus() && !PendingNewMenu.IsValid())
761   Объявляет — TSharedPtr<IMenu> FocussedMenu = FindMenuInWidgetPath(InFocussedPath);
763   Если (FocussedMenu.IsValid())
766     Объявляет — int32 FocussedIndex = Stack.IndexOfByKey(FocussedMenu);
767     Вызывает check(FocussedIndex != INDEX_NONE)
769     Цикл — for (int32 DismissIndex = FocussedIndex + 1; DismissIndex < Stack.Num(); DismissIndex++)
771       Если (Stack[DismissIndex]->IsCollapsedByParent())
773         Вызывает DismissFrom(Stack[DismissIndex])
774         Выходит из ближайшего цикла или switch — break;
778   Иначе
780     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
781       Если (!CVarSlateDismissMenuStacksOnFocusLost->GetBool())
783         Завершает вызов без значения
788     Вызывает DismissAll()
```

<a id="sym-1554219"></a>

## FMenuStack::WrapContent

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 793 · function

```
TSharedRef<SWidget> FMenuStack::WrapContent(TSharedRef<SWidget> InContent,FOptionalSize OptionalMinWidth,FOptionalSize OptionalMinHeight,bool bShouldShowBackground)
```

AST · строки 793–807

```
797 Возвращает SNew(MenuStackInternal::SMenuContentWrapper) .OnKeyDown_Static(&MenuStackInternal::OnMenuKeyDown) .OnMenuLostFocus_Raw(this, &FMenuStack::OnMenuContentLostFocus) .OptionalMinMenuWidth(OptionalMinWidth) .OptionalMinMenuHeight(OptionalMinHeight) .bShowBackground(bShouldShowBackground) .MenuContent() [ InContent ]
```

<a id="sym-1554220"></a>

## FMenuStack::FindMenuInWidgetPath

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 809 · function

```
TSharedPtr<IMenu> FMenuStack::FindMenuInWidgetPath(const FWidgetPath & PathToQuery) const
```

AST · строки 809–821

```
811 Цикл — for (int32 PathIndex = PathToQuery.Widgets.Num() - 1; PathIndex >= 0; --PathIndex)
813   Объявляет — TSharedPtr<const SWidget> Widget = PathToQuery.Widgets[PathIndex].Widget;
814   Объявляет — const TSharedPtr<FMenuBase>* FoundMenu = CachedContentMap.Find(Widget);
815   Если (FoundMenu != nullptr)
817     Возвращает *FoundMenu
820 Возвращает TSharedPtr<IMenu>()
```

<a id="sym-1554221"></a>

## FMenuStack::OnWindowDestroyed

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 823 · function

```
void FMenuStack::OnWindowDestroyed(TSharedRef<SWindow> InWindow)
```

AST · строки 823–844

```
825 Если (HostWindow == InWindow)
828   Вызывает Stack.Empty()
829   Вызывает CachedContentMap.Empty()
831   Вызывает SetHostPath(FWidgetPath())
833 Иначе
837   Объявляет — TSharedPtr<IMenu> Menu = FindMenuFromWindow(InWindow);
839   Если (Menu.IsValid())
841     Вызывает OnMenuDestroyed(Menu.ToSharedRef())
```

<a id="sym-1554222"></a>

## FMenuStack::OnWindowActivated

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 846 · function

```
void FMenuStack::OnWindowActivated(TSharedRef<SWindow> ActivatedWindow)
```

AST · строки 846–880

```
848 Если (ActivatedWindow != PendingNewWindow && HasMenus() && !FSlateApplication::Get().IsWindowHousingInteractiveTooltip(ActivatedWindow))
850   Объявляет — TWeakPtr<IMenu> ActivatedMenu = FindMenuFromWindow(ActivatedWindow);
852   Если (ActivatedMenu.IsValid())
855     Объявляет — int32 ActivatedIndex = Stack.IndexOfByKey(ActivatedMenu);
856     Вызывает check(ActivatedIndex != INDEX_NONE)
858     Цикл — for (int32 DismissIndex = ActivatedIndex + 1; DismissIndex < Stack.Num(); DismissIndex++)
860       Если (Stack[DismissIndex]->IsCollapsedByParent())
862         Вызывает DismissFrom(Stack[DismissIndex])
863         Выходит из ближайшего цикла или switch — break;
867   Иначе
869     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
870       Если (!CVarSlateDismissMenuStacksOnFocusLost->GetBool())
872         Завершает вызов без значения
877     Вызывает DismissAll()
```

<a id="sym-1554223"></a>

## FMenuStack::FindMenuFromWindow

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 882 · function

```
TSharedPtr<IMenu> FMenuStack::FindMenuFromWindow(TSharedRef<SWindow> InWindow) const
```

AST · строки 882–890

```
884 Объявляет — const TSharedPtr<FMenuBase>* FoundMenu = Stack.FindByPredicate([InWindow](TSharedPtr<FMenuBase> Menu) { return Menu->GetOwnedWindow() == InWindow; });
885 Если (FoundMenu != nullptr)
887   Возвращает *FoundMenu
889 Возвращает TSharedPtr<IMenu>()
```

<a id="sym-1554224"></a>

## FMenuStack::FindMenuFromWindow::__anon5525b0660202

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 884 · function

```
FMenuStack::FindMenuFromWindow::__anon5525b0660202(TSharedPtr<FMenuBase> Menu)
```

Лямбда AST · строки 884–884

```
884 Захват лямбды — [InWindow]
884 Возвращает Menu->GetOwnedWindow() == InWindow
```

<a id="sym-1554225"></a>

## FMenuStack::GetToolTipForceFieldRect

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 892 · function

```
bool FMenuStack::GetToolTipForceFieldRect(const TSharedRef<IMenu> & InMenu,const FWidgetPath & InPathContainingMenu,FSlateRect & OutSlateRect) const
```

AST · строки 892–932

```
894 Объявляет — bool bWasSolutionFound = false;
895 Записывает в OutSlateRect значение FSlateRect(0, 0, 0, 0)
897 Объявляет — int32 StackLevel = Stack.IndexOfByKey(InMenu);
899 Если (StackLevel != INDEX_NONE)
901   Цикл — for (int32 StackLevelIndex = StackLevel + 1; StackLevelIndex < Stack.Num(); ++StackLevelIndex)
903     Объявляет — TSharedPtr<SWidget> MenuContent = Stack[StackLevelIndex]->GetContent();
904     Если (MenuContent.IsValid())
906       Объявляет — FWidgetPath WidgetPath = InPathContainingMenu.GetPathDownTo(MenuContent.ToSharedRef());
907       Если (!WidgetPath.IsValid())
909         Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(MenuContent.ToSharedRef(), WidgetPath)
911       Если (WidgetPath.IsValid())
913         Объявляет — const FGeometry& ContentGeometry = WidgetPath.Widgets.Last().Geometry;
915         Если (bWasSolutionFound)
917           Записывает в OutSlateRect значение OutSlateRect.Expand(ContentGeometry.GetLayoutBoundingRect())
922         Иначе
924           Записывает в OutSlateRect значение ContentGeometry.GetLayoutBoundingRect()
925           Записывает в bWasSolutionFound значение true
931 Возвращает bWasSolutionFound
```

<a id="sym-1554226"></a>

## FMenuStack::HasMenus

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 934 · function

```
bool FMenuStack::HasMenus() const
```

AST · строки 934–937

```
936 Возвращает Stack.Num() > 0
```

<a id="sym-1554227"></a>

## FMenuStack::HasOpenSubMenus

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 939 · function

```
bool FMenuStack::HasOpenSubMenus(TSharedPtr<IMenu> InMenu) const
```

AST · строки 939–943

```
941 Объявляет — int32 StackIndex = Stack.IndexOfByKey(InMenu);
942 Возвращает StackIndex != INDEX_NONE && StackIndex < Stack.Num() - 1
```

<a id="sym-1554228"></a>

## FMenuStack::GetHostWindow

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 945 · function

```
TSharedPtr<SWindow> FMenuStack::GetHostWindow() const
```

AST · строки 945–948

```
947 Возвращает HostWindow
```

<a id="sym-1554229"></a>

## FMenuStack::GetHostWidget

Source/Runtime/Slate/Private/Framework/Application/MenuStack.cpp, строка 950 · function

```
TSharedPtr<SWidget> FMenuStack::GetHostWidget() const
```

Возвращает результат HostWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает HostWidget.Pin()
```

<a id="sym-1554230"></a>

## FNavigationConfig::FNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 8 · function

```
FNavigationConfig::FNavigationConfig()
```

AST · строки 8–39

```
9 Инициализирует — : bTabNavigation(true) , bKeyNavigation(true) , bAnalogNavigation(true) , bIgnoreModifiersForNavigationActions(true) , AnalogNavigationHorizontalThreshold(0.50f) , AnalogNavigationVerticalThreshold(0.50f)
16 Записывает в AnalogHorizontalKey значение EKeys::Gamepad_LeftX
17 Записывает в AnalogVerticalKey значение EKeys::Gamepad_LeftY
19 Вызывает KeyEventRules.Emplace(EKeys::Left, EUINavigation::Left)
20 Вызывает KeyEventRules.Emplace(EKeys::Gamepad_DPad_Left, EUINavigation::Left)
22 Вызывает KeyEventRules.Emplace(EKeys::Right, EUINavigation::Right)
23 Вызывает KeyEventRules.Emplace(EKeys::Gamepad_DPad_Right, EUINavigation::Right)
25 Вызывает KeyEventRules.Emplace(EKeys::Up, EUINavigation::Up)
26 Вызывает KeyEventRules.Emplace(EKeys::Gamepad_DPad_Up, EUINavigation::Up)
28 Вызывает KeyEventRules.Emplace(EKeys::Down, EUINavigation::Down)
29 Вызывает KeyEventRules.Emplace(EKeys::Gamepad_DPad_Down, EUINavigation::Down)
32 Вызывает KeyActionRules.Emplace(EKeys::Enter, EUINavigationAction::Accept)
33 Вызывает KeyActionRules.Emplace(EKeys::SpaceBar, EUINavigationAction::Accept)
34 Вызывает KeyActionRules.Emplace(EKeys::Virtual_Gamepad_Accept.GetVirtualKey(), EUINavigationAction::Accept)
37 Вызывает KeyActionRules.Emplace(EKeys::Escape, EUINavigationAction::Back)
38 Вызывает KeyActionRules.Emplace(EKeys::Virtual_Gamepad_Back.GetVirtualKey(), EUINavigationAction::Back)
```

<a id="sym-1554231"></a>

## FNavigationConfig::~FNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 41 · function

```
FNavigationConfig::~FNavigationConfig()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1554232"></a>

## FNavigationConfig::OnRegister

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 45 · function

```
void FNavigationConfig::OnRegister()
```

Передаёт управление UserNavigationState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UserNavigationState.Reset()
```

<a id="sym-1554233"></a>

## FNavigationConfig::OnUnregister

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 50 · function

```
void FNavigationConfig::OnUnregister()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1554234"></a>

## FNavigationConfig::OnUserRemoved

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 54 · function

```
void FNavigationConfig::OnUserRemoved(int32 UserIndex)
```

Передаёт управление UserNavigationState.Remove с аргументами UserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает UserNavigationState.Remove(UserIndex)
```

<a id="sym-1554235"></a>

## FNavigationConfig::GetNavigationDirectionFromKey

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 59 · function

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent) const
```

AST · строки 59–81

```
61 Если (const EUINavigation* Rule = KeyEventRules.Find(InKeyEvent.GetKey()))
63   Если (bKeyNavigation)
65     Возвращает *Rule
68 Иначе
68   Если (bTabNavigation && InKeyEvent.GetKey() == EKeys::Tab )
72     Объявляет — const bool bAllowEatingKeyEvents = !InKeyEvent.IsControlDown() && !InKeyEvent.IsAltDown() && !InKeyEvent.IsCommandDown();
74     Если ( bAllowEatingKeyEvents )
76       Возвращает ( InKeyEvent.IsShiftDown() ) ? EUINavigation::Previous : EUINavigation::Next
80 Возвращает EUINavigation::Invalid
```

<a id="sym-1554236"></a>

## FNavigationConfig::GetNavigationDirectionFromAnalog

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 83 · function

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

AST · строки 83–105

```
85 Если (bAnalogNavigation)
87   Объявляет — const EUINavigation DesiredNavigation = GetNavigationDirectionFromAnalogInternal(InAnalogEvent);
88   Если (DesiredNavigation != EUINavigation::Invalid)
90     Объявляет — FUserNavigationState& UserState = UserNavigationState.FindOrAdd(InAnalogEvent.GetUserIndex());
91     Объявляет — FAnalogNavigationState& AnalogState = UserState.AnalogNavigationState.FindOrAdd(FAnalogNavigationKey(InAnalogEvent.GetKey(), DesiredNavigation));
93     Объявляет — const float RepeatRate = GetRepeatRateForPressure(FMath::Abs(InAnalogEvent.GetAnalogValue()), FMath::Max(AnalogState.Repeats - 1, 0));
94     Объявляет — const double CurrentTime = FApp::GetCurrentTime();
95     Если (CurrentTime - AnalogState.LastNavigationTime > RepeatRate)
97       Записывает в AnalogState.LastNavigationTime значение CurrentTime
98       Операция — AnalogState.Repeats++
99       Возвращает DesiredNavigation
104 Возвращает EUINavigation::Invalid
```

<a id="sym-1554237"></a>

## FNavigationConfig::GetNavigationDirectionFromAnalogInternal

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 107 · function

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromAnalogInternal(const FAnalogInputEvent & InAnalogEvent)
```

AST · строки 107–151

```
109 Если (bAnalogNavigation)
111   Объявляет — FUserNavigationState& UserState = UserNavigationState.FindOrAdd(InAnalogEvent.GetUserIndex());
113   Объявляет — const FKey& AnalogKey = InAnalogEvent.GetKey();
114   Объявляет — const float AnalogValue = InAnalogEvent.GetAnalogValue();
116   Если (IsAnalogHorizontalKey(AnalogKey))
118     Если (AnalogValue < -AnalogNavigationHorizontalThreshold)
120       Возвращает EUINavigation::Left
122     Иначе
122       Если (AnalogValue > AnalogNavigationHorizontalThreshold)
124         Возвращает EUINavigation::Right
126       Иначе
128         Вызывает UserState.AnalogNavigationState.Add(FAnalogNavigationKey(AnalogKey,EUINavigation::Left), FAnalogNavigationState())
129         Вызывает UserState.AnalogNavigationState.Add(FAnalogNavigationKey(AnalogKey, EUINavigation::Right), FAnalogNavigationState())
132   Иначе
132     Если (IsAnalogVerticalKey(AnalogKey))
134       Если (AnalogValue > AnalogNavigationVerticalThreshold)
136         Возвращает EUINavigation::Up
138       Иначе
138         Если (AnalogValue < -AnalogNavigationVerticalThreshold)
140           Возвращает EUINavigation::Down
142         Иначе
144           Вызывает UserState.AnalogNavigationState.Add(FAnalogNavigationKey(AnalogKey, EUINavigation::Up), FAnalogNavigationState())
145           Вызывает UserState.AnalogNavigationState.Add(FAnalogNavigationKey(AnalogKey, EUINavigation::Down), FAnalogNavigationState())
150 Возвращает EUINavigation::Invalid
```

<a id="sym-1554238"></a>

## FNavigationConfig::GetRepeatRateForPressure

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 153 · function

```
float FNavigationConfig::GetRepeatRateForPressure(float InPressure,int32 InRepeats) const
```

AST · строки 153–162

```
155 Объявляет — const float RepeatRate = (InRepeats == 0) ? 0.5f : 0.25f;
156 Если (InPressure > 0.90f)
158   Возвращает RepeatRate * 0.5f
161 Возвращает RepeatRate
```

<a id="sym-1554239"></a>

## FNavigationConfig::GetNavigationActionFromKey

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 164 · function

```
EUINavigationAction FNavigationConfig::GetNavigationActionFromKey(const FKeyEvent & InKeyEvent) const
```

AST с фрагментами · строки 164–176

```
166 Объявляет — const bool bModifierHeld = InKeyEvent.IsControlDown() || InKeyEvent.IsAltDown() || InKeyEvent.IsCommandDown() || InKeyEvent.IsShiftDown();
167 Если (bIgnoreModifiersForNavigationActions || !bModifierHeld)
169   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Call raw key version for back compatibility, subclasses should override this function return GetNavigationActionForKey(InKeyEvent.GetKey());
172   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
175 Возвращает EUINavigationAction::Invalid
```

<a id="sym-1554240"></a>

## FNavigationConfig::GetNavigationActionForKey

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 178 · function

```
EUINavigationAction FNavigationConfig::GetNavigationActionForKey(const FKey & InKey) const
```

AST · строки 178–185

```
180 Если (const EUINavigationAction* Action = KeyActionRules.Find(InKey))
182   Возвращает *Action
184 Возвращает EUINavigationAction::Invalid
```

<a id="sym-1554241"></a>

## FNavigationConfig::ToString

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 187 · function

```
FString FNavigationConfig::ToString() const
```

AST · строки 187–206

```
189 Объявляет — TStringBuilder<1024> Builder;
191 Вызывает Builder.Appendf(TEXT("bTabNavigation: %u\n"), bTabNavigation)
192 Вызывает Builder.Appendf(TEXT("bKeyNavigation: %u\n"), bKeyNavigation)
193 Вызывает Builder.Appendf(TEXT("bAnalogNavigation: %u\n"), bAnalogNavigation)
194 Вызывает Builder.Appendf(TEXT("AnalogNavigationHorizontalThreshold: %f\n"), AnalogNavigationHorizontalThreshold)
195 Вызывает Builder.Appendf(TEXT("AnalogNavigationVerticalThreshold: %f\n"), AnalogNavigationVerticalThreshold)
196 Вызывает Builder.Appendf(TEXT("AnalogHorizontalKey: %s\n"), *AnalogHorizontalKey.ToString())
197 Вызывает Builder.Appendf(TEXT("AnalogVerticalKey: %s\n"), *AnalogVerticalKey.ToString())
199 Вызывает Builder.Appendf(TEXT("KeyEventRules: \n"))
200 Перебор — for (TPair<FKey, EUINavigation> KeyEventRule : KeyEventRules)
202   Вызывает Builder.Appendf(TEXT("Pair: %s -> %s\n"), *KeyEventRule.Key.ToString(), *UEnum::GetValueAsString(KeyEventRule.Value))
205 Возвращает Builder.ToString()
```

<a id="sym-1554242"></a>

## FNavigationConfig::IsAnalogEventBeyondNavigationThreshold

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 208 · function

```
bool FNavigationConfig::IsAnalogEventBeyondNavigationThreshold(const FAnalogInputEvent & InAnalogEvent) const
```

AST · строки 208–220

```
210 Если (bAnalogNavigation)
212   Объявляет — const FKey& AnalogKey = InAnalogEvent.GetKey();
213   Объявляет — const float AbsAnalogValue = FMath::Abs(InAnalogEvent.GetAnalogValue());
215   Возвращает (IsAnalogHorizontalKey(AnalogKey) && AbsAnalogValue > AnalogNavigationHorizontalThreshold) || (IsAnalogVerticalKey(AnalogKey) && AbsAnalogValue > AnalogNavigationVerticalThreshold)
219 Возвращает false
```

<a id="sym-1554243"></a>

## FTwinStickNavigationConfig::FTwinStickNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 222 · function

```
FTwinStickNavigationConfig::FTwinStickNavigationConfig()
```

AST · строки 222–233

```
224 Записывает в bTabNavigation значение false
226 Записывает в KeyEventRules значение { {EKeys::Gamepad_DPad_Left, EUINavigation::Left}, {EKeys::Gamepad_DPad_Right, EUINavigation::Right}, {EKeys::Gamepad_DPad_Up, EUINavigation::Up}, {EKeys::Gamepad_DPad_Down, EUINavigation::Down} }
```

<a id="sym-1554244"></a>

## FTwinStickNavigationConfig::IsAnalogHorizontalKey

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 235 · function

```
bool FTwinStickNavigationConfig::IsAnalogHorizontalKey(const FKey & InKey) const
```

AST · строки 235–238

```
237 Возвращает InKey == EKeys::Gamepad_LeftX || InKey == EKeys::Gamepad_RightX
```

<a id="sym-1554245"></a>

## FTwinStickNavigationConfig::IsAnalogVerticalKey

Source/Runtime/Slate/Private/Framework/Application/NavigationConfig.cpp, строка 240 · function

```
bool FTwinStickNavigationConfig::IsAnalogVerticalKey(const FKey & InKey) const
```

AST · строки 240–243

```
242 Возвращает InKey == EKeys::Gamepad_LeftY || InKey == EKeys::Gamepad_RightY
```

<a id="sym-1554246"></a>

## SWindowTitleBar::Construct

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 5 · function

```
void SWindowTitleBar::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InWindow,const TSharedPtr<SWidget> & InCenterContent,EHorizontalAlignment InCenterContentAlignment)
```

AST · строки 5–44

```
7 Вызывает SetCanTick(false)
9 Записывает в OwnerWindowPtr значение InWindow
10 Записывает в Style значение InArgs._Style
11 Записывает в ShowAppIcon значение InArgs._ShowAppIcon
12 Записывает в Title значение InArgs._Title
13 Записывает в CloseButtonToolTipText значение InArgs._CloseButtonToolTipText
15 Записывает в WindowMenuSlot значение nullptr
17 Если (!Title.IsSet() && !Title.IsBound())
19   Записывает в Title значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SWindowTitleBar::HandleWindowTitleText))
22 Операция — ChildSlot [ SNew(SBorder) .Padding(0.0f) .Visibility(EVisibility::SelfHitTestInvisible) .BorderImage(this, &SWindowTitleBar::GetWindowTitlebackgroundImage) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() [ SNew(SImage) .Visibility(this, &SWindowTitleBar::GetWindowFlashVisibility) .Image(&Style->FlashTitleBrush ) .ColorAndOpacity(this, &SWindowTitleBar::GetWindowTitleAreaColor) ] + SOverlay::Slot() [ MakeTitleBarContent(InCenterContent, InCenterContentAlignment) ] ] ]
```

<a id="sym-1554247"></a>

## SWindowTitleBar::Flash

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 46 · function

```
void SWindowTitleBar::Flash()
```

AST · строки 46–50

```
48 Записывает в TitleFlashSequence значение FCurveSequence(0, SWindowTitleBarDefs::WindowFlashDuration, ECurveEaseFunction::Linear)
49 Вызывает TitleFlashSequence.Play(this->AsShared())
```

<a id="sym-1554248"></a>

## SWindowTitleBar::UpdateWindowMenu

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 52 · function

```
void SWindowTitleBar::UpdateWindowMenu(TSharedPtr<SWidget> MenuContent)
```

AST · строки 52–73

```
54 Если (!WindowMenuSlot)
56   Завершает вызов без значения
59 Если (MenuContent.IsValid() && bAllowMenuBar)
61   Операция — (*WindowMenuSlot) [ MenuContent.ToSharedRef() ]
66 Иначе
68   Операция — (*WindowMenuSlot) [ SNullWidget::NullWidget ]
```

<a id="sym-1554249"></a>

## SWindowTitleBar::UpdateBackgroundContent

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 75 · function

```
void SWindowTitleBar::UpdateBackgroundContent(TSharedPtr<SWidget> BackgroundContent)
```

AST · строки 75–97

```
77 Если (BackgroundContent.IsValid())
79   Если (RightSideContentSlot != nullptr)
81     Операция — (*RightSideContentSlot) [ BackgroundContent.ToSharedRef() ]
87 Иначе
89   Если (RightSideContentSlot != nullptr)
91     Операция — (*RightSideContentSlot) [ SNullWidget::NullWidget ]
```

<a id="sym-1554250"></a>

## SWindowTitleBar::SetAllowMenuBar

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 99 · function

```
void SWindowTitleBar::SetAllowMenuBar(bool bInAllowMenuBar)
```

AST · строки 99–119

```
101 Если (!FSlateApplicationBase::IsInitialized())
103   Завершает вызов без значения
105 Записывает в bAllowMenuBar значение bInAllowMenuBar
107 Если (AppIconWidget)
109   Если (bInAllowMenuBar)
111     Вызывает AppIconWidget->SetIcon(FSlateApplicationBase::Get().GetAppIcon(), FAppStyle::Get().GetMargin("AppIconPadding", nullptr, FMargin(0)))
113   Иначе
115     Вызывает AppIconWidget->SetIcon(FSlateApplicationBase::Get().GetAppIconSmall(), FAppStyle::Get().GetMargin("AppIconPadding.Small", nullptr, FMargin(0)))
```

<a id="sym-1554251"></a>

## SWindowTitleBar::MakeTitleBarContentWidgets

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 121 · function

```
void SWindowTitleBar::MakeTitleBarContentWidgets(TSharedPtr<SWidget> & OutLeftContent,TSharedPtr<SWidget> & OutRightContent)
```

AST с фрагментами · строки 121–272

```
123 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
125 Если (!OwnerWindow.IsValid())
127   Завершает вызов без значения
130 Объявляет — const bool bHasWindowButtons = OwnerWindow->HasCloseBox() || OwnerWindow->HasMinimizeBox() || OwnerWindow->HasMaximizeBox();
133 Ветка препроцессора — #if !PLATFORM_MAC
134   Если (bHasWindowButtons)
136     Записывает в MinimizeButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(OwnerWindow->HasMinimizeBox()) .ContentPadding(0.f) .OnClicked(this, &SWindowTitleBar::MinimizeButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FAppStyle::Get(), "Window.MinMaxRestoreButtonHover") .AddMetaData(FDriverMetaData::Id("launcher-minimizeWindowButton")) [ SNew(SImage) .Image(this, &SWindowTitleBar::GetMinimizeImage) .ColorAndOpacity(this, &SWindowTitleBar::GetWindowTitleContentColor) .AccessibleText(NSLOCTEXT("WindowTitleBar", "Minimize", "Minimize")) .ToolTipText(NSLOCTEXT("WindowTitleBar", "Minimize", "Minimize")) ]
152     Записывает в MaximizeRestoreButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(OwnerWindow->HasMaximizeBox()) .ContentPadding(0.0f) .OnClicked(this, &SWindowTitleBar::MaximizeRestoreButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FAppStyle::Get(), "Window.MinMaxRestoreButtonHover") .AddMetaData(FDriverMetaData::Id("launcher-maximizeRestoreWindowButton")) [ SNew(SImage) .Image(this, &SWindowTitleBar::GetMaximizeRestoreImage) .ColorAndOpacity(this, &SWindowTitleBar::GetWindowTitleContentColor) .AccessibleText(this, &SWindowTitleBar::GetMaximizeButtonToolTip) .ToolTipText(this, &SWindowTitleBar::GetMaximizeButtonToolTip) ]
168     Записывает в CloseButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(OwnerWindow->HasCloseBox()) .ContentPadding(0.0f) .OnClicked(this, &SWindowTitleBar::CloseButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FAppStyle::Get(), "Window.CloseButtonHover") .AddMetaData(FDriverMetaData::Id("launcher-closeWindowButton")) [ SNew(SImage) .Image(this, &SWindowTitleBar::GetCloseImage) .ColorAndOpacity(this, &SWindowTitleBar::GetWindowTitleContentColor) .AccessibleText(CloseButtonToolTipText) .ToolTipText(CloseButtonToolTipText) ]
186 Если (ShowAppIcon && bHasWindowButtons)
188   Записывает в OutLeftContent значение SNew(SHorizontalBox)
190   Ветка препроцессора — #if PLATFORM_MAC
192     Операция — + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ // This leaves spaces for the macOS "traffic light" close/minimize/maximize buttons. Without this space, the traffic lights would render on top of the main menu on the Mac. SNew(SSpacer) .Size(FVector2D(64, 10)) ] #else + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(FMargin(0, 0, 0, 4.0f)) [ SAssignNew(AppIconWidget, SAppIconWidget) .IconColorAndOpacity(this, &SWindowTitleBar::GetWindowTitleContentColor) ] #endif //PLATFORM_MAC + SHorizontalBox::Slot() .VAlign(VAlign_Top) .FillWidth(1)
215     Ветка препроцессора — #if PLATFORM_MAC
217       Фрагмент с неоднозначным синтаксисом — .Padding(FMargin(0, 3.0f, 0, 0))
219     Фрагмент с неоднозначным синтаксисом — .
219     Вызывает Expose(WindowMenuSlot)
222     Вызывает SetAllowMenuBar(false)
224 Иначе
226   Записывает в WindowMenuSlot значение nullptr
228   Записывает в OutLeftContent значение SNew(SSpacer)
231 Если (bHasWindowButtons)
233   Записывает в OutRightContent значение SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SHorizontalBox) // We don't need to add these as macOS draws them for us. #if !PLATFORM_MAC // Minimize + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ MinimizeButton.ToSharedRef() ] // Maximize/Restore + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ MaximizeRestoreButton.ToSharedRef() ] // Close button + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ CloseButton.ToSharedRef() ] #endif //!PLATFORM_MAC ]
266 Иначе
268   Записывает в RightSideContentSlot значение nullptr
270   Записывает в OutRightContent значение SNew(SSpacer)
```

<a id="sym-1554252"></a>

## SWindowTitleBar::MakeTitleBarContent

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 274 · function

```
TSharedRef<SWidget> SWindowTitleBar::MakeTitleBarContent(TSharedPtr<SWidget> CenterContent,EHorizontalAlignment CenterContentAlignment)
```

AST · строки 274–424

```
276 Объявляет — TSharedPtr<SWidget> LeftContent;
277 Объявляет — TSharedPtr<SWidget> RightContent;
279 Вызывает MakeTitleBarContentWidgets(LeftContent, RightContent)
283 Объявляет — TSharedPtr<SWidget> ExtensionContent = SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(RightSideContentSlot) ];
292 Если (!CenterContent.IsValid())
294   Записывает в CenterContent значение SNew(SBox) .HAlign(HAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(5.0f, 2.0f, 5.0f, 2.0f)) [ // NOTE: We bind the window's title text to our window's GetTitle method, so that if the // title is changed later, the text will always be visually up to date SNew(STextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .TextStyle(&Style->TitleTextStyle) .Text(Title) ]
309 Если (LeftContent == SNullWidget::NullWidget && RightContent == SNullWidget::NullWidget && CenterContentAlignment == EHorizontalAlignment::HAlign_Left)
311   Записывает в CenterContentAlignment значение EHorizontalAlignment::HAlign_Center
315 Вызывает LeftContent->SlatePrepass()
316 Вызывает ExtensionContent->SlatePrepass()
317 Вызывает RightContent->SlatePrepass()
319 Объявляет — FVector2D LeftSize = LeftContent->GetDesiredSize();
320 Объявляет — FVector2D ExtensionSize = ExtensionContent->GetDesiredSize();
321 Объявляет — FVector2D ButtonsSize = RightContent->GetDesiredSize();
322 Объявляет — FVector2D RightSize = FVector2D(ExtensionSize.X + ButtonsSize.X, FMath::Max(ExtensionSize.Y, ButtonsSize.Y));
324 Если (CenterContentAlignment == HAlign_Center)
326   Записывает в LeftSize значение FVector2D::Max(LeftSize, RightSize)
327   Записывает в RightSize значение LeftSize
330 Объявляет — float SpacerHeight = (float)FMath::Max(LeftSize.Y, RightSize.Y);
333 Возвращает SAssignNew(TitleArea, SBox) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SSpacer) .Size(FVector2D(LeftSize.X, SpacerHeight)) ] + SHorizontalBox::Slot() .HAlign(CenterContentAlignment) .VAlign(VAlign_Center) .FillWidth(1.0f) [ CenterContent.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SSpacer) .Size(FVector2D(RightSize.X, SpacerHeight)) ] ] // Foreground: nested layout with explicit clip priority. // 1. RightContent (outer AutoWidth): never clips. // 2. ExtensionContent (inner FillWidth + ClipToBounds): clips first. // 3. LeftContent (inner AutoWidth, clipped by outer SBox): clips last. + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) // Outer fill slot: absorbs all available space left of the buttons. // ClipToBounds ensures LeftContent cannot bleed into the button area. + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) // LeftContent: AutoWidth inside the clipped container. // Only clips once the ExtensionContent area is fully gone. + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ LeftContent.ToSharedRef() ] // ExtensionContent: FillWidth so it clips before LeftContent is affected. + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) [ ExtensionContent.ToSharedRef() ] ] ] ] // RightContent: AutoWidth so it never clips. + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ RightContent.ToSharedRef() ] ] ]
```

<a id="sym-1554253"></a>

## SWindowTitleBar::CloseButton_OnClicked

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 426 · function

```
FReply SWindowTitleBar::CloseButton_OnClicked()
```

AST · строки 426–436

```
428 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
430 Если (OwnerWindow.IsValid())
432   Вызывает OwnerWindow->RequestDestroyWindow()
435 Возвращает FReply::Handled()
```

<a id="sym-1554254"></a>

## SWindowTitleBar::GetCloseImage

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 438 · function

```
const FSlateBrush * SWindowTitleBar::GetCloseImage() const
```

AST · строки 438–460

```
440 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
442 Если (!OwnerWindow.IsValid())
444   Возвращает nullptr
447 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
449 Если (CloseButton->IsPressed())
451   Возвращает &Style->CloseButtonStyle.Pressed
454 Если (CloseButton->IsHovered())
456   Возвращает &Style->CloseButtonStyle.Hovered
459 Возвращает &Style->CloseButtonStyle.Normal
```

<a id="sym-1554255"></a>

## SWindowTitleBar::MaximizeRestoreButton_OnClicked

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 462 · function

```
FReply SWindowTitleBar::MaximizeRestoreButton_OnClicked()
```

AST · строки 462–488

```
464 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
466 Если (OwnerWindow.IsValid())
468   Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
470   Если (NativeWindow.IsValid())
472     Если (NativeWindow->GetWindowMode() == EWindowMode::WindowedFullscreen)
474       Вызывает OwnerWindow->SetWindowMode(EWindowMode::Windowed)
476     Иначе
476       Если (NativeWindow->IsMaximized())
478         Вызывает NativeWindow->Restore()
480       Иначе
482         Вызывает NativeWindow->Maximize()
487 Возвращает FReply::Handled()
```

<a id="sym-1554256"></a>

## SWindowTitleBar::GetMaximizeRestoreImage

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 490 · function

```
const FSlateBrush * SWindowTitleBar::GetMaximizeRestoreImage() const
```

AST · строки 490–544

```
492 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
494 Если (!OwnerWindow.IsValid())
496   Возвращает nullptr
499 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
501 Если (!OwnerWindow->HasMaximizeBox())
503   Возвращает &Style->MaximizeButtonStyle.Disabled
506 Если (NativeWindow.IsValid())
508   Если (NativeWindow->GetWindowMode() == EWindowMode::WindowedFullscreen)
510     Если (MaximizeRestoreButton->IsPressed())
512       Возвращает &Style->ExitFullscreenButtonStyle.Pressed
514     Если (MaximizeRestoreButton->IsHovered())
516       Возвращает &Style->ExitFullscreenButtonStyle.Hovered
518     Возвращает &Style->ExitFullscreenButtonStyle.Normal
521   Если (NativeWindow->IsMaximized())
523     Если (MaximizeRestoreButton->IsPressed())
525       Возвращает &Style->RestoreButtonStyle.Pressed
527     Если (MaximizeRestoreButton->IsHovered())
529       Возвращает &Style->RestoreButtonStyle.Hovered
531     Возвращает &Style->RestoreButtonStyle.Normal
535 Если (MaximizeRestoreButton->IsPressed())
537   Возвращает &Style->MaximizeButtonStyle.Pressed
539 Если (MaximizeRestoreButton->IsHovered())
541   Возвращает &Style->MaximizeButtonStyle.Hovered
543 Возвращает &Style->MaximizeButtonStyle.Normal
```

<a id="sym-1554257"></a>

## SWindowTitleBar::MinimizeButton_OnClicked

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 546 · function

```
FReply SWindowTitleBar::MinimizeButton_OnClicked()
```

AST · строки 546–561

```
548 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
550 Если (OwnerWindow.IsValid())
552   Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
554   Если (NativeWindow.IsValid())
556     Вызывает NativeWindow->Minimize()
560 Возвращает FReply::Handled()
```

<a id="sym-1554258"></a>

## SWindowTitleBar::GetMinimizeImage

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 563 · function

```
const FSlateBrush * SWindowTitleBar::GetMinimizeImage() const
```

AST · строки 563–590

```
565 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
567 Если (!OwnerWindow.IsValid())
569   Возвращает nullptr
572 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
574 Если (!OwnerWindow->HasMinimizeBox())
576   Возвращает &Style->MinimizeButtonStyle.Disabled
578 Иначе
578   Если (MinimizeButton->IsPressed())
580     Возвращает &Style->MinimizeButtonStyle.Pressed
582   Иначе
582     Если (MinimizeButton->IsHovered())
584       Возвращает &Style->MinimizeButtonStyle.Hovered
586     Иначе
588       Возвращает &Style->MinimizeButtonStyle.Normal
```

<a id="sym-1554259"></a>

## SWindowTitleBar::GetWindowTitlebackgroundImage

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 592 · function

```
const FSlateBrush * SWindowTitleBar::GetWindowTitlebackgroundImage() const
```

AST · строки 592–605

```
594 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
596 Если (!OwnerWindow.IsValid())
598   Возвращает nullptr
601 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
602 Объявляет — const bool bIsActive = NativeWindow.IsValid() && NativeWindow->IsForegroundWindow();
604 Возвращает bIsActive ? &Style->ActiveTitleBrush : &Style->InactiveTitleBrush
```

<a id="sym-1554260"></a>

## SWindowTitleBar::GetWindowFlashVisibility

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 607 · function

```
EVisibility SWindowTitleBar::GetWindowFlashVisibility() const
```

AST · строки 607–610

```
609 Возвращает TitleFlashSequence.IsPlaying() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

<a id="sym-1554261"></a>

## SWindowTitleBar::GetWindowTitleAreaColor

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 612 · function

```
FSlateColor SWindowTitleBar::GetWindowTitleAreaColor() const
```

AST · строки 612–622

```
615 Объявляет — float Flash = GetFlashValue();
616 Объявляет — float Alpha = Flash * 0.4f;
618 Объявляет — FLinearColor Color = FLinearColor::White;
619 Записывает в Color.A значение Alpha
621 Возвращает Color
```

<a id="sym-1554262"></a>

## SWindowTitleBar::HandleWindowTitleText

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 624 · function

```
FText SWindowTitleBar::HandleWindowTitleText() const
```

AST · строки 624–634

```
626 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
628 Если (!OwnerWindow.IsValid())
630   Возвращает FText::GetEmpty()
633 Возвращает OwnerWindow->GetTitle()
```

<a id="sym-1554263"></a>

## SWindowTitleBar::GetMaximizeButtonToolTip

Source/Runtime/Slate/Private/Framework/Application/SWindowTitleBar.cpp, строка 636 · function

```
FText SWindowTitleBar::GetMaximizeButtonToolTip() const
```

AST · строки 636–657

```
638 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
640 Если (OwnerWindow.IsValid())
642   Объявляет — TSharedPtr<FGenericWindow> NativeWindow = OwnerWindow->GetNativeWindow();
643   Если (NativeWindow.IsValid())
645     Если (NativeWindow->IsMaximized())
647       Возвращает NSLOCTEXT("WindowTitleBar", "MaximizeRestoreDown", "Restore Down")
649     Если (NativeWindow->GetWindowMode() == EWindowMode::WindowedFullscreen)
651       Возвращает NSLOCTEXT("WindowTitleBar", "MaximizeExitWindowedFullscreen", "Exit Full Screen")
656 Возвращает NSLOCTEXT("WindowTitleBar", "Maximize", "Maximize")
```

<a id="sym-1554264"></a>

## UE::Slate::Private::VerifyParentChildrenRelationship

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 95 · prototype

```
void UE::Slate::Private::VerifyParentChildrenRelationship(const TSharedRef<SWindow> & WindowToDraw)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554728)

<a id="sym-1554265"></a>

## UE::Slate::Private::VerifyWidgetLayerId

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 96 · prototype

```
void UE::Slate::Private::VerifyWidgetLayerId(const TSharedRef<SWindow> & WindowToDraw)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554729)

<a id="sym-1554266"></a>

## FFauxSlateCursor::FFauxSlateCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 152 · function

```
FFauxSlateCursor::FFauxSlateCursor()
```

AST · строки 152–158

```
157 Записывает в CurrentPosition значение FVector2D(std::numeric_limits<int32>::min(), std::numeric_limits<int32>::min())
```

<a id="sym-1554267"></a>

## FFauxSlateCursor::~FFauxSlateCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 159 · function

```
FFauxSlateCursor::~FFauxSlateCursor()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1554268"></a>

## FFauxSlateCursor::SetTypeShape

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 160 · function

```
void FFauxSlateCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1554269"></a>

## FFauxSlateCursor::GetPosition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 162 · function

```
FVector2D FFauxSlateCursor::GetPosition() const
```

AST · строки 162–162

```
162 Возвращает CurrentPosition
```

<a id="sym-1554270"></a>

## FFauxSlateCursor::GetType

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 163 · function

```
EMouseCursor::Type FFauxSlateCursor::GetType() const
```

AST · строки 163–163

```
163 Возвращает CurrentType
```

<a id="sym-1554271"></a>

## FFauxSlateCursor::SetType

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 165 · function

```
void FFauxSlateCursor::SetType(const EMouseCursor::Type InNewCursor)
```

Выполняет присваивание CurrentType из InNewCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в CurrentType значение InNewCursor
```

<a id="sym-1554272"></a>

## FFauxSlateCursor::Show

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 166 · function

```
void FFauxSlateCursor::Show(bool bShow)
```

Выполняет присваивание bIsVisible из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в bIsVisible значение bShow
```

<a id="sym-1554273"></a>

## FFauxSlateCursor::SetPosition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 168 · function

```
void FFauxSlateCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 168–174

```
170 Объявляет — FVector2D NewPosition(X, Y);
171 Вызывает UpdateCursorClipping(NewPosition)
173 Записывает в CurrentPosition значение NewPosition
```

<a id="sym-1554274"></a>

## FFauxSlateCursor::GetSize

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 176 · function

```
void FFauxSlateCursor::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 176–179

```
178 Записывает в Width значение Height = 32
```

<a id="sym-1554275"></a>

## FFauxSlateCursor::Lock

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 181 · function

```
void FFauxSlateCursor::Lock(const RECT * const Bounds)
```

AST · строки 181–201

```
183 Если (Bounds)
185   Записывает в CursorClipRect.Min.X значение Bounds->left
186   Записывает в CursorClipRect.Min.Y значение Bounds->top
187   Записывает в CursorClipRect.Max.X значение Bounds->right - 1
188   Записывает в CursorClipRect.Max.Y значение Bounds->bottom - 1
190 Иначе
193   Записывает в CursorClipRect значение FIntRect()
196 Объявляет — FVector2D Position = GetPosition();
197 Если (UpdateCursorClipping(Position))
199   Вызывает SetPosition(Position.X, Position.Y)
```

<a id="sym-1554276"></a>

## FFauxSlateCursor::UpdateCursorClipping

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 204 · function

```
bool FFauxSlateCursor::UpdateCursorClipping(FVector2D & CursorPosition)
```

AST · строки 204–234

```
206 Объявляет — bool bAdjusted = false;
208 Если (CursorClipRect.Area() > 0)
210   Если (CursorPosition.X < CursorClipRect.Min.X)
212     Записывает в CursorPosition.X значение CursorClipRect.Min.X
213     Записывает в bAdjusted значение true
215   Иначе
215     Если (CursorPosition.X > CursorClipRect.Max.X)
217       Записывает в CursorPosition.X значение CursorClipRect.Max.X
218       Записывает в bAdjusted значение true
221   Если (CursorPosition.Y < CursorClipRect.Min.Y)
223     Записывает в CursorPosition.Y значение CursorClipRect.Min.Y
224     Записывает в bAdjusted значение true
226   Иначе
226     Если (CursorPosition.Y > CursorClipRect.Max.Y)
228       Записывает в CursorPosition.Y значение CursorClipRect.Max.Y
229       Записывает в bAdjusted значение true
233 Возвращает bAdjusted
```

<a id="sym-1554277"></a>

## FEventRouter::FDirectPolicy::FDirectPolicy

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 255 · function

```
FEventRouter::FDirectPolicy::FDirectPolicy(const FWidgetAndPointer & InTarget,const FWidgetPath & InRoutingPath)
```

AST · строки 255–261

```
256 Инициализирует — : bEventSent(false) , RoutingPath(InRoutingPath) , WidgetsUnderCursor(&RoutingPath) , Target(InTarget)
260 Пустое тело функции.
```

<a id="sym-1554278"></a>

## FEventRouter::FDirectPolicy::FDirectPolicy

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 263 · function

```
FEventRouter::FDirectPolicy::FDirectPolicy(const FWidgetAndPointer & InTarget,const FWidgetPath & InRoutingPath,const FWidgetPath * InWidgetsUnderCursor)
```

AST · строки 263–269

```
264 Инициализирует — : bEventSent(false) , RoutingPath(InRoutingPath) , WidgetsUnderCursor(InWidgetsUnderCursor) , Target(InTarget)
268 Пустое тело функции.
```

<a id="sym-1554279"></a>

## FEventRouter::FDirectPolicy::ShouldKeepGoing

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 273 · function

```
bool FEventRouter::FDirectPolicy::ShouldKeepGoing() const
```

Возвращает результат применения оператора ! к bEventSent.

AST · строки 273–276

```
275 Возвращает !bEventSent
```

<a id="sym-1554280"></a>

## FEventRouter::FDirectPolicy::Next

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 278 · function

```
void FEventRouter::FDirectPolicy::Next()
```

Выполняет присваивание bEventSent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в bEventSent значение true
```

<a id="sym-1554281"></a>

## FEventRouter::FDirectPolicy::GetWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 283 · function

```
FWidgetAndPointer FEventRouter::FDirectPolicy::GetWidget() const
```

AST · строки 283–286

```
285 Возвращает Target
```

<a id="sym-1554282"></a>

## FEventRouter::FDirectPolicy::GetRoutingPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 288 · function

```
const FWidgetPath & FEventRouter::FDirectPolicy::GetRoutingPath() const
```

Границы Ctags · строки 288–291

```
290 Возвращает RoutingPath
```

<a id="sym-1554283"></a>

## FEventRouter::FDirectPolicy::GetWidgetsUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 293 · function

```
const FWidgetPath * FEventRouter::FDirectPolicy::GetWidgetsUnderCursor() const
```

AST · строки 293–296

```
295 Возвращает WidgetsUnderCursor
```

<a id="sym-1554284"></a>

## FEventRouter::FToLeafmostPolicy::FToLeafmostPolicy

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 308 · function

```
FEventRouter::FToLeafmostPolicy::FToLeafmostPolicy(const FWidgetPath & InRoutingPath)
```

AST · строки 308–312

```
309 Инициализирует — : bEventSent(false) , RoutingPath(InRoutingPath)
311 Пустое тело функции.
```

<a id="sym-1554285"></a>

## FEventRouter::FToLeafmostPolicy::ShouldKeepGoing

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 316 · function

```
bool FEventRouter::FToLeafmostPolicy::ShouldKeepGoing() const
```

AST · строки 316–319

```
318 Возвращает !bEventSent && RoutingPath.Widgets.Num() > 0
```

<a id="sym-1554286"></a>

## FEventRouter::FToLeafmostPolicy::Next

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 321 · function

```
void FEventRouter::FToLeafmostPolicy::Next()
```

Выполняет присваивание bEventSent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в bEventSent значение true
```

<a id="sym-1554287"></a>

## FEventRouter::FToLeafmostPolicy::GetWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 326 · function

```
FWidgetAndPointer FEventRouter::FToLeafmostPolicy::GetWidget() const
```

AST · строки 326–330

```
328 Объявляет — const int32 WidgetIndex = RoutingPath.Widgets.Num()-1;
329 Возвращает FWidgetAndPointer(RoutingPath.Widgets[WidgetIndex], RoutingPath.GetVirtualPointerPosition(WidgetIndex))
```

<a id="sym-1554288"></a>

## FEventRouter::FToLeafmostPolicy::GetRoutingPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 332 · function

```
const FWidgetPath & FEventRouter::FToLeafmostPolicy::GetRoutingPath() const
```

Границы Ctags · строки 332–335

```
334 Возвращает RoutingPath
```

<a id="sym-1554289"></a>

## FEventRouter::FToLeafmostPolicy::GetWidgetsUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 337 · function

```
const FWidgetPath * FEventRouter::FToLeafmostPolicy::GetWidgetsUnderCursor() const
```

Применяет унарный оператор & к RoutingPath и возвращает результат.

AST · строки 337–340

```
339 Возвращает &RoutingPath
```

<a id="sym-1554290"></a>

## FEventRouter::FTunnelPolicy::FTunnelPolicy

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 350 · function

```
FEventRouter::FTunnelPolicy::FTunnelPolicy(const FWidgetPath & InRoutingPath)
```

AST · строки 350–354

```
351 Инициализирует — : WidgetIndex(0) , RoutingPath(InRoutingPath)
353 Пустое тело функции.
```

<a id="sym-1554291"></a>

## FEventRouter::FTunnelPolicy::ShouldKeepGoing

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 358 · function

```
bool FEventRouter::FTunnelPolicy::ShouldKeepGoing() const
```

AST · строки 358–361

```
360 Возвращает WidgetIndex < RoutingPath.Widgets.Num()
```

<a id="sym-1554292"></a>

## FEventRouter::FTunnelPolicy::Next

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 363 · function

```
void FEventRouter::FTunnelPolicy::Next()
```

AST · строки 363–366

```
365 Операция — ++WidgetIndex
```

<a id="sym-1554293"></a>

## FEventRouter::FTunnelPolicy::GetWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 368 · function

```
FWidgetAndPointer FEventRouter::FTunnelPolicy::GetWidget() const
```

AST · строки 368–371

```
370 Возвращает FWidgetAndPointer(RoutingPath.Widgets[WidgetIndex], RoutingPath.GetVirtualPointerPosition(WidgetIndex))
```

<a id="sym-1554294"></a>

## FEventRouter::FTunnelPolicy::GetRoutingPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 373 · function

```
const FWidgetPath & FEventRouter::FTunnelPolicy::GetRoutingPath() const
```

Границы Ctags · строки 373–376

```
375 Возвращает RoutingPath
```

<a id="sym-1554295"></a>

## FEventRouter::FTunnelPolicy::GetWidgetsUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 378 · function

```
const FWidgetPath * FEventRouter::FTunnelPolicy::GetWidgetsUnderCursor() const
```

Применяет унарный оператор & к RoutingPath и возвращает результат.

AST · строки 378–381

```
380 Возвращает &RoutingPath
```

<a id="sym-1554296"></a>

## FEventRouter::FBubblePolicy::FBubblePolicy

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 391 · function

```
FEventRouter::FBubblePolicy::FBubblePolicy(const FWidgetPath & InRoutingPath)
```

AST · строки 391–395

```
392 Инициализирует — : WidgetIndex( InRoutingPath.Widgets.Num()-1 ) , RoutingPath (InRoutingPath)
394 Пустое тело функции.
```

<a id="sym-1554297"></a>

## FEventRouter::FBubblePolicy::ShouldKeepGoing

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 399 · function

```
bool FEventRouter::FBubblePolicy::ShouldKeepGoing() const
```

Результат определяет оператор >= для левого операнда WidgetIndex и правого операнда 0.

AST · строки 399–402

```
401 Возвращает WidgetIndex >= 0
```

<a id="sym-1554298"></a>

## FEventRouter::FBubblePolicy::Next

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 404 · function

```
void FEventRouter::FBubblePolicy::Next()
```

AST · строки 404–407

```
406 Операция — --WidgetIndex
```

<a id="sym-1554299"></a>

## FEventRouter::FBubblePolicy::GetWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 409 · function

```
FWidgetAndPointer FEventRouter::FBubblePolicy::GetWidget() const
```

AST · строки 409–412

```
411 Возвращает FWidgetAndPointer(RoutingPath.Widgets[WidgetIndex], RoutingPath.GetVirtualPointerPosition(WidgetIndex))
```

<a id="sym-1554300"></a>

## FEventRouter::FBubblePolicy::GetRoutingPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 414 · function

```
const FWidgetPath & FEventRouter::FBubblePolicy::GetRoutingPath() const
```

Границы Ctags · строки 414–417

```
416 Возвращает RoutingPath
```

<a id="sym-1554301"></a>

## FEventRouter::FBubblePolicy::GetWidgetsUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 419 · function

```
const FWidgetPath * FEventRouter::FBubblePolicy::GetWidgetsUnderCursor() const
```

Применяет унарный оператор & к RoutingPath и возвращает результат.

AST · строки 419–422

```
421 Возвращает &RoutingPath
```

<a id="sym-1554302"></a>

## FEventRouter::RouteAlongFocusPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 437 · function

```
FReply FEventRouter::RouteAlongFocusPath(FSlateApplication * ThisApplication,RoutingPolicyType RoutingPolicy,EventType KeyEventCopy,const FuncType & Lambda,ESlateDebuggingInputEvent DebuggingInputEvent)
```

AST · строки 437–440

```
439 Возвращает Route<FReply>(ThisApplication, RoutingPolicy, KeyEventCopy, Lambda, DebuggingInputEvent)
```

<a id="sym-1554303"></a>

## FEventRouter::Route

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 446 · function

```
ReplyType FEventRouter::Route(FSlateApplication * ThisApplication,RoutingPolicyType RoutingPolicy,EventType EventCopy,const FuncType & Lambda,ESlateDebuggingInputEvent DebuggingInputEvent)
```

AST · строки 446–476

```
448 Объявляет — ReplyType Reply = ReplyType::Unhandled();
449 Объявляет — const FWidgetPath& RoutingPath = RoutingPolicy.GetRoutingPath();
450 Объявляет — const FWidgetPath* WidgetsUnderCursor = RoutingPolicy.GetWidgetsUnderCursor();
452 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
453   Объявляет — FSlateDebugging::FScopeRouteInputEvent Scope(DebuggingInputEvent, RoutingPolicyType::Name);
456 Вызывает EventCopy.SetEventPath( RoutingPath )
458 Цикл — for (; !Reply.IsEventHandled() && RoutingPolicy.ShouldKeepGoing(); RoutingPolicy.Next())
460   Объявляет — const FWidgetAndPointer& ArrangedWidget = RoutingPolicy.GetWidget();
462   Если (Translate<EventType>::TranslationNeeded())
464     Объявляет — const EventType TranslatedEvent = Translate<EventType>::PointerEvent(ArrangedWidget, EventCopy);
465     Записывает в Reply значение Lambda(ArrangedWidget, TranslatedEvent).SetHandler(ArrangedWidget.Widget)
466     Вызывает ProcessReply(ThisApplication, RoutingPath, Reply, WidgetsUnderCursor, &TranslatedEvent)
468   Иначе
470     Записывает в Reply значение Lambda(ArrangedWidget, EventCopy).SetHandler(ArrangedWidget.Widget)
471     Вызывает ProcessReply(ThisApplication, RoutingPath, Reply, WidgetsUnderCursor, &EventCopy)
475 Возвращает Reply
```

<a id="sym-1554304"></a>

## FEventRouter::ProcessReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 478 · function

```
void FEventRouter::ProcessReply(FSlateApplication * Application,const FWidgetPath & RoutingPath,const FNoReply & Reply,const FWidgetPath * WidgetsUnderCursor,const FInputEvent *)
```

AST · строки 478–480

```
479 Пустое тело функции.
```

<a id="sym-1554305"></a>

## FEventRouter::ProcessReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 482 · function

```
void FEventRouter::ProcessReply(FSlateApplication * Application,const FWidgetPath & RoutingPath,const FCursorReply & Reply,const FWidgetPath * WidgetsUnderCursor,const FInputEvent *)
```

AST · строки 482–484

```
483 Пустое тело функции.
```

<a id="sym-1554306"></a>

## FEventRouter::ProcessReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 486 · function

```
void FEventRouter::ProcessReply(FSlateApplication * Application,const FWidgetPath & RoutingPath,const FReply & Reply,const FWidgetPath * WidgetsUnderCursor,const FInputEvent * PointerEvent)
```

AST · строки 486–489

```
488 Вызывает Application->ProcessReply(RoutingPath, Reply, WidgetsUnderCursor, nullptr, PointerEvent->GetUserIndex())
```

<a id="sym-1554307"></a>

## FEventRouter::ProcessReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 491 · function

```
void FEventRouter::ProcessReply(FSlateApplication * Application,const FWidgetPath & RoutingPath,const FReply & Reply,const FWidgetPath * WidgetsUnderCursor,const FPointerEvent * PointerEvent)
```

AST · строки 491–494

```
493 Вызывает Application->ProcessReply(RoutingPath, Reply, WidgetsUnderCursor, PointerEvent, PointerEvent->GetUserIndex())
```

<a id="sym-1554308"></a>

## FEventRouter::Translate::TranslationNeeded

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 499 · function

```
bool FEventRouter::Translate::TranslationNeeded()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 499–499

```
499 Возвращает false
```

<a id="sym-1554309"></a>

## FEventRouter::Translate::PointerEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 500 · function

```
EventType FEventRouter::Translate::PointerEvent(const FWidgetAndPointer & InPosition,const EventType & InEvent)
```

AST · строки 500–504

```
503 Возвращает InEvent
```

<a id="sym-1554310"></a>

## FEventRouter::Translate::TranslationNeeded

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 517 · function

```
bool FEventRouter::Translate::TranslationNeeded()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 517–517

```
517 Возвращает true
```

<a id="sym-1554311"></a>

## FEventRouter::Translate::PointerEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 518 · function

```
FPointerEvent FEventRouter::Translate::PointerEvent(const FWidgetAndPointer & InPosition,const FPointerEvent & InEvent)
```

AST · строки 518–529

```
521 Если ( !InPosition.GetPointerPosition().IsSet() )
523   Возвращает InEvent
525 Иначе
527   Возвращает FPointerEvent::MakeTranslatedEvent<FPointerEvent>( InEvent, InPosition.GetPointerPosition().GetValue() )
```

<a id="sym-1554312"></a>

## FScopedNavigationTransition::FScopedNavigationTransition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 536 · function

```
FScopedNavigationTransition::FScopedNavigationTransition(EUINavigation NavigationType,TSharedPtr<FSlateUser> User)
```

AST · строки 536–541

```
537 Инициализирует — : NavigationType(NavigationType) , User(User)
540 Записывает в OldFocusedWidget значение GetFocusedWidget()
```

<a id="sym-1554313"></a>

## FScopedNavigationTransition::~FScopedNavigationTransition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 543 · function

```
FScopedNavigationTransition::~FScopedNavigationTransition()
```

AST · строки 543–555

```
545 Записывает в NewFocusedWidget значение GetFocusedWidget()
547 Вызывает ExecuteNavigationTransition(OldFocusedWidget, ENavigationTransitionDirection::Outgoing)
548 Вызывает ExecuteNavigationTransition(NewFocusedWidget, ENavigationTransitionDirection::Incoming)
551 Если (User.IsValid())
553   Вызывает FSlateApplication::Get().ClearPendingNavigationContext(User->GetUserIndex())
```

<a id="sym-1554314"></a>

## FScopedNavigationTransition::GetFocusedWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 557 · function

```
TWeakPtr<SWidget> FScopedNavigationTransition::GetFocusedWidget()
```

AST · строки 557–564

```
559 Если (User.IsValid() && User->GetWeakFocusPath().IsValid())
561   Возвращает User->GetWeakFocusPath().GetLastWidget().Pin()
563 Возвращает nullptr
```

<a id="sym-1554315"></a>

## FScopedNavigationTransition::ExecuteNavigationTransition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 566 · function

```
void FScopedNavigationTransition::ExecuteNavigationTransition(TWeakPtr<SWidget> Widget,const ENavigationTransitionDirection & Direction)
```

AST · строки 566–584

```
569 Если (OldFocusedWidget == NewFocusedWidget)
571   Завершает вызов без значения
574 Цикл с условием — while(Widget.IsValid())
576   Объявляет — TSharedPtr<SWidget> PinnedWidget = Widget.Pin();
577   Если (TSharedPtr<FNavigationTransitionMetadata> Metadata = PinnedWidget->GetMetaData<FNavigationTransitionMetadata>())
579     Объявляет — const FNavigationTransition Transition(NavigationType, OldFocusedWidget, NewFocusedWidget, Direction);
580     Вызывает Metadata->OnNavigationTransition.ExecuteIfBound(Transition)
582   Записывает в Widget значение PinnedWidget->GetParentWidget()
```

<a id="sym-1554316"></a>

## HandleGlobalInvalidateCVarTriggered

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 679 · function

```
void HandleGlobalInvalidateCVarTriggered(const TArray<FString> & Args)
```

AST · строки 679–682

```
681 Вызывает FSlateApplication::Get().InvalidateAllWidgets(true)
```

<a id="sym-1554317"></a>

## FPopupSupport::RegisterClickNotification

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 693 · function

```
FDelegateHandle FPopupSupport::RegisterClickNotification(const TSharedRef<SWidget> & NotifyWhenClickedOutsideMe,const FOnClickedOutside & InNotification)
```

AST · строки 693–718

```
698 Объявляет — struct { void operator()( TArray<FClickSubscriber>& Notifications ) { for ( int32 SubscriberIndex=0; SubscriberIndex < Notifications.Num(); ) { if ( !Notifications[SubscriberIndex].ShouldKeep() ) { Notifications.RemoveAtSwap(SubscriberIndex); } else { SubscriberIndex++; } } }} ClearOutStaleNotifications;
712 Вызывает ClearOutStaleNotifications( ClickZoneNotifications )
715 Вызывает ClickZoneNotifications.Add( FClickSubscriber( NotifyWhenClickedOutsideMe, InNotification ) )
717 Возвращает ClickZoneNotifications.Last().Notification.GetHandle()
```

<a id="sym-1554318"></a>

## FPopupSupport::RegisterClickNotification::__anon109c44080108::operator ()

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 698 · function

```
void FPopupSupport::RegisterClickNotification::__anon109c44080108::operator ()(TArray<FClickSubscriber> & Notifications)
```

AST · строки 698–710

```
699 Цикл — for ( int32 SubscriberIndex=0; SubscriberIndex < Notifications.Num(); )
701   Если ( !Notifications[SubscriberIndex].ShouldKeep() )
703     Вызывает Notifications.RemoveAtSwap(SubscriberIndex)
705   Иначе
707     Операция — SubscriberIndex++
```

<a id="sym-1554319"></a>

## FPopupSupport::UnregisterClickNotification

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 720 · function

```
void FPopupSupport::UnregisterClickNotification(FDelegateHandle Handle)
```

AST · строки 720–733

```
722 Цикл — for (int32 SubscriptionIndex=0; SubscriptionIndex < ClickZoneNotifications.Num();)
724   Если (ClickZoneNotifications[SubscriptionIndex].Notification.GetHandle() == Handle)
726     Вызывает ClickZoneNotifications.RemoveAtSwap(SubscriptionIndex)
728   Иначе
730     Операция — SubscriptionIndex++
```

<a id="sym-1554320"></a>

## FPopupSupport::SendNotifications

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 735 · function

```
void FPopupSupport::SendNotifications(const FWidgetPath & WidgetsUnderCursor)
```

AST · строки 735–767

```
737 Операция — struct FArrangedWidgetMatcher { FArrangedWidgetMatcher( const TSharedRef<SWidget>& InWidgetToMatch ) : WidgetToMatch( InWidgetToMatch ) {} bool operator()(const FArrangedWidget& Candidate) const { return WidgetToMatch == Candidate.Widget; } const TSharedRef<SWidget>& WidgetToMatch; }
753 Цикл — for (int32 SubscriberIndex=0; SubscriberIndex < ClickZoneNotifications.Num(); ++SubscriberIndex)
755   Объявляет — FClickSubscriber& Subscriber = ClickZoneNotifications[SubscriberIndex];
756   Если (Subscriber.DetectClicksOutsideMe.IsValid())
759     Объявляет — FArrangedWidgetMatcher Matcher(Subscriber.DetectClicksOutsideMe.Pin().ToSharedRef());
760     Объявляет — const bool bClickedOutsideOfWidget = WidgetsUnderCursor.Widgets.GetInternalArray().IndexOfByPredicate(Matcher) == INDEX_NONE;
761     Если ( bClickedOutsideOfWidget )
763       Вызывает Subscriber.Notification.ExecuteIfBound()
```

<a id="sym-1554321"></a>

## FPopupSupport::SendNotifications::FArrangedWidgetMatcher::FArrangedWidgetMatcher

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 739 · function

```
FPopupSupport::SendNotifications::FArrangedWidgetMatcher::FArrangedWidgetMatcher(const TSharedRef<SWidget> & InWidgetToMatch)
```

AST · строки 739–741

```
740 Инициализирует — : WidgetToMatch( InWidgetToMatch )
741 Пустое тело функции.
```

<a id="sym-1554322"></a>

## FPopupSupport::SendNotifications::FArrangedWidgetMatcher::operator ()

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 743 · function

```
bool FPopupSupport::SendNotifications::FArrangedWidgetMatcher::operator ()(const FArrangedWidget & Candidate) const
```

Результат определяет оператор == для левого операнда WidgetToMatch и правого операнда Candidate.Widget.

AST · строки 743–746

```
745 Возвращает WidgetToMatch == Candidate.Widget
```

<a id="sym-1554323"></a>

## FSlateApplication::SetPlatformApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 769 · function

```
void FSlateApplication::SetPlatformApplication(const TSharedRef<class GenericApplication> & InPlatformApplication)
```

AST · строки 769–781

```
771 Вызывает PlatformApplication->SetMessageHandler(MakeShareable(new FGenericApplicationMessageHandler()))
772 Ветка препроцессора — #if WITH_ACCESSIBILITY
773   Вызывает PlatformApplication->SetAccessibleMessageHandler(MakeShareable(new FGenericAccessibleMessageHandler()))
776 Записывает в PlatformApplication значение InPlatformApplication
777 Вызывает PlatformApplication->SetMessageHandler(CurrentApplication.ToSharedRef())
778 Ветка препроцессора — #if WITH_ACCESSIBILITY
779   Вызывает PlatformApplication->SetAccessibleMessageHandler(CurrentApplication->GetAccessibleMessageHandler())
```

<a id="sym-1554324"></a>

## FSlateApplication::OverridePlatformApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 783 · function

```
void FSlateApplication::OverridePlatformApplication(TSharedPtr<class GenericApplication> InPlatformApplication)
```

AST · строки 783–797

```
785 Записывает в PlatformApplication значение InPlatformApplication
787 Если (PlatformApplication && PlatformApplication->Cursor)
791   Вызывает GetCursorUser()->OverrideCursor(PlatformApplication->Cursor)
793 Иначе
795   Вызывает UE_LOGF(LogSlate, Warning, "OverridePlatformApplication: Cannot override cursor with invalid value")
```

<a id="sym-1554325"></a>

## FSlateApplication::Create

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 799 · function

```
void FSlateApplication::Create()
```

AST · строки 799–804

```
801 Записывает в GSlateFastWidgetPath значение GIsEditor ? false : true
803 Вызывает Create(MakeShareable(FPlatformApplicationMisc::CreateApplication()))
```

<a id="sym-1554326"></a>

## FSlateApplication::Create

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 806 · function

```
TSharedRef<FSlateApplication> FSlateApplication::Create(const TSharedRef<class GenericApplication> & InPlatformApplication)
```

AST · строки 806–846

```
808 Вызывает EKeys::Initialize()
810 Вызывает InitializeCoreStyle()
814 Записывает в PlatformApplication значение InPlatformApplication
816 Записывает в CurrentApplication значение MakeShareable( new FSlateApplication() )
817 Записывает в CurrentBaseApplication значение CurrentApplication
819 Вызывает UE_TRACE_SLATE_APPLICATION_REGISTER_TRACE_EVENTS(*CurrentApplication)
821 Вызывает PlatformApplication->SetMessageHandler( CurrentApplication.ToSharedRef() )
822 Ветка препроцессора — #if WITH_ACCESSIBILITY
823   Вызывает PlatformApplication->SetAccessibleMessageHandler(CurrentApplication->GetAccessibleMessageHandler())
831 Записывает в CurrentApplication->VirtualDesktopRect значение []() { FDisplayMetrics DisplayMetrics; FSlateApplicationBase::Get().GetDisplayMetrics(DisplayMetrics); const FPlatformRect& VirtualDisplayRect = DisplayMetrics.VirtualDisplayRect; return FSlateRect(VirtualDisplayRect.Left, VirtualDisplayRect.Top, VirtualDisplayRect.Right, VirtualDisplayRect.Bottom); }()
840 Вызывает PlatformApplication->OnDisplayMetricsChanged().AddSP(CurrentApplication.ToSharedRef(), &FSlateApplication::OnVirtualDesktopSizeChanged)
843 Вызывает FAsyncTaskNotificationFactory::Get().RegisterFactory(TEXT("Slate"), []() -> FAsyncTaskNotificationFactory::FImplPointerType { return MakeShared<FSlateAsyncTaskNotificationImpl>(); })
845 Возвращает CurrentApplication.ToSharedRef()
```

<a id="sym-1554327"></a>

## FSlateApplication::Create::__anon109c44080202

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 832 · function

```
FSlateApplication::Create::__anon109c44080202()
```

Лямбда AST · строки 832–837

```
831 Захват лямбды — []
833 Объявляет — FDisplayMetrics DisplayMetrics;
834 Вызывает FSlateApplicationBase::Get().GetDisplayMetrics(DisplayMetrics)
835 Объявляет — const FPlatformRect& VirtualDisplayRect = DisplayMetrics.VirtualDisplayRect;
836 Возвращает FSlateRect(VirtualDisplayRect.Left, VirtualDisplayRect.Top, VirtualDisplayRect.Right, VirtualDisplayRect.Bottom)
```

<a id="sym-1554328"></a>

## FSlateApplication::Create::__anon109c44080302

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 843 · function

```
FAsyncTaskNotificationFactory::FImplPointerType FSlateApplication::Create::__anon109c44080302()
```

Лямбда AST · строки 843–843

```
843 Захват лямбды — []
843 Возвращает MakeShared<FSlateAsyncTaskNotificationImpl>()
```

<a id="sym-1554329"></a>

## FSlateApplication::Shutdown

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 848 · function

```
void FSlateApplication::Shutdown(bool bShutdownPlatform)
```

AST · строки 848–874

```
850 Если (FSlateApplication::IsInitialized())
852   Вызывает CurrentApplication->OnPreShutdown().Broadcast()
854   Вызывает FAsyncTaskNotificationFactory::Get().UnregisterFactory(TEXT("Slate"))
856   Вызывает PlatformApplication->SetMessageHandler(MakeShareable(new FGenericApplicationMessageHandler()))
857   Ветка препроцессора — #if WITH_ACCESSIBILITY
858     Вызывает PlatformApplication->SetAccessibleMessageHandler(MakeShareable(new FGenericAccessibleMessageHandler()))
861   Вызывает CurrentApplication->OnShutdown()
862   Вызывает CurrentApplication->DestroyRenderer()
863   Вызывает CurrentApplication->Renderer.Reset()
865   Если (bShutdownPlatform)
867     Вызывает PlatformApplication->DestroyApplication()
870   Вызывает PlatformApplication.Reset()
871   Вызывает CurrentApplication.Reset()
872   Вызывает CurrentBaseApplication.Reset()
```

<a id="sym-1554330"></a>

## FSlateApplication::FSlateApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 879 · function

```
FSlateApplication::FSlateApplication()
```

AST · строки 879–972

```
880 Инициализирует — : bAppIsActive(true) , bSlateWindowActive(true) , Scale( 1.0f ) , DragTriggerDistance( 0 ) , CursorRadius( 0.0f ) , DrawId(0) , LastUserInteractionTime( 0.0 ) , LastUserInteractionTimeForThrottling( 0.0 ) , LastMouseMoveTime( 0.0 ) , SlateSoundDevice( MakeShareable(new FNullSlateSoundDevice()) ) , CurrentTime( FPlatformTime::Seconds() ) , LastTickTime( 0.0 ) , AverageDeltaTime( 1.0f / 30.0f ) // Prime the running average with a typical frame rate so it doesn't have to spin up from zero , AverageDeltaTimeForResponsiveness( 1.0f / 30.0f ) , OnExitRequested() , NumExternalModalWindowsActive( 0 ) , RootStyleNode(nullptr) , bRequestLeaveDebugMode( false ) , bLeaveDebugForSingleStep( false ) , bIsExternalUIOpened( false ) , bIsFakingTouch(FParse::Param(FCommandLine::Get(), TEXT("simmobile")) || FParse::Param(FCommandLine::Get(), TEXT("faketouches"))) , bIsGameFakingTouch( false ) , bIsFakingTouched( false ) , bAllowFakingTouch( true ) , bHandleDeviceInputWhenApplicationNotActive(false) , bTouchFallbackToMouse( true ) , bSoftwareCursorAvailable( false ) , bMenuAnimationsEnabled( false ) , AppIcon(nullptr) , VirtualDesktopRect( 0,0,0,0 ) , NavigationConfig(MakeShared<FNavigationConfig>()) #if WITH_EDITOR , EditorNavigationConfig(MakeShared<FNavigationConfig>()) #endif , SimulateGestures(false, (int32)EGestureEvent::Count) , ProcessingInput(0) , InputManager(MakeShared<FSlateDefaultInputMapping>())
918 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
919   Вызывает FModuleManager::Get().LoadModule(TEXT("Settings"))
923 Записывает в bAppIsActive значение !GUELibraryOverrideSettings.bIsEmbedded
925 Вызывает SetupPhysicalSensitivities()
927 Если (GConfig)
929   Вызывает GConfig->GetBool(TEXT("MobileSlateUI"), TEXT("bTouchFallbackToMouse"), bTouchFallbackToMouse, GEngineIni)
930   Вызывает GConfig->GetBool(TEXT("CursorControl"), TEXT("bAllowSoftwareCursor"), bSoftwareCursorAvailable, GEngineIni)
933 Записывает в bRenderOffScreen значение FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen"))
936 Объявляет — FInputCoreModule& InputCore = FModuleManager::LoadModuleChecked<FInputCoreModule>(TEXT("InputCore"));
938 Вызывает FGenericCommands::Register()
939 Вызывает FTabCommands::Register()
941 Вызывает NormalExecutionGetter.BindRaw( this, &FSlateApplication::IsNormalExecution )
945 Вызывает ensure(SlateAppPrimaryPlatformUser.IsValid() && SlateAppPrimaryPlatformUser == IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser())
946 Вызывает RegisterNewUser(SlateAppPrimaryPlatformUser)
948 Вызывает NavigationConfig->OnRegister()
949 Ветка препроцессора — #if WITH_EDITOR
950   Записывает в EditorNavigationConfig->bIgnoreModifiersForNavigationActions значение false
951   Вызывает EditorNavigationConfig->OnRegister()
954 Записывает в SimulateGestures[(int32)EGestureEvent::LongPress] значение true
956 Ветка препроцессора — #if WITH_EDITOR
957   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.AddRaw(this, &FSlateApplication::SwapSafeZoneTypes)
958   Вызывает OnDebugSafeZoneChanged.AddRaw(this, &FSlateApplication::UpdateCustomSafeZone)
960   Вызывает MenuStack.OnMenuDestroyedEvent().AddRaw(this, &FSlateApplication::OnMenuDestroyed)
963 Объявляет — IConsoleVariable* CVarGlobalInvalidation = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.EnableGlobalInvalidation"));
964 Если (CVarGlobalInvalidation)
966   Вызывает CVarGlobalInvalidation->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Variable) { UE_TRACE_SLATE_BOOKMARK(TEXT("GlobalInvalidationChanged")); OnGlobalInvalidationToggledEvent.Broadcast(GSlateEnableGlobalInvalidation); }))
```

<a id="sym-1554331"></a>

## FSlateApplication::FSlateApplication::__anon109c44080402

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 967 · function

```
FSlateApplication::FSlateApplication::__anon109c44080402(IConsoleVariable* Variable)
```

Лямбда AST · строки 967–970

```
966 Захват лямбды — [this]
968 Вызывает UE_TRACE_SLATE_BOOKMARK(TEXT("GlobalInvalidationChanged"))
969 Вызывает OnGlobalInvalidationToggledEvent.Broadcast(GSlateEnableGlobalInvalidation)
```

<a id="sym-1554332"></a>

## FSlateApplication::~FSlateApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 974 · function

```
FSlateApplication::~FSlateApplication()
```

AST · строки 974–990

```
976 Вызывает FTabCommands::Unregister()
977 Вызывает FGenericCommands::Unregister()
979 Ветка препроцессора — #if WITH_EDITOR
980   Вызывает OnDebugSafeZoneChanged.RemoveAll(this)
981   Вызывает MenuStack.OnMenuDestroyedEvent().RemoveAll(this)
984 Объявляет — IConsoleVariable* CVarGlobalInvalidation = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.EnableGlobalInvalidation"));
985 Если (CVarGlobalInvalidation)
987   Вызывает CVarGlobalInvalidation->SetOnChangedCallback(FConsoleVariableDelegate())
```

<a id="sym-1554333"></a>

## FSlateApplication::SetupPhysicalSensitivities

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 992 · function

```
void FSlateApplication::SetupPhysicalSensitivities()
```

AST · строки 992–1008

```
994 Объявляет — const float DragTriggerDistanceInInches = FUnitConversion::Convert(1.0f, EUnit::Millimeters, EUnit::Inches);
995 Вызывает FPlatformApplicationMisc::ConvertInchesToPixels(DragTriggerDistanceInInches, DragTriggerDistance)
1001 Ветка препроцессора — #if PLATFORM_DESKTOP
1002   Записывает в DragTriggerDistance значение FMath::Max(DragTriggerDistance, 5.0f)
1003   Ветка препроцессора — #else
1004     Записывает в DragTriggerDistance значение FMath::Max(DragTriggerDistance, 10.0f)
1007 Записывает в FGestureDetector::LongPressAllowedMovement значение DragTriggerDistance
```

<a id="sym-1554334"></a>

## FSlateApplication::InitHighDPI

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1010 · function

```
void FSlateApplication::InitHighDPI(const bool bForceEnable)
```

AST · строки 1010–1047

```
1012 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("EnableHighDPIAwareness"));
1014 Если (CVar)
1016   Объявляет — bool bRequestEnableHighDPI = true;
1017   Если (GIsEditor)
1019     Вызывает GConfig->GetBool(TEXT("HDPI"), TEXT("EnableHighDPIAwareness"), bRequestEnableHighDPI, GEditorSettingsIni)
1021   Иначе
1023     Вызывает GConfig->GetBool(TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("bAllowHighDPIInGameMode"), bRequestEnableHighDPI, GEngineIni)
1026   Объявляет — bool bEnableHighDPI = bRequestEnableHighDPI && !FParse::Param(FCommandLine::Get(), TEXT("nohighdpi"));
1027   Обновляет bEnableHighDPI операцией |= с bForceEnable
1030   Вызывает CVar->Set(bEnableHighDPI)
1033   Если (bEnableHighDPI)
1035     Вызывает FPlatformApplicationMisc::SetHighDPIMode()
1039     Если (FSlateApplication::IsInitialized())
1041       Объявляет — FDisplayMetrics DisplayMetrics;
1042       Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
1043       Вызывает FSlateApplication::Get().OnVirtualDesktopSizeChanged(DisplayMetrics)
```

<a id="sym-1554335"></a>

## FSlateApplication::GetRootStyle

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1049 · function

```
const FStyleNode * FSlateApplication::GetRootStyle() const
```

AST · строки 1049–1052

```
1051 Возвращает RootStyleNode
```

<a id="sym-1554336"></a>

## FSlateApplication::InitializeRenderer

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1054 · function

```
bool FSlateApplication::InitializeRenderer(TSharedRef<FSlateRenderer> InRenderer,bool bQuietMode)
```

AST · строки 1054–1064

```
1056 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateApplication::InitializeRenderer)
1057 Записывает в Renderer значение InRenderer
1058 Объявляет — bool bResult = Renderer->Initialize();
1059 Если (!bResult && !bQuietMode)
1061   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("SlateD3DRenderer", "ProblemWithGraphicsCard", "There is a problem with your graphics card. Please ensure your card meets the minimum system requirements and that you have the latest drivers installed.").ToString(), *NSLOCTEXT("SlateD3DRenderer", "UnsupportedVideoCardErrorTitle", "Unsupported Graphics Card").ToString())
1063 Возвращает bResult
```

<a id="sym-1554337"></a>

## FSlateApplication::InitializeSound

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1066 · function

```
void FSlateApplication::InitializeSound(const TSharedRef<ISlateSoundDevice> & InSlateSoundDevice)
```

Выполняет присваивание SlateSoundDevice из InSlateSoundDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1066–1069

```
1068 Записывает в SlateSoundDevice значение InSlateSoundDevice
```

<a id="sym-1554338"></a>

## FSlateApplication::DestroyRenderer

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1071 · function

```
void FSlateApplication::DestroyRenderer()
```

AST · строки 1071–1077

```
1073 Если ( Renderer.IsValid() )
1075   Вызывает Renderer->Destroy()
```

<a id="sym-1554339"></a>

## OnRequestExit

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1083 · function

```
void OnRequestExit()
```

AST · строки 1083–1086

```
1085 Вызывает RequestEngineExit(TEXT("Normal Slate Window Closed"))
```

<a id="sym-1554340"></a>

## FSlateApplication::PlaySound

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1088 · function

```
void FSlateApplication::PlaySound(const FSlateSound & SoundToPlay,int32 UserIndex) const
```

Передаёт управление SlateSoundDevice->PlaySound с аргументами SoundToPlay, UserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1088–1091

```
1090 Вызывает SlateSoundDevice->PlaySound(SoundToPlay, UserIndex)
```

<a id="sym-1554341"></a>

## FSlateApplication::GetSoundDuration

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1093 · function

```
float FSlateApplication::GetSoundDuration(const FSlateSound & Sound) const
```

Возвращает результат SlateSoundDevice->GetSoundDuration с аргументами Sound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает SlateSoundDevice->GetSoundDuration(Sound)
```

<a id="sym-1554342"></a>

## FSlateApplication::GetCursorPos

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1098 · function

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetCursorPos() const
```

AST · строки 1098–1101

```
1100 Возвращает GetCursorUser()->GetCursorPosition()
```

<a id="sym-1554343"></a>

## FSlateApplication::GetLastCursorPos

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1103 · function

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetLastCursorPos() const
```

AST · строки 1103–1106

```
1105 Возвращает GetCursorUser()->GetPreviousCursorPosition()
```

<a id="sym-1554344"></a>

## FSlateApplication::SetCursorPos

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1108 · function

```
void FSlateApplication::SetCursorPos(const FVector2D & MouseCoordinate)
```

AST · строки 1108–1115

```
1110 Вызывает GetCursorUser()->SetCursorPosition(UE::Slate::CastToVector2f(MouseCoordinate))
1111 Если (PlatformApplication->Cursor.IsValid())
1113   Записывает в LastPlatformCursorPosition значение UE::Slate::CastToVector2f(PlatformApplication->Cursor->GetPosition())
```

<a id="sym-1554345"></a>

## FSlateApplication::OverridePlatformTextField

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1117 · function

```
void FSlateApplication::OverridePlatformTextField(TUniquePtr<IPlatformTextField> PlatformTextField)
```

AST · строки 1117–1120

```
1119 Записывает в SlateTextField значение MoveTemp(PlatformTextField)
```

<a id="sym-1554346"></a>

## FSlateApplication::UsePlatformCursorForCursorUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1122 · function

```
void FSlateApplication::UsePlatformCursorForCursorUser(bool bUsePlatformCursor)
```

AST · строки 1122–1138

```
1124 Если (TSharedPtr<FSlateUser> SlateUser = GetUser(CursorUserIndex))
1126   Объявляет — const bool bIsUsingPlatformCursor = SlateUser->GetCursor() == PlatformApplication->Cursor;
1128   Если (bIsUsingPlatformCursor != bUsePlatformCursor)
1130     Если (PlatformApplication && PlatformApplication->Cursor)
1132       Записывает в PlatformMouseMovementEvents значение 0
1133       Вызывает SlateUser->OverrideCursor(bUsePlatformCursor ? PlatformApplication->Cursor : MakeShared<FFauxSlateCursor>())
1134       Вызывает UE_LOGF(LogSlate, Log, "User[%d] UsePlatformCursorForCursorUser(%ls)", SlateUser->GetUserIndex(), bUsePlatformCursor ? TEXT("true") : TEXT("false"))
```

<a id="sym-1554347"></a>

## FSlateApplication::SetPlatformCursorVisibility

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1140 · function

```
void FSlateApplication::SetPlatformCursorVisibility(bool bNewVisibility)
```

AST · строки 1140–1146

```
1142 Если (PlatformApplication && PlatformApplication->Cursor)
1144   Вызывает PlatformApplication->Cursor->SetType(bNewVisibility ? EMouseCursor::Default : EMouseCursor::None)
```

<a id="sym-1554348"></a>

## FSlateApplication::LocateWindowUnderMouse

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1148 · function

```
FWidgetPath FSlateApplication::LocateWindowUnderMouse(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TArray<TSharedRef<SWindow>> & Windows,bool bIgnoreEnabledStatus,int32 UserIndex)
```

AST · строки 1148–1194

```
1151 Объявляет — TSharedPtr<FGenericWindow> NativeWindowUnderMouse = PlatformApplication->GetWindowUnderCursor();
1152 Если (NativeWindowUnderMouse.IsValid())
1154   Объявляет — TSharedPtr<SWindow> Window = FSlateWindowHelper::FindWindowByPlatformWindow(Windows, NativeWindowUnderMouse.ToSharedRef());
1155   Если (Window.IsValid())
1157     Возвращает LocateWidgetInWindow(ScreenspaceMouseCoordinate, Window.ToSharedRef(), bIgnoreEnabledStatus, UserIndex)
1161 Объявляет — bool bPrevWindowWasModal = false;
1163 Цикл — for (int32 WindowIndex = Windows.Num() - 1; WindowIndex >= 0; --WindowIndex)
1165   Объявляет — const TSharedRef<SWindow>& Window = Windows[WindowIndex];
1167   Если ( !Window->IsVisible() || Window->IsWindowMinimized())
1169     Переходит к следующей итерации — continue;
1173   Объявляет — FWidgetPath ResultingPath = LocateWindowUnderMouse(ScreenspaceMouseCoordinate, Window->GetChildWindows(), bIgnoreEnabledStatus, UserIndex);
1174   Если (ResultingPath.IsValid())
1176     Возвращает ResultingPath
1183   Если (!bPrevWindowWasModal)
1185     Объявляет — FWidgetPath PathToLocatedWidget = LocateWidgetInWindow(ScreenspaceMouseCoordinate, Window, bIgnoreEnabledStatus, UserIndex);
1186     Если (PathToLocatedWidget.IsValid())
1188       Возвращает PathToLocatedWidget
1193 Возвращает FWidgetPath()
```

<a id="sym-1554349"></a>

## FSlateApplication::IsWindowHousingInteractiveTooltip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1196 · function

```
bool FSlateApplication::IsWindowHousingInteractiveTooltip(const TSharedRef<const SWindow> & WindowToTest) const
```

AST · строки 1196–1206

```
1198 Перебор — for (TSharedPtr<const FSlateUser> User : Users)
1200   Если (User && User->IsWindowHousingInteractiveTooltip(WindowToTest))
1202     Возвращает true
1205 Возвращает false
```

<a id="sym-1554350"></a>

## FSlateApplication::DrawWindows

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1208 · function

```
void FSlateApplication::DrawWindows()
```

AST · строки 1208–1212

```
1210 Вызывает SCOPED_NAMED_EVENT_TEXT("Slate::DrawWindows", FColor::Magenta)
1211 Вызывает PrivateDrawWindows()
```

<a id="sym-1554351"></a>

## FDrawWindowArgs::FDrawWindowArgs

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1216 · function

```
FDrawWindowArgs::FDrawWindowArgs(FSlateDrawBuffer & InDrawBuffer,const FWidgetPath & InWidgetsToVisualizeUnderCursor)
```

AST · строки 1216–1219

```
1217 Инициализирует — : OutDrawBuffer( InDrawBuffer ) , WidgetsToVisualizeUnderCursor(InWidgetsToVisualizeUnderCursor)
1219 Пустое тело функции.
```

<a id="sym-1554352"></a>

## FSlateApplication::DrawWindowAndChildren

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1226 · function

```
void FSlateApplication::DrawWindowAndChildren(const TSharedRef<SWindow> & WindowToDraw,FDrawWindowArgs & DrawWindowArgs)
```

AST · строки 1226–1324

```
1228 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1229   Если (GSlateVerifyParentChildrenRelationship)
1231     Вызывает UE::Slate::Private::VerifyParentChildrenRelationship(WindowToDraw)
1236 Если (TSharedPtr<SWindow> CurrentDebuggingWindowPinned = CurrentDebuggingWindow.Pin())
1238   Если (CurrentDebuggingWindowPinned == WindowToDraw)
1240     Завершает вызов без значения
1246 Объявляет — bool bDrawChildWindows = PLATFORM_MAC;
1249 Если (bRenderOffScreen || (WindowToDraw->IsVisible() && (!WindowToDraw->IsWindowMinimized() || FApp::UseVRFocus())) )
1251   Объявляет — TGuardValue TmpContext(CurrentDebugContextWidget, TWeakPtr<SWidget>(WindowToDraw));
1253   Объявляет — FScopedSwitchWorldHack SwitchWorld( WindowToDraw );
1256   Объявляет — FSlateWindowElementList& WindowElementList = DrawWindowArgs.OutDrawBuffer.AddWindowElementList(WindowToDraw);
1259   Объявляет — int32 MaxLayerId = 0;
1262   Вызывает SCOPED_NAMED_EVENT_TEXT("Slate::DrawWindow", FColor::Magenta)
1264   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1265     Вызывает FSlateDebugging::BeginWindow.Broadcast(WindowElementList)
1267   Записывает в MaxLayerId значение WindowToDraw->PaintWindow( GetCurrentTime(), GetDeltaTime(), WindowElementList, FWidgetStyle(), WindowToDraw->IsEnabled())
1274   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1275     Вызывает FSlateDebugging::EndWindow.Broadcast(WindowElementList)
1280   Вызывает ForEachUser([&WindowToDraw, &WindowElementList, &MaxLayerId](FSlateUser& User) { User.DrawWindowlessDragDropContent(WindowToDraw, WindowElementList, MaxLayerId); })
1285   Вызывает ForEachUser([&WindowToDraw, &WindowElementList, &MaxLayerId](FSlateUser& User) { User.DrawCursor(WindowToDraw, WindowElementList, MaxLayerId); })
1290   Ветка препроцессора — #if SLATE_HAS_WIDGET_REFLECTOR
1294     Объявляет — const bool bVisualizeLayoutUnderCursor = DrawWindowArgs.WidgetsToVisualizeUnderCursor.IsValid();
1295     Объявляет — const bool bCapturingFromThisWindow = bVisualizeLayoutUnderCursor && DrawWindowArgs.WidgetsToVisualizeUnderCursor.TopLevelWindow == WindowToDraw;
1296     Объявляет — TSharedPtr<IWidgetReflector> WidgetReflector = WidgetReflectorPtr.Pin();
1297     Если ( bCapturingFromThisWindow || (WidgetReflector.IsValid() && WidgetReflector->ReflectorNeedsToDrawIn(WindowToDraw)) )
1299       Записывает в MaxLayerId значение WidgetReflector->Visualize( DrawWindowArgs.WidgetsToVisualizeUnderCursor, WindowElementList, MaxLayerId )
1304   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1305     Если (GSlateVerifyWidgetLayerId)
1307       Вызывает UE::Slate::Private::VerifyWidgetLayerId(WindowToDraw)
1312   Записывает в bDrawChildWindows значение true
1315 Если (bDrawChildWindows)
1318   Объявляет — const TArray< TSharedRef<SWindow> > WindowChildren = WindowToDraw->GetChildWindows();
1319   Цикл — for (int32 ChildIndex=0; ChildIndex < WindowChildren.Num(); ++ChildIndex)
1321     Вызывает DrawWindowAndChildren( WindowChildren[ChildIndex], DrawWindowArgs )
```

<a id="sym-1554353"></a>

## FSlateApplication::DrawWindowAndChildren::__anon109c44080502

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1280 · function

```
FSlateApplication::DrawWindowAndChildren::__anon109c44080502(FSlateUser& User)
```

Лямбда AST · строки 1280–1282

```
1280 Захват лямбды — [&WindowToDraw, &WindowElementList, &MaxLayerId]
1281 Вызывает User.DrawWindowlessDragDropContent(WindowToDraw, WindowElementList, MaxLayerId)
```

<a id="sym-1554354"></a>

## FSlateApplication::DrawWindowAndChildren::__anon109c44080602

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1285 · function

```
FSlateApplication::DrawWindowAndChildren::__anon109c44080602(FSlateUser& User)
```

Лямбда AST · строки 1285–1287

```
1285 Захват лямбды — [&WindowToDraw, &WindowElementList, &MaxLayerId]
1286 Вызывает User.DrawCursor(WindowToDraw, WindowElementList, MaxLayerId)
```

<a id="sym-1554355"></a>

## DoAnyWindowDescendantsNeedPrepass

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1326 · function

```
bool DoAnyWindowDescendantsNeedPrepass(TSharedRef<SWindow> WindowToPrepass)
```

AST · строки 1326–1343

```
1328 Объявляет — TArray<TSharedRef<SWindow>>& ChildWindows = WindowToPrepass->GetChildWindows();
1329 Если (ChildWindows.IsEmpty())
1331   Возвращает false
1334 Объявляет — const TSharedRef<SWindow>& ChildWindow = ChildWindows[0];
1335 Если (ChildWindow->IsVisible() && !ChildWindow->IsWindowMinimized())
1337   Возвращает true
1339 Иначе
1341   Возвращает DoAnyWindowDescendantsNeedPrepass(ChildWindow)
```

<a id="sym-1554356"></a>

## PrepassWindowAndChildren

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1345 · function

```
void PrepassWindowAndChildren(TSharedRef<SWindow> WindowToPrepass,const TSharedPtr<SWindow> & DebuggingWindow,TWeakPtr<SWidget> & CurrentContext)
```

AST · строки 1345–1377

```
1348 Если (IsRunningDedicatedServer() || WindowToPrepass == DebuggingWindow)
1350   Завершает вызов без значения
1353 Объявляет — const bool bIsWindowVisible = WindowToPrepass->IsVisible() && !WindowToPrepass->IsWindowMinimized();
1355 Если (bIsWindowVisible || DoAnyWindowDescendantsNeedPrepass(WindowToPrepass))
1357   Объявляет — TGuardValue TmpContext(CurrentContext, TWeakPtr<SWidget>(WindowToPrepass));
1358   Объявляет — FScopedSwitchWorldHack SwitchWorld(WindowToPrepass);
1361   Вызывает WindowToPrepass->ProcessWindowInvalidation()
1362   Вызывает WindowToPrepass->SlatePrepass(FSlateApplication::Get().GetApplicationScale() * WindowToPrepass->GetNativeWindow()->GetDPIScaleFactor())
1365   Если ( bIsWindowVisible && WindowToPrepass->IsAutosized() )
1367     Вызывает WindowToPrepass->Resize(WindowToPrepass->GetDesiredSizeDesktopPixels())
1371   Объявляет — TArray<TSharedRef<SWindow>, FConcurrentLinearArrayAllocator> ChildWindows(WindowToPrepass->GetChildWindows());
1372   Перебор — for (const TSharedRef<SWindow>& ChildWindow : ChildWindows)
1374     Вызывает PrepassWindowAndChildren(ChildWindow, DebuggingWindow, CurrentContext)
```

<a id="sym-1554357"></a>

## FSlateApplication::DrawPrepass

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1379 · function

```
void FSlateApplication::DrawPrepass(TSharedPtr<SWindow> DrawOnlyThisWindow)
```

AST · строки 1379–1418

```
1381 Вызывает SCOPED_NAMED_EVENT_TEXT("Slate::Prepass", FColor::Magenta)
1382 Вызывает CSV_SCOPED_TIMING_STAT(Slate, DrawPrePass)
1384 Объявляет — TSharedPtr<SWindow> CurrentDebuggingWindowPinned = CurrentDebuggingWindow.Pin();
1386 Если (TSharedPtr<SWindow> ActiveModalWindow = GetActiveModalWindow())
1388   Вызывает PrepassWindowAndChildren(ActiveModalWindow.ToSharedRef(), CurrentDebuggingWindowPinned, CurrentDebugContextWidget)
1390   Цикл — for (TArray< TSharedRef<SWindow> >::TConstIterator CurrentWindowIt(SlateWindows); CurrentWindowIt; ++CurrentWindowIt)
1392     Объявляет — const TSharedRef<SWindow>& CurrentWindow = *CurrentWindowIt;
1393     Если (CurrentWindow->IsTopmostWindow())
1395       Вызывает PrepassWindowAndChildren(CurrentWindow, CurrentDebuggingWindowPinned, CurrentDebugContextWidget)
1399   Объявляет — TArray< TSharedRef<SWindow> > NotificationWindows;
1400   Вызывает FSlateNotificationManager::Get().GetWindows(NotificationWindows)
1401   Цикл — for (auto CurrentWindowIt(NotificationWindows.CreateIterator()); CurrentWindowIt; ++CurrentWindowIt)
1403     Вызывает PrepassWindowAndChildren(*CurrentWindowIt, CurrentDebuggingWindowPinned, CurrentDebugContextWidget)
1406 Иначе
1406   Если (DrawOnlyThisWindow.IsValid())
1408     Вызывает PrepassWindowAndChildren(DrawOnlyThisWindow.ToSharedRef(), CurrentDebuggingWindowPinned, CurrentDebugContextWidget)
1410   Иначе
1413     Перебор — for (const TSharedRef<SWindow>& CurrentWindow : SlateWindows)
1415       Вызывает PrepassWindowAndChildren(CurrentWindow, CurrentDebuggingWindowPinned, CurrentDebugContextWidget)
```

<a id="sym-1554358"></a>

## GatherAllDescendants

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1420 · function

```
TArray<SWindow * > GatherAllDescendants(const TArray<TSharedRef<SWindow>> & InWindowList)
```

AST · строки 1420–1435

```
1422 Объявляет — TArray<SWindow*> GatheredDescendants;
1423 Вызывает GatheredDescendants.Reserve(InWindowList.Num())
1424 Перебор — for (const TSharedRef<SWindow>& Window : InWindowList)
1426   Вызывает GatheredDescendants.Add(&Window.Get())
1429 Перебор — for (const TSharedRef<SWindow>& SomeWindow : InWindowList)
1431   Вызывает GatheredDescendants.Append(GatherAllDescendants(SomeWindow->GetChildWindows()))
1434 Возвращает GatheredDescendants
```

<a id="sym-1554359"></a>

## FSlateApplication::PrivateDrawWindows

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1437 · function

```
void FSlateApplication::PrivateDrawWindows(TSharedPtr<SWindow> DrawOnlyThisWindow)
```

AST · строки 1437–1532

```
1439 Если (GSlateSkipWidgetDrawingInHeadlessMode && !FApp::CanEverRender())
1442   Завершает вызов без значения
1445 Вызывает check(Renderer.IsValid())
1449 Объявляет — FScopeLock ScopeLock(Renderer->GetResourceCriticalSection());
1451 Объявляет — FWidgetPath WidgetsToVisualizeUnderCursor;
1453 Ветка препроцессора — #if SLATE_HAS_WIDGET_REFLECTOR
1455   Если (WidgetReflectorPtr.IsValid() && WidgetReflectorPtr.Pin()->IsVisualizingLayoutUnderCursor())
1457     Записывает в WidgetsToVisualizeUnderCursor значение GetCursorUser()->GetLastWidgetsUnderCursor().ToWidgetPath()
1462 Вызывает DrawPrepass( DrawOnlyThisWindow )
1464 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1465   Вызывает FSlateDebugging::ResetInvalidationPanelCount()
1469 Объявляет — FSlateRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *Renderer };
1470 Объявляет — FDrawWindowArgs DrawWindowArgs( ScopedDrawBuffer.GetDrawBuffer(), WidgetsToVisualizeUnderCursor);
1471 Вызывает ensureMsgf(DrawWindowArgs.OutDrawBuffer.IsLocked(), TEXT("The buffer should be lock by GetDrawBuffer."))
1474 Вызывает SCOPE_CYCLE_COUNTER( STAT_SlateDrawWindowTime )
1476 Объявляет — TSharedPtr<SWindow> ActiveModalWindow = GetActiveModalWindow();
1478 Если (ActiveModalWindow.IsValid())
1480   Вызывает DrawWindowAndChildren( ActiveModalWindow.ToSharedRef(), DrawWindowArgs )
1482   Цикл — for( TArray< TSharedRef<SWindow> >::TConstIterator CurrentWindowIt( SlateWindows ); CurrentWindowIt; ++CurrentWindowIt )
1484     Объявляет — const TSharedRef<SWindow>& CurrentWindow = *CurrentWindowIt;
1485     Если ( CurrentWindow->GetType() == EWindowType::ToolTip )
1487       Вызывает DrawWindowAndChildren(CurrentWindow, DrawWindowArgs)
1491   Объявляет — TArray< TSharedRef<SWindow> > NotificationWindows;
1492   Вызывает FSlateNotificationManager::Get().GetWindows(NotificationWindows)
1493   Цикл — for( auto CurrentWindowIt( NotificationWindows.CreateIterator() ); CurrentWindowIt; ++CurrentWindowIt )
1495     Вызывает DrawWindowAndChildren(*CurrentWindowIt, DrawWindowArgs)
1498 Иначе
1498   Если ( DrawOnlyThisWindow.IsValid() )
1500     Вызывает DrawWindowAndChildren( DrawOnlyThisWindow.ToSharedRef(), DrawWindowArgs )
1502   Иначе
1509     Цикл — for( TArray< TSharedRef<SWindow> >::TConstIterator CurrentWindowIt( SlateWindows ); CurrentWindowIt; ++CurrentWindowIt )
1511       Объявляет — TSharedRef<SWindow> CurrentWindow = *CurrentWindowIt;
1513       Если (bRenderOffScreen || CurrentWindow->IsVisible() )
1515         Вызывает DrawWindowAndChildren( CurrentWindow, DrawWindowArgs )
1522 Если (!IsInSlateThread())
1526   Объявляет — TArray<SWindow*> AllWindows = GatherAllDescendants(SlateWindows);
1527   Вызывает DrawWindowArgs.OutDrawBuffer.RemoveUnusedWindowElement(AllWindows)
1530 Вызывает Renderer->DrawWindows( DrawWindowArgs.OutDrawBuffer )
```

<a id="sym-1554360"></a>

## FSlateApplication::PollGameDeviceState

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1534 · function

```
void FSlateApplication::PollGameDeviceState()
```

AST · строки 1534–1541

```
1536 Если ( ActiveModalWindows.Num() == 0 && !GIntraFrameDebuggingGameThread && (!bRequireFocusForGamepadInput || IsActive()))
1539   Вызывает PlatformApplication->PollGameDeviceState( GetDeltaTime() )
```

<a id="sym-1554361"></a>

## FSlateApplication::FinishedInputThisFrame

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1543 · function

```
void FSlateApplication::FinishedInputThisFrame()
```

AST · строки 1543–1601

```
1545 Объявляет — const float DeltaTime = GetDeltaTime();
1547 Вызывает PlatformApplication->FinishedInputThisFrame()
1551 Если (PlatformApplication->Cursor.IsValid())
1553   Вызывает InputPreProcessors.Tick(DeltaTime, *this, PlatformApplication->Cursor.ToSharedRef())
1557 Вызывает ForEachUser([](FSlateUser& User) { if (User.HasAnyCapture()) { for (const TSharedRef<SWidget>& Captor : User.GetCaptorWidgets()) { Captor->OnFinishedPointerInput(); } } else { for (const auto& IndexPathPair : User.GetWidgetsUnderPointerLastEventByIndex()) { for (const TWeakPtr<SWidget>& WidgetPtr : IndexPathPair.Value.Widgets) { if (TSharedPtr<SWidget> Widget = WidgetPtr.Pin()) { Widget->OnFinishedPointerInput(); } else { break; } } } } })
1585 Вызывает ForEachUser([] (FSlateUser& User) { const FWeakWidgetPath& WidgetPath = User.GetWeakFocusPath(); for ( const TWeakPtr<SWidget>& WidgetPtr : WidgetPath.Widgets ) { if (TSharedPtr<SWidget> Widget = WidgetPtr.Pin()) { Widget->OnFinishedKeyInput(); } else { break; } } })
1600 Вызывает ForEachUser([] (FSlateUser& User) { User.FinishFrame(); })
```

<a id="sym-1554362"></a>

## FSlateApplication::FinishedInputThisFrame::__anon109c44080702

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1557 · function

```
FSlateApplication::FinishedInputThisFrame::__anon109c44080702(FSlateUser& User)
```

Лямбда AST · строки 1557–1582

```
1557 Захват лямбды — []
1558 Если (User.HasAnyCapture())
1560   Перебор — for (const TSharedRef<SWidget>& Captor : User.GetCaptorWidgets())
1562     Вызывает Captor->OnFinishedPointerInput()
1565 Иначе
1567   Перебор — for (const auto& IndexPathPair : User.GetWidgetsUnderPointerLastEventByIndex())
1569     Перебор — for (const TWeakPtr<SWidget>& WidgetPtr : IndexPathPair.Value.Widgets)
1571       Если (TSharedPtr<SWidget> Widget = WidgetPtr.Pin())
1573         Вызывает Widget->OnFinishedPointerInput()
1575       Иначе
1577         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1554363"></a>

## FSlateApplication::FinishedInputThisFrame::__anon109c44080802

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1585 · function

```
FSlateApplication::FinishedInputThisFrame::__anon109c44080802(FSlateUser& User)
```

Лямбда AST · строки 1585–1598

```
1585 Захват лямбды — []
1586 Объявляет — const FWeakWidgetPath& WidgetPath = User.GetWeakFocusPath();
1587 Перебор — for ( const TWeakPtr<SWidget>& WidgetPtr : WidgetPath.Widgets )
1589   Если (TSharedPtr<SWidget> Widget = WidgetPtr.Pin())
1591     Вызывает Widget->OnFinishedKeyInput()
1593   Иначе
1595     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1554364"></a>

## FSlateApplication::FinishedInputThisFrame::__anon109c44080902

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1600 · function

```
FSlateApplication::FinishedInputThisFrame::__anon109c44080902(FSlateUser& User)
```

Лямбда AST · строки 1600–1600

```
1600 Захват лямбды — []
1600 Вызывает User.FinishFrame()
```

<a id="sym-1554365"></a>

## LexToString

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1603 · function

```
const TCHAR * LexToString(ESlateTickType TickType)
```

AST · строки 1603–1619

```
1605 Выбор ветви — switch (TickType)
1607   Ветка ESlateTickType::Time
1608     Возвращает TEXT("Time")
1609   Ветка ESlateTickType::PlatformAndInput
1610     Возвращает TEXT("Platform and Input")
1611   Ветка ESlateTickType::Widgets
1612     Возвращает TEXT("Widgets")
1613   Ветка ESlateTickType::TimeAndWidgets
1614     Возвращает TEXT("Time and Widgets")
1615   Ветка ESlateTickType::All
1616   Ветка default
1617     Возвращает TEXT("All")
```

<a id="sym-1554366"></a>

## FSlateApplication::Tick

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1621 · function

```
void FSlateApplication::Tick(ESlateTickType TickType)
```

AST · строки 1621–1669

```
1623 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
1625 Вызывает SCOPE_TIME_GUARD(TEXT("FSlateApplication::Tick"))
1626 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UI)
1629 Вызывает check(IsInGameThread() || TickType == ESlateTickType::Time)
1631 Объявляет — FScopeLock SlateTickAccess(&SlateTickCriticalSection);
1633 Объявляет — TGuardValue<bool> IsTickingGuard(bIsTicking, true);
1635 Вызывает SCOPED_NAMED_EVENT_F(TEXT("Slate::Tick (%s)"), FColor::Magenta, LexToString(TickType))
1638 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateTickTime)
1640 Объявляет — float DeltaTime = GetDeltaTime();
1648 Если (EnumHasAnyFlags(TickType, ESlateTickType::PlatformAndInput))
1650   Вызывает TickPlatform(DeltaTime)
1653 Если (EnumHasAnyFlags(TickType, ESlateTickType::Time))
1655   Вызывает TickTime()
1658 Если (GSlateUseFixedDeltaTime)
1660   Записывает в DeltaTime значение GetFixedDeltaTime()
1664 Если (EnumHasAnyFlags(TickType, ESlateTickType::Widgets))
1666   Вызывает TickAndDrawWidgets(DeltaTime)
```

<a id="sym-1554367"></a>

## FSlateApplication::IsTicking

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1671 · function

```
bool FSlateApplication::IsTicking() const
```

AST · строки 1671–1674

```
1673 Возвращает bIsTicking
```

<a id="sym-1554368"></a>

## FSlateApplication::TickTime

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1676 · function

```
void FSlateApplication::TickTime()
```

AST · строки 1676–1687

```
1678 Записывает в LastTickTime значение CurrentTime
1679 Записывает в CurrentTime значение FPlatformTime::Seconds()
1682 Объявляет — const double MaxQuantumBeforeClamp = 1.0 / 8.0;
1683 Если (GetDeltaTime() > MaxQuantumBeforeClamp)
1685   Записывает в LastTickTime значение CurrentTime - MaxQuantumBeforeClamp
```

<a id="sym-1554369"></a>

## FSlateApplication::TickPlatform

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1689 · function

```
void FSlateApplication::TickPlatform(float DeltaTime)
```

AST · строки 1689–1744

```
1691 Вызывает SCOPED_NAMED_EVENT_TEXT("Slate::TickPlatform", FColor::Magenta)
1692 Вызывает CSV_SCOPED_TIMING_STAT(Slate, TickPlatform)
1694 Ветка препроцессора — #if WITH_ACCESSIBILITY
1697   Вызывает GetAccessibleMessageHandler()->ProcessAccessibleTasks()
1702 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateMessageTick)
1705 Если ( ( ActiveModalWindows.Num() > 0 ) || GIntraFrameDebuggingGameThread )
1708   Вызывает PlatformApplication->PumpMessages(DeltaTime)
1710   Если ( FCoreDelegates::StarvedGameLoop.IsBound() )
1712     Вызывает FCoreDelegates::StarvedGameLoop.Execute()
1716 Вызывает PlatformApplication->Tick(DeltaTime)
1717 Вызывает PlatformApplication->ProcessDeferredEvents(DeltaTime)
1721 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateApplicationInput)
1723 Объявляет — const bool bCanSpawnNewTooltip = PlatformApplication->IsCursorDirectlyOverSlateWindow();
1724 Вызывает ForEachUser([this, bCanSpawnNewTooltip](FSlateUser& User) { User.UpdateCursor(); User.UpdateTooltip(MenuStack, bCanSpawnNewTooltip); })
1729 Объявляет — bool bSynthesizedCursorMoveThisFrame = false;
1730 Вызывает ForEachUser([&bSynthesizedCursorMoveThisFrame](FSlateUser& User) { bSynthesizedCursorMoveThisFrame |= User.SynthesizeCursorMoveIfNeeded(); })
1733 Записывает в bSynthesizedCursorMove значение bSynthesizedCursorMoveThisFrame
1737 Если (!FGenericPlatformApplicationMisc::AreNativeGesturesEnabled())
1739   Вызывает ForEachUser([this](FSlateUser& User) { User.GetGestureDetector().GenerateGestures(*this, SimulateGestures); })
```

<a id="sym-1554370"></a>

## FSlateApplication::TickPlatform::__anon109c44080a02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1724 · function

```
FSlateApplication::TickPlatform::__anon109c44080a02(FSlateUser& User)
```

Лямбда AST · строки 1724–1727

```
1724 Захват лямбды — [this, bCanSpawnNewTooltip]
1725 Вызывает User.UpdateCursor()
1726 Вызывает User.UpdateTooltip(MenuStack, bCanSpawnNewTooltip)
```

<a id="sym-1554371"></a>

## FSlateApplication::TickPlatform::__anon109c44080b02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1730 · function

```
FSlateApplication::TickPlatform::__anon109c44080b02(FSlateUser& User)
```

Лямбда AST · строки 1730–1732

```
1730 Захват лямбды — [&bSynthesizedCursorMoveThisFrame]
1731 Обновляет bSynthesizedCursorMoveThisFrame операцией |= с User.SynthesizeCursorMoveIfNeeded()
```

<a id="sym-1554372"></a>

## FSlateApplication::TickPlatform::__anon109c44080c02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1739 · function

```
FSlateApplication::TickPlatform::__anon109c44080c02(FSlateUser& User)
```

Лямбда AST · строки 1739–1741

```
1739 Захват лямбды — [this]
1740 Вызывает User.GetGestureDetector().GenerateGestures(*this, SimulateGestures)
```

<a id="sym-1554373"></a>

## FSlateApplication::TickAndDrawWidgets

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1746 · function

```
void FSlateApplication::TickAndDrawWidgets(float DeltaTime)
```

AST · строки 1746–1840

```
1748 Если (Renderer.IsValid())
1753   Вызывает Renderer->ReleaseAccessedResources(/* Flush State */ false)
1757 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlatePreTickEvent)
1758 Вызывает PreTickEvent.Broadcast(DeltaTime)
1767 Объявляет — const float RunningAverageScale = 0.1f;
1769 Записывает в AverageDeltaTime значение AverageDeltaTime * ( 1.0f - RunningAverageScale ) + GetDeltaTime() * RunningAverageScale
1775 Если ( FSlateThrottleManager::Get().IsAllowingExpensiveTasks() )
1778   Объявляет — const float ClampedDeltaTime = FMath::Clamp( GetDeltaTime(), 0.0f, 1.0f );
1779   Записывает в AverageDeltaTimeForResponsiveness значение AverageDeltaTimeForResponsiveness * ( 1.0f - RunningAverageScale ) + ClampedDeltaTime * RunningAverageScale
1785 Вызывает ThrottleApplicationBasedOnMouseMovement()
1787 Объявляет — TSharedPtr<SWindow> ActiveModalWindow = GetActiveModalWindow();
1789 Объявляет — const float SleepThreshold = SleepBufferPostInput.GetValueOnGameThread();
1790 Объявляет — const double TimeSinceInput = LastTickTime - LastUserInteractionTime;
1791 Объявляет — const double TimeSinceMouseMove = LastTickTime - LastMouseMoveTime;
1793 Объявляет — const bool bIsUserIdle = (TimeSinceInput > SleepThreshold) && (TimeSinceMouseMove > SleepThreshold);
1794 Вызывает UpdateAnyActiveTimersArePending()
1800 Записывает в bIsSlateAsleep значение true
1801 Если (!AllowSlateToSleep.GetValueOnGameThread() || bAnyActiveTimersPending || !bIsUserIdle || bSynthesizedCursorMove || FApp::UseVRFocus())
1803   Если (!bSynthesizedCursorMove)
1805     Вызывает ForEachUser([](FSlateUser& User) { User.QueueSyntheticCursorMove(); })
1808   Записывает в bIsSlateAsleep значение false
1813   Вызывает FSlateNotificationManager::Get().Tick()
1817   Вызывает DrawWindows()
1819   Ветка препроцессора — #if WITH_ACCESSIBILITY
1820     Вызывает AccessibleMessageHandler->Tick()
1827 Вызывает PostTickEvent.Broadcast(DeltaTime)
1830 Ветка препроцессора — #if WITH_ACCESSIBILITY
1833   Вызывает GetAccessibleMessageHandler()->ProcessAccessibleTasks()
1837 Операция — ++DrawId
1839 Вызывает UE_TRACE_SLATE_APPLICATION_TICK_AND_DRAW_WIDGETS(GetDeltaTime())
```

<a id="sym-1554374"></a>

## FSlateApplication::TickAndDrawWidgets::__anon109c44080d02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1805 · function

```
FSlateApplication::TickAndDrawWidgets::__anon109c44080d02(FSlateUser& User)
```

Лямбда AST · строки 1805–1805

```
1805 Захват лямбды — []
1805 Вызывает User.QueueSyntheticCursorMove()
```

<a id="sym-1554375"></a>

## FSlateApplication::PumpMessages

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1842 · function

```
void FSlateApplication::PumpMessages()
```

AST · строки 1842–1845

```
1844 Вызывает PlatformApplication->PumpMessages( GetDeltaTime() )
```

<a id="sym-1554376"></a>

## FSlateApplication::ThrottleApplicationBasedOnMouseMovement

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1847 · function

```
void FSlateApplication::ThrottleApplicationBasedOnMouseMovement()
```

AST · строки 1847–1923

```
1849 Объявляет — bool bShouldThrottle = false;
1850 Если ( ThrottleWhenMouseIsMoving.GetValueOnGameThread() )
1853   Объявляет — const float TimeToThrottleAfterMouseStops = 0.1f;
1857   Объявляет — const double MinTimeSinceButtonPressToThrottle = 1.0;
1860   Объявляет — const float MinMouseMovePixelsBeforeThrottle = 2.0f;
1862   Объявляет — const FVector2f& CursorPos = GetCursorPos();
1863   Объявляет — static FVector2f LastCursorPos = GetCursorPos();
1865   Объявляет — static bool bIsMouseMoving = false;
1866   Если ( CursorPos != LastCursorPos )
1869     Если ( bIsMouseMoving || ( CursorPos - LastCursorPos ).SizeSquared() >= MinMouseMovePixelsBeforeThrottle * MinMouseMovePixelsBeforeThrottle )
1871       Записывает в bIsMouseMoving значение true
1872       Записывает в LastMouseMoveTime значение this->GetCurrentTime()
1873       Записывает в LastCursorPos значение CursorPos
1877   Объявляет — const double TimeSinceLastUserInteraction = CurrentTime - LastUserInteractionTimeForThrottling;
1878   Объявляет — const double TimeSinceLastMouseMove = CurrentTime - LastMouseMoveTime;
1879   Если ( TimeSinceLastMouseMove < TimeToThrottleAfterMouseStops )
1882     Если ( this->GetActiveTopLevelWindow().IsValid() )
1885       Если ( TimeSinceLastUserInteraction > MinTimeSinceButtonPressToThrottle )
1888         Если ( !HasAnyMouseCaptor() )
1891           Если ( LocateWindowUnderMouse( GetCursorPos(), GetInteractiveTopLevelWindows() ).IsValid() )
1893             Записывает в bShouldThrottle значение true
1899   Иначе
1902     Записывает в bIsMouseMoving значение false
1903     Записывает в LastCursorPos значение CursorPos
1907 Если ( bShouldThrottle )
1909   Если ( !UserInteractionResponsivnessThrottle.IsValid() )
1912     Записывает в UserInteractionResponsivnessThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
1915 Иначе
1917   Если ( UserInteractionResponsivnessThrottle.IsValid() )
1920     Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode( UserInteractionResponsivnessThrottle )
```

<a id="sym-1554377"></a>

## FSlateApplication::LocateWidgetInWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1925 · function

```
FWidgetPath FSlateApplication::LocateWidgetInWindow(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TSharedRef<SWindow> & Window,bool bIgnoreEnabledStatus,int32 UserIndex) const
```

AST · строки 1925–1954

```
1927 Объявляет — const bool bAcceptsInput = Window->IsVisible() && (Window->AcceptsInput() || IsWindowHousingInteractiveTooltip(Window));
1928 Если (bAcceptsInput && Window->IsScreenspaceMouseWithin(ScreenspaceMouseCoordinate))
1930   Объявляет — FVector2f CursorPosition = ScreenspaceMouseCoordinate;
1932   Если (TransformFullscreenMouseInput && !GIsEditor && Window->GetWindowMode() == EWindowMode::Fullscreen)
1936     Объявляет — const FVector2f WindowSize = Window->GetSizeInScreen();
1937     Объявляет — const FVector2f DisplaySize = CachedDisplayMetrics.MonitorInfo.IsEmpty() ? FVector2f(CachedDisplayMetrics.PrimaryDisplayWidth, CachedDisplayMetrics.PrimaryDisplayHeight) : Window->GetFullScreenInfo().GetSize2f();
1941     Объявляет — const FVector2f PositionInScreen = Window->GetPositionInScreen();
1942     Обновляет CursorPosition операцией -= с PositionInScreen
1943     Обновляет CursorPosition операцией *= с WindowSize / DisplaySize
1944     Обновляет CursorPosition операцией += с PositionInScreen
1947   Объявляет — TArray<FWidgetAndPointer> WidgetsAndCursors = Window->GetHittestGrid().GetBubblePath(CursorPosition, GetCursorRadius(), bIgnoreEnabledStatus, UserIndex);
1948   Возвращает FWidgetPath(MoveTemp(WidgetsAndCursors))
1950 Иначе
1952   Возвращает FWidgetPath()
```

<a id="sym-1554378"></a>

## FSlateApplication::AddWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1957 · function

```
TSharedRef<SWindow> FSlateApplication::AddWindow(TSharedRef<SWindow> InSlateWindow,const bool bShowImmediately)
```

AST · строки 1957–1981

```
1959 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateApplication::AddWindow)
1966 Вызывает FSlateWindowHelper::ArrangeWindowToFront(SlateWindows, InSlateWindow)
1967 Объявляет — TSharedRef<FGenericWindow> NewWindow = MakeWindow( InSlateWindow, bShowImmediately );
1969 Если ( bShowImmediately )
1971   Вызывает InSlateWindow->ShowWindow()
1974   Если ( InSlateWindow->SupportsKeyboardFocus() && InSlateWindow->IsFocusedInitially() )
1976     Вызывает InSlateWindow->GetNativeWindow()->SetWindowFocus()
1980 Возвращает InSlateWindow
```

<a id="sym-1554379"></a>

## FSlateApplication::MakeWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 1983 · function

```
TSharedRef<FGenericWindow> FSlateApplication::MakeWindow(TSharedRef<SWindow> InSlateWindow,const bool bShowImmediately)
```

AST · строки 1983–2064

```
1986 Если (bRenderOffScreen && !FNullPlatformApplicationMisc::IsUsingNullApplication())
1988   Объявляет — TSharedRef< FGenericWindow > NewWindow = MakeShareable(new FGenericWindow());
1989   Вызывает InSlateWindow->SetNativeWindow(NewWindow)
1990   Вызывает FSlateApplicationBase::Get().GetRenderer()->CreateViewport(InSlateWindow)
1991   Возвращает NewWindow
1994 Объявляет — TSharedPtr<FGenericWindow> NativeParent = nullptr;
1995 Объявляет — TSharedPtr<SWindow> ParentWindow = InSlateWindow->GetParentWindow();
1996 Если ( ParentWindow.IsValid() )
1998   Записывает в NativeParent значение ParentWindow->GetNativeWindow()
2001 Объявляет — TSharedRef< FGenericWindowDefinition > Definition = MakeShareable( new FGenericWindowDefinition() );
2003 Записывает в Definition->Type значение InSlateWindow->GetType()
2005 Объявляет — const FVector2f Size = InSlateWindow->GetInitialDesiredSizeInScreen();
2006 Записывает в Definition->WidthDesiredOnScreen значение Size.X
2007 Записывает в Definition->HeightDesiredOnScreen значение Size.Y
2009 Объявляет — const FVector2f Position = InSlateWindow->GetInitialDesiredPositionInScreen();
2010 Записывает в Definition->XDesiredPositionOnScreen значение Position.X
2011 Записывает в Definition->YDesiredPositionOnScreen значение Position.Y
2013 Записывает в Definition->HasOSWindowBorder значение InSlateWindow->HasOSWindowBorder()
2014 Записывает в Definition->TransparencySupport значение InSlateWindow->GetTransparencySupport()
2015 Записывает в Definition->AppearsInTaskbar значение InSlateWindow->AppearsInTaskbar()
2016 Записывает в Definition->IsTopmostWindow значение InSlateWindow->IsTopmostWindow()
2017 Записывает в Definition->AcceptsInput значение InSlateWindow->AcceptsInput()
2018 Записывает в Definition->ActivationPolicy значение InSlateWindow->ActivationPolicy()
2019 Записывает в Definition->FocusWhenFirstShown значение InSlateWindow->IsFocusedInitially()
2021 Записывает в Definition->HasCloseButton значение InSlateWindow->HasCloseBox()
2022 Записывает в Definition->SupportsMinimize значение InSlateWindow->HasMinimizeBox()
2023 Записывает в Definition->SupportsMaximize значение InSlateWindow->HasMaximizeBox()
2025 Записывает в Definition->IsModalWindow значение InSlateWindow->IsModalWindow()
2026 Записывает в Definition->IsRegularWindow значение InSlateWindow->IsRegularWindow()
2027 Записывает в Definition->HasSizingFrame значение InSlateWindow->HasSizingFrame()
2028 Записывает в Definition->SizeWillChangeOften значение InSlateWindow->SizeWillChangeOften()
2029 Записывает в Definition->ShouldPreserveAspectRatio значение InSlateWindow->ShouldPreserveAspectRatio()
2030 Записывает в Definition->ExpectedMaxWidth значение InSlateWindow->GetExpectedMaxWidth()
2031 Записывает в Definition->ExpectedMaxHeight значение InSlateWindow->GetExpectedMaxHeight()
2033 Записывает в Definition->Title значение InSlateWindow->GetTitle().ToString()
2034 Записывает в Definition->Opacity значение InSlateWindow->GetOpacity()
2035 Записывает в Definition->CornerRadius значение InSlateWindow->GetCornerRadius()
2037 Записывает в Definition->SizeLimits значение InSlateWindow->GetSizeLimits()
2039 Записывает в Definition->bManualDPI значение InSlateWindow->IsManualManageDPIChanges()
2041 Объявляет — TSharedRef< FGenericWindow > NewWindow = PlatformApplication->MakeWindow();
2043 Если (LIKELY(FApp::CanEverRender()))
2045   Вызывает InSlateWindow->SetNativeWindow(NewWindow)
2047   Вызывает InSlateWindow->SetCachedScreenPosition( Position )
2048   Вызывает InSlateWindow->SetCachedSize( Size )
2050   Вызывает PlatformApplication->InitializeWindow( NewWindow, Definition, NativeParent, bShowImmediately )
2052   Объявляет — ITextInputMethodSystem* const TextInputMethodSystem = PlatformApplication->GetTextInputMethodSystem();
2053   Если ( TextInputMethodSystem )
2055     Вызывает TextInputMethodSystem->ApplyDefaults( NewWindow )
2058 Иначе
2060   Вызывает InSlateWindow->SetNativeWindow(MakeShareable(new FGenericWindow()))
2063 Возвращает NewWindow
```

<a id="sym-1554380"></a>

## FSlateApplication::CanAddModalWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2066 · function

```
bool FSlateApplication::CanAddModalWindow() const
```

Возвращает результат CanDisplayWindows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2066–2070

```
2069 Возвращает CanDisplayWindows()
```

<a id="sym-1554381"></a>

## FSlateApplication::CanDisplayWindows

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2072 · function

```
bool FSlateApplication::CanDisplayWindows() const
```

AST · строки 2072–2076

```
2075 Возвращает Renderer.IsValid() && Renderer->AreShadersInitialized()
```

<a id="sym-1554382"></a>

## IsFocusInViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2079 · function

```
bool IsFocusInViewport(const TSet<TWeakPtr<SViewport>> Viewports,const FWeakWidgetPath & FocusPath)
```

AST · строки 2079–2095

```
2081 Если (Viewports.Num() > 0)
2083   Перебор — for (const TWeakPtr<SWidget>& FocusWidget : FocusPath.Widgets)
2085     Перебор — for (const TWeakPtr<SViewport>& Viewport : Viewports)
2087       Если (FocusWidget == Viewport)
2089         Возвращает true
2094 Возвращает false
```

<a id="sym-1554383"></a>

## FSlateApplication::GetNavigationDirectionFromKey

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2098 · function

```
EUINavigation FSlateApplication::GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent) const
```

AST · строки 2098–2102

```
2100 Объявляет — TSharedRef<FNavigationConfig> RelevantNavConfig = GetRelevantNavConfig(InKeyEvent.GetUserIndex());
2101 Возвращает RelevantNavConfig->GetNavigationDirectionFromKey(InKeyEvent)
```

<a id="sym-1554384"></a>

## FSlateApplication::GetNavigationDirectionFromAnalog

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2104 · function

```
EUINavigation FSlateApplication::GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

AST · строки 2104–2108

```
2106 Объявляет — TSharedRef<FNavigationConfig> RelevantNavConfig = GetRelevantNavConfig(InAnalogEvent.GetUserIndex());
2107 Возвращает RelevantNavConfig->GetNavigationDirectionFromAnalog(InAnalogEvent)
```

<a id="sym-1554385"></a>

## FSlateApplication::GetNavigationActionFromKey

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2110 · function

```
EUINavigationAction FSlateApplication::GetNavigationActionFromKey(const FKeyEvent & InKeyEvent) const
```

AST · строки 2110–2114

```
2112 Объявляет — TSharedRef<FNavigationConfig> RelevantNavConfig = GetRelevantNavConfig(InKeyEvent.GetUserIndex());
2113 Возвращает RelevantNavConfig->GetNavigationActionFromKey(InKeyEvent)
```

<a id="sym-1554386"></a>

## FSlateApplication::GetNavigationActionForKey

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2116 · function

```
EUINavigationAction FSlateApplication::GetNavigationActionForKey(const FKey & InKey) const
```

AST с фрагментами · строки 2116–2122

```
2118 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Not enough info to pick the best config, so this can only use the default return NavigationConfig->GetNavigationActionForKey(InKey);
2121 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1554387"></a>

## FSlateApplication::AddModalWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2124 · function

```
void FSlateApplication::AddModalWindow(TSharedRef<SWindow> InSlateWindow,const TSharedPtr<const SWidget> InParentWidget,bool bSlowTaskWindow)
```

AST с фрагментами · строки 2124–2281

```
2126 Если ( !CanAddModalWindow() )
2129   Завершает вызов без значения
2132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateApplication::AddModalWindow)
2134 Если ( GIsRunningUnattendedScript && !bSlowTaskWindow )
2136   Вызывает UE_LOGF(LogSlate, Warning, "A modal window tried to take control while running in unattended script mode. The window was canceled.")
2137   Если (FPlatformMisc::IsDebuggerPresent())
2139     Вызывает UE_DEBUG_BREAK()
2141   Иначе
2143     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Error)
2145   Завершает вызов без значения
2148 Ветка препроцессора — #if WITH_EDITOR
2149   Вызывает FCoreDelegates::PreSlateModalWithContext.Broadcast( FCoreDelegates::FModalWindowContext{ .bIsSlowTaskWindow = bSlowTaskWindow, .WindowIdentifier = (std::intptr_t)(&InSlateWindow.Get()) })
2153   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreDelegates::PreSlateModal.Broadcast();
2155   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2158 Вызывает ActiveModalWindows.AddUnique( InSlateWindow )
2162 Вызывает ForEachUser([](FSlateUser& User) { User.CloseTooltip(); })
2167 Вызывает InSlateWindow->SetAsModalWindow()
2170 Вызывает Renderer->FlushCommands()
2174 Объявляет — const bool bShowWindow = !bSlowTaskWindow;
2179 Если ( InParentWidget.IsValid() )
2182   Объявляет — FWidgetPath WidgetPath;
2183   Если (GeneratePathToWidgetUnchecked( InParentWidget.ToSharedRef(), WidgetPath ))
2185     Вызывает AddWindowAsNativeChild( InSlateWindow, WidgetPath.GetWindow(), bShowWindow )
2187   Иначе
2189     Вызывает UE_LOGF(LogSlate, Warning, "Modal Window fail to open as a native child. The path to the parent widget (%ls) could not be found", *InParentWidget->ToString())
2190     Вызывает AddWindow( InSlateWindow, bShowWindow )
2193 Иначе
2195   Вызывает AddWindow( InSlateWindow, bShowWindow )
2198 Если ( ActiveModalWindows.Num() == 1 )
2201   Вызывает ModalWindowStackStartedDelegate.ExecuteIfBound()
2206 Вызывает ReleaseAllPointerCapture()
2209 Вызывает PressedMouseButtons.Empty()
2212 Вызывает PlatformApplication->SetCapture( nullptr )
2215 Вызывает PlatformApplication->SetHighPrecisionMouseMode( false, nullptr )
2218 Если ( !bSlowTaskWindow )
2221   Вызывает SCOPE_STALL_DETECTOR_PAUSE()
2224   Если ( PlatformApplication->Cursor.IsValid() )
2226     Вызывает PlatformApplication->Cursor->Show( true )
2231   Вызывает Renderer->EndFrame()
2234   Объявляет — double LastLoopTime = FPlatformTime::Seconds();
2235   Объявляет — const double MinThrottlePeriod = (1.0 / 60.0);
2238   Цикл с условием — while( InSlateWindow == GetActiveModalWindow() )
2241     Объявляет — const double CurrentLoopTime = FPlatformTime::Seconds();
2242     Объявляет — const float SleepTime = static_cast<float>(MinThrottlePeriod - (CurrentLoopTime-LastLoopTime));
2243     Записывает в LastLoopTime значение CurrentLoopTime
2244     Если (SleepTime > 0.0f)
2247       Вызывает FPlatformProcess::Sleep(SleepTime)
2250     Объявляет — const float DeltaTime = GetDeltaTime();
2253     Вызывает ModalLoopTickEvent.Broadcast(DeltaTime)
2256     Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateTickTime)
2259     Вызывает TickPlatform(DeltaTime)
2263     Если ( InSlateWindow != GetActiveModalWindow() )
2265       Выходит из ближайшего цикла или switch — break;
2269     Вызывает TickTime()
2272     Вызывает TickAndDrawWidgets(DeltaTime)
2274     Вызывает Renderer->EndFrame()
2278     Вызывает Renderer->Sync()
```

<a id="sym-1554388"></a>

## FSlateApplication::AddModalWindow::__anon109c44080e02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2162 · function

```
FSlateApplication::AddModalWindow::__anon109c44080e02(FSlateUser& User)
```

Лямбда AST · строки 2162–2164

```
2162 Захват лямбды — []
2163 Вызывает User.CloseTooltip()
```

<a id="sym-1554389"></a>

## FSlateApplication::SetModalWindowStackStartedDelegate

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2283 · function

```
void FSlateApplication::SetModalWindowStackStartedDelegate(FModalWindowStackStarted StackStartedDelegate)
```

Выполняет присваивание ModalWindowStackStartedDelegate из StackStartedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2283–2286

```
2285 Записывает в ModalWindowStackStartedDelegate значение StackStartedDelegate
```

<a id="sym-1554390"></a>

## FSlateApplication::SetModalWindowStackEndedDelegate

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2288 · function

```
void FSlateApplication::SetModalWindowStackEndedDelegate(FModalWindowStackEnded StackEndedDelegate)
```

Выполняет присваивание ModalWindowStackEndedDelegate из StackEndedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2288–2291

```
2290 Записывает в ModalWindowStackEndedDelegate значение StackEndedDelegate
```

<a id="sym-1554391"></a>

## FSlateApplication::AddWindowAsNativeChild

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2293 · function

```
TSharedRef<SWindow> FSlateApplication::AddWindowAsNativeChild(TSharedRef<SWindow> InSlateWindow,TSharedRef<SWindow> InParentWindow,const bool bShowImmediately)
```

AST · строки 2293–2324

```
2304 Вызывает InParentWindow->AddChildWindow( InSlateWindow )
2307 Если ( InParentWindow->GetNativeWindow()->GetOSWindowHandle() || !FApp::CanEverRender() || bRenderOffScreen )
2309   Объявляет — TSharedRef<FGenericWindow> NewWindow = MakeWindow(InSlateWindow, bShowImmediately);
2311   Если ( bShowImmediately )
2313     Вызывает InSlateWindow->ShowWindow()
2316     Если ( InSlateWindow->SupportsKeyboardFocus() && InSlateWindow->IsFocusedInitially() )
2318       Вызывает InSlateWindow->GetNativeWindow()->SetWindowFocus()
2323 Возвращает InSlateWindow
```

<a id="sym-1554392"></a>

## FSlateApplication::PushMenu

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2326 · function

```
TSharedPtr<IMenu> FSlateApplication::PushMenu(const TSharedRef<SWidget> & InParentWidget,const FWidgetPath & InOwnerPath,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize,TOptional<EPopupMethod> Method,const bool bIsCollapsedByParent,const int32 FocusUserIndex)
```

AST · строки 2326–2344

```
2328 Объявляет — constexpr bool bEnablePerPixelTransparency = false;
2330 Если (InOwnerPath.IsValid())
2332   Возвращает MenuStack.Push(InOwnerPath, InContent, SummonLocation, TransitionEffect, bFocusImmediately, SummonLocationSize, Method, bIsCollapsedByParent, bEnablePerPixelTransparency, FocusUserIndex)
2336 Объявляет — FWidgetPath WidgetPath;
2337 Если (GeneratePathToWidgetUnchecked(InParentWidget, WidgetPath))
2339   Возвращает MenuStack.Push(WidgetPath, InContent, SummonLocation, TransitionEffect, bFocusImmediately, SummonLocationSize, Method, bIsCollapsedByParent, bEnablePerPixelTransparency, FocusUserIndex)
2342 Вызывает UE_LOGF(LogSlate, Warning, "Menu could not be pushed.  A path to the parent widget(%ls) could not be found", *InParentWidget->ToString())
2343 Возвращает TSharedPtr<IMenu>()
```

<a id="sym-1554393"></a>

## FSlateApplication::PushMenu

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2346 · function

```
TSharedPtr<IMenu> FSlateApplication::PushMenu(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize,const bool bIsCollapsedByParent,const int32 FocusUserIndex)
```

AST · строки 2346–2350

```
2348 Объявляет — constexpr bool bEnablePerPixelTransparency = false;
2349 Возвращает MenuStack.Push(InParentMenu, InContent, SummonLocation, TransitionEffect, bFocusImmediately, SummonLocationSize, bIsCollapsedByParent, bEnablePerPixelTransparency, FocusUserIndex)
```

<a id="sym-1554394"></a>

## FSlateApplication::PushHostedMenu

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2352 · function

```
TSharedPtr<IMenu> FSlateApplication::PushHostedMenu(const TSharedRef<SWidget> & InParentWidget,const FWidgetPath & InOwnerPath,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent)
```

AST · строки 2352–2368

```
2355 Если (InOwnerPath.IsValid())
2357   Возвращает MenuStack.PushHosted(InOwnerPath, InMenuHost, InContent, OutWrappedContent, TransitionEffect, ShouldThrottle, bIsCollapsedByParent)
2361 Объявляет — FWidgetPath WidgetPath;
2362 Если (GeneratePathToWidgetUnchecked(InParentWidget, WidgetPath))
2364   Возвращает MenuStack.PushHosted(WidgetPath, InMenuHost, InContent, OutWrappedContent, TransitionEffect, ShouldThrottle, bIsCollapsedByParent)
2367 Возвращает TSharedPtr<IMenu>()
```

<a id="sym-1554395"></a>

## FSlateApplication::PushHostedMenu

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2370 · function

```
TSharedPtr<IMenu> FSlateApplication::PushHostedMenu(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent)
```

Возвращает результат MenuStack.PushHosted с аргументами InParentMenu, InMenuHost, InContent, OutWrappedContent, TransitionEffect, ShouldThrottle, bIsCollapsedByParent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2370–2373

```
2372 Возвращает MenuStack.PushHosted(InParentMenu, InMenuHost, InContent, OutWrappedContent, TransitionEffect, ShouldThrottle, bIsCollapsedByParent)
```

<a id="sym-1554396"></a>

## FSlateApplication::HasOpenSubMenus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2375 · function

```
bool FSlateApplication::HasOpenSubMenus(TSharedPtr<IMenu> InMenu) const
```

Возвращает результат MenuStack.HasOpenSubMenus с аргументами InMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2375–2378

```
2377 Возвращает MenuStack.HasOpenSubMenus(InMenu)
```

<a id="sym-1554397"></a>

## FSlateApplication::AnyMenusVisible

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2380 · function

```
bool FSlateApplication::AnyMenusVisible() const
```

Возвращает результат MenuStack.HasMenus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2380–2383

```
2382 Возвращает MenuStack.HasMenus()
```

<a id="sym-1554398"></a>

## FSlateApplication::FindMenuInWidgetPath

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2385 · function

```
TSharedPtr<IMenu> FSlateApplication::FindMenuInWidgetPath(const FWidgetPath & InWidgetPath) const
```

Возвращает результат MenuStack.FindMenuInWidgetPath с аргументами InWidgetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2385–2388

```
2387 Возвращает MenuStack.FindMenuInWidgetPath(InWidgetPath)
```

<a id="sym-1554399"></a>

## FSlateApplication::GetVisibleMenuWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2390 · function

```
TSharedPtr<SWindow> FSlateApplication::GetVisibleMenuWindow() const
```

Возвращает результат MenuStack.GetHostWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2390–2393

```
2392 Возвращает MenuStack.GetHostWindow()
```

<a id="sym-1554400"></a>

## FSlateApplication::GetMenuHostWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2395 · function

```
TSharedPtr<SWidget> FSlateApplication::GetMenuHostWidget() const
```

Возвращает результат MenuStack.GetHostWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2395–2398

```
2397 Возвращает MenuStack.GetHostWidget()
```

<a id="sym-1554401"></a>

## FSlateApplication::DismissAllMenus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2400 · function

```
void FSlateApplication::DismissAllMenus()
```

Передаёт управление MenuStack.DismissAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2400–2403

```
2402 Вызывает MenuStack.DismissAll()
```

<a id="sym-1554402"></a>

## FSlateApplication::DismissMenu

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2405 · function

```
void FSlateApplication::DismissMenu(const TSharedPtr<IMenu> & InFromMenu)
```

Передаёт управление MenuStack.DismissFrom с аргументами InFromMenu. Сам вызов записан как отдельная инструкция.

AST · строки 2405–2408

```
2407 Вызывает MenuStack.DismissFrom(InFromMenu)
```

<a id="sym-1554403"></a>

## FSlateApplication::DismissMenuByWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2410 · function

```
void FSlateApplication::DismissMenuByWidget(const TSharedRef<SWidget> & InWidgetInMenu)
```

AST · строки 2410–2421

```
2412 Объявляет — FWidgetPath WidgetPath;
2413 Если (GeneratePathToWidgetUnchecked(InWidgetInMenu, WidgetPath))
2415   Объявляет — TSharedPtr<IMenu> Menu = MenuStack.FindMenuInWidgetPath(WidgetPath);
2416   Если (Menu.IsValid())
2418     Вызывает MenuStack.DismissFrom(Menu)
```

<a id="sym-1554404"></a>

## FSlateApplication::RequestDestroyWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2423 · function

```
void FSlateApplication::RequestDestroyWindow(TSharedRef<SWindow> InWindowToDestroy)
```

AST · строки 2423–2457

```
2425 Вызывает ForEachUser([&InWindowToDestroy] (FSlateUser& User) { User.NotifyWindowDestroyed(InWindowToDestroy); })
2430 Ветка препроцессора — #if !WITH_EDITOR
2431   Вызывает UE_LOGF(LogSlate, Log, "Request Window '%ls' being destroyed", *InWindowToDestroy->GetTitle().ToString() )
2433 Операция — struct local { static void Helper( const TSharedRef<SWindow> WindowToDestroy, TArray< TSharedRef<SWindow> >& OutWindowDestroyQueue) { /** @return the list of this window's child windows */ TArray< TSharedRef<SWindow> >& ChildWindows = WindowToDestroy->GetChildWindows(); // Children need to be destroyed first. if( ChildWindows.Num() > 0 ) { for( int32 ChildIndex = 0; ChildIndex < ChildWindows.Num(); ++ChildIndex ) { // Recursively request that the window is destroyed which will also queue any children of children etc... Helper( ChildWindows[ ChildIndex ], OutWindowDestroyQueue ); } } OutWindowDestroyQueue.AddUnique( WindowToDestroy ); } }
2454 Вызывает local::Helper( InWindowToDestroy, WindowDestroyQueue )
2456 Вызывает DestroyWindowsImmediately()
```

<a id="sym-1554405"></a>

## FSlateApplication::RequestDestroyWindow::__anon109c44080f02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2425 · function

```
FSlateApplication::RequestDestroyWindow::__anon109c44080f02(FSlateUser& User)
```

Лямбда AST · строки 2425–2427

```
2425 Захват лямбды — [&InWindowToDestroy]
2426 Вызывает User.NotifyWindowDestroyed(InWindowToDestroy)
```

<a id="sym-1554406"></a>

## FSlateApplication::RequestDestroyWindow::local::Helper

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2435 · function

```
void FSlateApplication::RequestDestroyWindow::local::Helper(const TSharedRef<SWindow> WindowToDestroy,TArray<TSharedRef<SWindow>> & OutWindowDestroyQueue)
```

AST · строки 2435–2451

```
2438 Объявляет — TArray< TSharedRef<SWindow> >& ChildWindows = WindowToDestroy->GetChildWindows();
2441 Если ( ChildWindows.Num() > 0 )
2443   Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildWindows.Num(); ++ChildIndex )
2446     Вызывает Helper( ChildWindows[ ChildIndex ], OutWindowDestroyQueue )
2450 Вызывает OutWindowDestroyQueue.AddUnique( WindowToDestroy )
```

<a id="sym-1554407"></a>

## FSlateApplication::DestroyWindowImmediately

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2459 · function

```
void FSlateApplication::DestroyWindowImmediately(TSharedRef<SWindow> WindowToDestroy)
```

AST · строки 2459–2465

```
2462 Вызывает RequestDestroyWindow( WindowToDestroy )
2464 Вызывает DestroyWindowsImmediately()
```

<a id="sym-1554408"></a>

## FSlateApplication::ExternalModalStart

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2468 · function

```
void FSlateApplication::ExternalModalStart()
```

AST · строки 2468–2499

```
2470 Если ( NumExternalModalWindowsActive++ == 0 )
2473   Вызывает DismissAllMenus()
2476   Вызывает ForEachUser([](FSlateUser& User) { User.CloseTooltip(); })
2481   Вызывает Tick()
2482   Вызывает Renderer->Sync()
2484   Если ( ActiveModalWindows.Num() > 0 )
2487     Вызывает GetActiveModalWindow()->EnableWindow( false )
2489   Иначе
2492     Цикл — for( TArray< TSharedRef<SWindow> >::TIterator CurrentWindowIt( SlateWindows ); CurrentWindowIt; ++CurrentWindowIt )
2494       Объявляет — TSharedRef<SWindow> CurrentWindow = ( *CurrentWindowIt );
2495       Вызывает CurrentWindow->EnableWindow( false )
```

<a id="sym-1554409"></a>

## FSlateApplication::ExternalModalStart::__anon109c44081002

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2476 · function

```
FSlateApplication::ExternalModalStart::__anon109c44081002(FSlateUser& User)
```

Лямбда AST · строки 2476–2478

```
2476 Захват лямбды — []
2477 Вызывает User.CloseTooltip()
```

<a id="sym-1554410"></a>

## FSlateApplication::ExternalModalStop

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2502 · function

```
void FSlateApplication::ExternalModalStop()
```

AST · строки 2502–2522

```
2504 Вызывает check(NumExternalModalWindowsActive > 0)
2505 Если ( --NumExternalModalWindowsActive == 0 )
2507   Если ( ActiveModalWindows.Num() > 0 )
2510     Вызывает GetActiveModalWindow()->EnableWindow( true )
2512   Иначе
2515     Цикл — for( TArray< TSharedRef<SWindow> >::TIterator CurrentWindowIt( SlateWindows ); CurrentWindowIt; ++CurrentWindowIt )
2517       Объявляет — TSharedRef<SWindow> CurrentWindow = ( *CurrentWindowIt );
2518       Вызывает CurrentWindow->EnableWindow( true )
```

<a id="sym-1554411"></a>

## FSlateApplication::RegisterGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2524 · function

```
void FSlateApplication::RegisterGameViewport(TSharedRef<SViewport> InViewport)
```

AST · строки 2524–2539

```
2526 Вызывает RegisterViewport(InViewport)
2528 Ветка препроцессора — #if WITH_EDITOR
2529   Вызывает AllGameViewports.Add(InViewport)
2532 Если (GameViewportWidget != InViewport)
2534   Вызывает InViewport->SetActive(true)
2535   Записывает в GameViewportWidget значение InViewport
2538 Вызывает ActivateGameViewport()
```

<a id="sym-1554412"></a>

## FSlateApplication::RegisterViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2541 · function

```
void FSlateApplication::RegisterViewport(TSharedRef<SViewport> InViewport)
```

AST · строки 2541–2552

```
2543 Объявляет — TSharedPtr<SWindow> ParentWindow = FindWidgetWindow(InViewport);
2544 Если (ParentWindow.IsValid())
2546   Объявляет — TWeakPtr<ISlateViewport> SlateViewport = InViewport->GetViewportInterface();
2547   Если (ensure(SlateViewport.IsValid()))
2549     Вызывает ParentWindow->SetViewport(SlateViewport.Pin().ToSharedRef())
```

<a id="sym-1554413"></a>

## FSlateApplication::UnregisterGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2554 · function

```
void FSlateApplication::UnregisterGameViewport()
```

AST · строки 2554–2570

```
2556 Вызывает ResetToDefaultPointerInputSettings()
2558 Записывает в bIsFakingTouched значение false
2559 Записывает в bIsGameFakingTouch значение false
2561 Ветка препроцессора — #if WITH_EDITOR
2562   Вызывает AllGameViewports.Empty()
2565 Если (GameViewportWidget.IsValid())
2567   Вызывает GameViewportWidget.Pin()->SetActive(false)
2569 Вызывает GameViewportWidget.Reset()
```

<a id="sym-1554414"></a>

## FSlateApplication::RegisterVirtualWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2572 · function

```
void FSlateApplication::RegisterVirtualWindow(TSharedRef<SWindow> InWindow)
```

Передаёт управление SlateVirtualWindows.AddUnique с аргументами InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 2572–2575

```
2574 Вызывает SlateVirtualWindows.AddUnique(InWindow)
```

<a id="sym-1554415"></a>

## FSlateApplication::UnregisterVirtualWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2577 · function

```
void FSlateApplication::UnregisterVirtualWindow(TSharedRef<SWindow> InWindow)
```

Передаёт управление SlateVirtualWindows.Remove с аргументами InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 2577–2580

```
2579 Вызывает SlateVirtualWindows.Remove(InWindow)
```

<a id="sym-1554416"></a>

## FSlateApplication::FlushRenderState

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2582 · function

```
void FSlateApplication::FlushRenderState()
```

AST · строки 2582–2593

```
2584 Вызывает InvalidateAllWidgets(true)
2586 Если ( Renderer.IsValid() )
2591   Вызывает Renderer->ReleaseAccessedResources(/* Flush State */ true)
```

<a id="sym-1554417"></a>

## FSlateApplication::GetGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2595 · function

```
TSharedPtr<SViewport> FSlateApplication::GetGameViewport() const
```

Возвращает результат GameViewportWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2595–2598

```
2597 Возвращает GameViewportWidget.Pin()
```

<a id="sym-1554418"></a>

## FSlateApplication::GetUserIndexForMouse

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2600 · function

```
int32 FSlateApplication::GetUserIndexForMouse() const
```

Возвращает результат InputManager->GetUserIndexForMouse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2600–2603

```
2602 Возвращает InputManager->GetUserIndexForMouse()
```

<a id="sym-1554419"></a>

## FSlateApplication::GetUserIndexForKeyboard

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2605 · function

```
int32 FSlateApplication::GetUserIndexForKeyboard() const
```

Возвращает результат InputManager->GetUserIndexForKeyboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2605–2608

```
2607 Возвращает InputManager->GetUserIndexForKeyboard()
```

<a id="sym-1554420"></a>

## FSlateApplication::GetInputDeviceIdForMouse

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2610 · function

```
FInputDeviceId FSlateApplication::GetInputDeviceIdForMouse() const
```

Возвращает результат InputManager->GetInputDeviceIdForMouse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2610–2613

```
2612 Возвращает InputManager->GetInputDeviceIdForMouse()
```

<a id="sym-1554421"></a>

## FSlateApplication::GetInputDeviceIdForKeyboard

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2615 · function

```
FInputDeviceId FSlateApplication::GetInputDeviceIdForKeyboard() const
```

Возвращает результат InputManager->GetInputDeviceIdForKeyboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2615–2618

```
2617 Возвращает InputManager->GetInputDeviceIdForKeyboard()
```

<a id="sym-1554422"></a>

## FSlateApplication::GetUserIndexForController

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2620 · function

```
TOptional<int32> FSlateApplication::GetUserIndexForController(int32 ControllerId,FKey InKey) const
```

Возвращает результат InputManager->GetUserIndexForController с аргументами ControllerId, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2620–2623

```
2622 Возвращает InputManager->GetUserIndexForController(ControllerId, InKey)
```

<a id="sym-1554423"></a>

## FSlateApplication::GetUserIndexForController

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2625 · function

```
int32 FSlateApplication::GetUserIndexForController(int32 ControllerId) const
```

Возвращает результат InputManager->GetUserIndexForController с аргументами ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2625–2628

```
2627 Возвращает InputManager->GetUserIndexForController(ControllerId)
```

<a id="sym-1554424"></a>

## FSlateApplication::GetUserIndexForInputDevice

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2630 · function

```
TOptional<int32> FSlateApplication::GetUserIndexForInputDevice(FInputDeviceId InputDeviceId) const
```

Возвращает результат InputManager->GetUserIndexForInputDevice с аргументами InputDeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2630–2633

```
2632 Возвращает InputManager->GetUserIndexForInputDevice(InputDeviceId)
```

<a id="sym-1554425"></a>

## FSlateApplication::GetUserIndexForPlatformUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2635 · function

```
TOptional<int32> FSlateApplication::GetUserIndexForPlatformUser(FPlatformUserId PlatformUser) const
```

Возвращает результат InputManager->GetUserIndexForPlatformUser с аргументами PlatformUser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2635–2638

```
2637 Возвращает InputManager->GetUserIndexForPlatformUser(PlatformUser)
```

<a id="sym-1554426"></a>

## FSlateApplication::SetInputManager

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2640 · function

```
void FSlateApplication::SetInputManager(TSharedRef<ISlateInputManager> InInputManager)
```

Выполняет присваивание InputManager из InInputManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2640–2644

```
2643 Записывает в InputManager значение InInputManager
```

<a id="sym-1554427"></a>

## FSlateApplication::SetUserFocusToGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2646 · function

```
void FSlateApplication::SetUserFocusToGameViewport(uint32 UserIndex,EFocusCause ReasonFocusIsChanging)
```

AST · строки 2646–2653

```
2648 Объявляет — TSharedPtr<SViewport> CurrentGameViewportWidget = GameViewportWidget.Pin();
2649 Если (CurrentGameViewportWidget.IsValid())
2651   Вызывает SetUserFocus(UserIndex, CurrentGameViewportWidget, ReasonFocusIsChanging)
```

<a id="sym-1554428"></a>

## FSlateApplication::SetAllUserFocusToGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2655 · function

```
void FSlateApplication::SetAllUserFocusToGameViewport(EFocusCause ReasonFocusIsChanging)
```

AST · строки 2655–2666

```
2657 Объявляет — TSharedPtr< SViewport > CurrentGameViewportWidget = GameViewportWidget.Pin();
2659 Если (CurrentGameViewportWidget.IsValid())
2661   Объявляет — FWidgetPath PathToWidget;
2662   Вызывает FSlateWindowHelper::FindPathToWidget(SlateWindows, CurrentGameViewportWidget.ToSharedRef(), /*OUT*/ PathToWidget)
2664   Вызывает SetAllUserFocus(PathToWidget, ReasonFocusIsChanging)
```

<a id="sym-1554429"></a>

## FSlateApplication::ActivateGameViewport

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2668 · function

```
void FSlateApplication::ActivateGameViewport()
```

AST · строки 2668–2696

```
2671 Если (bAppIsActive && GameViewportWidget.IsValid())
2673   Объявляет — TSharedRef<SViewport> GameViewportWidgetRef = GameViewportWidget.Pin().ToSharedRef();
2675   Объявляет — FWidgetPath PathToViewport;
2677   Если (FSlateWindowHelper::FindPathToWidget(SlateWindows, GameViewportWidgetRef, PathToViewport, EVisibility::All))
2679     Объявляет — TSharedRef<SWindow> Window = PathToViewport.GetWindow();
2685     Вызывает Window->GetNativeWindow()->SetWindowFocus()
2688     Объявляет — FWindowActivateEvent ActivateEvent(FWindowActivateEvent::EA_Activate, Window);
2689     Объявляет — FReply ViewportActivatedReply = GameViewportWidgetRef->OnViewportActivated(ActivateEvent);
2690     Если (ViewportActivatedReply.IsEventHandled())
2692       Вызывает ProcessReply(PathToViewport, ViewportActivatedReply, nullptr, nullptr)
```

<a id="sym-1554430"></a>

## FSlateApplication::GetTransformFullscreenMouseInput

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2698 · function

```
bool FSlateApplication::GetTransformFullscreenMouseInput() const
```

AST · строки 2698–2701

```
2700 Возвращает TransformFullscreenMouseInput
```

<a id="sym-1554431"></a>

## FSlateApplication::TryDumpNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2704 · function

```
void FSlateApplication::TryDumpNavigationConfig(TSharedPtr<FNavigationConfig> InNavigationConfig) const
```

AST · строки 2704–2718

```
2706 Если (GSlateTraceNavigationConfig && InNavigationConfig)
2708   Вызывает UE_LOGF(LogSlate, Log, "Navigation Config Change:\n%ls", *InNavigationConfig->ToString())
2710   Объявляет — const uint32 DumpCallstackSize = 65535;
2711   Объявляет — ANSICHAR DumpCallstack[DumpCallstackSize] = { 0 };
2712   Объявляет — FString ScriptStack = FFrame::GetScriptCallstack(true /* bReturnEmpty */);
2713   Вызывает FPlatformStackWalk::StackWalkAndDump(DumpCallstack, DumpCallstackSize, 0)
2714   Вызывает UE_LOGF(LogSlate, Log, "--- Navigation Config Changing Callstack ---")
2715   Вызывает UE_LOGF(LogSlate, Log, "Script Stack:\n%ls", *ScriptStack)
2716   Вызывает UE_LOGF(LogSlate, Log, "Callstack:\n%ls", ANSI_TO_TCHAR(DumpCallstack))
```

<a id="sym-1554432"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2721 · function

```
bool FSlateApplication::SetUserFocus(uint32 UserIndex,const TSharedPtr<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging)
```

AST · строки 2721–2747

```
2723 Объявляет — TSharedPtr<FSlateUser> CurrentUser = GetUser(UserIndex);
2724 Если (ensureMsgf(WidgetToFocus.IsValid(), TEXT("Attempting to focus an invalid widget. If your intent is to clear focus use ClearUserFocus()")) && CurrentUser)
2726   Объявляет — FWidgetPath PathToWidget;
2727   Объявляет — const bool bFound = FSlateWindowHelper::FindPathToWidget(SlateWindows, WidgetToFocus.ToSharedRef(), /*OUT*/ PathToWidget);
2728   Если (bFound)
2730     Возвращает SetUserFocus(*CurrentUser, PathToWidget, ReasonFocusIsChanging)
2732   Иначе
2734     Объявляет — const bool bFoundVirtual = FSlateWindowHelper::FindPathToWidget(SlateVirtualWindows, WidgetToFocus.ToSharedRef(), /*OUT*/ PathToWidget);
2735     Если (bFoundVirtual)
2737       Возвращает SetUserFocus(*CurrentUser, PathToWidget, ReasonFocusIsChanging)
2742 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
2743   Вызывает FSlateDebugging::BroadcastWarning(NSLOCTEXT("SlateDebugging", "SetUserFocusFailed", "Attempting to focus a widget that isn't in the tree and visible. If your intent is to clear focus use ClearUserFocus()"), WidgetToFocus)
2746 Возвращает false
```

<a id="sym-1554433"></a>

## FSlateApplication::SetAllUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2749 · function

```
void FSlateApplication::SetAllUserFocus(const TSharedPtr<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging)
```

AST · строки 2749–2768

```
2751 Объявляет — const bool bValidWidget = WidgetToFocus.IsValid();
2752 Вызывает ensureMsgf(bValidWidget, TEXT("Attempting to focus an invalid widget. If your intent is to clear focus use ClearAllUserFocus()"))
2753 Если (bValidWidget)
2755   Объявляет — FWidgetPath PathToWidget;
2756   Объявляет — const bool bFound = FSlateWindowHelper::FindPathToWidget(SlateWindows, WidgetToFocus.ToSharedRef(), /*OUT*/ PathToWidget);
2757   Если (bFound)
2759     Вызывает SetAllUserFocus(PathToWidget, ReasonFocusIsChanging)
2761   Иначе
2763     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
2764       Вызывает FSlateDebugging::BroadcastWarning(NSLOCTEXT("SlateDebugging", "SetUserFocusFailedAll", "Attempting to focus a widget that isn't in the tree and visible. If your intent is to clear focus use ClearUserFocus()"), WidgetToFocus)
```

<a id="sym-1554434"></a>

## FSlateApplication::GetUserFocusedWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2770 · function

```
TSharedPtr<SWidget> FSlateApplication::GetUserFocusedWidget(uint32 UserIndex) const
```

AST · строки 2770–2774

```
2772 Объявляет — TSharedPtr<const FSlateUser> User = GetUser(UserIndex);
2773 Возвращает User ? User->GetFocusedWidget() : TSharedPtr<SWidget>()
```

<a id="sym-1554435"></a>

## FSlateApplication::ClearUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2776 · function

```
void FSlateApplication::ClearUserFocus(uint32 UserIndex,EFocusCause ReasonFocusIsChanging)
```

AST · строки 2776–2779

```
2778 Вызывает SetUserFocus(UserIndex, FWidgetPath(), ReasonFocusIsChanging)
```

<a id="sym-1554436"></a>

## FSlateApplication::ClearAllUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2781 · function

```
void FSlateApplication::ClearAllUserFocus(EFocusCause ReasonFocusIsChanging)
```

AST · строки 2781–2784

```
2783 Вызывает SetAllUserFocus(FWidgetPath(), ReasonFocusIsChanging)
```

<a id="sym-1554437"></a>

## FSlateApplication::SetPendingNavigationContext

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2786 · function

```
void FSlateApplication::SetPendingNavigationContext(uint32 UserIndex,TSharedPtr<ISlateMetaData> InContext)
```

AST · строки 2786–2789

```
2788 Вызывает PendingNavigationContexts.Add(UserIndex, MoveTemp(InContext))
```

<a id="sym-1554438"></a>

## FSlateApplication::ClearPendingNavigationContext

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2791 · function

```
void FSlateApplication::ClearPendingNavigationContext(uint32 UserIndex)
```

Передаёт управление PendingNavigationContexts.Remove с аргументами UserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2791–2794

```
2793 Вызывает PendingNavigationContexts.Remove(UserIndex)
```

<a id="sym-1554439"></a>

## FSlateApplication::SetKeyboardFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2796 · function

```
bool FSlateApplication::SetKeyboardFocus(const TSharedPtr<SWidget> & OptionalWidgetToFocus,EFocusCause ReasonFocusIsChanging)
```

AST · строки 2796–2799

```
2798 Возвращает SetUserFocus(GetUserIndexForKeyboard(), OptionalWidgetToFocus, ReasonFocusIsChanging)
```

<a id="sym-1554440"></a>

## FSlateApplication::ClearKeyboardFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2801 · function

```
void FSlateApplication::ClearKeyboardFocus(const EFocusCause ReasonFocusIsChanging)
```

AST · строки 2801–2804

```
2803 Вызывает SetUserFocus(GetUserIndexForKeyboard(), FWidgetPath(), ReasonFocusIsChanging)
```

<a id="sym-1554441"></a>

## FSlateApplication::GetCurrentDebugContextWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2806 · function

```
TSharedPtr<SWidget> FSlateApplication::GetCurrentDebugContextWidget() const
```

Возвращает результат CurrentDebugContextWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2806–2809

```
2808 Возвращает CurrentDebugContextWidget.Pin()
```

<a id="sym-1554442"></a>

## FSlateApplication::ResetToDefaultInputSettings

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2811 · function

```
void FSlateApplication::ResetToDefaultInputSettings()
```

AST · строки 2811–2815

```
2813 Вызывает ProcessReply(FWidgetPath(), FReply::Handled().ClearUserFocus(true), nullptr, nullptr)
2814 Вызывает ResetToDefaultPointerInputSettings()
```

<a id="sym-1554443"></a>

## FSlateApplication::ResetToDefaultPointerInputSettings

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2817 · function

```
void FSlateApplication::ResetToDefaultPointerInputSettings()
```

AST · строки 2817–2831

```
2822 Вызывает ForEachUser([this](FSlateUser& User) { for (const FWidgetPath& CaptorPath : User.GetCaptorPaths()) { ProcessReply(CaptorPath, FReply::Handled().ReleaseMouseCapture(), nullptr, nullptr); } User.GetCursor()->SetType(EMouseCursor::Default); })
2830 Вызывает ProcessReply(FWidgetPath(), FReply::Handled().ReleaseMouseLock(), nullptr, nullptr)
```

<a id="sym-1554444"></a>

## FSlateApplication::ResetToDefaultPointerInputSettings::__anon109c44081102

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2822 · function

```
FSlateApplication::ResetToDefaultPointerInputSettings::__anon109c44081102(FSlateUser& User)
```

Лямбда AST · строки 2822–2828

```
2822 Захват лямбды — [this]
2823 Перебор — for (const FWidgetPath& CaptorPath : User.GetCaptorPaths())
2825   Вызывает ProcessReply(CaptorPath, FReply::Handled().ReleaseMouseCapture(), nullptr, nullptr)
2827 Вызывает User.GetCursor()->SetType(EMouseCursor::Default)
```

<a id="sym-1554445"></a>

## FSlateApplication::GetMouseCaptureWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2833 · function

```
void * FSlateApplication::GetMouseCaptureWindow() const
```

Возвращает результат PlatformApplication->GetCapture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2833–2836

```
2835 Возвращает PlatformApplication->GetCapture()
```

<a id="sym-1554446"></a>

## FSlateApplication::ReleaseMouseCapture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2838 · function

```
void FSlateApplication::ReleaseMouseCapture()
```

Передаёт управление ReleaseAllPointerCapture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2838–2841

```
2840 Вызывает ReleaseAllPointerCapture()
```

<a id="sym-1554447"></a>

## FSlateApplication::ReleaseAllPointerCapture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2843 · function

```
void FSlateApplication::ReleaseAllPointerCapture()
```

AST · строки 2843–2846

```
2845 Вызывает ForEachUser([](FSlateUser& User) { User.ReleaseAllCapture(); })
```

<a id="sym-1554448"></a>

## FSlateApplication::ReleaseAllPointerCapture::__anon109c44081202

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2845 · function

```
FSlateApplication::ReleaseAllPointerCapture::__anon109c44081202(FSlateUser& User)
```

Лямбда AST · строки 2845–2845

```
2845 Захват лямбды — []
2845 Вызывает User.ReleaseAllCapture()
```

<a id="sym-1554449"></a>

## FSlateApplication::ReleaseAllPointerCapture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2848 · function

```
void FSlateApplication::ReleaseAllPointerCapture(int32 UserIndex)
```

AST · строки 2848–2854

```
2850 Если (TSharedPtr<FSlateUser> User = GetUser(UserIndex))
2852   Вызывает User->ReleaseAllCapture()
```

<a id="sym-1554450"></a>

## FSlateApplication::ReleaseMouseCaptureForUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2856 · function

```
void FSlateApplication::ReleaseMouseCaptureForUser(int32 UserIndex)
```

Передаёт управление ReleaseAllPointerCapture с аргументами UserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2856–2859

```
2858 Вызывает ReleaseAllPointerCapture(UserIndex)
```

<a id="sym-1554451"></a>

## FSlateApplication::RegisterOnWindowActionNotification

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2861 · function

```
FDelegateHandle FSlateApplication::RegisterOnWindowActionNotification(const FOnWindowAction & Notification)
```

AST · строки 2861–2865

```
2863 Вызывает OnWindowActionNotifications.Add(Notification)
2864 Возвращает OnWindowActionNotifications.Last().GetHandle()
```

<a id="sym-1554452"></a>

## FSlateApplication::UnregisterOnWindowActionNotification

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2867 · function

```
void FSlateApplication::UnregisterOnWindowActionNotification(FDelegateHandle Handle)
```

AST · строки 2867–2880

```
2869 Цикл — for (int32 Index = 0; Index < OnWindowActionNotifications.Num();)
2871   Если (OnWindowActionNotifications[Index].GetHandle() == Handle)
2873     Вызывает OnWindowActionNotifications.RemoveAtSwap(Index)
2875   Иначе
2877     Операция — Index++
```

<a id="sym-1554453"></a>

## FSlateApplication::FindBestParentWindowForDialogs

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2882 · function

```
TSharedPtr<SWindow> FSlateApplication::FindBestParentWindowForDialogs(const TSharedPtr<SWidget> & InWidget,const ESlateParentWindowSearchMethod InParentWindowSearchMethod)
```

AST · строки 2882–2910

```
2884 Объявляет — TSharedPtr<SWindow> ParentWindow = ( InWidget.IsValid() ) ? FindWidgetWindow(InWidget.ToSharedRef()) : TSharedPtr<SWindow>();
2886 Если ( !ParentWindow.IsValid() )
2889   Объявляет — TSharedPtr<SWindow> ActiveTopWindow = GetActiveTopLevelWindow();
2890   Если ( ActiveTopWindow.IsValid() && ActiveTopWindow->IsRegularWindow() && InParentWindowSearchMethod == ESlateParentWindowSearchMethod::ActiveWindow )
2892     Записывает в ParentWindow значение ActiveTopWindow
2894   Иначе
2898     Перебор — for ( TSharedPtr<SWindow> SlateWindow : SlateWindows )
2900       Если ( SlateWindow->IsVisible() && SlateWindow->IsRegularWindow() )
2902         Записывает в ParentWindow значение SlateWindow
2903         Выходит из ближайшего цикла или switch — break;
2909 Возвращает ParentWindow
```

<a id="sym-1554454"></a>

## FSlateApplication::FindBestParentWindowHandleForDialogs

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2912 · function

```
const void * FSlateApplication::FindBestParentWindowHandleForDialogs(const TSharedPtr<SWidget> & InWidget,const ESlateParentWindowSearchMethod InParentWindowSearchMethod)
```

AST · строки 2912–2923

```
2914 Объявляет — TSharedPtr<SWindow> ParentWindow = FindBestParentWindowForDialogs(InWidget, InParentWindowSearchMethod);
2916 Объявляет — const void* ParentWindowWindowHandle = nullptr;
2917 Если ( ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid() )
2919   Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
2922 Возвращает ParentWindowWindowHandle
```

<a id="sym-1554455"></a>

## FSlateApplication::GetCurrentDrawId

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2925 · function

```
uint32 FSlateApplication::GetCurrentDrawId() const
```

AST · строки 2925–2928

```
2927 Возвращает DrawId
```

<a id="sym-1554456"></a>

## FSlateApplication::GetPressedMouseButtons

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2930 · function

```
const TSet<FKey> & FSlateApplication::GetPressedMouseButtons() const
```

Границы Ctags · строки 2930–2933

```
2932 Возвращает PressedMouseButtons
```

<a id="sym-1554457"></a>

## FSlateApplication::GetActiveTopLevelWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2935 · function

```
TSharedPtr<SWindow> FSlateApplication::GetActiveTopLevelWindow() const
```

Возвращает результат ActiveTopLevelWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2935–2938

```
2937 Возвращает ActiveTopLevelWindow.Pin()
```

<a id="sym-1554458"></a>

## FSlateApplication::GetActiveTopLevelRegularWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2940 · function

```
TSharedPtr<SWindow> FSlateApplication::GetActiveTopLevelRegularWindow() const
```

AST · строки 2940–2949

```
2942 Объявляет — TSharedPtr<SWindow> ActiveWindow = ActiveTopLevelWindow.Pin();
2943 Цикл с условием — while (ActiveWindow && !ActiveWindow->IsRegularWindow())
2945   Записывает в ActiveWindow значение ActiveWindow->GetParentWindow()
2948 Возвращает ActiveWindow
```

<a id="sym-1554459"></a>

## FSlateApplication::GetActiveModalWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2951 · function

```
TSharedPtr<SWindow> FSlateApplication::GetActiveModalWindow() const
```

AST · строки 2951–2954

```
2953 Возвращает (ActiveModalWindows.Num() > 0) ? ActiveModalWindows.Last() : nullptr
```

<a id="sym-1554460"></a>

## FSlateApplication::SetKeyboardFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2956 · function

```
bool FSlateApplication::SetKeyboardFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 2956–2959

```
2958 Возвращает SetUserFocus(GetUserIndexForKeyboard(), InFocusPath, InCause)
```

<a id="sym-1554461"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2961 · function

```
bool FSlateApplication::SetUserFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 2961–2965

```
2963 Объявляет — TSharedPtr<FSlateUser> User = GetUser(InUserIndex);
2964 Возвращает User && SetUserFocus(*User, InFocusPath, InCause)
```

<a id="sym-1554462"></a>

## FSlateApplication::SetUserFocusAllowingDescendantFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2967 · function

```
bool FSlateApplication::SetUserFocusAllowingDescendantFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 2967–2982

```
2969 Если (TSharedPtr<FSlateUser> User = GetUser(InUserIndex))
2971   Объявляет — const TSharedRef<SWidget>& FocusWidget = InFocusPath.Widgets.Last().Widget;
2972   Если (User->GetWeakFocusPath().ContainsWidget(&FocusWidget.Get()))
2975     Возвращает true
2978   Возвращает SetUserFocus(*User, InFocusPath, InCause)
2981 Возвращает false
```

<a id="sym-1554463"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 2984 · function

```
bool FSlateApplication::SetUserFocus(FSlateUser & User,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 2984–3181

```
2986 Если (InFocusPath.IsValid())
2988   Объявляет — TSharedRef<SWindow> Window = InFocusPath.GetWindow();
2991   Если (IsWindowHousingInteractiveTooltip(Window))
2993     Возвращает false
2996   Если (ActiveModalWindows.Num() != 0 && !(Window->IsDescendantOf(GetActiveModalWindow()) || ActiveModalWindows.Top() == Window))
2998     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
2999       Вызывает FSlateDebugging::BroadcastWarning(NSLOCTEXT("SlateDebugging", "SetUserFocusInvalidWindowFailed", "Ignoring SetUserFocus because it's not an active modal Window"), Window)
3001     Вызывает UE_LOGF(LogSlate, Warning, "Ignoring SetUserFocus because it's not an active modal Window (user %i not set to %ls.", User.GetUserIndex(), *InFocusPath.GetLastWidget()->ToString())
3002     Возвращает false
3006 Объявляет — TSharedPtr<IWidgetReflector> WidgetReflector = WidgetReflectorPtr.Pin();
3007 Объявляет — const bool bReflectorShowingFocus = WidgetReflector.IsValid() && WidgetReflector->IsShowingFocus();
3010 Объявляет — const FWeakWidgetPath OldFocusedWidgetPath = User.GetWeakFocusPath();
3011 Объявляет — TSharedPtr<SWidget> OldFocusedWidget = OldFocusedWidgetPath.IsValid() ? OldFocusedWidgetPath.GetLastWidget().Pin() : TSharedPtr< SWidget >();
3014 Объявляет — FWidgetPath NewFocusedWidgetPath;
3015 Объявляет — TSharedPtr<SWidget> NewFocusedWidget;
3017 Если (InFocusPath.IsValid())
3021   Цикл — for (int32 WidgetIndex = InFocusPath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
3023     Объявляет — const FArrangedWidget& WidgetToFocus = InFocusPath.Widgets[WidgetIndex];
3026     Если (WidgetToFocus.Widget->SupportsKeyboardFocus())
3029       Если (WidgetToFocus.Widget == OldFocusedWidget)
3032         Возвращает false
3034       Записывает в NewFocusedWidget значение WidgetToFocus.Widget
3035       Записывает в NewFocusedWidgetPath значение InFocusPath.GetPathDownTo(NewFocusedWidget.ToSharedRef())
3036       Выходит из ближайшего цикла или switch — break;
3041 Вызывает User.IncrementFocusVersion()
3042 Объявляет — int32 CurrentFocusVersion = User.GetFocusVersion();
3044 Объявляет — FFocusEvent FocusEvent(InCause, User.GetUserIndex());
3046 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3047   Вызывает FSlateDebugging::BroadcastFocusChanging(FocusEvent, OldFocusedWidgetPath, OldFocusedWidget, NewFocusedWidgetPath, NewFocusedWidget)
3049 Вызывает FocusChangingDelegate.Broadcast(FocusEvent, OldFocusedWidgetPath, OldFocusedWidget, NewFocusedWidgetPath, NewFocusedWidget)
3052 Если (OldFocusedWidgetPath.IsValid())
3054   Объявляет — FScopedSwitchWorldHack SwitchWorld(OldFocusedWidgetPath.Window.Pin());
3056   Цикл — for (int32 ChildIndex = 0; ChildIndex < OldFocusedWidgetPath.Widgets.Num(); ++ChildIndex)
3058     Объявляет — TSharedPtr<SWidget> SomeWidget = OldFocusedWidgetPath.Widgets[ChildIndex].Pin();
3059     Если (SomeWidget.IsValid())
3061       Вызывает SomeWidget->OnFocusChanging(OldFocusedWidgetPath, NewFocusedWidgetPath, FocusEvent)
3064       Если ( CurrentFocusVersion != User.GetFocusVersion())
3066         Возвращает false
3073 Если (NewFocusedWidgetPath.IsValid())
3075   Объявляет — FScopedSwitchWorldHack SwitchWorld(NewFocusedWidgetPath.GetWindow());
3077   Цикл — for (int32 ChildIndex = 0; ChildIndex < NewFocusedWidgetPath.Widgets.Num(); ++ChildIndex)
3079     Объявляет — TSharedPtr<SWidget> SomeWidget = NewFocusedWidgetPath.Widgets[ChildIndex].Widget;
3080     Если (SomeWidget.IsValid())
3082       Вызывает SomeWidget->OnFocusChanging(OldFocusedWidgetPath, NewFocusedWidgetPath, FocusEvent)
3085       Если ( CurrentFocusVersion != User.GetFocusVersion())
3087         Возвращает false
3096 Объявляет — bool ShowFocus = false;
3097 Если (NewFocusedWidgetPath.IsValid())
3099   Записывает в ShowFocus значение InCause == EFocusCause::Navigation
3100   Цикл — for (int32 WidgetIndex = NewFocusedWidgetPath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
3102     Объявляет — TOptional<bool> QueryShowFocus = NewFocusedWidgetPath.Widgets[WidgetIndex].Widget->OnQueryShowFocus(InCause);
3103     Если ( QueryShowFocus.IsSet())
3105       Записывает в ShowFocus значение QueryShowFocus.GetValue()
3106       Выходит из ближайшего цикла или switch — break;
3112 Вызывает User.SetFocusPath(NewFocusedWidgetPath, InCause, ShowFocus)
3115 Если (OldFocusedWidget.IsValid())
3118   Объявляет — FScopedSwitchWorldHack SwitchWorld(OldFocusedWidgetPath.Window.Pin());
3120   Ветка препроцессора — #if PLATFORM_UI_NEEDS_FOCUS_OUTLINES
3121     Если (OldFocusedWidget->CanSupportFocus() && OldFocusedWidget->SupportsKeyboardFocus())
3123       Вызывает OldFocusedWidget->Invalidate(EInvalidateWidgetReason::Paint)
3126   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3127     Вызывает FSlateDebugging::BroadcastFocusLost(FocusEvent, OldFocusedWidgetPath, OldFocusedWidget, NewFocusedWidgetPath, NewFocusedWidget)
3131   Вызывает OldFocusedWidget->OnFocusLost(FocusEvent)
3132   Ветка препроцессора — #if WITH_ACCESSIBILITY
3133     Вызывает GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(OldFocusedWidget.ToSharedRef(), EAccessibleEvent::FocusChange, true, false, User.GetUserIndex()))
3137 Ветка препроцессора — #if SLATE_HAS_WIDGET_REFLECTOR
3138   Если (bReflectorShowingFocus)
3140     Вызывает WidgetReflector->SetWidgetsToVisualize(NewFocusedWidgetPath)
3145 Если (NewFocusedWidget.IsValid())
3147   Объявляет — TSharedPtr<SWindow> FocusedWindow = NewFocusedWidgetPath.GetWindow();
3150   Объявляет — FScopedSwitchWorldHack SwitchWorld(FocusedWindow);
3153   Записывает в ActiveTopLevelWindow значение FocusedWindow
3155   Объявляет — const FArrangedWidget& WidgetToFocus = NewFocusedWidgetPath.Widgets.Last();
3157   Ветка препроцессора — #if PLATFORM_UI_NEEDS_FOCUS_OUTLINES
3158     Если (NewFocusedWidget->CanSupportFocus() && NewFocusedWidget->SupportsKeyboardFocus())
3160       Вызывает NewFocusedWidget->Invalidate(EInvalidateWidgetReason::Paint)
3163   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3164     Вызывает FSlateDebugging::BroadcastFocusReceived(FocusEvent, OldFocusedWidgetPath, OldFocusedWidget, NewFocusedWidgetPath, NewFocusedWidget)
3167   Объявляет — FReply Reply = NewFocusedWidget->OnFocusReceived(WidgetToFocus.Geometry, FocusEvent);
3168   Если (Reply.IsEventHandled())
3170     Вызывает ProcessReply(InFocusPath, Reply, nullptr, nullptr, User.GetUserIndex())
3173   Вызывает GetRelevantNavConfig(User.GetUserIndex())->OnNavigationChangedFocus(OldFocusedWidget, NewFocusedWidget, FocusEvent)
3175   Ветка препроцессора — #if WITH_ACCESSIBILITY
3176     Вызывает GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(NewFocusedWidget.ToSharedRef(), EAccessibleEvent::FocusChange, false, true, User.GetUserIndex()))
3180 Возвращает true
```

<a id="sym-1554464"></a>

## FSlateApplication::SetAllUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3184 · function

```
void FSlateApplication::SetAllUserFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 3184–3200

```
3186 Вызывает ForEachUser([&] (FSlateUser& User) { SetUserFocus(User, InFocusPath, InCause); })
3191 Если (InFocusPath.IsValid())
3193   Записывает в LastAllUsersFocusWidget значение InFocusPath.GetLastWidget()
3195 Иначе
3197   Вызывает LastAllUsersFocusWidget.Reset()
3199 Записывает в LastAllUsersFocusCause значение InCause
```

<a id="sym-1554465"></a>

## FSlateApplication::SetAllUserFocus::__anon109c44081302

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3186 · function

```
FSlateApplication::SetAllUserFocus::__anon109c44081302(FSlateUser& User)
```

Лямбда AST · строки 3186–3188

```
3186 Захват лямбды — [&]
3187 Вызывает SetUserFocus(User, InFocusPath, InCause)
```

<a id="sym-1554466"></a>

## FSlateApplication::SetAllUserFocusAllowingDescendantFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3202 · function

```
void FSlateApplication::SetAllUserFocusAllowingDescendantFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

AST · строки 3202–3216

```
3204 Объявляет — const TSharedRef<SWidget>& FocusWidget = InFocusPath.Widgets.Last().Widget;
3206 Вызывает ForEachUser([&] (FSlateUser& User) { if (!User.GetWeakFocusPath().ContainsWidget(&FocusWidget.Get())) { SetUserFocus(User, InFocusPath, InCause); } })
3214 Записывает в LastAllUsersFocusWidget значение FocusWidget
3215 Записывает в LastAllUsersFocusCause значение InCause
```

<a id="sym-1554467"></a>

## FSlateApplication::SetAllUserFocusAllowingDescendantFocus::__anon109c44081402

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3206 · function

```
FSlateApplication::SetAllUserFocusAllowingDescendantFocus::__anon109c44081402(FSlateUser& User)
```

Лямбда AST · строки 3206–3211

```
3206 Захват лямбды — [&]
3207 Если (!User.GetWeakFocusPath().ContainsWidget(&FocusWidget.Get()))
3209   Вызывает SetUserFocus(User, InFocusPath, InCause)
```

<a id="sym-1554468"></a>

## FSlateApplication::GetModifierKeys

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3218 · function

```
FModifierKeysState FSlateApplication::GetModifierKeys() const
```

Возвращает результат PlatformApplication->GetModifierKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3218–3221

```
3220 Возвращает PlatformApplication->GetModifierKeys()
```

<a id="sym-1554469"></a>

## FSlateApplication::OnShutdown

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3224 · function

```
void FSlateApplication::OnShutdown()
```

Передаёт управление CloseAllWindowsImmediately без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3224–3227

```
3226 Вызывает CloseAllWindowsImmediately()
```

<a id="sym-1554470"></a>

## FSlateApplication::CloseAllWindowsImmediately

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3229 · function

```
void FSlateApplication::CloseAllWindowsImmediately()
```

AST · строки 3229–3246

```
3231 Вызывает ForEachUser([](FSlateUser& User) { User.ResetDragDropContent(); User.ResetTooltipWindow(); })
3239 Цикл — for (int32 WindowIndex = SlateWindows.Num() -1; WindowIndex >= 0; --WindowIndex)
3242   Вызывает RequestDestroyWindow(SlateWindows[WindowIndex])
3245 Вызывает DestroyWindowsImmediately()
```

<a id="sym-1554471"></a>

## FSlateApplication::CloseAllWindowsImmediately::__anon109c44081502

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3231 · function

```
FSlateApplication::CloseAllWindowsImmediately::__anon109c44081502(FSlateUser& User)
```

Лямбда AST · строки 3231–3234

```
3231 Захват лямбды — []
3232 Вызывает User.ResetDragDropContent()
3233 Вызывает User.ResetTooltipWindow()
```

<a id="sym-1554472"></a>

## FSlateApplication::DestroyWindowsImmediately

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3248 · function

```
void FSlateApplication::DestroyWindowsImmediately()
```

AST · строки 3248–3290

```
3255 Цикл с условием — while ( WindowDestroyQueue.Num() > 0 )
3257   Объявляет — TSharedRef<SWindow> CurrentWindow = WindowDestroyQueue[0];
3258   Вызывает WindowDestroyQueue.Remove(CurrentWindow)
3259   Если ( ActiveModalWindows.Num() > 0 && ActiveModalWindows.Contains( CurrentWindow ) )
3261     Вызывает ActiveModalWindows.Remove( CurrentWindow )
3263     Если ( ActiveModalWindows.Num() > 0 )
3266       Вызывает GetActiveModalWindow()->EnableWindow( true )
3268     Иначе
3271       Цикл — for ( TArray< TSharedRef<SWindow> >::TConstIterator SlateWindowIter( SlateWindows ); SlateWindowIter; ++SlateWindowIter )
3274         Вызывает (*SlateWindowIter)->EnableWindow( true )
3278       Вызывает ModalWindowStackEndedDelegate.ExecuteIfBound()
3283   Вызывает MenuStack.OnWindowDestroyed(CurrentWindow)
3286   Вызывает PrivateDestroyWindow( CurrentWindow )
3289 Вызывает WindowDestroyQueue.Empty()
```

<a id="sym-1554473"></a>

## FSlateApplication::SetExitRequestedHandler

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3293 · function

```
void FSlateApplication::SetExitRequestedHandler(const FSimpleDelegate & OnExitRequestedHandler)
```

Выполняет присваивание OnExitRequested из OnExitRequestedHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3293–3296

```
3295 Записывает в OnExitRequested значение OnExitRequestedHandler
```

<a id="sym-1554474"></a>

## FSlateApplication::GeneratePathToWidgetUnchecked

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3299 · function

```
bool FSlateApplication::GeneratePathToWidgetUnchecked(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter) const
```

AST · строки 3299–3307

```
3301 Если ( !FSlateWindowHelper::FindPathToWidget(SlateWindows, InWidget, OutWidgetPath, VisibilityFilter) )
3303   Возвращает FSlateWindowHelper::FindPathToWidget(SlateVirtualWindows, InWidget, OutWidgetPath, VisibilityFilter)
3306 Возвращает true
```

<a id="sym-1554475"></a>

## FSlateApplication::GeneratePathToWidgetChecked

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3310 · function

```
void FSlateApplication::GeneratePathToWidgetChecked(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter) const
```

AST · строки 3310–3317

```
3312 Если ( !FSlateWindowHelper::FindPathToWidget(SlateWindows, InWidget, OutWidgetPath, VisibilityFilter) )
3314   Объявляет — const bool bWasFound = FSlateWindowHelper::FindPathToWidget(SlateVirtualWindows, InWidget, OutWidgetPath, VisibilityFilter);
3315   Вызывает check(bWasFound)
```

<a id="sym-1554476"></a>

## FSlateApplication::FindWidgetWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3320 · function

```
TSharedPtr<SWindow> FSlateApplication::FindWidgetWindow(TSharedRef<const SWidget> InWidget) const
```

AST · строки 3320–3334

```
3322 Объявляет — TSharedPtr<SWidget> TestWidget = ConstCastSharedRef<SWidget>(InWidget);
3323 Цикл с условием — while (TestWidget.IsValid())
3325   Если (TestWidget->Advanced_IsWindow())
3327     Возвращает StaticCastSharedPtr<SWindow>(TestWidget)
3330   Записывает в TestWidget значение TestWidget->GetParentWidget()
3331 Операция — ;
3333 Возвращает nullptr
```

<a id="sym-1554477"></a>

## FSlateApplication::FindWidgetWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3337 · function

```
TSharedPtr<SWindow> FSlateApplication::FindWidgetWindow(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath) const
```

AST · строки 3337–3349

```
3340 Если ( !FSlateWindowHelper::FindPathToWidget(SlateWindows, InWidget, OutWidgetPath, EVisibility::All) )
3342   Если ( !FSlateWindowHelper::FindPathToWidget(SlateVirtualWindows, InWidget, OutWidgetPath, EVisibility::All) )
3344     Возвращает nullptr
3348 Возвращает OutWidgetPath.TopLevelWindow
```

<a id="sym-1554478"></a>

## FSlateApplication::ProcessExternalReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3351 · function

```
void FSlateApplication::ProcessExternalReply(const FWidgetPath & CurrentEventPath,const FReply TheReply,const int32 UserIndex,const int32 PointerIndex)
```

AST · строки 3351–3385

```
3353 Объявляет — const int32 ValidatedUserIndex = (UserIndex >= 0) ? UserIndex : 0;
3354 Если (PointerIndex == CursorPointerIndex)
3356   Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(ValidatedUserIndex);
3357   Объявляет — const bool bIsPrimaryUser = ValidatedUserIndex == CursorUserIndex;
3359   Объявляет — FPointerEvent MouseEvent( ValidatedUserIndex, PointerIndex, SlateUser->GetCursorPosition(), SlateUser->GetPreviousCursorPosition(), bIsPrimaryUser ? PressedMouseButtons : SlateDefs::EmptyTouchKeySet, EKeys::Invalid, 0, bIsPrimaryUser ? PlatformApplication->GetModifierKeys() : FModifierKeysState() );
3370   Объявляет — FWidgetPath PathToWidget;
3371   Объявляет — const FWidgetPath* PathToWidgetPtr = nullptr;
3372   Объявляет — FWeakWidgetPath LastWidgetsUnderCursor = SlateUser->GetLastWidgetsUnderCursor();
3373   Если (LastWidgetsUnderCursor.IsValid())
3375     Записывает в PathToWidget значение LastWidgetsUnderCursor.ToWidgetPath()
3376     Записывает в PathToWidgetPtr значение &PathToWidget
3379   Вызывает ProcessReply(CurrentEventPath, TheReply, PathToWidgetPtr, &MouseEvent, ValidatedUserIndex)
3381 Иначе
3383   Вызывает ProcessReply(CurrentEventPath, TheReply, nullptr, nullptr, ValidatedUserIndex)
```

<a id="sym-1554479"></a>

## FSlateApplication::ProcessReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3387 · function

```
void FSlateApplication::ProcessReply(const FWidgetPath & CurrentEventPath,const FReply & TheReply,const FWidgetPath * WidgetsUnderMouse,const FPointerEvent * InMouseEvent,const uint32 UserIndex)
```

AST · строки 3387–3726

```
3389 Объявляет — const TSharedPtr<FDragDropOperation> ReplyDragDropContent = TheReply.GetDragDropContent();
3390 Объявляет — const bool bStartingDragDrop = ReplyDragDropContent.IsValid() && WidgetsUnderMouse && WidgetsUnderMouse->IsValid();
3391 Объявляет — const bool bIsVirtualInteraction = CurrentEventPath.IsValid() ? CurrentEventPath.GetWindow()->IsVirtualWindow() : false;
3395 Объявляет — uint32 PointerIndex = InMouseEvent != nullptr ? InMouseEvent->GetPointerIndex() : CursorPointerIndex;
3397 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(UserIndex);
3398 Если (SlateUser->HasCapture(PointerIndex) && (TheReply.ShouldReleaseMouse() || bStartingDragDrop))
3400   Вызывает SlateUser->ReleaseCapture(PointerIndex)
3404 Если (TheReply.ShouldReleaseUserFocus())
3406   Если (TheReply.AffectsAllUsers())
3408     Вызывает ClearAllUserFocus(TheReply.GetFocusCause())
3410   Иначе
3412     Вызывает SlateUser->ClearFocus(TheReply.GetFocusCause())
3416 Если ((bDisableLastDragOnDragEnter && bStartingDragDrop && SlateUser->IsDragDropping()) || TheReply.ShouldEndDragDrop())
3418   Вызывает SlateUser->CancelDragDrop()
3421 Если (bStartingDragDrop)
3423   Вызывает checkf(!SlateUser->IsDragDropping(), TEXT("Drag and Drop already in progress!"))
3424   Вызывает check(TheReply.IsEventHandled())
3425   Вызывает check(WidgetsUnderMouse)
3426   Вызывает check(InMouseEvent)
3428   Объявляет — FPointerEvent TransformedPointerEvent = TransformPointerEvent(*InMouseEvent, WidgetsUnderMouse->GetWindow());
3430   Вызывает SlateUser->SetDragDropContent(ReplyDragDropContent.ToSharedRef())
3432   Объявляет — const FWeakWidgetPath LastWidgetsUnderCursor = SlateUser->GetLastWidgetsUnderPointer(PointerIndex);
3455   Вызывает FEventRouter::Route<FNoReply>(this, FEventRouter::FBubblePolicy(LastWidgetsUnderCursor.ToWidgetPath()), TransformedPointerEvent, [](const FArrangedWidget& SomeWidget, const FPointerEvent& PointerEvent) { SomeWidget.Widget->OnMouseLeave( PointerEvent ); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseLeave, &PointerEvent, SomeWidget.Widget); #endif return FNoReply(); }, ESlateDebuggingInputEvent::MouseLeave)
3465   Вызывает FEventRouter::Route<FNoReply>(this, FEventRouter::FBubblePolicy(CurrentEventPath), FDragDropEvent( TransformedPointerEvent, ReplyDragDropContent ), [](const FArrangedWidget& SomeWidget, const FDragDropEvent& DragDropEvent ) { SomeWidget.Widget->OnDragEnter( SomeWidget.Geometry, DragDropEvent ); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::DragEnter, &DragDropEvent, SomeWidget.Widget); #endif return FNoReply(); }, ESlateDebuggingInputEvent::DragEnter)
3494 Если (bHandleDeviceInputWhenApplicationNotActive || bAppIsActive || bIsVirtualInteraction)
3496   Объявляет — TSharedPtr<SWidget> RequestedMouseCaptor = TheReply.GetMouseCaptor();
3499   Если (RequestedMouseCaptor.IsValid() && !bStartingDragDrop)
3501     Если (SlateUser->SetPointerCaptor(PointerIndex, RequestedMouseCaptor.ToSharedRef(), CurrentEventPath))
3503       Объявляет — const FWeakWidgetPath LastWidgetsUnderCursor = SlateUser->GetLastWidgetsUnderPointer(PointerIndex);
3504       Если (LastWidgetsUnderCursor.IsValid())
3506         Цикл — for (int32 WidgetIndex = LastWidgetsUnderCursor.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
3508           Объявляет — TSharedPtr<SWidget> WidgetPreviouslyUnderCursor = LastWidgetsUnderCursor.Widgets[WidgetIndex].Pin();
3510           Если (WidgetPreviouslyUnderCursor.IsValid())
3512             Если (WidgetPreviouslyUnderCursor != RequestedMouseCaptor)
3516               Если (InMouseEvent && WidgetsUnderMouse && WidgetsUnderMouse->IsValid())
3518                 Объявляет — FPointerEvent TransformedPointerEvent = TransformPointerEvent(*InMouseEvent, WidgetsUnderMouse->GetWindow());
3521                 Вызывает WidgetPreviouslyUnderCursor->OnMouseLeave(TransformedPointerEvent)
3523               Иначе
3525                 Объявляет — const FPointerEvent& SimulatedPointer = FPointerEvent();
3526                 Вызывает WidgetPreviouslyUnderCursor->OnMouseLeave(SimulatedPointer)
3528               Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3529                 Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseLeave, InMouseEvent, WidgetPreviouslyUnderCursor)
3532             Иначе
3535               Выходит из ближайшего цикла или switch — break;
3540         Если (WidgetsUnderMouse && WidgetsUnderMouse->IsValid() && LastWidgetsUnderCursor.Widgets.Last().Pin() != WidgetsUnderMouse->Widgets.Last().Widget)
3542           Цикл — for (int32 WidgetIndex = WidgetsUnderMouse->Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
3544             Объявляет — TSharedPtr<SWidget> WidgetNowUnderCursor = WidgetsUnderMouse->Widgets[WidgetIndex].Widget;
3546             Если (WidgetNowUnderCursor.IsValid())
3548               Если (WidgetNowUnderCursor != RequestedMouseCaptor && !LastWidgetsUnderCursor.ContainsWidget(WidgetNowUnderCursor.Get()))
3551                 Если (InMouseEvent)
3553                   Объявляет — FPointerEvent TransformedPointerEvent = TransformPointerEvent(*InMouseEvent, WidgetsUnderMouse->GetWindow());
3556                   Вызывает WidgetNowUnderCursor->OnMouseLeave(TransformedPointerEvent)
3558                 Иначе
3560                   Объявляет — const FPointerEvent& SimulatedPointer = FPointerEvent();
3561                   Вызывает WidgetNowUnderCursor->OnMouseLeave(SimulatedPointer)
3563                 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3564                   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseLeave, InMouseEvent, WidgetNowUnderCursor)
3567               Иначе
3570                 Выходит из ближайшего цикла или switch — break;
3577     Иначе
3579       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3580         Вызывает FSlateDebugging::BroadcastWarning(NSLOCTEXT("SlateDebugging", "FailedToCaptureMouse", "Failed To Mouse Capture"), RequestedMouseCaptor)
3585     Вызывает SlateUser->RequestCursorQuery()
3588   Если ( !bIsVirtualInteraction && CurrentEventPath.IsValid() && RequestedMouseCaptor.IsValid())
3592     Если (TheReply.ShouldUseHighPrecisionMouse() && !PlatformApplication->IsUsingHighPrecisionMouseMode())
3594       Объявляет — const TSharedRef< SWindow> Window = CurrentEventPath.GetWindow();
3595       Вызывает PlatformApplication->SetCapture(Window->GetNativeWindow())
3596       Вызывает PlatformApplication->SetHighPrecisionMouseMode(true, Window->GetNativeWindow())
3598       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3603       Вызывает SlateUser->RequestCursorQuery()
3607   Объявляет — TOptional<FIntPoint> RequestedMousePos = TheReply.GetRequestedMousePos();
3608   Если (RequestedMousePos.IsSet())
3610     Вызывает SlateUser->SetCursorPosition(RequestedMousePos.GetValue())
3613   Если (TheReply.GetMouseLockWidget())
3616     Вызывает SlateUser->LockCursor(TheReply.GetMouseLockWidget().ToSharedRef())
3623 Если ( UserIndex == CursorUserIndex && !bIsVirtualInteraction )
3625   Если ( CurrentEventPath.IsValid() && TheReply.ShouldReleaseMouse() && !TheReply.ShouldUseHighPrecisionMouse() )
3627     Если ( PlatformApplication->IsUsingHighPrecisionMouseMode() )
3629       Объявляет — const TSharedRef< SWindow> Window = CurrentEventPath.GetWindow();
3630       Вызывает PlatformApplication->SetHighPrecisionMouseMode(false, Window->GetNativeWindow())
3631       Вызывает PlatformApplication->SetCapture(nullptr)
3633       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3638       Вызывает SlateUser->RequestCursorQuery()
3644 Если (TheReply.ShouldReleaseMouseLock())
3646   Вызывает SlateUser->UnlockCursor()
3650 Если (TheReply.GetNavigationDestination().IsValid() || TheReply.GetNavigationType() != EUINavigation::Invalid)
3652   Объявляет — FWidgetPath NavigationSource;
3653   Если (TheReply.GetNavigationSource() == ENavigationSource::WidgetUnderCursor)
3655     Записывает в NavigationSource значение *WidgetsUnderMouse
3657   Иначе
3659     Записывает в NavigationSource значение SlateUser->GetFocusPath().Get()
3662   Если (NavigationSource.IsValid())
3664     Если (!GSlateEnableGamepadEditorNavigation && TheReply.GetNavigationGenesis() == ENavigationGenesis::Controller && !NavigationSource.GetLastWidget()->GetPersistentState().IsProjectContent())
3668     Иначе
3668       Если (TheReply.GetNavigationDestination().IsValid())
3670         Объявляет — FScopedNavigationTransition ScopedNavigationTransition(TheReply.GetNavigationType(), SlateUser);
3672         Объявляет — const bool bAlwaysHandleNavigationAttempt = false;
3673         Вызывает ExecuteNavigation(NavigationSource, TheReply.GetNavigationDestination(), UserIndex, bAlwaysHandleNavigationAttempt)
3675       Иначе
3677         Объявляет — TSharedRef<SWindow> NavigationWindow = NavigationSource.GetDeepestWindow();
3679         Объявляет — FNavigationEvent NavigationEvent(PlatformApplication->GetModifierKeys(), UserIndex, TheReply.GetNavigationType(), TheReply.GetNavigationGenesis());
3681         Объявляет — FNavigationReply NavigationReply = FNavigationReply::Escape();
3683         Цикл — for (int32 WidgetIndex = NavigationSource.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
3685           Объявляет — FArrangedWidget& SomeWidgetGettingEvent = NavigationSource.Widgets[WidgetIndex];
3686           Если (SomeWidgetGettingEvent.Widget->IsEnabled())
3688             Записывает в NavigationReply значение SomeWidgetGettingEvent.Widget->OnNavigation(SomeWidgetGettingEvent.Geometry, NavigationEvent).SetHandler(SomeWidgetGettingEvent.Widget)
3689             Если (NavigationReply.GetBoundaryRule() != EUINavigationRule::Escape || SomeWidgetGettingEvent.Widget == NavigationWindow || WidgetIndex == 0)
3691               Вызывает AttemptNavigation(NavigationSource, NavigationEvent, NavigationReply, SomeWidgetGettingEvent)
3692               Выходит из ближайшего цикла или switch — break;
3700 Если ( TheReply.GetDetectDragRequest().IsValid() )
3702   Вызывает checkSlow(InMouseEvent)
3704   Объявляет — FPointerEvent TransformedPointerEvent = TransformPointerEvent(*InMouseEvent, WidgetsUnderMouse->GetWindow());
3706   Вызывает SlateUser->StartDragDetection( WidgetsUnderMouse->GetPathDownTo(TheReply.GetDetectDragRequest().ToSharedRef()), TransformedPointerEvent.GetPointerIndex(), TheReply.GetDetectDragRequestButton(), TransformedPointerEvent.GetScreenSpacePosition())
3714 Объявляет — TSharedPtr<SWidget> RequestedFocusRecepient = TheReply.GetUserFocusRecepient();
3715 Если (TheReply.ShouldSetUserFocus() && RequestedFocusRecepient.IsValid())
3717   Если (TheReply.AffectsAllUsers())
3719     Вызывает SetAllUserFocus(RequestedFocusRecepient, TheReply.GetFocusCause())
3721   Иначе
3723     Вызывает SlateUser->SetFocus(RequestedFocusRecepient.ToSharedRef(), TheReply.GetFocusCause())
```

<a id="sym-1554480"></a>

## FSlateApplication::ProcessReply::__anon109c44081602

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3456 · function

```
FSlateApplication::ProcessReply::__anon109c44081602(const FArrangedWidget& SomeWidget, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 3456–3462

```
3455 Захват лямбды — []
3457 Вызывает SomeWidget.Widget->OnMouseLeave( PointerEvent )
3458 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3459   Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseLeave, &PointerEvent, SomeWidget.Widget)
3461 Возвращает FNoReply()
```

<a id="sym-1554481"></a>

## FSlateApplication::ProcessReply::__anon109c44081702

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3466 · function

```
FSlateApplication::ProcessReply::__anon109c44081702(const FArrangedWidget& SomeWidget, const FDragDropEvent& DragDropEvent )
```

Лямбда AST · строки 3466–3472

```
3465 Захват лямбды — []
3467 Вызывает SomeWidget.Widget->OnDragEnter( SomeWidget.Geometry, DragDropEvent )
3468 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
3469   Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::DragEnter, &DragDropEvent, SomeWidget.Widget)
3471 Возвращает FNoReply()
```

<a id="sym-1554482"></a>

## FSlateApplication::SetLastUserInteractionTime

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3728 · function

```
void FSlateApplication::SetLastUserInteractionTime(double InCurrentTime)
```

AST · строки 3728–3735

```
3730 Если (LastUserInteractionTime != InCurrentTime)
3732   Записывает в LastUserInteractionTime значение InCurrentTime
3733   Вызывает LastUserInteractionTimeUpdateEvent.Broadcast(LastUserInteractionTime)
```

<a id="sym-1554483"></a>

## FSlateApplication::QueryCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3737 · function

```
void FSlateApplication::QueryCursor()
```

AST · строки 3737–3740

```
3739 Вызывает GetCursorUser()->QueryCursor()
```

<a id="sym-1554484"></a>

## FSlateApplication::ProcessCursorReply

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3742 · function

```
void FSlateApplication::ProcessCursorReply(const FCursorReply & CursorReply)
```

AST · строки 3742–3745

```
3744 Вызывает GetCursorUser()->ProcessCursorReply(CursorReply)
```

<a id="sym-1554485"></a>

## FSlateApplication::SpawnToolTip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3747 · function

```
void FSlateApplication::SpawnToolTip(const TSharedRef<IToolTip> & InToolTip,const UE::Slate::FDeprecateVector2DParameter & InSpawnLocation)
```

AST · строки 3747–3750

```
3749 Вызывает GetCursorUser()->ShowTooltip(InToolTip, InSpawnLocation)
```

<a id="sym-1554486"></a>

## FSlateApplication::CloseToolTip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3752 · function

```
void FSlateApplication::CloseToolTip()
```

AST · строки 3752–3755

```
3754 Вызывает GetCursorUser()->CloseTooltip()
```

<a id="sym-1554487"></a>

## FSlateApplication::UpdateToolTip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3757 · function

```
void FSlateApplication::UpdateToolTip(bool bAllowSpawningOfNewToolTips)
```

AST · строки 3757–3760

```
3759 Вызывает GetCursorUser()->UpdateTooltip(MenuStack, bAllowSpawningOfNewToolTips)
```

<a id="sym-1554488"></a>

## FSlateApplication::GetInteractiveTopLevelWindows

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3762 · function

```
TArray<TSharedRef<SWindow>> FSlateApplication::GetInteractiveTopLevelWindows()
```

AST · строки 3762–3787

```
3764 Если (ActiveModalWindows.Num() > 0)
3767   Объявляет — TArray< TSharedRef<SWindow>, TInlineAllocator<1> > OutWindows;
3768   Вызывает OutWindows.Add(ActiveModalWindows.Last().ToSharedRef())
3771   Цикл — for (int32 WindowIndex = SlateWindows.Num() - 1; WindowIndex >= 0; WindowIndex--)
3773     Объявляет — TSharedRef<SWindow> CurrentWindow = SlateWindows[WindowIndex];
3774     Если (GetCursorUser()->IsWindowHousingInteractiveTooltip(CurrentWindow))
3776       Вызывает OutWindows.Add(CurrentWindow)
3780   Возвращает TArray< TSharedRef<SWindow> >(OutWindows)
3782 Иначе
3785   Возвращает SlateWindows
```

<a id="sym-1554489"></a>

## FSlateApplication::GetAllVisibleWindowsOrdered

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3789 · function

```
void FSlateApplication::GetAllVisibleWindowsOrdered(TArray<TSharedRef<SWindow>> & OutWindows)
```

AST · строки 3789–3799

```
3791 Цикл — for( TArray< TSharedRef<SWindow> >::TConstIterator CurrentWindowIt( SlateWindows ); CurrentWindowIt; ++CurrentWindowIt )
3793   Объявляет — TSharedRef<SWindow> CurrentWindow = *CurrentWindowIt;
3794   Если ( CurrentWindow->IsVisible() && !CurrentWindow->IsWindowMinimized() )
3796     Вызывает GetAllVisibleChildWindows(OutWindows, CurrentWindow)
```

<a id="sym-1554490"></a>

## FSlateApplication::GetAllVisibleChildWindows

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3801 · function

```
void FSlateApplication::GetAllVisibleChildWindows(TArray<TSharedRef<SWindow>> & OutWindows,TSharedRef<SWindow> CurrentWindow)
```

AST · строки 3801–3813

```
3803 Если ( CurrentWindow->IsVisible() && !CurrentWindow->IsWindowMinimized() )
3805   Вызывает OutWindows.Add(CurrentWindow)
3807   Объявляет — const TArray< TSharedRef<SWindow> >& WindowChildren = CurrentWindow->GetChildWindows();
3808   Цикл — for (int32 ChildIndex=0; ChildIndex < WindowChildren.Num(); ++ChildIndex)
3810     Вызывает GetAllVisibleChildWindows( OutWindows, WindowChildren[ChildIndex] )
```

<a id="sym-1554491"></a>

## FSlateApplication::EnterDebuggingMode

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3815 · function

```
void FSlateApplication::EnterDebuggingMode()
```

AST · строки 3815–3982

```
3817 Если (!IsInGameThread())
3819   Вызывает ensureMsgf(false, TEXT("Can only enter Debugging Mode while on the game thread."))
3820   Завершает вызов без значения
3823 Объявляет — auto AddNotification = [Self=this](const FText& SubText) { if (TSharedPtr<SNotificationItem> MessagePinned = Self->DebuggingModeNotificationMessage.Pin()) { static float DefaultDuration = FNotificationInfo{FText::GetEmpty()}.ExpireDuration; MessagePinned->SetSubText(SubText); } else { FNotificationInfo Info(NSLOCTEXT("EnterDebuggingMode", "FailTitle", "Debugging Mode Fail")); Info.SubText = SubText; Info.ExpireDuration = 15.f; Self->DebuggingModeNotificationMessage = FSlateNotificationManager::Get().AddNotification(Info); } UE_LOGF(LogSlate, Warning, "Enter Debugging Mode failed."); static volatile bool bDoDebugBreak = true; if (bDoDebugBreak) { //The application was not able to enter debugging mode. //The user will see a notification, but Blueprint breakpoint will not stop the execution. //We detected that the debugging mode would prevent the editor from ticking. //Entering debugging mode could make the application unresponsive or corrupt the application's message stack. // //This can occur when you are debugging an editor blueprint that is executed inside a modal. //ie. // Engine::Tick // RenamePrompt. ShowModal that blocks execution until the user presses a button. // Inside the rename modal window, code executes that triggers a blueprint. // //This can occur when you are debugging a Widget that is painting. //Game widgets are sadly included in the editor paint. It is related to how Slate rendering works. //ie. // World::Tick (no problem here) // SlateApplication::TickAndPaint // SWindow::Paint // paint the editor // SMyWidget::Paint (includes OnPaint, Tick, and other callbacks). UE_DEBUG_BREAK(); } };
3864 Если (GetActiveModalWindow().IsValid())
3866   Вызывает AddNotification(NSLOCTEXT("EnterDebuggingMode", "Fail_ModalWindow", "A modal window is open."))
3867   Завершает вызов без значения
3870 Ветка препроцессора — #if WITH_EDITOR
3874   Если (bIsTicking)
3876     Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
3877     Объявляет — TSharedPtr<SWidget> ContextWidgetPinned = CurrentDebugContextWidget.Pin();
3878     Объявляет — TSharedPtr<SWindow> DebugWindow = ContextWidgetPinned.IsValid() ? FindWidgetWindow(ContextWidgetPinned.ToSharedRef()) : TSharedPtr<SWindow>();
3879     Если (DebugWindow.IsValid() && DebugWindow == RootWindow)
3881       Вызывает AddNotification(INVTEXT("Tried to enter debugging mode inside Tick in the main editor window.\n\n" "Restart PIE using New Editor Window instead of Selected Viewport (or undock the viewport tab) and try again."))
3883       Завершает вызов без значения
3887   Если (PreventDebuggingModeStack.Num() > 0)
3889     Вызывает AddNotification(PreventDebuggingModeStack.Last().Key)
3890     Завершает вызов без значения
3892   Объявляет — FScopedPreventDebuggingMode Scope(NSLOCTEXT("EnterDebuggingMode", "AlreadyInDebuggingMode", "Already in debug mode."));
3895 Записывает в bRequestLeaveDebugMode значение false
3898 Объявляет — TSharedPtr<SViewport> PreviousGameViewport;
3902 Если (GameViewportWidget.IsValid())
3904   Записывает в PreviousGameViewport значение GameViewportWidget.Pin()
3905   Вызывает PreviousGameViewport->SetActive(false)
3906   Вызывает GameViewportWidget.Reset()
3910 Вызывает ensureMsgf(!CurrentDebuggingWindow.IsValid(), TEXT("Reentry of EnterDebuggingMode with a valid Debugging Window is not supported"))
3911 Вызывает CurrentDebuggingWindow.Reset()
3912 Если (TSharedPtr<SWidget> CurrentDebugContextWidgetPinned = CurrentDebugContextWidget.Pin())
3916   Если (SlateWindows.Num() > 0)
3918     Записывает в CurrentDebuggingWindow значение FindWidgetWindow(CurrentDebugContextWidgetPinned.ToSharedRef())
3920   Иначе
3922     Вызывает UE_LOGF(LogSlate, Warning, "EnterDebuggingMode without blocking the window Paint. That may start a new Paint on the same Window while the previous Paint is not completed.")
3925 Объявляет — TGuardValue TmpContext(CurrentDebugContextWidget, TWeakPtr<SWidget>());
3927 Вызывает Renderer->EndFrame()
3929 Вызывает Renderer->FlushCommands()
3932 Вызывает Renderer->Sync()
3934 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3936   Записывает в GFirstFrameIntraFrameDebugging значение true
3940 Цикл с условием — while (!bRequestLeaveDebugMode)
3943   Вызывает Tick()
3945   Вызывает Renderer->EndFrame()
3947   Вызывает Renderer->FlushCommands()
3950   Вызывает Renderer->Sync()
3952   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3954     Записывает в GFirstFrameIntraFrameDebugging значение false
3957     Записывает в GIntraFrameDebuggingGameThread значение !bRequestLeaveDebugMode
3961 Записывает в bRequestLeaveDebugMode значение false
3963 Вызывает CurrentDebuggingWindow.Reset()
3964 Если ( PreviousGameViewport.IsValid() )
3966   Вызывает check(!GameViewportWidget.IsValid())
3970   Если ( bLeaveDebugForSingleStep )
3972     Записывает в GameViewportWidget значение PreviousGameViewport
3974   Иначе
3977     Вызывает RegisterGameViewport( PreviousGameViewport.ToSharedRef() )
3981 Записывает в bLeaveDebugForSingleStep значение false
```

<a id="sym-1554492"></a>

## FSlateApplication::EnterDebuggingMode::__anon109c44081802

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3824 · function

```
FSlateApplication::EnterDebuggingMode::__anon109c44081802(const FText& SubText)
```

Лямбда AST · строки 3824–3862

```
3823 Захват лямбды — [Self=this]
3825 Если (TSharedPtr<SNotificationItem> MessagePinned = Self->DebuggingModeNotificationMessage.Pin())
3827   Объявляет — static float DefaultDuration = FNotificationInfo{FText::GetEmpty()}.ExpireDuration;
3828   Вызывает MessagePinned->SetSubText(SubText)
3830 Иначе
3832   Объявляет — FNotificationInfo Info(NSLOCTEXT("EnterDebuggingMode", "FailTitle", "Debugging Mode Fail"));
3833   Записывает в Info.SubText значение SubText
3834   Записывает в Info.ExpireDuration значение 15.f
3835   Записывает в Self->DebuggingModeNotificationMessage значение FSlateNotificationManager::Get().AddNotification(Info)
3837 Вызывает UE_LOGF(LogSlate, Warning, "Enter Debugging Mode failed.")
3839 Объявляет — static volatile bool bDoDebugBreak = true;
3840 Если (bDoDebugBreak)
3860   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1554493"></a>

## FSlateApplication::LeaveDebuggingMode

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3984 · function

```
void FSlateApplication::LeaveDebuggingMode(bool bLeavingForSingleStep)
```

AST · строки 3984–3988

```
3986 Записывает в bRequestLeaveDebugMode значение true
3987 Записывает в bLeaveDebugForSingleStep значение bLeavingForSingleStep
```

<a id="sym-1554494"></a>

## FSlateApplication::FScopedPreventDebuggingMode::FScopedPreventDebuggingMode

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3991 · function

```
FSlateApplication::FScopedPreventDebuggingMode::FScopedPreventDebuggingMode(FText InReason)
```

Границы Ctags · строки 3991–3996

```
3993 Объявляет — static int32 IdGenerator = 0;
3994 Записывает в Id значение ++IdGenerator
3995 Вызывает FSlateApplication::Get().PreventDebuggingModeStack.Emplace(MoveTemp(InReason), Id)
```

<a id="sym-1554495"></a>

## FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 3998 · function

```
FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode()
```

Границы Ctags · строки 3998–4005

```
4000 Объявляет — int32 IndexToRemove = FSlateApplication::Get().PreventDebuggingModeStack.IndexOfByPredicate([this](const TPair<FText, int32>& Reference){ return Reference.Value == Id;});
4001 Если (ensure(IndexToRemove != INDEX_NONE))
4003   Вызывает FSlateApplication::Get().PreventDebuggingModeStack.RemoveAtSwap(IndexToRemove)
```

<a id="sym-1554496"></a>

## FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode::__anon109c44081902

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4000 · function

```
FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode::__anon109c44081902(const TPair<FText, int32>& Reference)
```

Лямбда AST · строки 4000–4000

```
4000 Захват лямбды — [this]
4000 Возвращает Reference.Value == Id
```

<a id="sym-1554497"></a>

## FSlateApplication::IsWindowInDestroyQueue

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4008 · function

```
bool FSlateApplication::IsWindowInDestroyQueue(TSharedRef<SWindow> Window) const
```

Возвращает результат WindowDestroyQueue.Contains с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4008–4011

```
4010 Возвращает WindowDestroyQueue.Contains(Window)
```

<a id="sym-1554498"></a>

## FSlateApplication::SetUnhandledKeyDownEventHandler

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4013 · function

```
void FSlateApplication::SetUnhandledKeyDownEventHandler(const FOnKeyEvent & NewHandler)
```

Выполняет присваивание UnhandledKeyDownEventHandler из NewHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4013–4016

```
4015 Записывает в UnhandledKeyDownEventHandler значение NewHandler
```

<a id="sym-1554499"></a>

## FSlateApplication::SetUnhandledKeyUpEventHandler

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4018 · function

```
void FSlateApplication::SetUnhandledKeyUpEventHandler(const FOnKeyEvent & NewHandler)
```

Выполняет присваивание UnhandledKeyUpEventHandler из NewHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4018–4021

```
4020 Записывает в UnhandledKeyUpEventHandler значение NewHandler
```

<a id="sym-1554500"></a>

## FSlateApplication::GetDragTriggerDistance

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4023 · function

```
float FSlateApplication::GetDragTriggerDistance() const
```

AST · строки 4023–4026

```
4025 Возвращает DragTriggerDistance
```

<a id="sym-1554501"></a>

## FSlateApplication::GetDragTriggerDistanceSquared

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4028 · function

```
float FSlateApplication::GetDragTriggerDistanceSquared() const
```

AST · строки 4028–4031

```
4030 Возвращает DragTriggerDistance * DragTriggerDistance
```

<a id="sym-1554502"></a>

## FSlateApplication::HasTraveledFarEnoughToTriggerDrag

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4033 · function

```
bool FSlateApplication::HasTraveledFarEnoughToTriggerDrag(const FPointerEvent & PointerEvent,const UE::Slate::FDeprecateVector2DParameter ScreenSpaceOrigin) const
```

AST · строки 4033–4036

```
4035 Возвращает ( PointerEvent.GetScreenSpacePosition() - ScreenSpaceOrigin ).SizeSquared() >= ( DragTriggerDistance * DragTriggerDistance )
```

<a id="sym-1554503"></a>

## FSlateApplication::HasTraveledFarEnoughToTriggerDrag

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4038 · function

```
bool FSlateApplication::HasTraveledFarEnoughToTriggerDrag(const FPointerEvent & PointerEvent,const UE::Slate::FDeprecateVector2DParameter ScreenSpaceOrigin,EOrientation Orientation) const
```

AST · строки 4038–4048

```
4040 Если (Orientation == Orient_Horizontal)
4042   Возвращает FMath::Abs(PointerEvent.GetScreenSpacePosition().X - ScreenSpaceOrigin.X) >= DragTriggerDistance
4044 Иначе
4046   Возвращает FMath::Abs(PointerEvent.GetScreenSpacePosition().Y - ScreenSpaceOrigin.Y) >= DragTriggerDistance
```

<a id="sym-1554504"></a>

## FSlateApplication::SetDragTriggerDistance

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4050 · function

```
void FSlateApplication::SetDragTriggerDistance(float ScreenPixels)
```

Выполняет присваивание DragTriggerDistance из ScreenPixels. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4050–4053

```
4052 Записывает в DragTriggerDistance значение ScreenPixels
```

<a id="sym-1554505"></a>

## FSlateApplication::ToggleDisableLastDragOnDragEnter

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4055 · function

```
void FSlateApplication::ToggleDisableLastDragOnDragEnter(bool bInDisableLastDragOnDragEnter)
```

Выполняет присваивание bDisableLastDragOnDragEnter из bInDisableLastDragOnDragEnter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4055–4058

```
4057 Записывает в bDisableLastDragOnDragEnter значение bInDisableLastDragOnDragEnter
```

<a id="sym-1554506"></a>

## FSlateApplication::IsLastDragOnDragEnterDisabled

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4060 · function

```
bool FSlateApplication::IsLastDragOnDragEnterDisabled() const
```

AST · строки 4060–4063

```
4062 Возвращает bDisableLastDragOnDragEnter
```

<a id="sym-1554507"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4065 · function

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor)
```

AST · строки 4065–4068

```
4067 Возвращает RegisterInputPreProcessor(InputProcessor, FInputPreprocessorRegistrationKey())
```

<a id="sym-1554508"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4070 · function

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor,const int32 Index)
```

Возвращает результат RegisterInputPreProcessor с аргументами InputProcessor, FInputPreprocessorRegistrationKey{ EInputPreProcessorType::Game, Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4070–4073

```
4072 Возвращает RegisterInputPreProcessor(InputProcessor, FInputPreprocessorRegistrationKey{ EInputPreProcessorType::Game, Index })
```

<a id="sym-1554509"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4075 · function

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor,const EInputPreProcessorType Type)
```

Возвращает результат RegisterInputPreProcessor с аргументами InputProcessor, FInputPreprocessorRegistrationKey{ Type, INDEX_NONE }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4075–4078

```
4077 Возвращает RegisterInputPreProcessor(InputProcessor, FInputPreprocessorRegistrationKey{ Type, INDEX_NONE })
```

<a id="sym-1554510"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4080 · function

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor,const FInputPreprocessorRegistrationKey & Info)
```

AST · строки 4080–4088

```
4082 Объявляет — bool bResult = false;
4083 Если (InputProcessor.IsValid())
4085   Записывает в bResult значение InputPreProcessors.Add(FInputPreprocessorRegistration{ Info, InputProcessor.ToSharedRef() })
4087 Возвращает bResult
```

<a id="sym-1554511"></a>

## FSlateApplication::UnregisterInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4090 · function

```
void FSlateApplication::UnregisterInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor)
```

Передаёт управление InputPreProcessors.Remove с аргументами InputProcessor. Сам вызов записан как отдельная инструкция.

AST · строки 4090–4093

```
4092 Вызывает InputPreProcessors.Remove(InputProcessor)
```

<a id="sym-1554512"></a>

## FSlateApplication::FindInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4095 · function

```
int32 FSlateApplication::FindInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor) const
```

Возвращает результат InputPreProcessors.Find с аргументами InputProcessor, EInputPreProcessorType::Game. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4095–4098

```
4097 Возвращает InputPreProcessors.Find(InputProcessor, EInputPreProcessorType::Game)
```

<a id="sym-1554513"></a>

## FSlateApplication::FindInputPreProcessor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4100 · function

```
int32 FSlateApplication::FindInputPreProcessor(TSharedPtr<IInputProcessor> InputProcessor,const EInputPreProcessorType & Type) const
```

Возвращает результат InputPreProcessors.Find с аргументами InputProcessor, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4100–4103

```
4102 Возвращает InputPreProcessors.Find(InputProcessor, Type)
```

<a id="sym-1554514"></a>

## FSlateApplication::SetCursorRadius

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4105 · function

```
void FSlateApplication::SetCursorRadius(float NewRadius)
```

AST · строки 4105–4108

```
4107 Записывает в CursorRadius значение FMath::Max<float>(0.0f, NewRadius)
```

<a id="sym-1554515"></a>

## FSlateApplication::GetCursorRadius

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4110 · function

```
float FSlateApplication::GetCursorRadius() const
```

AST · строки 4110–4113

```
4112 Возвращает CursorRadius
```

<a id="sym-1554516"></a>

## FSlateApplication::SetAllowTooltips

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4115 · function

```
void FSlateApplication::SetAllowTooltips(bool bCanShow)
```

Выполняет присваивание bEnableTooltips из bCanShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4115–4118

```
4117 Записывает в bEnableTooltips значение bCanShow
```

<a id="sym-1554517"></a>

## FSlateApplication::GetAllowTooltips

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4120 · function

```
bool FSlateApplication::GetAllowTooltips() const
```

AST · строки 4120–4123

```
4122 Возвращает bEnableTooltips
```

<a id="sym-1554518"></a>

## FSlateApplication::SetIsFakeTouch

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4125 · function

```
void FSlateApplication::SetIsFakeTouch(bool bInIsFakingTouch)
```

Выполняет присваивание bIsFakingTouch из bInIsFakingTouch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4125–4128

```
4127 Записывает в bIsFakingTouch значение bInIsFakingTouch
```

<a id="sym-1554519"></a>

## FSlateApplication::GetIsFakeTouch

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4130 · function

```
bool FSlateApplication::GetIsFakeTouch() const
```

AST · строки 4130–4133

```
4132 Возвращает bIsFakingTouch
```

<a id="sym-1554520"></a>

## FSlateApplication::CalculateTooltipWindowPosition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4135 · function

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::CalculateTooltipWindowPosition(const FSlateRect & InAnchorRect,const UE::Slate::FDeprecateVector2DParameter & InSize,bool bAutoAdjustForDPIScale,EPopupCursorOverlapMode CursorOverlapMode) const
```

AST · строки 4135–4183

```
4138 Объявляет — FVector2f PopupPosition = CalculatePopupWindowPosition(InAnchorRect, InSize, bAutoAdjustForDPIScale, UE::Math::TVector2<float>::ZeroVector, Orient_Vertical, EPopupLayoutMode::ToolTip);
4139 Объявляет — FVector2f Cursor = GetCursorPos();
4140 Если (CursorOverlapMode == EPopupCursorOverlapMode::AllowOverlap || (PopupPosition.X > Cursor.X || PopupPosition.X + InSize.X < Cursor.X || PopupPosition.Y > Cursor.Y || PopupPosition.Y + InSize.Y < Cursor.Y))
4143   Возвращает PopupPosition
4146 Объявляет — const FPlatformRect WorkAreaFinderRect (Cursor.X, Cursor.Y, Cursor.X + 1.0f, Cursor.Y + 1.0f);
4147 Объявляет — const FPlatformRect PlatformWorkArea = PlatformApplication->GetWorkArea(WorkAreaFinderRect);
4149 Объявляет — const FSlateRect WorkAreaRect( PlatformWorkArea.Left, PlatformWorkArea.Top, PlatformWorkArea.Right, PlatformWorkArea.Bottom);
4155 Объявляет — float DPIScale = 1.0f;
4157 Если (bAutoAdjustForDPIScale)
4159   Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(Cursor.X, Cursor.Y)
4165 Объявляет — const FVector2f TooltipCursorOffset(16 * DPIScale, 12 * DPIScale);
4168 Объявляет — FVector2f ToolTipLocation = Cursor - TooltipCursorOffset - InSize;
4171 Если ( ToolTipLocation.X < WorkAreaRect.Left )
4173   Обновляет ToolTipLocation.X операцией += с (InSize.X + 2.0 * TooltipCursorOffset.X)
4177 Если ( ToolTipLocation.Y < WorkAreaRect.Top )
4179   Обновляет ToolTipLocation.Y операцией += с (InSize.Y + 2.0 * TooltipCursorOffset.Y)
4182 Возвращает ToolTipLocation
```

<a id="sym-1554521"></a>

## FSlateApplication::CalculatePopupWindowPosition

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4185 · function

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::CalculatePopupWindowPosition(const FSlateRect & InAnchor,const UE::Slate::FDeprecateVector2DParameter & InSize,bool bAutoAdjustForDPIScale,const UE::Slate::FDeprecateVector2DParameter & InProposedPlacement,const EOrientation Orientation,const EPopupLayoutMode LayoutMode) const
```

AST · строки 4185–4243

```
4187 Объявляет — FVector2D CalculatedPopUpWindowPosition(0.f, 0.f);
4189 Объявляет — float DPIScale = 1.0f;
4191 Если (bAutoAdjustForDPIScale)
4193   Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(InAnchor.Left, InAnchor.Top)
4196 Объявляет — FVector2f AdjustedSize = InSize * DPIScale;
4198 Объявляет — FPlatformRect AnchorRect;
4199 Записывает в AnchorRect.Left значение InAnchor.Left
4200 Записывает в AnchorRect.Top значение InAnchor.Top
4201 Записывает в AnchorRect.Right значение InAnchor.Right
4202 Записывает в AnchorRect.Bottom значение InAnchor.Bottom
4204 Объявляет — EPopUpOrientation::Type PopUpOrientation = EPopUpOrientation::Horizontal;
4206 Если (Orientation == EOrientation::Orient_Vertical)
4208   Записывает в PopUpOrientation значение EPopUpOrientation::Vertical
4211 Если (PlatformApplication->TryCalculatePopupWindowPosition(AnchorRect, FVector2D(AdjustedSize), FVector2D(InProposedPlacement), PopUpOrientation, /*OUT*/&CalculatedPopUpWindowPosition))
4213   Возвращает UE::Slate::CastToVector2f(CalculatedPopUpWindowPosition / DPIScale)
4215 Иначе
4220   Объявляет — FPlatformRect WorkAreaFinderRect(AnchorRect);
4221   Записывает в WorkAreaFinderRect.Right значение AnchorRect.Left + 1
4222   Записывает в WorkAreaFinderRect.Bottom значение AnchorRect.Top + 1
4223   Объявляет — const FPlatformRect PlatformWorkArea = PlatformApplication->GetWorkArea(WorkAreaFinderRect);
4225   Объявляет — const FSlateRect WorkAreaRect( PlatformWorkArea.Left, PlatformWorkArea.Top, PlatformWorkArea.Right, PlatformWorkArea.Bottom);
4231   Объявляет — FVector2f ProposedPlacement = InProposedPlacement;
4233   Если (ProposedPlacement.IsZero())
4236     Записывает в ProposedPlacement значение FVector2f( Orientation == Orient_Horizontal ? AnchorRect.Right : AnchorRect.Left, Orientation == Orient_Horizontal ? AnchorRect.Top : AnchorRect.Bottom)
4241   Возвращает ComputePopupFitInRect(InAnchor, FSlateRect(ProposedPlacement, ProposedPlacement + AdjustedSize), Orientation, WorkAreaRect, /*bAllowFlip*/LayoutMode == EPopupLayoutMode::Menu) / DPIScale
```

<a id="sym-1554522"></a>

## FSlateApplication::IsRunningAtTargetFrameRate

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4245 · function

```
bool FSlateApplication::IsRunningAtTargetFrameRate() const
```

AST · строки 4245–4249

```
4247 Объявляет — const float MinimumDeltaTime = 1.0f / TargetFrameRateForResponsiveness.GetValueOnGameThread();
4248 Возвращает ( AverageDeltaTimeForResponsiveness <= MinimumDeltaTime ) || !IsNormalExecution()
```

<a id="sym-1554523"></a>

## FSlateApplication::AreMenuAnimationsEnabled

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4252 · function

```
bool FSlateApplication::AreMenuAnimationsEnabled() const
```

AST · строки 4252–4255

```
4254 Возвращает bMenuAnimationsEnabled
```

<a id="sym-1554524"></a>

## FSlateApplication::EnableMenuAnimations

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4258 · function

```
void FSlateApplication::EnableMenuAnimations(const bool bEnableAnimations)
```

Выполняет присваивание bMenuAnimationsEnabled из bEnableAnimations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4258–4261

```
4260 Записывает в bMenuAnimationsEnabled значение bEnableAnimations
```

<a id="sym-1554525"></a>

## FSlateApplication::SetAppIcon

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4264 · function

```
void FSlateApplication::SetAppIcon(const FSlateBrush * const InAppIcon)
```

AST · строки 4264–4268

```
4266 Вызывает check(InAppIcon)
4267 Записывает в AppIcon значение InAppIcon
```

<a id="sym-1554526"></a>

## FSlateApplication::GetAppIcon

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4271 · function

```
const FSlateBrush * FSlateApplication::GetAppIcon() const
```

AST · строки 4271–4275

```
4273 Объявляет — static FName AppIconName("AppIcon");
4274 Возвращает FAppStyle::Get().GetBrush(AppIconName)
```

<a id="sym-1554527"></a>

## FSlateApplication::GetAppIconSmall

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4277 · function

```
const FSlateBrush * FSlateApplication::GetAppIconSmall() const
```

AST · строки 4277–4281

```
4279 Объявляет — static FName AppIconName("AppIcon.Small");
4280 Возвращает FAppStyle::Get().GetBrush(AppIconName)
```

<a id="sym-1554528"></a>

## FSlateApplication::ShowVirtualKeyboard

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4283 · function

```
void FSlateApplication::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

AST · строки 4283–4298

```
4285 Вызывает SCOPE_CYCLE_COUNTER(STAT_ShowVirtualKeyboard)
4287 Если (!SlateTextField.IsValid())
4289   Записывает в SlateTextField значение IPlatformTextFieldFactory::TryCreateInstance()
4292 Если (!SlateTextField.IsValid())
4294   Записывает в SlateTextField значение MakeUnique<FPlatformTextField>()
4297 Вызывает SlateTextField->ShowVirtualKeyboard(bShow, UserIndex, TextEntryWidget)
```

<a id="sym-1554529"></a>

## FSlateApplication::AllowMoveCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4300 · function

```
bool FSlateApplication::AllowMoveCursor()
```

AST · строки 4300–4313

```
4302 Если (!SlateTextField.IsValid())
4304   Записывает в SlateTextField значение IPlatformTextFieldFactory::TryCreateInstance()
4307 Если (!SlateTextField.IsValid())
4309   Записывает в SlateTextField значение MakeUnique<FPlatformTextField>()
4312 Возвращает SlateTextField->AllowMoveCursor()
```

<a id="sym-1554530"></a>

## FSlateApplication::GetPreferredWorkArea

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4315 · function

```
FSlateRect FSlateApplication::GetPreferredWorkArea() const
```

AST · строки 4315–4359

```
4317 Если (TSharedPtr<const FSlateUser> KeyboardUser = GetUser(GetUserIndexForKeyboard()))
4319   Объявляет — const FWeakWidgetPath& FocusedWidgetPath = KeyboardUser->GetWeakFocusPath();
4322   Если (FocusedWidgetPath.IsValid() && FocusedWidgetPath.Window.IsValid())
4324     Объявляет — const FVector2f WindowPos = FocusedWidgetPath.Window.Pin()->GetPositionInScreen();
4325     Объявляет — const FVector2f WindowSize = FocusedWidgetPath.Window.Pin()->GetSizeInScreen();
4326     Возвращает GetWorkArea(FSlateRect(WindowPos.X, WindowPos.Y, WindowPos.X + WindowSize.X, WindowPos.Y + WindowSize.Y))
4330   Объявляет — const FVector2f CursorPos = KeyboardUser->GetCursorPosition();
4331   Объявляет — const FSlateRect WorkArea = GetWorkArea(FSlateRect(CursorPos.X, CursorPos.Y, CursorPos.X + 1.0f, CursorPos.Y + 1.0f));
4333   Если (FSlateWindowHelper::CheckWorkAreaForWindows(SlateWindows, WorkArea))
4335     Возвращает WorkArea
4339   Если (TSharedPtr<SWindow> ActiveTop = GetActiveTopLevelWindow())
4342     Возвращает GetWorkArea(ActiveTop->GetRectInScreen())
4346   Если (TSharedPtr<SWindow> ActiveModal = GetActiveModalWindow())
4349     Возвращает GetWorkArea(ActiveModal->GetRectInScreen())
4354 Объявляет — FDisplayMetrics DisplayMetrics;
4355 Вызывает GetCachedDisplayMetrics(DisplayMetrics)
4357 Объявляет — const FPlatformRect& DisplayRect = DisplayMetrics.PrimaryDisplayWorkAreaRect;
4358 Возвращает FSlateRect((float)DisplayRect.Left, (float)DisplayRect.Top, (float)DisplayRect.Right, (float)DisplayRect.Bottom)
```

<a id="sym-1554531"></a>

## FSlateApplication::GetWorkArea

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4361 · function

```
FSlateRect FSlateApplication::GetWorkArea(const FSlateRect & InRect) const
```

AST · строки 4361–4371

```
4363 Объявляет — FPlatformRect InPlatformRect;
4364 Записывает в InPlatformRect.Left значение FMath::TruncToInt(InRect.Left)
4365 Записывает в InPlatformRect.Top значение FMath::TruncToInt(InRect.Top)
4366 Записывает в InPlatformRect.Right значение FMath::TruncToInt(InRect.Right)
4367 Записывает в InPlatformRect.Bottom значение FMath::TruncToInt(InRect.Bottom)
4369 Объявляет — const FPlatformRect OutPlatformRect = PlatformApplication->GetWorkArea( InPlatformRect );
4370 Возвращает FSlateRect( OutPlatformRect.Left, OutPlatformRect.Top, OutPlatformRect.Right, OutPlatformRect.Bottom )
```

<a id="sym-1554532"></a>

## FSlateApplication::SupportsSourceAccess

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4373 · function

```
bool FSlateApplication::SupportsSourceAccess() const
```

AST · строки 4373–4380

```
4375 Если (QuerySourceCodeAccessDelegate.IsBound())
4377   Возвращает QuerySourceCodeAccessDelegate.Execute()
4379 Возвращает false
```

<a id="sym-1554533"></a>

## FSlateApplication::GotoLineInSource

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4382 · function

```
void FSlateApplication::GotoLineInSource(const FString & FileName,int32 LineNumber) const
```

AST · строки 4382–4391

```
4384 Если ( SupportsSourceAccess() )
4386   Если (SourceCodeAccessDelegate.IsBound())
4388     Вызывает SourceCodeAccessDelegate.Execute(FileName, LineNumber, 0)
```

<a id="sym-1554534"></a>

## FSlateApplication::ForceRedrawWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4393 · function

```
void FSlateApplication::ForceRedrawWindow(const TSharedRef<SWindow> & InWindowToDraw)
```

Передаёт управление PrivateDrawWindows с аргументами  InWindowToDraw . Сам вызов записан как отдельная инструкция.

AST · строки 4393–4396

```
4395 Вызывает PrivateDrawWindows( InWindowToDraw )
```

<a id="sym-1554535"></a>

## FSlateApplication::TakeScreenshot

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4398 · function

```
bool FSlateApplication::TakeScreenshot(const TSharedRef<SWidget> & Widget,TArray<FColor> & OutColorData,FIntVector & OutSize)
```

AST · строки 4398–4401

```
4400 Возвращает TakeScreenshot(Widget, FIntRect(), OutColorData, OutSize)
```

<a id="sym-1554536"></a>

## FSlateApplication::TakeHDRScreenshot

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4403 · function

```
bool FSlateApplication::TakeHDRScreenshot(const TSharedRef<SWidget> & Widget,TArray<FLinearColor> & OutColorData,FIntVector & OutSize)
```

AST · строки 4403–4406

```
4405 Возвращает TakeHDRScreenshot(Widget, FIntRect(), OutColorData, OutSize)
```

<a id="sym-1554537"></a>

## TakeScreenshotCommon

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4408 · function

```
void TakeScreenshotCommon(const TSharedRef<SWidget> & Widget,const FIntRect & InnerWidgetArea,FIntRect & ScreenshotRect,SWindow * WidgetWindow)
```

AST · строки 4408–4427

```
4411 Объявляет — FWidgetPath WidgetPath;
4412 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(Widget, WidgetPath)
4414 Объявляет — FArrangedWidget ArrangedWidget = WidgetPath.FindArrangedWidget(Widget).Get(FArrangedWidget::GetNullWidget());
4415 Объявляет — FVector2f Position = FVector2f(ArrangedWidget.Geometry.AbsolutePosition);
4416 Объявляет — FVector2f Size = ArrangedWidget.Geometry.GetDrawSize();
4417 Объявляет — FVector2f WindowPosition = WidgetWindow->GetPositionInScreen();
4419 Записывает в ScreenshotRect значение InnerWidgetArea.IsEmpty() ? FIntRect(0, 0, (int32)Size.X, (int32)Size.Y) : InnerWidgetArea
4421 Обновляет ScreenshotRect.Min.X операцией += с ( Position.X - WindowPosition.X )
4422 Обновляет ScreenshotRect.Min.Y операцией += с ( Position.Y - WindowPosition.Y )
4423 Обновляет ScreenshotRect.Max.X операцией += с ( Position.X - WindowPosition.X )
4424 Обновляет ScreenshotRect.Max.Y операцией += с ( Position.Y - WindowPosition.Y )
4426 Вызывает FSlateApplication::Get().OnPreScreenshot().Broadcast(Widget)
```

<a id="sym-1554538"></a>

## FSlateApplication::TakeScreenshot

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4429 · function

```
bool FSlateApplication::TakeScreenshot(const TSharedRef<SWidget> & Widget,const FIntRect & InnerWidgetArea,TArray<FColor> & OutColorData,FIntVector & OutSize)
```

AST · строки 4429–4450

```
4432 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(Widget);
4433 Если (!WidgetWindow.IsValid())
4435   Возвращает false
4438 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
4440 Объявляет — FIntRect ScreenshotRect;
4441 Вызывает TakeScreenshotCommon(Widget, InnerWidgetArea, ScreenshotRect, WidgetWindow.Get())
4443 Вызывает Renderer->PrepareToTakeScreenshot(ScreenshotRect, &OutColorData, WidgetWindow.Get())
4444 Вызывает PrivateDrawWindows(WidgetWindow)
4446 Записывает в OutSize.X значение ScreenshotRect.Size().X
4447 Записывает в OutSize.Y значение ScreenshotRect.Size().Y
4449 Возвращает (OutSize.X != 0 && OutSize.Y != 0 && OutColorData.Num() >= OutSize.X * OutSize.Y)
```

<a id="sym-1554539"></a>

## FSlateApplication::TakeHDRScreenshot

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4452 · function

```
bool FSlateApplication::TakeHDRScreenshot(const TSharedRef<SWidget> & Widget,const FIntRect & InnerWidgetArea,TArray<FLinearColor> & OutColorData,FIntVector & OutSize)
```

AST · строки 4452–4473

```
4455 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(Widget);
4456 Если (!WidgetWindow.IsValid())
4458   Возвращает false
4461 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
4463 Объявляет — FIntRect ScreenshotRect;
4464 Вызывает TakeScreenshotCommon(Widget, InnerWidgetArea, ScreenshotRect, WidgetWindow.Get())
4466 Вызывает Renderer->PrepareToTakeHDRScreenshot(ScreenshotRect, &OutColorData, WidgetWindow.Get())
4467 Вызывает PrivateDrawWindows(WidgetWindow)
4469 Записывает в OutSize.X значение ScreenshotRect.Size().X
4470 Записывает в OutSize.Y значение ScreenshotRect.Size().Y
4472 Возвращает (OutSize.X != 0 && OutSize.Y != 0 && OutColorData.Num() >= OutSize.X * OutSize.Y)
```

<a id="sym-1554540"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4475 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetUser(FPlatformUserId PlatformUser)
```

AST · строки 4475–4487

```
4477 Объявляет — int32 InternalId = 0;
4478 Если (PlatformUser.IsValid())
4480   Записывает в InternalId значение PlatformUser.GetInternalId()
4482 Иначе
4484   Вызывает UE_LOGF(LogSlate, Warning, "SlateApplication::GetUser called with an invalid platform user! Defaulting to 0")
4486 Возвращает Users.IsValidIndex(InternalId) ? Users[InternalId] : nullptr
```

<a id="sym-1554541"></a>

## FSlateApplication::GetUserFromPlatformUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4489 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetUserFromPlatformUser(FPlatformUserId PlatformUser)
```

AST · строки 4489–4497

```
4491 Объявляет — TOptional<int32> UserIndex = GetUserIndexForPlatformUser(PlatformUser);
4492 Если (UserIndex.IsSet())
4494   Возвращает GetUser(UserIndex.GetValue())
4496 Возвращает nullptr
```

<a id="sym-1554542"></a>

## FSlateApplication::GetUserFromPlatformUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4499 · function

```
TSharedPtr<const FSlateUser> FSlateApplication::GetUserFromPlatformUser(FPlatformUserId PlatformUser) const
```

AST · строки 4499–4507

```
4501 Объявляет — TOptional<int32> UserIndex = GetUserIndexForPlatformUser(PlatformUser);
4502 Если (UserIndex.IsSet())
4504   Возвращает GetUser(UserIndex.GetValue())
4506 Возвращает nullptr
```

<a id="sym-1554543"></a>

## FSlateApplication::FindOrCreateVirtualUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4509 · function

```
TSharedRef<FSlateVirtualUserHandle> FSlateApplication::FindOrCreateVirtualUser(int32 VirtualUserIndex)
```

AST · строки 4509–4537

```
4512 Если ( VirtualUserIndex >= VirtualUsers.Num() )
4514   Вызывает VirtualUsers.SetNum(VirtualUserIndex + 1)
4517 Объявляет — TSharedPtr<FSlateVirtualUserHandle> VirtualUserHandle = VirtualUsers[VirtualUserIndex].Pin();
4518 Если (!VirtualUserHandle.IsValid())
4521   Объявляет — int32 NextVirtualUserIndex = SlateApplicationDefs::MaxHardwareUsers;
4522   Цикл с условием — while (GetUser(NextVirtualUserIndex))
4524     Операция — NextVirtualUserIndex++
4527   Объявляет — TSharedRef<FSlateUser> NewUser = RegisterNewUser(NextVirtualUserIndex, true);
4530   Записывает в VirtualUserHandle значение MakeShareable(new FSlateVirtualUserHandle(NewUser->GetUserIndex(), VirtualUserIndex))
4533   Записывает в VirtualUsers[VirtualUserIndex] значение VirtualUserHandle
4536 Возвращает VirtualUserHandle.ToSharedRef()
```

<a id="sym-1554544"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4539 · function

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(int32 UserIndex)
```

AST · строки 4539–4546

```
4541 Если (TSharedPtr<FSlateUser> FoundUser = GetUser(UserIndex))
4543   Возвращает FoundUser.ToSharedRef()
4545 Возвращает RegisterNewUser(UserIndex)
```

<a id="sym-1554545"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4548 · function

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(FPlatformUserId PlatformUserId)
```

AST · строки 4548–4555

```
4550 Если (TSharedPtr<FSlateUser> FoundUser = GetUser(PlatformUserId))
4552   Возвращает FoundUser.ToSharedRef()
4554 Возвращает RegisterNewUser(PlatformUserId)
```

<a id="sym-1554546"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4557 · function

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(FInputDeviceId DeviceId)
```

AST · строки 4557–4561

```
4560 Возвращает GetOrCreateUser(IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceId))
```

<a id="sym-1554547"></a>

## FSlateApplication::RegisterNewUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4563 · function

```
TSharedRef<FSlateUser> FSlateApplication::RegisterNewUser(int32 UserIndex,bool bIsVirtual)
```

AST · строки 4563–4566

```
4565 Возвращает RegisterNewUser(FGenericPlatformMisc::GetPlatformUserForUserIndex(UserIndex), bIsVirtual)
```

<a id="sym-1554548"></a>

## FSlateApplication::RegisterNewUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4568 · function

```
TSharedRef<FSlateUser> FSlateApplication::RegisterNewUser(FPlatformUserId PlatformUserId,bool bIsVirtual)
```

AST · строки 4568–4610

```
4570 Объявляет — int32 UserIndex = PlatformUserId.GetInternalId();
4574 Вызывает check(UserIndex >= 0)
4575 Вызывает check(!Users.IsValidIndex(UserIndex) || !Users[UserIndex])
4577 Объявляет — TSharedPtr<ICursor> UserCursor;
4578 Если (UserIndex == CursorUserIndex && PlatformApplication && PlatformApplication->Cursor)
4580   Вызывает check(!bIsVirtual)
4581   Записывает в UserCursor значение PlatformApplication->Cursor
4583 Иначе
4583   Если (!bIsVirtual)
4587     Записывает в UserCursor значение MakeShared<FFauxSlateCursor>()
4590 Объявляет — TSharedRef<FSlateUser> NewUser = FSlateUser::Create(UserIndex, UserCursor);
4593 Если (UserIndex >= Users.Num())
4595   Вызывает Users.SetNum(UserIndex + 1)
4598 Записывает в Users[UserIndex] значение NewUser
4601 Если (!NewUser->HasValidFocusPath() && LastAllUsersFocusWidget.IsValid())
4603   Вызывает SetUserFocus(NewUser->GetUserIndex(), LastAllUsersFocusWidget.Pin(), LastAllUsersFocusCause)
4606 Вызывает UE_LOGF(LogSlate, Log, "Slate User Registered.  User Index %d, Is Virtual User: %d", UserIndex, bIsVirtual)
4607 Вызывает UserRegisteredEvent.Broadcast(UserIndex)
4609 Возвращает NewUser
```

<a id="sym-1554549"></a>

## FSlateApplication::UnregisterUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4612 · function

```
void FSlateApplication::UnregisterUser(int32 UserIndex)
```

AST · строки 4612–4627

```
4614 Если ( UserIndex < Users.Num() )
4616   Вызывает UE_LOGF(LogSlate, Log, "Slate User Unregistered.  User Index %d", UserIndex)
4618   Вызывает ClearUserFocus(UserIndex, EFocusCause::SetDirectly)
4619   Вызывает ClearPendingNavigationContext(UserIndex)
4620   Вызывает Users[UserIndex].Reset()
4622   Вызывает NavigationConfig->OnUserRemoved(UserIndex)
4623   Ветка препроцессора — #if WITH_EDITOR
4624     Вызывает EditorNavigationConfig->OnUserRemoved(UserIndex)
```

<a id="sym-1554550"></a>

## FSlateApplication::ForEachUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4629 · function

```
void FSlateApplication::ForEachUser(TFunctionRef<void (FSlateUser &)> InPredicate,bool bIncludeVirtualUsers)
```

AST · строки 4629–4639

```
4631 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4634   Если (User && (bIncludeVirtualUsers || !User->IsVirtualUser()))
4636     Вызывает InPredicate(*User)
```

<a id="sym-1554551"></a>

## FSlateApplication::ForEachUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4641 · function

```
void FSlateApplication::ForEachUser(TFunctionRef<void (FSlateUser *)> InPredicate,bool bIncludeVirtualUsers)
```

AST · строки 4641–4647

```
4643 Вызывает ForEachUser([&InPredicate](FSlateUser& User) { InPredicate(&User); }, bIncludeVirtualUsers)
```

<a id="sym-1554552"></a>

## FSlateApplication::ForEachUser::__anon109c44081a02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4644 · function

```
FSlateApplication::ForEachUser::__anon109c44081a02(FSlateUser& User)
```

Лямбда AST · строки 4644–4646

```
4643 Захват лямбды — [&InPredicate]
4645 Вызывает InPredicate(&User)
```

<a id="sym-1554553"></a>

## FSlateApplication::SetFixedDeltaTime

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4649 · function

```
void FSlateApplication::SetFixedDeltaTime(double InSeconds)
```

Выполняет присваивание FixedDeltaTime из InSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4649–4652

```
4651 Записывает в FixedDeltaTime значение InSeconds
```

<a id="sym-1554554"></a>

## FSlateApplication::GetCursorSize

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4656 · function

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetCursorSize() const
```

AST · строки 4656–4667

```
4658 Если ( PlatformApplication->Cursor.IsValid() )
4660   Объявляет — int32 X;
4661   Объявляет — int32 Y;
4662   Вызывает PlatformApplication->Cursor->GetSize( X, Y )
4663   Возвращает FVector2f( static_cast<float>(X), static_cast<float>(Y) )
4666 Возвращает FVector2f( 1.0f, 1.0f )
```

<a id="sym-1554555"></a>

## FSlateApplication::GetSoftwareCursorVis

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4669 · function

```
EVisibility FSlateApplication::GetSoftwareCursorVis() const
```

AST · строки 4669–4677

```
4671 Объявляет — const TSharedPtr<ICursor>& Cursor = PlatformApplication->Cursor;
4672 Если (bSoftwareCursorAvailable && Cursor.IsValid() && Cursor->GetType() != EMouseCursor::None)
4674   Возвращает EVisibility::HitTestInvisible
4676 Возвращает EVisibility::Hidden
```

<a id="sym-1554556"></a>

## FSlateApplication::GetKeyboardFocusedWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4679 · function

```
TSharedPtr<SWidget> FSlateApplication::GetKeyboardFocusedWidget() const
```

AST · строки 4679–4683

```
4681 Объявляет — TSharedPtr<const FSlateUser> KeyboardUser = GetUser(GetUserIndexForKeyboard());
4682 Возвращает KeyboardUser ? KeyboardUser->GetFocusedWidget() : nullptr
```

<a id="sym-1554557"></a>

## FSlateApplication::GetMouseCaptorImpl

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4685 · function

```
TSharedPtr<SWidget> FSlateApplication::GetMouseCaptorImpl() const
```

AST · строки 4685–4688

```
4687 Возвращает GetCursorUser()->GetCursorCaptor()
```

<a id="sym-1554558"></a>

## FSlateApplication::HasAnyMouseCaptor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4690 · function

```
bool FSlateApplication::HasAnyMouseCaptor() const
```

AST · строки 4690–4700

```
4692 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4694   Если (User && User->HasAnyCapture())
4696     Возвращает true
4699 Возвращает false
```

<a id="sym-1554559"></a>

## FSlateApplication::HasUserMouseCapture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4702 · function

```
bool FSlateApplication::HasUserMouseCapture(int32 UserIndex) const
```

AST · строки 4702–4706

```
4704 Объявляет — TSharedPtr<const FSlateUser> FoundUser = GetUser(UserIndex);
4705 Возвращает FoundUser && FoundUser->HasAnyCapture()
```

<a id="sym-1554560"></a>

## FSlateApplication::TransformPointerEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4708 · function

```
FPointerEvent FSlateApplication::TransformPointerEvent(const FPointerEvent & PointerEvent,const TSharedPtr<SWindow> & Window) const
```

AST · строки 4708–4737

```
4710 Объявляет — FPointerEvent TransformedPointerEvent = PointerEvent;
4711 Если (Window)
4713   Если (TransformFullscreenMouseInput && !GIsEditor && Window->GetWindowMode() == EWindowMode::Fullscreen)
4717     Объявляет — const FVector2f WindowSize = Window->GetSizeInScreen();
4718     Объявляет — const FVector2f DisplaySize = CachedDisplayMetrics.MonitorInfo.IsEmpty() ? FVector2f(CachedDisplayMetrics.PrimaryDisplayWidth, CachedDisplayMetrics.PrimaryDisplayHeight) : Window->GetFullScreenInfo().GetSize2f();
4722     Объявляет — const FVector2f PositionInScreen = Window->GetPositionInScreen();
4723     Объявляет — const FVector2f Ratio = WindowSize / DisplaySize;
4724     Объявляет — FVector2f Position = PointerEvent.GetScreenSpacePosition();
4725     Обновляет Position операцией -= с PositionInScreen
4726     Обновляет Position операцией *= с Ratio
4727     Обновляет Position операцией += с PositionInScreen
4728     Объявляет — FVector2f LastPosition = PointerEvent.GetLastScreenSpacePosition();
4729     Обновляет LastPosition операцией -= с PositionInScreen
4730     Обновляет LastPosition операцией *= с Ratio
4731     Обновляет LastPosition операцией += с PositionInScreen
4732     Записывает в TransformedPointerEvent значение FPointerEvent(PointerEvent, Position, LastPosition)
4736 Возвращает TransformedPointerEvent
```

<a id="sym-1554561"></a>

## FSlateApplication::DoesWidgetHaveMouseCaptureByUser

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4739 · function

```
bool FSlateApplication::DoesWidgetHaveMouseCaptureByUser(const TSharedPtr<const SWidget> Widget,int32 UserIndex,TOptional<int32> PointerIndex) const
```

AST · строки 4739–4746

```
4741 Если (TSharedPtr<const FSlateUser> FoundUser = GetUser(UserIndex))
4743   Возвращает PointerIndex.IsSet() ? FoundUser->DoesWidgetHaveCapture(Widget, PointerIndex.GetValue()) : FoundUser->DoesWidgetHaveAnyCapture(Widget)
4745 Возвращает false
```

<a id="sym-1554562"></a>

## FSlateApplication::DoesWidgetHaveMouseCapture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4748 · function

```
bool FSlateApplication::DoesWidgetHaveMouseCapture(const TSharedPtr<const SWidget> Widget) const
```

AST · строки 4748–4758

```
4750 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4752   Если (User && User->DoesWidgetHaveAnyCapture(Widget))
4754     Возвращает true
4757 Возвращает false
```

<a id="sym-1554563"></a>

## FSlateApplication::HasUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4760 · function

```
TOptional<EFocusCause> FSlateApplication::HasUserFocus(const TSharedPtr<const SWidget> Widget,int32 UserIndex) const
```

AST · строки 4760–4764

```
4762 Объявляет — TSharedPtr<const FSlateUser> FoundUser = GetUser(UserIndex);
4763 Возвращает FoundUser ? FoundUser->HasFocus(Widget) : TOptional<EFocusCause>()
```

<a id="sym-1554564"></a>

## FSlateApplication::HasAnyUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4766 · function

```
TOptional<EFocusCause> FSlateApplication::HasAnyUserFocus(const TSharedPtr<const SWidget> Widget) const
```

AST · строки 4766–4778

```
4768 Объявляет — TOptional<EFocusCause> FocusCause;
4769 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4771   Записывает в FocusCause значение User ? User->HasFocus(Widget) : TOptional<EFocusCause>()
4772   Если (FocusCause.IsSet())
4774     Выходит из ближайшего цикла или switch — break;
4777 Возвращает FocusCause
```

<a id="sym-1554565"></a>

## FSlateApplication::IsWidgetDirectlyHovered

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4780 · function

```
bool FSlateApplication::IsWidgetDirectlyHovered(const TSharedPtr<const SWidget> Widget) const
```

AST · строки 4780–4790

```
4782 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4784   Если (User && User->IsWidgetDirectlyUnderAnyPointer(Widget))
4786     Возвращает true
4789 Возвращает false
```

<a id="sym-1554566"></a>

## FSlateApplication::ShowUserFocus

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4792 · function

```
bool FSlateApplication::ShowUserFocus(const TSharedPtr<const SWidget> Widget) const
```

AST · строки 4792–4802

```
4794 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4796   Если (User && User->ShouldShowFocus(Widget))
4798     Возвращает true
4801 Возвращает false
```

<a id="sym-1554567"></a>

## FSlateApplication::GetRelevantNavConfig

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4804 · function

```
TSharedRef<FNavigationConfig> FSlateApplication::GetRelevantNavConfig(int32 UserIndex) const
```

AST с фрагментами · строки 4804–4825

```
4806 Объявляет — TSharedPtr<FNavigationConfig> RelevantNavConfig = NavigationConfig;
4807 Если (TSharedPtr<const FSlateUser> User = GetUser(UserIndex))
4809   Ветка препроцессора — #if WITH_EDITOR
4811     Если (UserIndex == GetUserIndexForKeyboard() && !IsFocusInViewport(AllGameViewports, User->GetWeakFocusPath()))
4813       Записывает в RelevantNavConfig значение EditorNavigationConfig
4815     Фрагмент с неоднозначным синтаксисом — else
4817   Если (TSharedPtr<FNavigationConfig> UserNavConfig = User->GetUserNavigationConfig())
4820     Записывает в RelevantNavConfig значение UserNavConfig
4824 Возвращает RelevantNavConfig.ToSharedRef()
```

<a id="sym-1554568"></a>

## FSlateApplication::HasUserFocusedDescendants

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4827 · function

```
bool FSlateApplication::HasUserFocusedDescendants(const TSharedRef<const SWidget> & Widget,int32 UserIndex) const
```

AST · строки 4827–4831

```
4829 Объявляет — TSharedPtr<const FSlateUser> User = GetUser(UserIndex);
4830 Возвращает User && User->HasFocusedDescendants(Widget)
```

<a id="sym-1554569"></a>

## FSlateApplication::HasFocusedDescendants

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4833 · function

```
bool FSlateApplication::HasFocusedDescendants(const TSharedRef<const SWidget> & Widget) const
```

AST · строки 4833–4843

```
4835 Перебор — for (const TSharedPtr<FSlateUser>& User : Users)
4837   Если (User && User->HasFocusedDescendants(Widget))
4839     Возвращает true
4842 Возвращает false
```

<a id="sym-1554570"></a>

## FSlateApplication::IsExternalUIOpened

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4845 · function

```
bool FSlateApplication::IsExternalUIOpened()
```

AST · строки 4845–4848

```
4847 Возвращает bIsExternalUIOpened
```

<a id="sym-1554571"></a>

## FSlateApplication::MakeImage

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4851 · function

```
TSharedRef<SImage> FSlateApplication::MakeImage(const TAttribute<const FSlateBrush * > & Image,const TAttribute<FSlateColor> & Color,const TAttribute<EVisibility> & Visibility) const
```

AST · строки 4851–4857

```
4853 Возвращает SNew(SImage) .ColorAndOpacity(Color) .Image(Image) .Visibility(Visibility)
```

<a id="sym-1554572"></a>

## FSlateApplication::MakeWindowTitleBar

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4860 · function

```
TSharedRef<SWidget> FSlateApplication::MakeWindowTitleBar(const FWindowTitleBarArgs & InArgs,TSharedPtr<IWindowTitleBar> & OutTitleBar) const
```

AST · строки 4860–4869

```
4862 Объявляет — TSharedRef<SWindowTitleBar> TitleBar = SNew(SWindowTitleBar, InArgs.Window, InArgs.CenterContent, InArgs.CenterContentAlignment) .Visibility(EVisibility::SelfHitTestInvisible) .CloseButtonToolTipText(InArgs.CloseButtonToolTipText);
4866 Записывает в OutTitleBar значение TitleBar
4868 Возвращает TitleBar
```

<a id="sym-1554573"></a>

## FSlateApplication::MakeToolTip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4872 · function

```
TSharedRef<IToolTip> FSlateApplication::MakeToolTip(const TAttribute<FText> & ToolTipText)
```

AST · строки 4872–4875

```
4874 Возвращает MakeShared<SDeferredToolTipText>(ToolTipText)
```

<a id="sym-1554574"></a>

## FSlateApplication::MakeToolTip

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4878 · function

```
TSharedRef<IToolTip> FSlateApplication::MakeToolTip(const FText & ToolTipText)
```

AST · строки 4878–4881

```
4880 Возвращает MakeShared<SDeferredToolTipText>(ToolTipText)
```

<a id="sym-1554575"></a>

## FSlateApplication::ShouldProcessUserInputMessages

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4886 · function

```
bool FSlateApplication::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

AST · строки 4886–4901

```
4888 Объявляет — TSharedPtr< SWindow > Window;
4889 Если ( PlatformWindow.IsValid() )
4891   Записывает в Window значение FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow.ToSharedRef() )
4894 Если (ActiveModalWindows.Num() == 0 || (Window.IsValid() && (Window->IsDescendantOf(GetActiveModalWindow()) || ActiveModalWindows.Top() == Window || IsWindowHousingInteractiveTooltip(Window.ToSharedRef()))))
4898   Возвращает true
4900 Возвращает false
```

<a id="sym-1554576"></a>

## FSlateApplication::OnKeyChar

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4903 · function

```
bool FSlateApplication::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

AST · строки 4903–4907

```
4905 Объявляет — FCharacterEvent CharacterEvent( Character, PlatformApplication->GetModifierKeys(), 0, IsRepeat );
4906 Возвращает ProcessKeyCharEvent( CharacterEvent )
```

<a id="sym-1554577"></a>

## FSlateApplication::ProcessKeyCharEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4909 · function

```
bool FSlateApplication::ProcessKeyCharEvent(const FCharacterEvent & InCharacterEvent)
```

AST · строки 4909–4951

```
4911 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessKeyChar)
4913 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
4914   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::KeyChar, InCharacterEvent);
4917 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
4919 Объявляет — FReply Reply = FReply::Unhandled();
4924 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(InCharacterEvent);
4925 Объявляет — TSharedRef<FWidgetPath> EventPathRef = User->GetFocusPath();
4926 Объявляет — const FWidgetPath& EventPath = EventPathRef.Get();
4929 Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
4932 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessKeyChar_RouteAlongFocusPath)
4933 Записывает в Reply значение FEventRouter::RouteAlongFocusPath(this, FEventRouter::FBubblePolicy(EventPath), InCharacterEvent, [](const FArrangedWidget& SomeWidgetGettingEvent, const FCharacterEvent& Event) { SCOPE_CYCLE_COUNTER(STAT_ProcessKeyChar_Call_OnKeyChar); if (SomeWidgetGettingEvent.Widget->IsEnabled()) { const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyChar(SomeWidgetGettingEvent.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyChar, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetCharacter()); #endif return TempReply; } return FReply::Unhandled(); }, ESlateDebuggingInputEvent::KeyChar)
4950 Возвращает Reply.IsEventHandled()
```

<a id="sym-1554578"></a>

## FSlateApplication::ProcessKeyCharEvent::__anon109c44081b02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4934 · function

```
FSlateApplication::ProcessKeyCharEvent::__anon109c44081b02(const FArrangedWidget& SomeWidgetGettingEvent, const FCharacterEvent& Event)
```

Лямбда AST · строки 4934–4947

```
4933 Захват лямбды — []
4935 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessKeyChar_Call_OnKeyChar)
4937 Если (SomeWidgetGettingEvent.Widget->IsEnabled())
4939   Объявляет — const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyChar(SomeWidgetGettingEvent.Geometry, Event);
4940   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
4941     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyChar, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetCharacter())
4943   Возвращает TempReply
4946 Возвращает FReply::Unhandled()
```

<a id="sym-1554579"></a>

## FSlateApplication::OnKeyDown

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4953 · function

```
bool FSlateApplication::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 4953–4959

```
4955 Объявляет — FKey const Key = FInputKeyManager::Get().GetKeyFromCodes( KeyCode, CharacterCode );
4956 Объявляет — FKeyEvent KeyEvent(Key, PlatformApplication->GetModifierKeys(), GetUserIndexForKeyboard(), IsRepeat, CharacterCode, KeyCode);
4958 Возвращает ProcessKeyDownEvent( KeyEvent )
```

<a id="sym-1554580"></a>

## FSlateApplication::ProcessKeyDownEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 4961 · function

```
bool FSlateApplication::ProcessKeyDownEvent(const FKeyEvent & InKeyEvent)
```

AST · строки 4961–5076

```
4963 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessKeyDown)
4965 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
4966   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::KeyDown, InKeyEvent);
4969 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
4971 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(InKeyEvent);
4973 Ветка препроцессора — #if WITH_EDITOR
4975   Если (OnApplicationPreInputKeyDownListenerEvent.IsBound())
4977     Вызывает OnApplicationPreInputKeyDownListenerEvent.Broadcast(InKeyEvent)
4982 Если (InputPreProcessors.HandleKeyDownEvent(*this, InKeyEvent))
4984   Возвращает true
4987 Объявляет — FReply Reply = FReply::Unhandled();
4989 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
4992 Если (SlateUser->IsDragDropping() && InKeyEvent.GetKey() == EKeys::Escape)
4995   Вызывает SlateUser->CancelDragDrop()
4996   Записывает в Reply значение FReply::Handled()
4998 Иначе
5000   Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
5002   Ветка препроцессора — #if SLATE_HAS_WIDGET_REFLECTOR
5004     Если ( InKeyEvent.GetKey() == EKeys::Escape )
5006       Объявляет — TSharedPtr<IWidgetReflector> WidgetReflector = WidgetReflectorPtr.Pin();
5007       Объявляет — const bool bIsWidgetReflectorPicking = WidgetReflector.IsValid() && WidgetReflector->IsInPickingMode();
5008       Если ( bIsWidgetReflectorPicking )
5010         Вызывает WidgetReflector->OnWidgetPicked()
5011         Записывает в Reply значение FReply::Handled()
5013         Возвращает Reply.IsEventHandled()
5018   Объявляет — TSharedRef<FWidgetPath> EventPathRef = SlateUser->GetFocusPath();
5019   Объявляет — const FWidgetPath& EventPath = EventPathRef.Get();
5022   Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
5025   Записывает в Reply значение FEventRouter::RouteAlongFocusPath(this, FEventRouter::FTunnelPolicy(EventPath), InKeyEvent, [] (const FArrangedWidget& CurrentWidget, const FKeyEvent& Event) { if (CurrentWidget.Widget->IsEnabled()) { const FReply TempReply = CurrentWidget.Widget->OnPreviewKeyDown(CurrentWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewKeyDown, &Event, TempReply, CurrentWidget.Widget, Event.GetKey().GetFName()); #endif return TempReply; } else { #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::PreviewKeyDown, &Event, CurrentWidget.Widget); #endif } return FReply::Unhandled(); }, ESlateDebuggingInputEvent::PreviewKeyDown)
5045   Если ( !Reply.IsEventHandled() )
5047     Записывает в Reply значение FEventRouter::RouteAlongFocusPath(this, FEventRouter::FBubblePolicy(EventPath), InKeyEvent, [] (const FArrangedWidget& SomeWidgetGettingEvent, const FKeyEvent& Event) { if (SomeWidgetGettingEvent.Widget->IsEnabled()) { const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyDown(SomeWidgetGettingEvent.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyDown, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().GetFName()); #endif return TempReply; } else { #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::KeyDown, &Event, SomeWidgetGettingEvent.Widget); #endif } return FReply::Unhandled(); }, ESlateDebuggingInputEvent::KeyDown)
5069   Если ( !Reply.IsEventHandled() && UnhandledKeyDownEventHandler.IsBound() )
5071     Записывает в Reply значение UnhandledKeyDownEventHandler.Execute(InKeyEvent)
5075 Возвращает Reply.IsEventHandled()
```

<a id="sym-1554581"></a>

## FSlateApplication::ProcessKeyDownEvent::__anon109c44081c02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5026 · function

```
FSlateApplication::ProcessKeyDownEvent::__anon109c44081c02(const FArrangedWidget& CurrentWidget, const FKeyEvent& Event)
```

Лямбда AST · строки 5026–5042

```
5025 Захват лямбды — []
5027 Если (CurrentWidget.Widget->IsEnabled())
5029   Объявляет — const FReply TempReply = CurrentWidget.Widget->OnPreviewKeyDown(CurrentWidget.Geometry, Event);
5030   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5031     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewKeyDown, &Event, TempReply, CurrentWidget.Widget, Event.GetKey().GetFName())
5033   Возвращает TempReply
5035 Иначе
5037   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5038     Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::PreviewKeyDown, &Event, CurrentWidget.Widget)
5041 Возвращает FReply::Unhandled()
```

<a id="sym-1554582"></a>

## FSlateApplication::ProcessKeyDownEvent::__anon109c44081d02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5048 · function

```
FSlateApplication::ProcessKeyDownEvent::__anon109c44081d02(const FArrangedWidget& SomeWidgetGettingEvent, const FKeyEvent& Event)
```

Лямбда AST · строки 5048–5065

```
5047 Захват лямбды — []
5049 Если (SomeWidgetGettingEvent.Widget->IsEnabled())
5051   Объявляет — const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyDown(SomeWidgetGettingEvent.Geometry, Event);
5052   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5053     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyDown, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().GetFName())
5055   Возвращает TempReply
5057 Иначе
5059   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5060     Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::KeyDown, &Event, SomeWidgetGettingEvent.Widget)
5064 Возвращает FReply::Unhandled()
```

<a id="sym-1554583"></a>

## FSlateApplication::OnKeyUp

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5078 · function

```
bool FSlateApplication::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 5078–5084

```
5080 Объявляет — FKey const Key = FInputKeyManager::Get().GetKeyFromCodes( KeyCode, CharacterCode );
5081 Объявляет — FKeyEvent KeyEvent(Key, PlatformApplication->GetModifierKeys(), GetUserIndexForKeyboard(), IsRepeat, CharacterCode, KeyCode);
5083 Возвращает ProcessKeyUpEvent( KeyEvent )
```

<a id="sym-1554584"></a>

## FSlateApplication::ProcessKeyUpEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5086 · function

```
bool FSlateApplication::ProcessKeyUpEvent(const FKeyEvent & InKeyEvent)
```

AST · строки 5086–5136

```
5088 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessKeyUp)
5090 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5091   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::KeyUp, InKeyEvent);
5094 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5097 Если (InputPreProcessors.HandleKeyUpEvent(*this, InKeyEvent))
5099   Возвращает true
5102 Объявляет — FReply Reply = FReply::Unhandled();
5104 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
5106 Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
5109 Объявляет — TSharedRef<FWidgetPath> EventPathRef = GetOrCreateUser(InKeyEvent)->GetFocusPath();
5110 Объявляет — const FWidgetPath& EventPath = EventPathRef.Get();
5113 Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
5115 Записывает в Reply значение FEventRouter::RouteAlongFocusPath(this, FEventRouter::FBubblePolicy(EventPath), InKeyEvent, [](const FArrangedWidget& SomeWidgetGettingEvent, const FKeyEvent& Event) { if (SomeWidgetGettingEvent.Widget->IsEnabled()) { const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyUp(SomeWidgetGettingEvent.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyUp, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().ToString()); #endif return TempReply; } return FReply::Unhandled(); }, ESlateDebuggingInputEvent::KeyUp)
5130 Если (!Reply.IsEventHandled() && UnhandledKeyUpEventHandler.IsBound())
5132   Записывает в Reply значение UnhandledKeyUpEventHandler.Execute(InKeyEvent)
5135 Возвращает Reply.IsEventHandled()
```

<a id="sym-1554585"></a>

## FSlateApplication::ProcessKeyUpEvent::__anon109c44081e02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5116 · function

```
FSlateApplication::ProcessKeyUpEvent::__anon109c44081e02(const FArrangedWidget& SomeWidgetGettingEvent, const FKeyEvent& Event)
```

Лямбда AST · строки 5116–5127

```
5115 Захват лямбды — []
5117 Если (SomeWidgetGettingEvent.Widget->IsEnabled())
5119   Объявляет — const FReply TempReply = SomeWidgetGettingEvent.Widget->OnKeyUp(SomeWidgetGettingEvent.Geometry, Event);
5120   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5121     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::KeyUp, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().ToString())
5123   Возвращает TempReply
5126 Возвращает FReply::Unhandled()
```

<a id="sym-1554586"></a>

## FSlateApplication::OnInputLanguageChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5138 · function

```
void FSlateApplication::OnInputLanguageChanged()
```

AST · строки 5138–5141

```
5140 Вызывает FInputKeyManager::Get().InitKeyMappings()
```

<a id="sym-1554587"></a>

## FSlateApplication::ProcessAnalogInputEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5143 · function

```
bool FSlateApplication::ProcessAnalogInputEvent(const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 5143–5196

```
5145 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessAnalogInput)
5147 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5148   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::AnalogInput, InAnalogInputEvent);
5151 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5153 Объявляет — FReply Reply = FReply::Unhandled();
5156 Если (InputPreProcessors.HandleAnalogInputEvent(*this, InAnalogInputEvent))
5158   Записывает в Reply значение FReply::Handled()
5161 Если (!Reply.IsEventHandled())
5163   Объявляет — TSharedRef<FWidgetPath> EventPathRef = GetOrCreateUser(InAnalogInputEvent)->GetFocusPath();
5164   Объявляет — const FWidgetPath& EventPath = EventPathRef.Get();
5166   Объявляет — FAnalogInputEvent ModifiedEvent(InAnalogInputEvent);
5167   Вызывает ModifiedEvent.SetEventPath(EventPath)
5170   Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
5172   Записывает в Reply значение FEventRouter::RouteAlongFocusPath(this, FEventRouter::FBubblePolicy(EventPath), ModifiedEvent, [](const FArrangedWidget& SomeWidgetGettingEvent, const FAnalogInputEvent& Event) { if (SomeWidgetGettingEvent.Widget->IsEnabled()) { const FReply TempReply = SomeWidgetGettingEvent.Widget->OnAnalogValueChanged(SomeWidgetGettingEvent.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::AnalogInput, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().ToString()); #endif return TempReply; } return FReply::Unhandled(); }, ESlateDebuggingInputEvent::AnalogInput)
5188 Объявляет — const TSharedRef<FNavigationConfig> RelevantNavConfig = GetRelevantNavConfig(InAnalogInputEvent.GetUserIndex());
5189 Если (RelevantNavConfig->IsAnalogEventBeyondNavigationThreshold(InAnalogInputEvent))
5191   Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
5192   Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
5195 Возвращает Reply.IsEventHandled()
```

<a id="sym-1554588"></a>

## FSlateApplication::ProcessAnalogInputEvent::__anon109c44081f02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5173 · function

```
FSlateApplication::ProcessAnalogInputEvent::__anon109c44081f02(const FArrangedWidget& SomeWidgetGettingEvent, const FAnalogInputEvent& Event)
```

Лямбда AST · строки 5173–5184

```
5172 Захват лямбды — []
5174 Если (SomeWidgetGettingEvent.Widget->IsEnabled())
5176   Объявляет — const FReply TempReply = SomeWidgetGettingEvent.Widget->OnAnalogValueChanged(SomeWidgetGettingEvent.Geometry, Event);
5177   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5178     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::AnalogInput, &Event, TempReply, SomeWidgetGettingEvent.Widget, Event.GetKey().ToString())
5180   Возвращает TempReply
5183 Возвращает FReply::Unhandled()
```

<a id="sym-1554589"></a>

## TranslateMouseButtonToKey

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5198 · function

```
FKey TranslateMouseButtonToKey(const EMouseButtons::Type Button)
```

AST · строки 5198–5222

```
5200 Объявляет — FKey Key = EKeys::Invalid;
5202 Выбор ветви — switch( Button )
5204   Ветка EMouseButtons::Left
5205     Записывает в Key значение EKeys::LeftMouseButton
5206     Выходит из ближайшего цикла или switch — break;
5207   Ветка EMouseButtons::Middle
5208     Записывает в Key значение EKeys::MiddleMouseButton
5209     Выходит из ближайшего цикла или switch — break;
5210   Ветка EMouseButtons::Right
5211     Записывает в Key значение EKeys::RightMouseButton
5212     Выходит из ближайшего цикла или switch — break;
5213   Ветка EMouseButtons::Thumb01
5214     Записывает в Key значение EKeys::ThumbMouseButton
5215     Выходит из ближайшего цикла или switch — break;
5216   Ветка EMouseButtons::Thumb02
5217     Записывает в Key значение EKeys::ThumbMouseButton2
5218     Выходит из ближайшего цикла или switch — break;
5221 Возвращает Key
```

<a id="sym-1554590"></a>

## FSlateApplication::SetGameIsFakingTouchEvents

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5224 · function

```
void FSlateApplication::SetGameIsFakingTouchEvents(const bool bIsFaking,FVector2D * CursorLocation)
```

AST · строки 5224–5237

```
5228 Если ( bIsGameFakingTouch != bIsFaking )
5230   Если (bAllowFakingTouch && bIsFakingTouched && !bIsFaking && bIsGameFakingTouch && !bIsFakingTouch)
5232     Вызывает OnTouchEnded((CursorLocation ? *CursorLocation : PlatformApplication->Cursor->GetPosition()), 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice())
5235   Записывает в bIsGameFakingTouch значение bIsFaking
```

<a id="sym-1554591"></a>

## FSlateApplication::SetGameAllowsFakingTouchEvents

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5239 · function

```
void FSlateApplication::SetGameAllowsFakingTouchEvents(const bool bAllowFaking)
```

AST · строки 5239–5246

```
5241 Записывает в bAllowFakingTouch значение bAllowFaking
5242 Если (!bAllowFaking && IsFakingTouchEvents())
5244   Вызывает SetGameIsFakingTouchEvents(bAllowFaking)
```

<a id="sym-1554592"></a>

## FSlateApplication::IsFakingTouchEvents

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5248 · function

```
bool FSlateApplication::IsFakingTouchEvents() const
```

AST · строки 5248–5251

```
5250 Возвращает bAllowFakingTouch && (bIsFakingTouch || bIsGameFakingTouch)
```

<a id="sym-1554593"></a>

## FSlateApplication::OnMouseDown

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5253 · function

```
bool FSlateApplication::OnMouseDown(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button)
```

AST · строки 5253–5256

```
5255 Возвращает OnMouseDown(PlatformWindow, Button, GetCursorPos())
```

<a id="sym-1554594"></a>

## FSlateApplication::OnMouseDown

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5258 · function

```
bool FSlateApplication::OnMouseDown(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 5258–5290

```
5261 Если (IsFakingTouchEvents() && Button == EMouseButtons::Left)
5263   Записывает в bIsFakingTouched значение true
5264   Возвращает OnTouchStarted( PlatformWindow, PlatformApplication->Cursor->GetPosition(), 1.0f, /* touch index */ 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice() )
5267 Объявляет — FKey Key = TranslateMouseButtonToKey( Button );
5273 Если (GetUserIndexForMouse() == CursorUserIndex)
5275   Вызывает PressedMouseButtons.Add(Key)
5278 Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, CursorPos, GetLastCursorPos(), PressedMouseButtons, Key, 0, PlatformApplication->GetModifierKeys() );
5289 Возвращает ProcessMouseButtonDownEvent( PlatformWindow, MouseEvent )
```

<a id="sym-1554595"></a>

## FSlateApplication::ProcessMouseButtonDownEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5292 · function

```
bool FSlateApplication::ProcessMouseButtonDownEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & MouseEvent)
```

AST · строки 5292–5412

```
5294 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessMouseButtonDown)
5296 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5298 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5299   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MouseButtonDown, MouseEvent);
5302 Ветка препроцессора — #if WITH_EDITOR
5304   Если (OnApplicationMousePreInputButtonDownListenerEvent.IsBound())
5306     Вызывает OnApplicationMousePreInputButtonDownListenerEvent.Broadcast(MouseEvent)
5310 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
5311 Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
5313 Если (PlatformWindow.IsValid())
5315   Вызывает PlatformApplication->SetCapture(PlatformWindow)
5318 Если (MouseEvent.GetUserIndex() == CursorUserIndex)
5320   Вызывает PressedMouseButtons.Add(MouseEvent.GetEffectingButton())
5324 Если (InputPreProcessors.HandleMouseButtonDownEvent(*this, MouseEvent))
5326   Возвращает true
5329 Объявляет — bool bInGame = false;
5332 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(MouseEvent);
5333 Если (!SlateUser->IsDragDropping())
5335   Объявляет — FReply Reply = FReply::Unhandled();
5336   Если (SlateUser->HasCapture(MouseEvent.GetPointerIndex()))
5338     Объявляет — FWidgetPath MouseCaptorPath = SlateUser->GetCaptorPath(MouseEvent.GetPointerIndex(), FWeakWidgetPath::EInterruptedPathHandling::Truncate, &MouseEvent);
5339     Объявляет — FArrangedWidget& MouseCaptorWidget = MouseCaptorPath.Widgets.Last();
5342     Объявляет — FScopedSwitchWorldHack SwitchWorld(MouseCaptorPath);
5343     Записывает в bInGame значение FApp::IsGame()
5345     Объявляет — FPointerEvent TransformedPointerEvent = TransformPointerEvent(MouseEvent, MouseCaptorPath.GetWindow());
5347     Записывает в Reply значение FEventRouter::Route<FReply>(this, FEventRouter::FToLeafmostPolicy(MouseCaptorPath), TransformedPointerEvent, [] (const FArrangedWidget& InMouseCaptorWidget, const FPointerEvent& Event) { const FReply TempReply = InMouseCaptorWidget.Widget->OnPreviewMouseButtonDown(InMouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewMouseButtonDown, &Event, TempReply, InMouseCaptorWidget.Widget); #endif return TempReply; }, ESlateDebuggingInputEvent::PreviewMouseButtonDown)
5356     Если ( !Reply.IsEventHandled() )
5358       Записывает в Reply значение FEventRouter::Route<FReply>(this, FEventRouter::FToLeafmostPolicy(MouseCaptorPath), TransformedPointerEvent, [this] (const FArrangedWidget& InMouseCaptorWidget, const FPointerEvent& Event) { FReply TempReply = FReply::Unhandled(); if ( Event.IsTouchEvent() ) { TempReply = InMouseCaptorWidget.Widget->OnTouchStarted(InMouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchStart, &Event, TempReply, InMouseCaptorWidget.Widget); #endif } if ( !Event.IsTouchEvent() || ( !TempReply.IsEventHandled() && this->bTouchFallbackToMouse ) ) { TempReply = InMouseCaptorWidget.Widget->OnMouseButtonDown(InMouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDown, &Event, TempReply, InMouseCaptorWidget.Widget); #endif } return TempReply; }, ESlateDebuggingInputEvent::MouseButtonDown)
5380   Иначе
5382     Объявляет — FWidgetPath WidgetsUnderCursor = LocateWindowUnderMouse( MouseEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, SlateUser->GetUserIndex());
5384     Вызывает PopupSupport.SendNotifications( WidgetsUnderCursor )
5387     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetsUnderCursor);
5388     Записывает в bInGame значение FApp::IsGame()
5391     Записывает в Reply значение RoutePointerDownEvent(WidgetsUnderCursor, MouseEvent)
5396   Если (Reply.IsEventHandled() && !bInGame && !MouseEvent.IsTouchEvent())
5399     Если ( Reply.ShouldThrottle() && !MouseButtonDownResponsivnessThrottle.IsValid() )
5401       Записывает в MouseButtonDownResponsivnessThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
5403     Иначе
5403       Если ( !Reply.ShouldThrottle() && MouseButtonDownResponsivnessThrottle.IsValid() )
5406         Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode( MouseButtonDownResponsivnessThrottle )
5411 Возвращает true
```

<a id="sym-1554596"></a>

## FSlateApplication::ProcessMouseButtonDownEvent::__anon109c44082002

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5348 · function

```
FSlateApplication::ProcessMouseButtonDownEvent::__anon109c44082002(const FArrangedWidget& InMouseCaptorWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 5348–5354

```
5347 Захват лямбды — []
5349 Объявляет — const FReply TempReply = InMouseCaptorWidget.Widget->OnPreviewMouseButtonDown(InMouseCaptorWidget.Geometry, Event);
5350 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5351   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewMouseButtonDown, &Event, TempReply, InMouseCaptorWidget.Widget)
5353 Возвращает TempReply
```

<a id="sym-1554597"></a>

## FSlateApplication::ProcessMouseButtonDownEvent::__anon109c44082102

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5360 · function

```
FSlateApplication::ProcessMouseButtonDownEvent::__anon109c44082102(const FArrangedWidget& InMouseCaptorWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 5360–5377

```
5359 Захват лямбды — [this]
5361 Объявляет — FReply TempReply = FReply::Unhandled();
5362 Если ( Event.IsTouchEvent() )
5364   Записывает в TempReply значение InMouseCaptorWidget.Widget->OnTouchStarted(InMouseCaptorWidget.Geometry, Event)
5365   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5366     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchStart, &Event, TempReply, InMouseCaptorWidget.Widget)
5369 Если ( !Event.IsTouchEvent() || ( !TempReply.IsEventHandled() && this->bTouchFallbackToMouse ) )
5371   Записывает в TempReply значение InMouseCaptorWidget.Widget->OnMouseButtonDown(InMouseCaptorWidget.Geometry, Event)
5372   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5373     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDown, &Event, TempReply, InMouseCaptorWidget.Widget)
5376 Возвращает TempReply
```

<a id="sym-1554598"></a>

## FSlateApplication::RoutePointerDownEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5414 · function

```
FReply FSlateApplication::RoutePointerDownEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

AST с фрагментами · строки 5414–5534

```
5416 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5418 Объявляет — FPointerEvent TransformedPointerEvent = WidgetsUnderPointer.IsValid() ? TransformPointerEvent(PointerEvent, WidgetsUnderPointer.GetWindow()) : PointerEvent;
5420 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(PointerEvent);
5421 Вызывает SlateUser->UpdatePointerPosition(PointerEvent)
5423 Ветка препроцессора — #if PLATFORM_MAC
5424   Объявляет — void* ActiveWindow = FMacPlatformApplicationMisc::GetActiveWindowPtr();
5425   Объявляет — const bool bNeedToActivateWindow = ( ActiveWindow == nullptr );
5426   Ветка препроцессора — #else
5427     Объявляет — const bool bNeedToActivateWindow = false;
5430 Объявляет — const TSharedPtr<SWidget> PreviouslyFocusedWidget = GetKeyboardFocusedWidget();
5432 Объявляет — FReply Reply = FEventRouter::Route<FReply>( this, FEventRouter::FTunnelPolicy( WidgetsUnderPointer ), TransformedPointerEvent, []( const FArrangedWidget TargetWidget, const FPointerEvent& Event ) { const FReply TempReply = TargetWidget.Widget->OnPreviewMouseButtonDown(TargetWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewMouseButtonDown, &Event, TempReply, TargetWidget.Widget); #endif return TempReply; }, ESlateDebuggingInputEvent::PreviewMouseButtonDown);
5441 Если ( !Reply.IsEventHandled() )
5443   Записывает в Reply значение FEventRouter::Route<FReply>( this, FEventRouter::FBubblePolicy( WidgetsUnderPointer ), TransformedPointerEvent, [this]( const FArrangedWidget TargetWidget, const FPointerEvent& Event ) { FReply TempReply = FReply::Unhandled(); if( !TempReply.IsEventHandled() ) { if( Event.IsTouchEvent() ) { TempReply = TargetWidget.Widget->OnTouchStarted( TargetWidget.Geometry, Event ); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchStart, &Event, TempReply, TargetWidget.Widget); #endif } if( !Event.IsTouchEvent() || ( !TempReply.IsEventHandled() && this->bTouchFallbackToMouse ) ) { TempReply = TargetWidget.Widget->OnMouseButtonDown( TargetWidget.Geometry, Event ); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDown, &Event, TempReply, TargetWidget.Widget); #endif } } return TempReply; }, ESlateDebuggingInputEvent::MouseButtonDown)
5467   Если (PointerEvent.IsTouchEvent() && !IsFakingTouchEvents())
5469     Цикл — for (int32 WidgetIndex = WidgetsUnderPointer.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
5471       Объявляет — const FArrangedWidget& TargetWidget = WidgetsUnderPointer.Widgets[WidgetIndex];
5473       Вызывает TargetWidget.Widget->OnMouseEnter(TargetWidget.Geometry, TransformedPointerEvent)
5474       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5475         Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseEnter, &TransformedPointerEvent, TargetWidget.Widget)
5481 Ветка препроцессора — #if PLATFORM_MAC
5482   Объявляет — const bool bIsDetectingLMBDrag = PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && SlateUser->IsDetectingDrag(PointerEvent.GetPointerIndex());
5487 Объявляет — const bool bFocusChangedByEventHandler = PreviouslyFocusedWidget != GetKeyboardFocusedWidget();
5488 Если ( ( !bFocusChangedByEventHandler || bNeedToActivateWindow ) && ( !Reply.GetUserFocusRecepient().IsValid() #if PLATFORM_MAC || bIsDetectingLMBDrag #endif ) )
5496   Цикл — for ( int32 WidgetIndex = WidgetsUnderPointer.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex )
5498     Объявляет — const FArrangedWidget& CurWidget = WidgetsUnderPointer.Widgets[WidgetIndex];
5499     Если ( CurWidget.Widget->SupportsKeyboardFocus() )
5501       Объявляет — FWidgetPath NewFocusedWidgetPath = WidgetsUnderPointer.GetPathDownTo(CurWidget.Widget);
5502       Вызывает SetUserFocus(PointerEvent.GetUserIndex(), NewFocusedWidgetPath, EFocusCause::Mouse)
5503       Выходит из ближайшего цикла или switch — break;
5507   Ветка препроцессора — #if PLATFORM_MAC
5508     Объявляет — const bool bIsVirtualInteraction = WidgetsUnderPointer.TopLevelWindow.IsValid() ? WidgetsUnderPointer.TopLevelWindow->IsVirtualWindow() : false;
5509     Если ( !bIsVirtualInteraction )
5511       Объявляет — TSharedPtr<SWindow> TopLevelWindow = WidgetsUnderPointer.TopLevelWindow;
5512       Если ( bNeedToActivateWindow || ( TopLevelWindow.IsValid() && TopLevelWindow->GetNativeWindow()->GetOSWindowHandle() != ActiveWindow ) )
5516         Объявляет — const bool bIsContextMenu = TopLevelWindow.IsValid() && !TopLevelWindow->IsRegularWindow() && TopLevelWindow->HasMinimizeBox() && TopLevelWindow->HasMaximizeBox();
5517         Если ( !bIsContextMenu && bIsDetectingLMBDrag && ActiveWindow == FMacPlatformApplicationMisc::GetActiveWindowPtr())
5519           Объявляет — TMap<TSharedRef<FSlateUser>, TMap<uint32, FWeakWidgetPath>> AllPointerCaptors;
5520           Вызывает ForEachUser([&AllPointerCaptors](FSlateUser& User) { AllPointerCaptors.Add(User.AsShared(), User.GetCaptorPathsByIndex()); })
5521           Вызывает FPlatformApplicationMisc::ActivateApplication()
5522           Если ( TopLevelWindow.IsValid() )
5524             Вызывает TopLevelWindow->BringToFront(true)
5526           Вызывает ForEachUser([&AllPointerCaptors](FSlateUser& User) { User.RestoreCaptorPathsByIndex(AllPointerCaptors.FindChecked(User.AsShared())); })
5533 Возвращает Reply
```

<a id="sym-1554599"></a>

## FSlateApplication::RoutePointerDownEvent::__anon109c44082202

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5433 · function

```
FSlateApplication::RoutePointerDownEvent::__anon109c44082202( const FArrangedWidget TargetWidget, const FPointerEvent& Event )
```

Лямбда AST · строки 5433–5439

```
5432 Захват лямбды — []
5434 Объявляет — const FReply TempReply = TargetWidget.Widget->OnPreviewMouseButtonDown(TargetWidget.Geometry, Event);
5435 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5436   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::PreviewMouseButtonDown, &Event, TempReply, TargetWidget.Widget)
5438 Возвращает TempReply
```

<a id="sym-1554600"></a>

## FSlateApplication::RoutePointerDownEvent::__anon109c44082302

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5444 · function

```
FSlateApplication::RoutePointerDownEvent::__anon109c44082302( const FArrangedWidget TargetWidget, const FPointerEvent& Event )
```

Лямбда AST · строки 5444–5464

```
5443 Захват лямбды — [this]
5445 Объявляет — FReply TempReply = FReply::Unhandled();
5446 Если ( !TempReply.IsEventHandled() )
5448   Если ( Event.IsTouchEvent() )
5450     Записывает в TempReply значение TargetWidget.Widget->OnTouchStarted( TargetWidget.Geometry, Event )
5451     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5452       Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchStart, &Event, TempReply, TargetWidget.Widget)
5455   Если ( !Event.IsTouchEvent() || ( !TempReply.IsEventHandled() && this->bTouchFallbackToMouse ) )
5457     Записывает в TempReply значение TargetWidget.Widget->OnMouseButtonDown( TargetWidget.Geometry, Event )
5458     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5459       Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDown, &Event, TempReply, TargetWidget.Widget)
5463 Возвращает TempReply
```

<a id="sym-1554601"></a>

## FSlateApplication::RoutePointerDownEvent::__anon109c44082402

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5520 · function

```
FSlateApplication::RoutePointerDownEvent::__anon109c44082402(FSlateUser& User)
```

Лямбда AST · строки 5520–5520

```
5520 Захват лямбды — [&AllPointerCaptors]
5520 Вызывает AllPointerCaptors.Add(User.AsShared(), User.GetCaptorPathsByIndex())
```

<a id="sym-1554602"></a>

## FSlateApplication::RoutePointerDownEvent::__anon109c44082502

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5526 · function

```
FSlateApplication::RoutePointerDownEvent::__anon109c44082502(FSlateUser& User)
```

Лямбда AST · строки 5526–5526

```
5526 Захват лямбды — [&AllPointerCaptors]
5526 Вызывает User.RestoreCaptorPathsByIndex(AllPointerCaptors.FindChecked(User.AsShared()))
```

<a id="sym-1554603"></a>

## FSlateApplication::RoutePointerUpEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5537 · function

```
FReply FSlateApplication::RoutePointerUpEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

AST с фрагментами · строки 5537–5680

```
5539 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5541 Объявляет — FPointerEvent TransformedPointerEvent = WidgetsUnderPointer.IsValid() ? TransformPointerEvent(PointerEvent, WidgetsUnderPointer.GetWindow()) : PointerEvent;
5543 Объявляет — FReply Reply = FReply::Unhandled();
5544 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(PointerEvent);
5545 Объявляет — const bool bIsDragDropping = SlateUser->IsDragDroppingAffected(PointerEvent);
5546 Объявляет — TSharedPtr<FDragDropOperation> LocalDragDropContent;
5548 Объявляет — bool bDropWasHandled = false;
5549 Объявляет — FWidgetPath LocalWidgetsUnderPointer = WidgetsUnderPointer;
5551 Если (SlateUser->HasCapture(PointerEvent.GetPointerIndex()))
5553   Объявляет — FWidgetPath MouseCaptorPath = SlateUser->GetCaptorPath(PointerEvent.GetPointerIndex(), FWeakWidgetPath::EInterruptedPathHandling::Truncate, &PointerEvent);
5554   Ветка препроцессора — #if PLATFORM_MAC
5556     Если ( MouseCaptorPath.Widgets.Num() > 0 )
5558       Если ( ensureMsgf(MouseCaptorPath.Widgets.Num() > 0, TEXT("A window had a widget with mouse capture. That entire window has been dismissed before the mouse up could be processed.")) )
5558         Операция — 
5562   Объявляет — FScopedSwitchWorldHack SwitchWorld( MouseCaptorPath );
5564   Записывает в Reply значение FEventRouter::Route<FReply>( this, FEventRouter::FToLeafmostPolicy(MouseCaptorPath), TransformedPointerEvent, [this]( const FArrangedWidget& TargetWidget, const FPointerEvent& Event ) { FReply TempReply = FReply::Unhandled(); if (Event.IsTouchEvent()) { TempReply = TargetWidget.Widget->OnTouchEnded(TargetWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchEnd, &Event, TempReply, TargetWidget.Widget); #endif } if (!Event.IsTouchEvent() || (!TempReply.IsEventHandled() && this->bTouchFallbackToMouse)) { TempReply = TargetWidget.Widget->OnMouseButtonUp( TargetWidget.Geometry, Event ); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonUp, &Event, TempReply, TargetWidget.Widget); #endif } if ( Event.IsTouchEvent() && !IsFakingTouchEvents() ) { // Generate a Leave event when a touch ends as well, since a touch can enter a widget and then end inside it TargetWidget.Widget->OnMouseLeave(Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseLeave, &Event, TargetWidget.Widget); #endif } return TempReply; }, ESlateDebuggingInputEvent::MouseButtonUp)
5597 Иначе
5599   Если (!LocalWidgetsUnderPointer.IsValid())
5601     Записывает в LocalWidgetsUnderPointer значение LocateWindowUnderMouse(PointerEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, SlateUser->GetUserIndex())
5605   Объявляет — FScopedSwitchWorldHack SwitchWorld(LocalWidgetsUnderPointer);
5607   Если (bIsDragDropping)
5610     Если (GSlateInputPointerUpFiresPointerMoveForDragDrop)
5612       Объявляет — const bool bIsSynthetic = true;
5613       Вызывает RoutePointerMoveEvent(LocalWidgetsUnderPointer, PointerEvent, bIsSynthetic)
5618     Записывает в LocalDragDropContent значение SlateUser->GetDragDropContent()
5619     Вызывает SlateUser->ResetDragDropContent()
5622   Записывает в Reply значение FEventRouter::Route<FReply>(this, FEventRouter::FBubblePolicy(LocalWidgetsUnderPointer), TransformedPointerEvent, [&](const FArrangedWidget& CurWidget, const FPointerEvent& Event) { if (bIsDragDropping) { FDragDropEvent LocalDropEvent(Event, LocalDragDropContent); const FReply TempDropReply = CurWidget.Widget->OnDrop(CurWidget.Geometry, LocalDropEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragDrop, &LocalDropEvent, TempDropReply, CurWidget.Widget); #endif return TempDropReply; } FReply TempReply = FReply::Unhandled(); if (Event.IsTouchEvent()) { TempReply = CurWidget.Widget->OnTouchEnded(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchEnd, &Event, TempReply, CurWidget.Widget); #endif } if (!Event.IsTouchEvent() || (!TempReply.IsEventHandled() && bTouchFallbackToMouse)) { TempReply = CurWidget.Widget->OnMouseButtonUp(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonUp, &Event, TempReply, CurWidget.Widget); #endif } return TempReply; }, ESlateDebuggingInputEvent::MouseButtonUp)
5656 Вызывает SlateUser->NotifyPointerReleased(PointerEvent, LocalWidgetsUnderPointer, LocalDragDropContent, Reply.IsEventHandled())
5658 Ветка препроцессора — #if PLATFORM_MAC
5660   Если (PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && !bIsDragDropping)
5662     Объявляет — TSharedPtr<SWindow> ActiveWindow = GetActiveTopLevelWindow();
5663     Если (ActiveWindow.IsValid() && !ActiveWindow->GetNativeWindow()->IsForegroundWindow() && !ActiveWindow->GetNativeWindow()->IsMinimized())
5665       Вызывает FPlatformApplicationMisc::ActivateApplication()
5667       Если (!ActiveWindow->IsVirtualWindow())
5669         Вызывает ActiveWindow->BringToFront(true)
5672     Иначе
5672       Если (FPlatformApplicationMisc::GetActiveWindowPtr() == nullptr)
5674         Вызывает FPlatformApplicationMisc::ActivateApplication()
5679 Возвращает Reply
```

<a id="sym-1554604"></a>

## FSlateApplication::RoutePointerUpEvent::__anon109c44082602

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5566 · function

```
FSlateApplication::RoutePointerUpEvent::__anon109c44082602( const FArrangedWidget& TargetWidget, const FPointerEvent& Event )
```

Лямбда AST · строки 5566–5594

```
5565 Захват лямбды — [this]
5567 Объявляет — FReply TempReply = FReply::Unhandled();
5568 Если (Event.IsTouchEvent())
5570   Записывает в TempReply значение TargetWidget.Widget->OnTouchEnded(TargetWidget.Geometry, Event)
5571   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5572     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchEnd, &Event, TempReply, TargetWidget.Widget)
5576 Если (!Event.IsTouchEvent() || (!TempReply.IsEventHandled() && this->bTouchFallbackToMouse))
5578   Записывает в TempReply значение TargetWidget.Widget->OnMouseButtonUp( TargetWidget.Geometry, Event )
5579   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5580     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonUp, &Event, TempReply, TargetWidget.Widget)
5584 Если ( Event.IsTouchEvent() && !IsFakingTouchEvents() )
5587   Вызывает TargetWidget.Widget->OnMouseLeave(Event)
5588   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5589     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseLeave, &Event, TargetWidget.Widget)
5593 Возвращает TempReply
```

<a id="sym-1554605"></a>

## FSlateApplication::RoutePointerUpEvent::__anon109c44082702

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5623 · function

```
FSlateApplication::RoutePointerUpEvent::__anon109c44082702(const FArrangedWidget& CurWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 5623–5653

```
5622 Захват лямбды — [&]
5624 Если (bIsDragDropping)
5626   Объявляет — FDragDropEvent LocalDropEvent(Event, LocalDragDropContent);
5627   Объявляет — const FReply TempDropReply = CurWidget.Widget->OnDrop(CurWidget.Geometry, LocalDropEvent);
5628   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5629     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragDrop, &LocalDropEvent, TempDropReply, CurWidget.Widget)
5631   Возвращает TempDropReply
5634 Объявляет — FReply TempReply = FReply::Unhandled();
5636 Если (Event.IsTouchEvent())
5638   Записывает в TempReply значение CurWidget.Widget->OnTouchEnded(CurWidget.Geometry, Event)
5639   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5640     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchEnd, &Event, TempReply, CurWidget.Widget)
5644 Если (!Event.IsTouchEvent() || (!TempReply.IsEventHandled() && bTouchFallbackToMouse))
5646   Записывает в TempReply значение CurWidget.Widget->OnMouseButtonUp(CurWidget.Geometry, Event)
5647   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5648     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonUp, &Event, TempReply, CurWidget.Widget)
5652 Возвращает TempReply
```

<a id="sym-1554606"></a>

## FSlateApplication::RoutePointerMoveEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5682 · function

```
bool FSlateApplication::RoutePointerMoveEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent,bool bIsSynthetic)
```

AST · строки 5682–5985

```
5684 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
5686 Объявляет — bool bHandled = false;
5687 Объявляет — FWeakWidgetPath LastWidgetsUnderPointer;
5689 Объявляет — FPointerEvent TransformedPointerEvent = WidgetsUnderPointer.IsValid() ? TransformPointerEvent(PointerEvent, WidgetsUnderPointer.GetWindow()) : PointerEvent;
5691 Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(PointerEvent);
5692 Вызывает SlateUser->NotifyPointerMoveBegin(PointerEvent)
5695 Объявляет — bool bShouldStartDetectingDrag = !SlateUser->IsDragDropping();
5697 Ветка препроцессора — #if WITH_EDITOR
5699   Если (bShouldStartDetectingDrag && OnDragDropCheckOverride.IsBound())
5701     Записывает в bShouldStartDetectingDrag значение OnDragDropCheckOverride.Execute()
5705 Если (!bIsSynthetic && bShouldStartDetectingDrag)
5707   Объявляет — FWidgetPath DragDetectPath = SlateUser->DetectDrag(PointerEvent, GetDragTriggerDistance());
5708   Если (DragDetectPath.IsValid())
5710     Объявляет — FWidgetAndPointer DetectDragForMe = DragDetectPath.FindArrangedWidgetAndCursor(DragDetectPath.GetLastWidget()).Get(FWidgetAndPointer());
5714     Записывает в LastWidgetsUnderPointer значение DragDetectPath
5717     Объявляет — FScopedSwitchWorldHack SwitchWorld(DragDetectPath);
5720     Объявляет — FReply Reply = FEventRouter::Route<FReply>(this, FEventRouter::FDirectPolicy(DetectDragForMe, DragDetectPath, &WidgetsUnderPointer), PointerEvent, [](const FArrangedWidget& InDetectDragForMe, const FPointerEvent& TranslatedMouseEvent) { const FReply TempReply = InDetectDragForMe.Widget->OnDragDetected(InDetectDragForMe.Geometry, TranslatedMouseEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragDetected, &TranslatedMouseEvent, TempReply, InDetectDragForMe.Widget); #endif return TempReply; }, ESlateDebuggingInputEvent::DragDetected);
5732 Если (bShouldStartDetectingDrag && SlateUser->IsDragDropping())
5737 Иначе
5739   Записывает в LastWidgetsUnderPointer значение SlateUser->GetWidgetsUnderPointerLastEventByIndex().FindRef(PointerEvent.GetPointerIndex())
5742 Объявляет — FWidgetPath MouseCaptorPath = SlateUser->GetCaptorPath(PointerEvent.GetPointerIndex(), FWeakWidgetPath::EInterruptedPathHandling::ReturnInvalid, &PointerEvent);
5746 Объявляет — TSharedPtr<FDragDropOperation> DragDropContent = SlateUser->GetDragDropContent();
5748 Объявляет — FDragDropEvent DragDropEvent(PointerEvent, DragDropContent);
5750 Объявляет — FScopedSwitchWorldHack SwitchWorld(LastWidgetsUnderPointer.Window.Pin());
5752 Цикл — for (int32 WidgetIndex = LastWidgetsUnderPointer.Widgets.Num()-1; WidgetIndex >=0; --WidgetIndex)
5755   Если (WidgetIndex >= LastWidgetsUnderPointer.Widgets.Num())
5757     Записывает в WidgetIndex значение LastWidgetsUnderPointer.Widgets.Num() - 1
5760   Если (WidgetIndex >= 0)
5762     Объявляет — const TSharedPtr<SWidget>& SomeWidgetPreviouslyUnderCursor = LastWidgetsUnderPointer.Widgets[WidgetIndex].Pin();
5763     Если (SomeWidgetPreviouslyUnderCursor.IsValid())
5765       Объявляет — TOptional<FArrangedWidget> FoundWidget = WidgetsUnderPointer.FindArrangedWidget(SomeWidgetPreviouslyUnderCursor.ToSharedRef());
5766       Объявляет — const bool bWidgetNoLongerUnderMouse = !FoundWidget.IsSet();
5768       Объявляет — bool bWidgetUnderOtherUsersPointer = false;
5771       Если (bWidgetNoLongerUnderMouse)
5773         Перебор — for (const TSharedPtr<FSlateUser>& user : Users)
5775           Если (user != nullptr && user->GetUserIndex() != PointerEvent.GetUserIndex())
5777             Если (user->IsWidgetDirectlyUnderAnyPointer(SomeWidgetPreviouslyUnderCursor))
5779               Записывает в bWidgetUnderOtherUsersPointer значение true
5781               Выходит из ближайшего цикла или switch — break;
5788       Если (bWidgetNoLongerUnderMouse && !bWidgetUnderOtherUsersPointer)
5793         Если (SlateUser->IsDragDroppingAffected(PointerEvent))
5796           Вызывает SomeWidgetPreviouslyUnderCursor->OnDragLeave(DragDropEvent)
5797           Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5798             Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragLeave, &DragDropEvent, SomeWidgetPreviouslyUnderCursor)
5801           Вызывает DragDropEvent.GetOperation()->SetCursorOverride(TOptional<EMouseCursor::Type>())
5803         Иначе
5806           Если (MouseCaptorPath.IsValid() == false || MouseCaptorPath.ContainsWidget(SomeWidgetPreviouslyUnderCursor.Get()))
5809             Вызывает SomeWidgetPreviouslyUnderCursor->OnMouseLeave(PointerEvent)
5810             Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5811               Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseLeave, &PointerEvent, SomeWidgetPreviouslyUnderCursor)
5821 Если (MouseCaptorPath.IsValid())
5824   Объявляет — FScopedSwitchWorldHack SwitchWorld(MouseCaptorPath);
5826   Вызывает FEventRouter::Route<FNoReply>(this, FEventRouter::FBubblePolicy(WidgetsUnderPointer), TransformedPointerEvent, [&MouseCaptorPath, &LastWidgetsUnderPointer](const FArrangedWidget& WidgetUnderCursor, const FPointerEvent& Event) { if (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr())) { if (MouseCaptorPath.ContainsWidget(WidgetUnderCursor.GetWidgetPtr())) { WidgetUnderCursor.Widget->OnMouseEnter(WidgetUnderCursor.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseEnter, &Event, WidgetUnderCursor.Widget); #endif } } return FNoReply(); }, ESlateDebuggingInputEvent::MouseEnter)
5841   Объявляет — FReply Reply = FEventRouter::Route<FReply>(this, FEventRouter::FToLeafmostPolicy(MouseCaptorPath), TransformedPointerEvent, [this, bIsSynthetic](const FArrangedWidget& MouseCaptorWidget, const FPointerEvent& Event) { FReply TempReply = FReply::Unhandled(); bool bAllowMouseFallback = true; if (Event.IsTouchEvent()) { if (Event.IsTouchForceChangedEvent()) { TempReply = MouseCaptorWidget.Widget->OnTouchForceChanged(MouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchForceChanged, &Event, TempReply, MouseCaptorWidget.Widget); #endif bAllowMouseFallback = false; } else if (Event.IsTouchFirstMoveEvent()) { TempReply = MouseCaptorWidget.Widget->OnTouchFirstMove(MouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchFirstMove, &Event, TempReply, MouseCaptorWidget.Widget); #endif bAllowMouseFallback = false; } else { TempReply = MouseCaptorWidget.Widget->OnTouchMoved(MouseCaptorWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchMoved, &Event, TempReply, MouseCaptorWidget.Widget); #endif } } if ((!Event.IsTouchEvent() && bAllowMouseFallback) || (!TempReply.IsEventHandled() && this->bTouchFallbackToMouse)) { // Only handle if not synthetic, else widgets with mouse capture can cause the mouse to move at app start. if (!bIsSynthetic) { TempReply = MouseCaptorWidget.Widget->OnMouseMove(MouseCaptorWidget.Geometry, Event); } #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseMove, &Event, TempReply, MouseCaptorWidget.Widget); #endif } return TempReply; }, ESlateDebuggingInputEvent::MouseEnter);
5885   Записывает в bHandled значение Reply.IsEventHandled()
5887 Иначе
5890   Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetsUnderPointer);
5892   Объявляет — const bool bIsDragDroppingAffected = SlateUser->IsDragDroppingAffected(PointerEvent);
5895   Если (bIsDragDroppingAffected)
5897     Объявляет — FDragDropEvent DragDropEvent(PointerEvent, DragDropContent);
5898     Вызывает FEventRouter::Route<FNoReply>(this, FEventRouter::FBubblePolicy(WidgetsUnderPointer), DragDropEvent, [&LastWidgetsUnderPointer](const FArrangedWidget& WidgetUnderCursor, const FDragDropEvent& InDragDropEvent) { if (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr())) { WidgetUnderCursor.Widget->OnDragEnter(WidgetUnderCursor.Geometry, InDragDropEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::DragEnter, &InDragDropEvent, WidgetUnderCursor.Widget); #endif } return FNoReply(); }, ESlateDebuggingInputEvent::DragEnter)
5910   Иначе
5912     Вызывает FEventRouter::Route<FNoReply>(this, FEventRouter::FBubblePolicy(WidgetsUnderPointer), TransformedPointerEvent, [&LastWidgetsUnderPointer](const FArrangedWidget& WidgetUnderCursor, const FPointerEvent& Event) { if (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr())) { WidgetUnderCursor.Widget->OnMouseEnter(WidgetUnderCursor.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseEnter, &Event, WidgetUnderCursor.Widget); #endif } return FNoReply(); }, ESlateDebuggingInputEvent::MouseEnter)
5926   Объявляет — FReply Reply = FEventRouter::Route<FReply>(this, FEventRouter::FBubblePolicy(WidgetsUnderPointer), TransformedPointerEvent, [&](const FArrangedWidget& CurWidget, const FPointerEvent& Event) { FReply TempReply = FReply::Unhandled(); if (bIsDragDroppingAffected) { FDragDropEvent DragDropEvent(Event, DragDropContent); TempReply = CurWidget.Widget->OnDragOver(CurWidget.Geometry, DragDropEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragOver, &DragDropEvent, TempReply, CurWidget.Widget); #endif } else { bool bAllowMouseFallback = true; if (Event.IsTouchEvent()) { if (Event.IsTouchForceChangedEvent()) { TempReply = CurWidget.Widget->OnTouchForceChanged(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchForceChanged, &Event, TempReply, CurWidget.Widget); #endif bAllowMouseFallback = false; } else if (Event.IsTouchFirstMoveEvent()) { TempReply = CurWidget.Widget->OnTouchFirstMove(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchFirstMove, &Event, TempReply, CurWidget.Widget); #endif bAllowMouseFallback = false; } else { TempReply = CurWidget.Widget->OnTouchMoved(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchMoved, &Event, TempReply, CurWidget.Widget); #endif } } if (!TempReply.IsEventHandled() && bAllowMouseFallback) { TempReply = CurWidget.Widget->OnMouseMove(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseMove, &Event, TempReply, CurWidget.Widget); #endif } } return TempReply; }, ESlateDebuggingInputEvent::MouseMove);
5979   Записывает в bHandled значение Reply.IsEventHandled()
5982 Вызывает SlateUser->NotifyPointerMoveComplete(PointerEvent, WidgetsUnderPointer)
5984 Возвращает bHandled
```

<a id="sym-1554607"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082802

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5721 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082802(const FArrangedWidget& InDetectDragForMe, const FPointerEvent& TranslatedMouseEvent)
```

Лямбда AST · строки 5721–5727

```
5720 Захват лямбды — []
5722 Объявляет — const FReply TempReply = InDetectDragForMe.Widget->OnDragDetected(InDetectDragForMe.Geometry, TranslatedMouseEvent);
5723 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5724   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragDetected, &TranslatedMouseEvent, TempReply, InDetectDragForMe.Widget)
5726 Возвращает TempReply
```

<a id="sym-1554608"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082902

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5827 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082902(const FArrangedWidget& WidgetUnderCursor, const FPointerEvent& Event)
```

Лямбда AST · строки 5827–5839

```
5826 Захват лямбды — [&MouseCaptorPath, &LastWidgetsUnderPointer]
5828 Если (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr()))
5830   Если (MouseCaptorPath.ContainsWidget(WidgetUnderCursor.GetWidgetPtr()))
5832     Вызывает WidgetUnderCursor.Widget->OnMouseEnter(WidgetUnderCursor.Geometry, Event)
5833     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5834       Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseEnter, &Event, WidgetUnderCursor.Widget)
5838 Возвращает FNoReply()
```

<a id="sym-1554609"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082a02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5842 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082a02(const FArrangedWidget& MouseCaptorWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 5842–5884

```
5841 Захват лямбды — [this, bIsSynthetic]
5843 Объявляет — FReply TempReply = FReply::Unhandled();
5845 Объявляет — bool bAllowMouseFallback = true;
5846 Если (Event.IsTouchEvent())
5848   Если (Event.IsTouchForceChangedEvent())
5850     Записывает в TempReply значение MouseCaptorWidget.Widget->OnTouchForceChanged(MouseCaptorWidget.Geometry, Event)
5851     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5852       Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchForceChanged, &Event, TempReply, MouseCaptorWidget.Widget)
5854     Записывает в bAllowMouseFallback значение false
5856   Иначе
5856     Если (Event.IsTouchFirstMoveEvent())
5858       Записывает в TempReply значение MouseCaptorWidget.Widget->OnTouchFirstMove(MouseCaptorWidget.Geometry, Event)
5859       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5860         Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchFirstMove, &Event, TempReply, MouseCaptorWidget.Widget)
5862       Записывает в bAllowMouseFallback значение false
5864     Иначе
5866       Записывает в TempReply значение MouseCaptorWidget.Widget->OnTouchMoved(MouseCaptorWidget.Geometry, Event)
5867       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5868         Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchMoved, &Event, TempReply, MouseCaptorWidget.Widget)
5872 Если ((!Event.IsTouchEvent() && bAllowMouseFallback) || (!TempReply.IsEventHandled() && this->bTouchFallbackToMouse))
5875   Если (!bIsSynthetic)
5877     Записывает в TempReply значение MouseCaptorWidget.Widget->OnMouseMove(MouseCaptorWidget.Geometry, Event)
5879   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5880     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseMove, &Event, TempReply, MouseCaptorWidget.Widget)
5883 Возвращает TempReply
```

<a id="sym-1554610"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082b02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5899 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082b02(const FArrangedWidget& WidgetUnderCursor, const FDragDropEvent& InDragDropEvent)
```

Лямбда AST · строки 5899–5908

```
5898 Захват лямбды — [&LastWidgetsUnderPointer]
5900 Если (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr()))
5902   Вызывает WidgetUnderCursor.Widget->OnDragEnter(WidgetUnderCursor.Geometry, InDragDropEvent)
5903   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5904     Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::DragEnter, &InDragDropEvent, WidgetUnderCursor.Widget)
5907 Возвращает FNoReply()
```

<a id="sym-1554611"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082c02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5913 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082c02(const FArrangedWidget& WidgetUnderCursor, const FPointerEvent& Event)
```

Лямбда AST · строки 5913–5922

```
5912 Захват лямбды — [&LastWidgetsUnderPointer]
5914 Если (!LastWidgetsUnderPointer.ContainsWidget(WidgetUnderCursor.GetWidgetPtr()))
5916   Вызывает WidgetUnderCursor.Widget->OnMouseEnter(WidgetUnderCursor.Geometry, Event)
5917   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5918     Вызывает FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent::MouseEnter, &Event, WidgetUnderCursor.Widget)
5921 Возвращает FNoReply()
```

<a id="sym-1554612"></a>

## FSlateApplication::RoutePointerMoveEvent::__anon109c44082d02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5927 · function

```
FSlateApplication::RoutePointerMoveEvent::__anon109c44082d02(const FArrangedWidget& CurWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 5927–5977

```
5926 Захват лямбды — [&]
5928 Объявляет — FReply TempReply = FReply::Unhandled();
5930 Если (bIsDragDroppingAffected)
5932   Объявляет — FDragDropEvent DragDropEvent(Event, DragDropContent);
5933   Записывает в TempReply значение CurWidget.Widget->OnDragOver(CurWidget.Geometry, DragDropEvent)
5934   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5935     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::DragOver, &DragDropEvent, TempReply, CurWidget.Widget)
5938 Иначе
5940   Объявляет — bool bAllowMouseFallback = true;
5941   Если (Event.IsTouchEvent())
5943     Если (Event.IsTouchForceChangedEvent())
5945       Записывает в TempReply значение CurWidget.Widget->OnTouchForceChanged(CurWidget.Geometry, Event)
5946       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5947         Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchForceChanged, &Event, TempReply, CurWidget.Widget)
5949       Записывает в bAllowMouseFallback значение false
5951     Иначе
5951       Если (Event.IsTouchFirstMoveEvent())
5953         Записывает в TempReply значение CurWidget.Widget->OnTouchFirstMove(CurWidget.Geometry, Event)
5954         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5955           Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchFirstMove, &Event, TempReply, CurWidget.Widget)
5957         Записывает в bAllowMouseFallback значение false
5959       Иначе
5961         Записывает в TempReply значение CurWidget.Widget->OnTouchMoved(CurWidget.Geometry, Event)
5962         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5963           Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchMoved, &Event, TempReply, CurWidget.Widget)
5967   Если (!TempReply.IsEventHandled() && bAllowMouseFallback)
5969     Записывает в TempReply значение CurWidget.Widget->OnMouseMove(CurWidget.Geometry, Event)
5970     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
5971       Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseMove, &Event, TempReply, CurWidget.Widget)
5976 Возвращает TempReply
```

<a id="sym-1554613"></a>

## FSlateApplication::OnMouseDoubleClick

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5987 · function

```
bool FSlateApplication::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button)
```

AST · строки 5987–5990

```
5989 Возвращает OnMouseDoubleClick(PlatformWindow, Button, GetCursorPos())
```

<a id="sym-1554614"></a>

## FSlateApplication::OnMouseDoubleClick

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 5992 · function

```
bool FSlateApplication::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 5992–6020

```
5994 Если (IsFakingTouchEvents())
5996   Записывает в bIsFakingTouched значение true
5997   Возвращает OnTouchStarted(PlatformWindow, PlatformApplication->Cursor->GetPosition(), 1.0f, /* touch index */ 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice())
6000 Объявляет — FKey Key = TranslateMouseButtonToKey( Button );
6003 Если (GetUserIndexForMouse() == CursorUserIndex)
6005   Вызывает PressedMouseButtons.Add(Key)
6008 Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, CursorPos, GetLastCursorPos(), PressedMouseButtons, Key, 0, PlatformApplication->GetModifierKeys() );
6019 Возвращает ProcessMouseButtonDoubleClickEvent( PlatformWindow, MouseEvent )
```

<a id="sym-1554615"></a>

## FSlateApplication::ProcessMouseButtonDoubleClickEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6022 · function

```
bool FSlateApplication::ProcessMouseButtonDoubleClickEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & InMouseEvent)
```

AST · строки 6022–6057

```
6024 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessMouseButtonDoubleClick)
6026 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6027   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MouseButtonDoubleClick, InMouseEvent);
6030 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
6031 Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
6033 Вызывает PlatformApplication->SetCapture( PlatformWindow )
6035 Если (InMouseEvent.GetUserIndex() == CursorUserIndex)
6037   Вызывает PressedMouseButtons.Add( InMouseEvent.GetEffectingButton() )
6041 Если (InputPreProcessors.HandleMouseButtonDoubleClickEvent(*this, InMouseEvent))
6043   Возвращает true
6046 Если (GetOrCreateUser(InMouseEvent)->HasCapture(InMouseEvent.GetPointerIndex()))
6049   Возвращает ProcessMouseButtonDownEvent(PlatformWindow, InMouseEvent)
6052 Объявляет — FWidgetPath WidgetsUnderCursor = LocateWindowUnderMouse(InMouseEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, InMouseEvent.GetUserIndex());
6054 Объявляет — FReply Reply = RoutePointerDoubleClickEvent( WidgetsUnderCursor, InMouseEvent );
6056 Возвращает Reply.IsEventHandled()
```

<a id="sym-1554616"></a>

## FSlateApplication::RoutePointerDoubleClickEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6060 · function

```
FReply FSlateApplication::RoutePointerDoubleClickEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

AST · строки 6060–6081

```
6062 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
6064 Объявляет — FReply Reply = FReply::Unhandled();
6067 Объявляет — FScopedSwitchWorldHack SwitchWorld( WidgetsUnderPointer );
6069 Объявляет — FPointerEvent TransformedPointerEvent = WidgetsUnderPointer.IsValid() ? TransformPointerEvent(PointerEvent, WidgetsUnderPointer.GetWindow()) : PointerEvent;
6071 Записывает в Reply значение FEventRouter::Route<FReply>( this, FEventRouter::FBubblePolicy( WidgetsUnderPointer ), TransformedPointerEvent, []( const FArrangedWidget& TargetWidget, const FPointerEvent& Event ) { const FReply TempReply = TargetWidget.Widget->OnMouseButtonDoubleClick(TargetWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDoubleClick, &Event, TempReply, TargetWidget.Widget); #endif return TempReply; }, ESlateDebuggingInputEvent::MouseButtonDoubleClick)
6080 Возвращает Reply
```

<a id="sym-1554617"></a>

## FSlateApplication::RoutePointerDoubleClickEvent::__anon109c44082e02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6072 · function

```
FSlateApplication::RoutePointerDoubleClickEvent::__anon109c44082e02( const FArrangedWidget& TargetWidget, const FPointerEvent& Event )
```

Лямбда AST · строки 6072–6078

```
6071 Захват лямбды — []
6073 Объявляет — const FReply TempReply = TargetWidget.Widget->OnMouseButtonDoubleClick(TargetWidget.Geometry, Event);
6074 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6075   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseButtonDoubleClick, &Event, TempReply, TargetWidget.Widget)
6077 Возвращает TempReply
```

<a id="sym-1554618"></a>

## FSlateApplication::OnMouseUp

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6084 · function

```
bool FSlateApplication::OnMouseUp(const EMouseButtons::Type Button)
```

AST · строки 6084–6087

```
6086 Возвращает OnMouseUp(Button, GetCursorPos())
```

<a id="sym-1554619"></a>

## FSlateApplication::OnMouseUp

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6089 · function

```
bool FSlateApplication::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 6089–6121

```
6092 Если (IsFakingTouchEvents() && Button == EMouseButtons::Left)
6094   Записывает в bIsFakingTouched значение false
6095   Возвращает OnTouchEnded(PlatformApplication->Cursor->GetPosition(), 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice())
6098 Объявляет — FKey Key = TranslateMouseButtonToKey( Button );
6104 Если (GetUserIndexForMouse() == CursorUserIndex)
6106   Вызывает PressedMouseButtons.Remove(Key)
6109 Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, CursorPos, GetLastCursorPos(), PressedMouseButtons, Key, 0, PlatformApplication->GetModifierKeys() );
6120 Возвращает ProcessMouseButtonUpEvent( MouseEvent )
```

<a id="sym-1554620"></a>

## FSlateApplication::ProcessMouseButtonUpEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6123 · function

```
bool FSlateApplication::ProcessMouseButtonUpEvent(const FPointerEvent & MouseEvent)
```

AST · строки 6123–6172

```
6125 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessMouseButtonUp)
6127 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6128   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MouseButtonUp, MouseEvent);
6133 Если (MouseButtonDownResponsivnessThrottle.IsValid())
6135   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(MouseButtonDownResponsivnessThrottle)
6138 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
6139 Записывает в LastUserInteractionTimeForThrottling значение LastUserInteractionTime
6141 Объявляет — const bool bIsCursorUser = MouseEvent.GetUserIndex() == CursorUserIndex;
6142 Если (bIsCursorUser)
6144   Вызывает PressedMouseButtons.Remove(MouseEvent.GetEffectingButton())
6148 Если (InputPreProcessors.HandleMouseButtonUpEvent(*this, MouseEvent))
6152   Если (MouseEvent.IsTouchEvent())
6154     Объявляет — TSharedRef<FSlateUser> SlateUser = GetOrCreateUser(MouseEvent);
6155     Объявляет — FWidgetPath WidgetsUnderPointer = LocateWindowUnderMouse(MouseEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, SlateUser->GetUserIndex());
6157     Вызывает SlateUser->NotifyPointerReleased(MouseEvent, WidgetsUnderPointer, nullptr, true)
6159   Возвращает true
6163 Объявляет — FWidgetPath EmptyPath;
6164 Объявляет — const bool bHandled = RoutePointerUpEvent( EmptyPath, MouseEvent ).IsEventHandled();
6166 Если ( bIsCursorUser && PressedMouseButtons.Num() == 0 )
6168   Вызывает PlatformApplication->SetCapture( nullptr )
6171 Возвращает bHandled
```

<a id="sym-1554621"></a>

## FSlateApplication::OnMouseWheel

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6174 · function

```
bool FSlateApplication::OnMouseWheel(const float Delta)
```

AST · строки 6174–6177

```
6176 Возвращает OnMouseWheel(Delta, GetCursorPos())
```

<a id="sym-1554622"></a>

## FSlateApplication::OnMouseWheel

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6179 · function

```
bool FSlateApplication::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

AST · строки 6179–6193

```
6181 Объявляет — FPointerEvent MouseWheelEvent( GetUserIndexForMouse(), CursorPointerIndex, CursorPos, CursorPos, PressedMouseButtons, EKeys::Invalid, Delta, PlatformApplication->GetModifierKeys() );
6192 Возвращает ProcessMouseWheelOrGestureEvent( MouseWheelEvent, nullptr )
```

<a id="sym-1554623"></a>

## FSlateApplication::ProcessMouseWheelOrGestureEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6195 · function

```
bool FSlateApplication::ProcessMouseWheelOrGestureEvent(const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 6195–6242

```
6197 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessMouseWheelGesture)
6199 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6200   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MouseWheel, InWheelEvent);
6203 Объявляет — bool bShouldProcessEvent = false;
6205 Если ( InGestureEvent )
6207   Выбор ветви — switch ( InGestureEvent->GetGestureType() )
6209     Ветка EGestureEvent::LongPress
6210       Записывает в bShouldProcessEvent значение true
6211       Выходит из ближайшего цикла или switch — break;
6212     Ветка default
6213       Записывает в bShouldProcessEvent значение (InGestureEvent->GetGestureDelta() != FVector2f::ZeroVector) || (InGestureEvent->GetGesturePhase() == EGesturePhase::Started) || (InGestureEvent->GetGesturePhase() == EGesturePhase::Ended)
6216       Выходит из ближайшего цикла или switch — break;
6219 Иначе
6221   Записывает в bShouldProcessEvent значение InWheelEvent.GetWheelDelta() != 0
6224 Если ( !bShouldProcessEvent )
6226   Возвращает false
6229 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
6232 Если (InputPreProcessors.HandleMouseWheelOrGestureEvent(*this, InWheelEvent, InGestureEvent))
6234   Возвращает true
6239 Объявляет — FWidgetPath EventPath = LocateWindowUnderMouse(InWheelEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, InWheelEvent.GetUserIndex());
6241 Возвращает RouteMouseWheelOrGestureEvent(EventPath, InWheelEvent, InGestureEvent).IsEventHandled()
```

<a id="sym-1554624"></a>

## FSlateApplication::RouteMouseWheelOrGestureEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6244 · function

```
FReply FSlateApplication::RouteMouseWheelOrGestureEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 6244–6286

```
6246 Объявляет — TScopeCounter<int32> BeginInput(ProcessingInput);
6248 Объявляет — FWidgetPath MouseCaptorPath;
6250 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(InWheelEvent);
6251 Если (User->HasCapture(InWheelEvent.GetPointerIndex()))
6253   Записывает в MouseCaptorPath значение User->GetCaptorPath(InWheelEvent.GetPointerIndex(), FWeakWidgetPath::EInterruptedPathHandling::ReturnInvalid, &InWheelEvent)
6256 Объявляет — const FWidgetPath& EventPath = MouseCaptorPath.IsValid() ? MouseCaptorPath : WidgetsUnderPointer;
6259 Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
6261 Объявляет — FReply Reply = FEventRouter::Route<FReply>(this, FEventRouter::FBubblePolicy(EventPath), InWheelEvent, [&InGestureEvent] (const FArrangedWidget& CurWidget, const FPointerEvent& Event) { FReply TempReply = FReply::Unhandled(); // Gesture event gets first shot, if slate doesn't respond to it, we'll try the wheel event. if ( InGestureEvent != nullptr ) { TempReply = CurWidget.Widget->OnTouchGesture(CurWidget.Geometry, *InGestureEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchGesture, InGestureEvent, TempReply, CurWidget.Widget); #endif } // Send the mouse wheel event if we haven't already handled the gesture version of this event. if ( !TempReply.IsEventHandled() && Event.GetWheelDelta() != 0 ) { TempReply = CurWidget.Widget->OnMouseWheel(CurWidget.Geometry, Event); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseWheel, &Event, TempReply, CurWidget.Widget); #endif } return TempReply; }, ESlateDebuggingInputEvent::MouseWheel);
6285 Возвращает Reply
```

<a id="sym-1554625"></a>

## FSlateApplication::RouteMouseWheelOrGestureEvent::__anon109c44082f02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6262 · function

```
FSlateApplication::RouteMouseWheelOrGestureEvent::__anon109c44082f02(const FArrangedWidget& CurWidget, const FPointerEvent& Event)
```

Лямбда AST · строки 6262–6283

```
6261 Захват лямбды — [&InGestureEvent]
6263 Объявляет — FReply TempReply = FReply::Unhandled();
6265 Если ( InGestureEvent != nullptr )
6267   Записывает в TempReply значение CurWidget.Widget->OnTouchGesture(CurWidget.Geometry, *InGestureEvent)
6268   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6269     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::TouchGesture, InGestureEvent, TempReply, CurWidget.Widget)
6274 Если ( !TempReply.IsEventHandled() && Event.GetWheelDelta() != 0 )
6276   Записывает в TempReply значение CurWidget.Widget->OnMouseWheel(CurWidget.Geometry, Event)
6277   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6278     Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MouseWheel, &Event, TempReply, CurWidget.Widget)
6282 Возвращает TempReply
```

<a id="sym-1554626"></a>

## FSlateApplication::OnMouseMove

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6288 · function

```
bool FSlateApplication::OnMouseMove()
```

AST · строки 6288–6350

```
6290 Если (!PlatformApplication->Cursor.IsValid())
6292   Возвращает false
6296 Если (IsFakingTouchEvents() && (GetPressedMouseButtons().Num() == 0 || GetPressedMouseButtons().Contains(EKeys::LeftMouseButton)))
6299   Если (bIsFakingTouched)
6301     Возвращает OnTouchMoved(PlatformApplication->Cursor->GetPosition(), 1.0f, 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice())
6305   Возвращает false
6308 Объявляет — bool Result = true;
6309 Объявляет — const FVector2f CurrentCursorPosition = UE::Slate::CastToVector2f(PlatformApplication->Cursor->GetPosition());
6310 Если (LastPlatformCursorPosition != CurrentCursorPosition)
6325   Операция — PlatformMouseMovementEvents++
6327   Если (PlatformMouseMovementEvents > 3)
6329     Вызывает UsePlatformCursorForCursorUser(true)
6332   Записывает в LastMouseMoveTime значение GetCurrentTime()
6334   Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, CurrentCursorPosition, LastPlatformCursorPosition, PressedMouseButtons, EKeys::Invalid, 0, PlatformApplication->GetModifierKeys() );
6345   Записывает в Result значение ProcessMouseMoveEvent( MouseEvent )
6346   Записывает в LastPlatformCursorPosition значение CurrentCursorPosition
6349 Возвращает Result
```

<a id="sym-1554627"></a>

## FSlateApplication::OnRawMouseMove

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6352 · function

```
bool FSlateApplication::OnRawMouseMove(const int32 X,const int32 Y)
```

AST · строки 6352–6383

```
6355 Если (IsFakingTouchEvents() && (GetPressedMouseButtons().Num() == 0 || GetPressedMouseButtons().Contains(EKeys::LeftMouseButton)))
6358   Если (bIsFakingTouched)
6360     Возвращает OnTouchMoved(GetCursorPos(), 1.0f, 0, FSlateApplicationBase::SlateAppPrimaryPlatformUser, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice())
6364   Возвращает false
6367 Если ( X != 0 || Y != 0 )
6369   Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, GetCursorPos(), GetLastCursorPos(), FVector2f( X, Y ), PressedMouseButtons, PlatformApplication->GetModifierKeys() );
6379   Вызывает ProcessMouseMoveEvent(MouseEvent)
6382 Возвращает true
```

<a id="sym-1554628"></a>

## FSlateApplication::ProcessMouseMoveEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6385 · function

```
bool FSlateApplication::ProcessMouseMoveEvent(const FPointerEvent & MouseEvent,bool bIsSynthetic)
```

AST · строки 6385–6428

```
6387 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessMouseMove)
6389 Если (IsFakingTouchEvents() && !MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
6392   Возвращает false
6395 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6396   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MouseMove, MouseEvent);
6399 Если ( !bIsSynthetic )
6401   Если (InputPreProcessors.HandleMouseMoveEvent(*this, MouseEvent))
6403     Возвращает true
6407   Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
6414 Объявляет — const bool bOverSlateWindow = !bIsSynthetic || IsActive() || PlatformApplication->IsCursorDirectlyOverSlateWindow() || GetHandleDeviceInputWhenApplicationNotActive();
6416 Объявляет — FWidgetPath WidgetsUnderCursor = bOverSlateWindow ? LocateWindowUnderMouse(MouseEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, MouseEvent.GetUserIndex()) : FWidgetPath();
6420 Объявляет — bool bResult;
6423 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ProcessMouseMove_RoutePointerMoveEvent)
6424 Записывает в bResult значение RoutePointerMoveEvent(WidgetsUnderCursor, MouseEvent, bIsSynthetic)
6427 Возвращает bResult
```

<a id="sym-1554629"></a>

## FSlateApplication::OnCursorSet

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6430 · function

```
bool FSlateApplication::OnCursorSet()
```

AST · строки 6430–6434

```
6432 Вызывает GetCursorUser()->RequestCursorQuery()
6433 Возвращает true
```

<a id="sym-1554630"></a>

## FSlateApplication::NavigateToWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6436 · function

```
void FSlateApplication::NavigateToWidget(const uint32 UserIndex,const TSharedPtr<SWidget> & NavigationDestination,ENavigationSource NavigationSource,EUINavigation NavigationType)
```

AST · строки 6436–6458

```
6438 Если (NavigationDestination.IsValid())
6440   Объявляет — FWidgetPath NavigationSourceWP;
6441   Если (NavigationSource == ENavigationSource::WidgetUnderCursor)
6443     Записывает в NavigationSourceWP значение LocateWindowUnderMouse(GetOrCreateUser(UserIndex)->GetCursorPosition(), GetInteractiveTopLevelWindows(), false, UserIndex)
6445   Иначе
6447     Записывает в NavigationSourceWP значение *GetOrCreateUser(UserIndex)->GetFocusPath()
6450   Если (NavigationSourceWP.IsValid())
6452     Объявляет — FScopedNavigationTransition ScopedNavigationTransition(NavigationType, GetUser(UserIndex));
6454     Объявляет — bool bAlwaysHandleNavigationAttempt = false;
6455     Вызывает ExecuteNavigation(NavigationSourceWP, NavigationDestination, UserIndex, bAlwaysHandleNavigationAttempt)
```

<a id="sym-1554631"></a>

## FSlateApplication::NavigateFromWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6460 · function

```
EUINavigation FSlateApplication::NavigateFromWidget(const uint32 InUserIndex,TSharedPtr<SWidget> InNavigationSource,const TArray<EUINavigation> & InNavigationTypes)
```

AST · строки 6460–6496

```
6462 Объявляет — FWidgetPath NavigationSourcePath;
6463 Если (InNavigationSource.IsValid())
6465   Вызывает FindPathToWidget(InNavigationSource.ToSharedRef(), NavigationSourcePath, EVisibility::All)
6467 Иначе
6469   Записывает в NavigationSourcePath значение Users[InUserIndex]->GetFocusPath().Get()
6472 Если (!NavigationSourcePath.IsValid())
6474   Вызывает UE_LOGF(LogSlate, Log, "Failed to navigate from widget %ls. No widget currently in Focus", *(InNavigationSource->ToString()))
6475   Возвращает EUINavigation::Invalid
6479 Цикл — for (int32 WidgetIndex = NavigationSourcePath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
6481   Объявляет — const FArrangedWidget& BoundaryWidget = NavigationSourcePath.Widgets[WidgetIndex];
6483   Перебор — for (EUINavigation Direction : InNavigationTypes)
6486     Объявляет — const FNavigationEvent NavigationEventNext(PlatformApplication->GetModifierKeys(), InUserIndex, Direction, ENavigationGenesis::User);
6487     Если (AttemptNavigation(NavigationSourcePath, NavigationEventNext, FNavigationReply::Escape(), BoundaryWidget))
6489       Возвращает Direction
6494 Вызывает UE_LOGF(LogSlate, Log, "Failed to navigate from widget %ls. No neighboring widgets could be reached.", *(InNavigationSource->ToString()))
6495 Возвращает EUINavigation::Invalid
```

<a id="sym-1554632"></a>

## FSlateApplication::CalculateDestinationWidget

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6498 · function

```
FSlateApplication::FNavigationResult FSlateApplication::CalculateDestinationWidget(const FWidgetPath & NavigationSource,const FNavigationReply & NavigationReply,EUINavigation NavigationType,uint32 UserIndex,const FArrangedWidget & BoundaryWidget) const
```

AST с фрагментами · строки 6498–6599

```
6500 Если (!NavigationSource.IsValid())
6502   Возвращает FNavigationResult()
6505 Объявляет — FNavigationResult Result;
6507 Если ( NavigationReply.GetBoundaryRule() == EUINavigationRule::Explicit )
6509   Объявляет — const SWidget* FocusRecipient = NavigationReply.GetFocusRecipient().Get();
6510   Если ( FocusRecipient && FocusRecipient->IsEnabled() && FocusRecipient->SupportsKeyboardFocus() )
6512     Записывает в Result.DestinationWidget значение NavigationReply.GetFocusRecipient()
6513     Записывает в Result.bAlwaysHandleNavigationAttempt значение true
6515     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6516       Записывает в Result.NavigationMethod значение ESlateDebuggingNavigationMethod::Explicit
6519   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6520     Операция — else { const TCHAR* Reason = TEXT("Unknown")
6523     Если (!FocusRecipient)
6525       Записывает в Reason значение TEXT("Widget is a nullptr")
6527     Иначе
6527       Если (!FocusRecipient->IsEnabled())
6529         Записывает в Reason значение TEXT("Widget disabled")
6531       Иначе
6533         Вызывает ensure(!FocusRecipient->SupportsKeyboardFocus())
6534         Записывает в Reason значение TEXT("Widget does not support keyboard focus")
6537     Вызывает UE_LOGF(LogSlate, VeryVerbose, "Could not Explicitly navigate to widget '%ls' because '%ls'", *FReflectionMetaData::GetWidgetDebugInfo(FocusRecipient), Reason)
6538     Фрагмент с неоднозначным синтаксисом — }
6541 Иначе
6541   Если ( NavigationReply.GetBoundaryRule() == EUINavigationRule::Custom )
6543     Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
6544     Если ( FocusDelegate.IsBound() )
6547       Объявляет — FScopedSwitchWorldHack SwitchWorld(NavigationSource);
6549       Записывает в Result.DestinationWidget значение FocusDelegate.Execute(NavigationType)
6550       Записывает в Result.bAlwaysHandleNavigationAttempt значение true
6552       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6553         Записывает в Result.NavigationMethod значение ESlateDebuggingNavigationMethod::CustomDelegateBound
6556     Иначе
6558       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6559         Записывает в Result.NavigationMethod значение ESlateDebuggingNavigationMethod::CustomDelegateUnbound
6563   Иначе
6566     Если (NavigationType == EUINavigation::Next || NavigationType == EUINavigation::Previous)
6569       Объявляет — FWeakWidgetPath WeakNavigationSource(NavigationSource);
6570       Объявляет — FWidgetPath NewFocusedWidgetPath = WeakNavigationSource.ToNextFocusedPath(NavigationType, NavigationReply, BoundaryWidget);
6572       Вызывает checkf(NewFocusedWidgetPath.IsValid(), TEXT("This was assuming the `NewFocusedWidgetPath` is valid already"))
6575       Объявляет — FArrangedWidget& NewFocusedArrangedWidget = NewFocusedWidgetPath.Widgets.Last();
6576       Записывает в Result.DestinationWidget значение NewFocusedArrangedWidget.Widget
6578       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6579         Записывает в Result.NavigationMethod значение ESlateDebuggingNavigationMethod::NextOrPrevious
6582     Иначе
6585       Объявляет — const FArrangedWidget& FocusedArrangedWidget = NavigationSource.Widgets.Last();
6588       Объявляет — FScopedSwitchWorldHack SwitchWorld(NavigationSource);
6590       Записывает в Result.DestinationWidget значение NavigationSource.GetDeepestWindow()->GetHittestGrid().FindNextFocusableWidget(FocusedArrangedWidget, NavigationType, NavigationReply, BoundaryWidget, UserIndex)
6592       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6593         Записывает в Result.NavigationMethod значение ESlateDebuggingNavigationMethod::HitTestGrid
6598 Возвращает Result
```

<a id="sym-1554633"></a>

## FSlateApplication::AttemptNavigation

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6601 · function

```
bool FSlateApplication::AttemptNavigation(const FWidgetPath & NavigationSource,const FNavigationEvent & NavigationEvent,const FNavigationReply & NavigationReply,const FArrangedWidget & BoundaryWidget)
```

AST · строки 6601–6619

```
6603 Если ( !NavigationSource.IsValid() )
6605   Возвращает false
6608 Объявляет — const EUINavigation NavigationType = NavigationEvent.GetNavigationType();
6609 Объявляет — const uint32 UserIndex = NavigationEvent.GetUserIndex();
6610 Объявляет — const FNavigationResult DestinationResult = CalculateDestinationWidget(NavigationSource, NavigationReply, NavigationType, UserIndex, BoundaryWidget);
6612 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6613   Вызывает FSlateDebugging::BroadcastAttemptNavigation(NavigationEvent, NavigationReply, NavigationSource, DestinationResult.DestinationWidget, DestinationResult.NavigationMethod)
6616 Объявляет — FScopedNavigationTransition ScopedNavigationTransition(NavigationType, GetUser(UserIndex));
6618 Возвращает ExecuteNavigation(NavigationSource, DestinationResult.DestinationWidget, NavigationEvent.GetUserIndex(), DestinationResult.bAlwaysHandleNavigationAttempt)
```

<a id="sym-1554634"></a>

## FSlateApplication::ExecuteNavigation

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6621 · function

```
bool FSlateApplication::ExecuteNavigation(const FWidgetPath & NavigationSource,TSharedPtr<SWidget> DestinationWidget,const uint32 UserIndex,bool bAlwaysHandleNavigationAttempt)
```

AST · строки 6621–6662

```
6623 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6627 Объявляет — bool bHandled = false;
6630 Объявляет — TSharedPtr<ISlateViewport> Viewport = NavigationSource.GetWindow()->GetViewport();
6631 Если (Viewport.IsValid())
6633   Объявляет — TSharedPtr<SWidget> ViewportWidget = Viewport->GetWidget().Pin();
6634   Если (ViewportWidget.IsValid())
6636     Если (NavigationSource.ContainsWidget(ViewportWidget.Get()))
6638       Записывает в bHandled значение Viewport->HandleNavigation(UserIndex, DestinationWidget)
6644 Если (!bHandled)
6646   Если (DestinationWidget.IsValid())
6648     Вызывает SetUserFocus(UserIndex, DestinationWidget, EFocusCause::Navigation)
6649     Записывает в bHandled значение true
6651   Иначе
6651     Если (bAlwaysHandleNavigationAttempt)
6653       Записывает в bHandled значение true
6657 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6658   Вызывает FSlateDebugging::BroadcastExecuteNavigation()
6661 Возвращает bHandled
```

<a id="sym-1554635"></a>

## FSlateApplication::OnMenuDestroyed

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6665 · function

```
void FSlateApplication::OnMenuDestroyed(const TSharedRef<IMenu> & Menu)
```

AST · строки 6665–6671

```
6667 Если (MenuBeingDestroyedEvent.IsBound())
6669   Вызывает MenuBeingDestroyedEvent.Broadcast(Menu)
```

<a id="sym-1554636"></a>

## FSlateApplication::OnControllerAnalog

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6673 · function

```
bool FSlateApplication::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

AST · строки 6673–6684

```
6675 Объявляет — FKey Key(KeyName);
6676 Объявляет — TOptional<int32> UserIndex = GetUserIndexForInputDevice(InputDeviceId);
6677 Если (UserIndex.IsSet() && ensureMsgf(Key.IsValid(), TEXT("OnControllerAnalog(KeyName=%s,InputDeviceId=%d,AnalogValue=%f) key is invalid"), *KeyName.ToString(), InputDeviceId.GetId(), AnalogValue))
6679   Объявляет — FAnalogInputEvent AnalogInputEvent(Key, PlatformApplication->GetModifierKeys(), InputDeviceId, false, 0, 0, AnalogValue, UserIndex);
6681   Возвращает ProcessAnalogInputEvent(AnalogInputEvent)
6683 Возвращает false
```

<a id="sym-1554637"></a>

## FSlateApplication::OnControllerButtonPressed

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6686 · function

```
bool FSlateApplication::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 6686–6697

```
6688 Объявляет — FKey Key(KeyName);
6689 Объявляет — TOptional<int32> UserIndex = GetUserIndexForInputDevice(InputDeviceId);
6690 Если (UserIndex.IsSet() && ensureMsgf(Key.IsValid(), TEXT("OnControllerButtonPressed(KeyName=%s,InputDeviceId=%d,IsRepeat=%u) key is invalid"), *KeyName.ToString(), InputDeviceId.GetId(), IsRepeat))
6692   Объявляет — FKeyEvent KeyEvent(Key, PlatformApplication->GetModifierKeys(), InputDeviceId, IsRepeat, 0, 0, UserIndex);
6694   Возвращает ProcessKeyDownEvent(KeyEvent)
6696 Возвращает false
```

<a id="sym-1554638"></a>

## FSlateApplication::OnControllerButtonReleased

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6699 · function

```
bool FSlateApplication::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 6699–6710

```
6701 Объявляет — FKey Key(KeyName);
6702 Объявляет — TOptional<int32> UserIndex = GetUserIndexForInputDevice(InputDeviceId);
6703 Если (UserIndex.IsSet() && ensureMsgf(Key.IsValid(), TEXT("OnControllerButtonReleased(KeyName=%s,InputDeviceId=%d,IsRepeat=%u) key is invalid"), *KeyName.ToString(), InputDeviceId.GetId(), IsRepeat))
6705   Объявляет — FKeyEvent KeyEvent(Key, PlatformApplication->GetModifierKeys(), InputDeviceId, IsRepeat, 0, 0, UserIndex);
6707   Возвращает ProcessKeyUpEvent(KeyEvent)
6709 Возвращает false
```

<a id="sym-1554639"></a>

## FSlateApplication::HandleTouchGesture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6712 · function

```
bool FSlateApplication::HandleTouchGesture(FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & Delta,const float Value,bool bIsDirectionInvertedFromDevice)
```

AST · строки 6712–6740

```
6714 Объявляет — const FVector2f CurrentCursorPosition = GetCursorPos();
6716 Объявляет — FPointerEvent GestureEvent( DeviceId, CurrentCursorPosition, CurrentCursorPosition, PressedMouseButtons, PlatformApplication->GetModifierKeys(), GestureType, GesturePhase, Delta, bIsDirectionInvertedFromDevice );
6728 Объявляет — FPointerEvent MouseWheelEvent( DeviceId, CursorPointerIndex, CurrentCursorPosition, CurrentCursorPosition, PressedMouseButtons, EKeys::Invalid, Value, PlatformApplication->GetModifierKeys() );
6739 Возвращает ProcessMouseWheelOrGestureEvent( MouseWheelEvent, &GestureEvent )
```

<a id="sym-1554640"></a>

## FSlateApplication::OnTouchGesture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6742 · function

```
bool FSlateApplication::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,const float MouseWheelDelta,bool bIsDirectionInvertedFromDevice)
```

AST · строки 6742–6747

```
6746 Возвращает HandleTouchGesture(FInputDeviceId::CreateFromInternalId(0), GestureType, EGesturePhase::Update, Delta, MouseWheelDelta, bIsDirectionInvertedFromDevice)
```

<a id="sym-1554641"></a>

## FSlateApplication::OnNativeGestureBegin

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6749 · function

```
bool FSlateApplication::OnNativeGestureBegin(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Возвращает результат HandleTouchGesture с аргументами DeviceId, GestureType, EGesturePhase::Started, Delta, Value, bIsDirectionInvertedFromDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6749–6752

```
6751 Возвращает HandleTouchGesture(DeviceId, GestureType, EGesturePhase::Started, Delta, Value, bIsDirectionInvertedFromDevice)
```

<a id="sym-1554642"></a>

## FSlateApplication::OnNativeGestureUpdate

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6754 · function

```
bool FSlateApplication::OnNativeGestureUpdate(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Возвращает результат HandleTouchGesture с аргументами DeviceId, GestureType, EGesturePhase::Update, Delta, Value, bIsDirectionInvertedFromDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6754–6757

```
6756 Возвращает HandleTouchGesture(DeviceId, GestureType, EGesturePhase::Update, Delta, Value, bIsDirectionInvertedFromDevice)
```

<a id="sym-1554643"></a>

## FSlateApplication::OnNativeGestureEnd

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6759 · function

```
bool FSlateApplication::OnNativeGestureEnd(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Возвращает результат HandleTouchGesture с аргументами DeviceId, GestureType, EGesturePhase::Ended, Delta, Value, bIsDirectionInvertedFromDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6759–6762

```
6761 Возвращает HandleTouchGesture(DeviceId, GestureType, EGesturePhase::Ended, Delta, Value, bIsDirectionInvertedFromDevice)
```

<a id="sym-1554644"></a>

## ValidateTouchIndex

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6764 · function

```
bool ValidateTouchIndex(int32 TouchIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6764–6767

```
6766 Возвращает true
```

<a id="sym-1554645"></a>

## FSlateApplication::OnTouchStarted

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6769 · function

```
bool FSlateApplication::OnTouchStarted(const TSharedPtr<FGenericWindow> & PlatformWindow,const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

AST · строки 6769–6791

```
6772 Если (TouchIndex >= (int32)ETouchIndex::CursorPointerIndex)
6774   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6776     Вызывает UE_LOGF(LogSlate, Warning, "Maximum Touch Index Exceeded, %d, the maximum index allowed is %d", TouchIndex, (((int32)ETouchIndex::CursorPointerIndex) - 1))
6778   Возвращает false
6781 Объявляет — FPointerEvent PointerEvent( DeviceId, TouchIndex, Location, Location, Force, true);
6788 Вызывает ProcessTouchStartedEvent( PlatformWindow, PointerEvent )
6790 Возвращает true
```

<a id="sym-1554646"></a>

## FSlateApplication::ProcessTouchStartedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6793 · function

```
void FSlateApplication::ProcessTouchStartedEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & InTouchEvent)
```

AST · строки 6793–6801

```
6795 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6796   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::TouchStart, InTouchEvent);
6799 Вызывает GetOrCreateUser(InTouchEvent)->NotifyTouchStarted(InTouchEvent)
6800 Вызывает ProcessMouseButtonDownEvent(PlatformWindow, InTouchEvent)
```

<a id="sym-1554647"></a>

## FSlateApplication::OnTouchMoved

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6803 · function

```
bool FSlateApplication::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 6803–6821

```
6805 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(DeviceID);
6806 Если (User->IsTouchPointerActive(TouchIndex))
6808   Объявляет — FPointerEvent PointerEvent( DeviceID, TouchIndex, Location, User->GetPreviousPointerPosition(TouchIndex), Force, true);
6815   Вызывает ProcessTouchMovedEvent(PointerEvent)
6817   Возвращает true
6820 Возвращает false
```

<a id="sym-1554648"></a>

## FSlateApplication::ProcessTouchMovedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6823 · function

```
void FSlateApplication::ProcessTouchMovedEvent(const FPointerEvent & PointerEvent)
```

AST · строки 6823–6830

```
6825 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6826   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::TouchMoved, PointerEvent);
6829 Вызывает ProcessMouseMoveEvent(PointerEvent)
```

<a id="sym-1554649"></a>

## FSlateApplication::OnTouchEnded

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6832 · function

```
bool FSlateApplication::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 6832–6850

```
6834 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(DeviceID);
6835 Если (User->IsTouchPointerActive(TouchIndex))
6837   Объявляет — FPointerEvent PointerEvent( DeviceID, TouchIndex, Location, Location, 0.0f, true);
6844   Вызывает ProcessTouchEndedEvent(PointerEvent)
6846   Возвращает true
6849 Возвращает false
```

<a id="sym-1554650"></a>

## FSlateApplication::ProcessTouchEndedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6852 · function

```
void FSlateApplication::ProcessTouchEndedEvent(const FPointerEvent & PointerEvent)
```

AST · строки 6852–6859

```
6854 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6855   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::TouchEnd, PointerEvent);
6858 Вызывает ProcessMouseButtonUpEvent(PointerEvent)
```

<a id="sym-1554651"></a>

## FSlateApplication::OnTouchForceChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6861 · function

```
bool FSlateApplication::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 6861–6881

```
6863 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(DeviceID);
6864 Если (User->IsTouchPointerActive(TouchIndex))
6866   Объявляет — FPointerEvent PointerEvent( DeviceID, TouchIndex, Location, Location, Force, true, true, false);
6875   Вызывает ProcessTouchMovedEvent(PointerEvent)
6877   Возвращает true
6880 Возвращает false
```

<a id="sym-1554652"></a>

## FSlateApplication::OnTouchFirstMove

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6883 · function

```
bool FSlateApplication::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 6883–6903

```
6885 Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(DeviceID);
6886 Если (User->IsTouchPointerActive(TouchIndex))
6888   Объявляет — FPointerEvent PointerEvent( DeviceID, TouchIndex, Location, User->GetPreviousPointerPosition(TouchIndex), Force, true, false, true);
6897   Вызывает ProcessTouchMovedEvent(PointerEvent)
6899   Возвращает true
6902 Возвращает false
```

<a id="sym-1554653"></a>

## FSlateApplication::ShouldSimulateGesture

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6905 · function

```
void FSlateApplication::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

AST · строки 6905–6910

```
6907 Вызывает check(FGestureDetector::IsGestureSupported(Gesture))
6909 Записывает в SimulateGestures[(uint8)Gesture] значение bEnable
```

<a id="sym-1554654"></a>

## FSlateApplication::OnMotionDetected

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6912 · function

```
bool FSlateApplication::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 6912–6924

```
6914 Объявляет — FMotionEvent MotionEvent( InputDeviceId, Tilt, RotationRate, Gravity, Acceleration );
6921 Вызывает ProcessMotionDetectedEvent(MotionEvent)
6923 Возвращает true
```

<a id="sym-1554655"></a>

## FSlateApplication::ProcessMotionDetectedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6926 · function

```
void FSlateApplication::ProcessMotionDetectedEvent(const FMotionEvent & MotionEvent)
```

AST · строки 6926–6958

```
6928 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6929   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::MotionDetected, MotionEvent);
6932 Если (GSlateInputMotionFiresUserInteractionEvents)
6934   Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
6937 Если (!InputPreProcessors.HandleMotionDetectedEvent(*this, MotionEvent))
6939   Объявляет — TSharedRef<FSlateUser> User = GetOrCreateUser(MotionEvent);
6940   Если (User->HasValidFocusPath())
6943     Объявляет — TSharedRef<FWidgetPath> EventPathRef = User->GetFocusPath();
6944     Объявляет — const FWidgetPath& EventPath = EventPathRef.Get();
6946     Объявляет — FScopedSwitchWorldHack SwitchWorld(EventPath);
6948     Объявляет — FReply Reply = FEventRouter::Route<FReply>(this, FEventRouter::FBubblePolicy(EventPath), MotionEvent, [](const FArrangedWidget& SomeWidget, const FMotionEvent& InMotionEvent) { const FReply TempReply = SomeWidget.Widget->OnMotionDetected(SomeWidget.Geometry, InMotionEvent); #if WITH_SLATE_DEBUGGING FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MotionDetected, &InMotionEvent, TempReply, SomeWidget.Widget); #endif return TempReply; }, ESlateDebuggingInputEvent::MotionDetected);
```

<a id="sym-1554656"></a>

## FSlateApplication::ProcessMotionDetectedEvent::__anon109c44083002

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6949 · function

```
FSlateApplication::ProcessMotionDetectedEvent::__anon109c44083002(const FArrangedWidget& SomeWidget, const FMotionEvent& InMotionEvent)
```

Лямбда AST · строки 6949–6955

```
6948 Захват лямбды — []
6950 Объявляет — const FReply TempReply = SomeWidget.Widget->OnMotionDetected(SomeWidget.Geometry, InMotionEvent);
6951 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
6952   Вызывает FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent::MotionDetected, &InMotionEvent, TempReply, SomeWidget.Widget)
6954 Возвращает TempReply
```

<a id="sym-1554657"></a>

## FSlateApplication::OnSizeChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6960 · function

```
bool FSlateApplication::OnSizeChanged(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 Width,const int32 Height,bool bWasMinimized)
```

AST · строки 6960–6994

```
6962 Вызывает LLM_SCOPE(ELLMTag::UI)
6964 Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow );
6966 Если ( Window.IsValid() )
6968   Вызывает Window->SetCachedSize( FVector2f( Width, Height ) )
6970   Вызывает Renderer->RequestResize( Window, Width, Height )
6972   Если (FPlatformProperties::HasFixedResolution())
6974     Вызывает Renderer->SetSystemResolution(Width, Height)
6977   Если ( !bWasMinimized && Window->IsRegularWindow() && !Window->HasOSWindowBorder() && Window->IsVisible() && Window->IsDrawingEnabled() )
6979     Вызывает PrivateDrawWindows( Window )
6982   Если ( !bWasMinimized && Window->IsVisible() && Window->IsRegularWindow() && Window->IsAutosized() )
6985     Вызывает Renderer->FlushCommands()
6990   Вызывает FSlateNotificationManager::Get().ForceNotificationsInFront( Window.ToSharedRef() )
6993 Возвращает true
```

<a id="sym-1554658"></a>

## FSlateApplication::OnOSPaint

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 6996 · function

```
void FSlateApplication::OnOSPaint(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 6996–7006

```
7000 Если (GIsEditor)
7002   Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow(SlateWindows, PlatformWindow);
7003   Вызывает PrivateDrawWindows(Window)
7004   Вызывает Renderer->FlushCommands()
```

<a id="sym-1554659"></a>

## FSlateApplication::GetSizeLimitsForWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7008 · function

```
FWindowSizeLimits FSlateApplication::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

AST · строки 7008–7020

```
7010 Объявляет — TSharedPtr<SWindow> SlateWindow = FSlateWindowHelper::FindWindowByPlatformWindow(SlateWindows, Window);
7011 Если (SlateWindow.IsValid())
7013   Возвращает SlateWindow->GetSizeLimits()
7015 Иначе
7017   Возвращает FWindowSizeLimits()
```

<a id="sym-1554660"></a>

## FSlateApplication::OnResizingWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7022 · function

```
void FSlateApplication::OnResizingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

Передаёт управление Renderer->FlushCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7022–7026

```
7025 Вызывает Renderer->FlushCommands()
```

<a id="sym-1554661"></a>

## FSlateApplication::BeginReshapingWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7028 · function

```
bool FSlateApplication::BeginReshapingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7028–7041

```
7030 Если (!IsExternalUIOpened())
7032   Если (!ThrottleHandle.IsValid())
7034     Записывает в ThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
7037   Возвращает true
7040 Возвращает false
```

<a id="sym-1554662"></a>

## FSlateApplication::FinishedReshapingWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7043 · function

```
void FSlateApplication::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7043–7049

```
7045 Если (ThrottleHandle.IsValid())
7047   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ThrottleHandle)
```

<a id="sym-1554663"></a>

## FSlateApplication::SignalSystemDPIChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7051 · function

```
void FSlateApplication::SignalSystemDPIChanged(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7051–7061

```
7053 Ветка препроцессора — #if WITH_EDITOR
7054   Объявляет — TSharedPtr< SWindow > SlateWindow = FSlateWindowHelper::FindWindowByPlatformWindow(SlateWindows, PlatformWindow);
7056   Если (SlateWindow.IsValid() && SlateWindow->IsRegularWindow())
7058     Вызывает OnSignalSystemDPIChangedEvent.Broadcast(SlateWindow.ToSharedRef())
```

<a id="sym-1554664"></a>

## FSlateApplication::HandleDPIScaleChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7063 · function

```
void FSlateApplication::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7063–7073

```
7065 Ветка препроцессора — #if WITH_EDITOR
7066   Объявляет — TSharedPtr< SWindow > SlateWindow = FSlateWindowHelper::FindWindowByPlatformWindow(SlateWindows, PlatformWindow);
7068   Если (SlateWindow.IsValid() && SlateWindow->IsRegularWindow())
7070     Вызывает OnWindowDPIScaleChangedEvent.Broadcast(SlateWindow.ToSharedRef())
```

<a id="sym-1554665"></a>

## FSlateApplication::OnRegularWindowMovedOrResized

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7075 · function

```
void FSlateApplication::OnRegularWindowMovedOrResized(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7075–7083

```
7077 Объявляет — TSharedPtr< SWindow > SlateWindow = FSlateWindowHelper::FindWindowByPlatformWindow(SlateWindows, PlatformWindow);
7079 Если (SlateWindow.IsValid() && SlateWindow->IsRegularWindow())
7081   Вызывает OnRegularWindowMovedOrResizedEvent.Broadcast(SlateWindow.ToSharedRef())
```

<a id="sym-1554666"></a>

## FSlateApplication::OnMovedWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7085 · function

```
void FSlateApplication::OnMovedWindow(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 X,const int32 Y)
```

AST · строки 7085–7093

```
7087 Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow );
7089 Если ( Window.IsValid() )
7091   Вызывает Window->SetCachedScreenPosition( FVector2f( X, Y ) )
```

<a id="sym-1554667"></a>

## TranslationWindowActivationMessage

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7095 · function

```
FWindowActivateEvent::EActivationType TranslationWindowActivationMessage(const EWindowActivation ActivationType)
```

AST · строки 7095–7115

```
7097 Объявляет — FWindowActivateEvent::EActivationType Result = FWindowActivateEvent::EA_Activate;
7099 Выбор ветви — switch( ActivationType )
7101   Ветка EWindowActivation::Activate
7102     Записывает в Result значение FWindowActivateEvent::EA_Activate
7103     Выходит из ближайшего цикла или switch — break;
7104   Ветка EWindowActivation::ActivateByMouse
7105     Записывает в Result значение FWindowActivateEvent::EA_ActivateByMouse
7106     Выходит из ближайшего цикла или switch — break;
7107   Ветка EWindowActivation::Deactivate
7108     Записывает в Result значение FWindowActivateEvent::EA_Deactivate
7109     Выходит из ближайшего цикла или switch — break;
7110   Ветка default
7111     Вызывает check( false )
7114 Возвращает Result
```

<a id="sym-1554668"></a>

## FSlateApplication::OnWindowActivationChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7117 · function

```
bool FSlateApplication::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & PlatformWindow,const EWindowActivation ActivationType)
```

AST · строки 7117–7130

```
7119 Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow );
7121 Если ( !Window.IsValid() )
7123   Возвращает false
7126 Объявляет — FWindowActivateEvent::EActivationType TranslatedActivationType = TranslationWindowActivationMessage( ActivationType );
7127 Объявляет — FWindowActivateEvent WindowActivateEvent( TranslatedActivationType, Window.ToSharedRef() );
7129 Возвращает ProcessWindowActivatedEvent( WindowActivateEvent )
```

<a id="sym-1554669"></a>

## FSlateApplication::ProcessWindowActivatedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7132 · function

```
bool FSlateApplication::ProcessWindowActivatedEvent(const FWindowActivateEvent & ActivateEvent)
```

AST · строки 7132–7249

```
7136 Объявляет — TSharedPtr<SWindow> ActiveModalWindow = GetActiveModalWindow();
7138 Если ( ActivateEvent.GetActivationType() != FWindowActivateEvent::EA_Deactivate )
7140   Вызывает ReleaseAllPointerCapture()
7142   Объявляет — const bool bActivatedByMouse = ActivateEvent.GetActivationType() == FWindowActivateEvent::EA_ActivateByMouse;
7145   Если (bActivatedByMouse)
7147     Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
7153   Вызывает FSlateWindowHelper::BringWindowToFront(SlateWindows, ActivateEvent.GetAffectedWindow())
7156   Если ( !ActiveModalWindow.IsValid() || ActivateEvent.GetAffectedWindow() == ActiveModalWindow || ActivateEvent.GetAffectedWindow()->IsDescendantOf(ActiveModalWindow) || IsWindowHousingInteractiveTooltip(ActivateEvent.GetAffectedWindow()) )
7162     Объявляет — FScopedSwitchWorldHack SwitchWorld( ActivateEvent.GetAffectedWindow() );
7163     Вызывает ActivateEvent.GetAffectedWindow()->OnIsActiveChanged( ActivateEvent )
7166     Если ( ActivateEvent.GetAffectedWindow()->IsRegularWindow() )
7168       Записывает в ActiveTopLevelWindow значение ActivateEvent.GetAffectedWindow()
7172     Записывает в bSlateWindowActive значение true
7175     Объявляет — FScopedSwitchWorldHack SwitchWorld( ActivateEvent.GetAffectedWindow() );
7177     Вызывает MenuStack.OnWindowActivated( ActivateEvent.GetAffectedWindow() )
7182     Вызывает FSlateNotificationManager::Get().ForceNotificationsInFront( ActivateEvent.GetAffectedWindow() )
7187     Вызывает Renderer->RestoreSystemResolution(ActivateEvent.GetAffectedWindow())
7189   Иначе
7192     Вызывает ActiveModalWindow->BringToFront()
7193     Вызывает ActiveModalWindow->FlashWindow()
7196   Объявляет — TSharedRef<SWindow> Window = ActivateEvent.GetAffectedWindow();
7197   Объявляет — TSharedPtr<ISlateViewport> Viewport = Window->GetViewport();
7198   Если (Viewport.IsValid())
7200     Объявляет — TSharedPtr<SWidget> ViewportWidgetPtr = Viewport->GetWidget().Pin();
7201     Если (ViewportWidgetPtr.IsValid())
7203       Объявляет — TArray< TSharedRef<SWindow> > JustThisWindow;
7204       Вызывает JustThisWindow.Add(Window)
7206       Объявляет — FWidgetPath PathToViewport;
7207       Если (FSlateWindowHelper::FindPathToWidget(JustThisWindow, ViewportWidgetPtr.ToSharedRef(), PathToViewport, EVisibility::All))
7210         Объявляет — FReply ViewportActivatedReply = Viewport->OnViewportActivated(ActivateEvent);
7211         Если (ViewportActivatedReply.IsEventHandled())
7213           Вызывает ProcessReply(PathToViewport, ViewportActivatedReply, nullptr, nullptr)
7219 Иначе
7224   Если ( ActivateEvent.GetAffectedWindow()->IsRegularWindow() && ActivateEvent.GetAffectedWindow() == ActiveTopLevelWindow.Pin() )
7227     Вызывает ActiveTopLevelWindow.Reset()
7231   Записывает в bSlateWindowActive значение false
7234   Объявляет — FScopedSwitchWorldHack SwitchWorld( ActivateEvent.GetAffectedWindow() );
7235   Вызывает ActivateEvent.GetAffectedWindow()->OnIsActiveChanged( ActivateEvent )
7237   Объявляет — TSharedRef<SWindow> Window = ActivateEvent.GetAffectedWindow();
7238   Объявляет — TSharedPtr<ISlateViewport> Viewport = Window->GetViewport();
7239   Если (Viewport.IsValid())
7241     Вызывает Viewport->OnViewportDeactivated(ActivateEvent)
7245   Вызывает ResetToDefaultPointerInputSettings()
7248 Возвращает true
```

<a id="sym-1554670"></a>

## FSlateApplication::OnApplicationActivationChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7251 · function

```
bool FSlateApplication::OnApplicationActivationChanged(const bool IsActive)
```

AST · строки 7251–7255

```
7253 Вызывает ProcessApplicationActivationEvent( IsActive )
7254 Возвращает true
```

<a id="sym-1554671"></a>

## FSlateApplication::ProcessApplicationActivationEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7257 · function

```
void FSlateApplication::ProcessApplicationActivationEvent(bool InAppActivated)
```

AST · строки 7257–7302

```
7259 Если (GUELibraryOverrideSettings.bIsEmbedded)
7261   Завершает вызов без значения
7264 Объявляет — const bool UserSwitchedAway = bAppIsActive && !InAppActivated;
7265 Объявляет — const bool StateChanged = bAppIsActive != InAppActivated;
7267 Записывает в bAppIsActive значение InAppActivated
7272 Если (UserSwitchedAway)
7275   Вызывает DismissAllMenus()
7278   Вызывает ForEachUser([](FSlateUser& User) { User.CloseTooltip(); })
7283   Записывает в bSlateWindowActive значение false
7286   Вызывает ForEachUser([](FSlateUser& User) { if (User.IsDragDropping() && User.GetDragDropContent()->IsExternalOperation()) { User.CancelDragDrop(); } })
7294   Вызывает PressedMouseButtons.Reset()
7298 Если (StateChanged)
7300   Вызывает OnApplicationActivationStateChanged().Broadcast(InAppActivated)
```

<a id="sym-1554672"></a>

## FSlateApplication::ProcessApplicationActivationEvent::__anon109c44083102

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7278 · function

```
FSlateApplication::ProcessApplicationActivationEvent::__anon109c44083102(FSlateUser& User)
```

Лямбда AST · строки 7278–7280

```
7278 Захват лямбды — []
7279 Вызывает User.CloseTooltip()
```

<a id="sym-1554673"></a>

## FSlateApplication::ProcessApplicationActivationEvent::__anon109c44083202

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7286 · function

```
FSlateApplication::ProcessApplicationActivationEvent::__anon109c44083202(FSlateUser& User)
```

Лямбда AST · строки 7286–7291

```
7286 Захват лямбды — []
7287 Если (User.IsDragDropping() && User.GetDragDropContent()->IsExternalOperation())
7289   Вызывает User.CancelDragDrop()
```

<a id="sym-1554674"></a>

## FSlateApplication::SetNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7304 · function

```
void FSlateApplication::SetNavigationConfig(TSharedRef<FNavigationConfig> InNavigationConfig)
```

AST · строки 7304–7313

```
7306 Вызывает NavigationConfig->OnUnregister()
7307 Записывает в NavigationConfig значение InNavigationConfig
7308 Вызывает NavigationConfig->OnRegister()
7310 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
7311   Вызывает TryDumpNavigationConfig(NavigationConfig)
```

<a id="sym-1554675"></a>

## FSlateApplication::OnConvertibleLaptopModeChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7315 · function

```
bool FSlateApplication::OnConvertibleLaptopModeChanged()
```

AST · строки 7315–7336

```
7317 Объявляет — EConvertibleLaptopMode NewMode = FPlatformMisc::GetConvertibleLaptopMode();
7320 Если (!(FParse::Param(FCommandLine::Get(), TEXT("simmobile")) || FParse::Param(FCommandLine::Get(), TEXT("faketouches"))))
7323   Если (NewMode == EConvertibleLaptopMode::Tablet)
7325     Записывает в bIsFakingTouch значение true
7327   Иначе
7329     Записывает в bIsFakingTouch значение false
7333 Вызывает FCoreDelegates::PlatformChangedLaptopMode.Broadcast(NewMode)
7335 Возвращает true
```

<a id="sym-1554676"></a>

## FSlateApplication::GetWindowZoneForPoint

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7339 · function

```
EWindowZone::Type FSlateApplication::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 X,const int32 Y)
```

AST · строки 7339–7349

```
7341 Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow );
7343 Если ( Window.IsValid() )
7345   Возвращает Window->GetCurrentWindowZone( FVector2f( X, Y ) )
7348 Возвращает EWindowZone::NotInWindow
```

<a id="sym-1554677"></a>

## FSlateApplication::PrivateDestroyWindow

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7352 · function

```
void FSlateApplication::PrivateDestroyWindow(const TSharedRef<SWindow> & DestroyedWindow)
```

AST · строки 7352–7388

```
7354 Вызывает WindowBeingDestroyedEvent.Broadcast(*DestroyedWindow)
7358 Вызывает DestroyedWindow->NotifyWindowBeingDestroyed()
7362 Вызывает Renderer->OnWindowDestroyed( DestroyedWindow )
7365 Вызывает DestroyedWindow->DestroyWindowImmediately()
7368 Вызывает FSlateWindowHelper::RemoveWindowFromList(SlateWindows, DestroyedWindow)
7372 Объявляет — bool bAnyRegularWindows = false;
7373 Цикл — for( auto WindowIter( SlateWindows.CreateConstIterator() ); WindowIter; ++WindowIter )
7375   Объявляет — auto Window = *WindowIter;
7376   Если ( Window->IsRegularWindow() )
7378     Записывает в bAnyRegularWindows значение true
7379     Выходит из ближайшего цикла или switch — break;
7383 Если (!bAnyRegularWindows)
7385   Вызывает OnExitRequested.ExecuteIfBound()
```

<a id="sym-1554678"></a>

## FSlateApplication::OnWindowClose

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7390 · function

```
void FSlateApplication::OnWindowClose(const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 7390–7412

```
7392 Объявляет — TSharedPtr< SWindow > Window = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, PlatformWindow );
7394 Если ( Window.IsValid() )
7396   Объявляет — bool bCanCloseWindow = true;
7397   Объявляет — TSharedPtr< SViewport > CurrentGameViewportWidget = GameViewportWidget.Pin();
7398   Если (CurrentGameViewportWidget.IsValid())
7400     Объявляет — TSharedPtr< ISlateViewport > SlateViewport = CurrentGameViewportWidget->GetViewportInterface().Pin();
7401     Если (SlateViewport.IsValid())
7403       Записывает в bCanCloseWindow значение !SlateViewport->OnRequestWindowClose().bIsHandled
7407   Если (bCanCloseWindow)
7409     Вызывает Window->RequestDestroyWindow()
```

<a id="sym-1554679"></a>

## FSlateApplication::OnDragEnterText

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7414 · function

```
EDropEffect::Type FSlateApplication::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

AST · строки 7414–7426

```
7416 Объявляет — const TSharedPtr< FExternalDragOperation > DragDropOperation = FExternalDragOperation::NewText( Text );
7417 Объявляет — const TSharedPtr< SWindow > EffectingWindow = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, Window );
7419 Объявляет — EDropEffect::Type Result = EDropEffect::None;
7420 Если ( DragDropOperation.IsValid() && EffectingWindow.IsValid() )
7422   Записывает в Result значение OnDragEnter( EffectingWindow.ToSharedRef(), DragDropOperation.ToSharedRef() )
7425 Возвращает Result
```

<a id="sym-1554680"></a>

## FSlateApplication::OnDragEnterFiles

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7428 · function

```
EDropEffect::Type FSlateApplication::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

AST · строки 7428–7440

```
7430 Объявляет — const TSharedPtr< FExternalDragOperation > DragDropOperation = FExternalDragOperation::NewFiles( Files );
7431 Объявляет — const TSharedPtr< SWindow > EffectingWindow = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, Window );
7433 Объявляет — EDropEffect::Type Result = EDropEffect::None;
7434 Если ( DragDropOperation.IsValid() && EffectingWindow.IsValid() )
7436   Записывает в Result значение OnDragEnter( EffectingWindow.ToSharedRef(), DragDropOperation.ToSharedRef() )
7439 Возвращает Result
```

<a id="sym-1554681"></a>

## FSlateApplication::OnDragEnterExternal

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7442 · function

```
EDropEffect::Type FSlateApplication::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

AST · строки 7442–7454

```
7444 Объявляет — const TSharedPtr< FExternalDragOperation > DragDropOperation = FExternalDragOperation::NewOperation( Text, Files );
7445 Объявляет — const TSharedPtr< SWindow > EffectingWindow = FSlateWindowHelper::FindWindowByPlatformWindow( SlateWindows, Window );
7447 Объявляет — EDropEffect::Type Result = EDropEffect::None;
7448 Если ( DragDropOperation.IsValid() && EffectingWindow.IsValid() )
7450   Записывает в Result значение OnDragEnter( EffectingWindow.ToSharedRef(), DragDropOperation.ToSharedRef() )
7453 Возвращает Result
```

<a id="sym-1554682"></a>

## FSlateApplication::OnDragEnter

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7456 · function

```
EDropEffect::Type FSlateApplication::OnDragEnter(const TSharedRef<SWindow> & Window,const TSharedRef<FExternalDragOperation> & DragDropOperation)
```

AST · строки 7456–7482

```
7460 Записывает в DragIsHandled значение false
7462 Объявляет — const FVector2f CurrentCursorPosition = GetCursorPos();
7463 Объявляет — const FVector2f LastCursorPosition = GetLastCursorPos();
7467 Объявляет — FDragDropEvent DragDropEvent( FPointerEvent( GetUserIndexForMouse(), CursorPointerIndex, CurrentCursorPosition, LastCursorPosition, PressedMouseButtons, EKeys::Invalid, 0, PlatformApplication->GetModifierKeys() ), DragDropOperation );
7480 Вызывает ProcessDragEnterEvent( Window, DragDropEvent )
7481 Возвращает EDropEffect::None
```

<a id="sym-1554683"></a>

## FSlateApplication::ProcessDragEnterEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7484 · function

```
bool FSlateApplication::ProcessDragEnterEvent(TSharedRef<SWindow> WindowEntered,const FDragDropEvent & DragDropEvent)
```

AST · строки 7484–7508

```
7486 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
7487   Объявляет — FSlateDebugging::FScopeProcessInputEvent Scope(ESlateDebuggingInputEvent::DragDrop, DragDropEvent);
7490 Вызывает SetLastUserInteractionTime(this->GetCurrentTime())
7492 Объявляет — FWidgetPath WidgetsUnderCursor = LocateWindowUnderMouse( DragDropEvent.GetScreenSpacePosition(), GetInteractiveTopLevelWindows(), false, DragDropEvent.GetUserIndex());
7494 Если (!WidgetsUnderCursor.IsValid())
7496   Возвращает false
7500 Объявляет — FScopedSwitchWorldHack SwitchWorld( WidgetsUnderCursor );
7502 Объявляет — FReply TriggerDragDropReply = FReply::Handled().BeginDragDrop( DragDropEvent.GetOperation().ToSharedRef() );
7503 Вызывает ProcessReply( WidgetsUnderCursor, TriggerDragDropReply, &WidgetsUnderCursor, &DragDropEvent )
7505 Вызывает GetOrCreateUser(DragDropEvent)->UpdatePointerPosition(DragDropEvent)
7507 Возвращает true
```

<a id="sym-1554684"></a>

## FSlateApplication::OnDragOver

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7510 · function

```
EDropEffect::Type FSlateApplication::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 7510–7552

```
7512 Объявляет — EDropEffect::Type Result = EDropEffect::None;
7514 Если (GetCursorUser()->IsDragDropping())
7516   Объявляет — bool MouseMoveHandled = true;
7517   Объявляет — FVector2f CursorMovementDelta( 0, 0 );
7518   Объявляет — const FVector2f CurrentCursorPosition = GetCursorPos();
7519   Объявляет — const FVector2f LastCursorPosition = GetLastCursorPos();
7521   Если ( LastCursorPosition != CurrentCursorPosition )
7523     Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, CurrentCursorPosition, LastCursorPosition, PressedMouseButtons, EKeys::Invalid, 0, PlatformApplication->GetModifierKeys() );
7534     Записывает в MouseMoveHandled значение ProcessMouseMoveEvent( MouseEvent )
7535     Записывает в CursorMovementDelta значение MouseEvent.GetCursorDelta()
7540   Если ( CursorMovementDelta.SizeSquared() > 0 )
7542     Записывает в DragIsHandled значение MouseMoveHandled
7545   Если ( DragIsHandled )
7547     Записывает в Result значение EDropEffect::Copy
7551 Возвращает Result
```

<a id="sym-1554685"></a>

## FSlateApplication::OnDragLeave

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7554 · function

```
void FSlateApplication::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 7554–7557

```
7556 Вызывает GetCursorUser()->ResetDragDropContent()
```

<a id="sym-1554686"></a>

## FSlateApplication::OnDragDrop

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7559 · function

```
EDropEffect::Type FSlateApplication::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 7559–7592

```
7561 Объявляет — EDropEffect::Type Result = EDropEffect::None;
7563 Если (GetCursorUser()->IsDragDropping())
7567   Если (GetUserIndexForMouse() == CursorUserIndex)
7569     Вызывает PressedMouseButtons.Remove(EKeys::LeftMouseButton)
7572   Объявляет — FPointerEvent MouseEvent( GetUserIndexForMouse(), CursorPointerIndex, GetCursorPos(), GetLastCursorPos(), PressedMouseButtons, EKeys::LeftMouseButton, 0, PlatformApplication->GetModifierKeys() );
7585   Если (ProcessMouseButtonUpEvent(MouseEvent))
7587     Записывает в Result значение EDropEffect::Copy
7591 Возвращает Result
```

<a id="sym-1554687"></a>

## FSlateApplication::OnWindowAction

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7594 · function

```
bool FSlateApplication::OnWindowAction(const TSharedRef<FGenericWindow> & PlatformWindow,const EWindowAction::Type InActionType)
```

AST · строки 7594–7630

```
7598 Если (IsExternalUIOpened())
7600   Возвращает false
7603 Объявляет — bool bResult = true;
7605 Цикл — for (int32 Index = 0; Index < OnWindowActionNotifications.Num(); Index++)
7607   Если (OnWindowActionNotifications[Index].IsBound())
7609     Если (OnWindowActionNotifications[Index].Execute(PlatformWindow, InActionType))
7612       Записывает в bResult значение false
7617 Если (InActionType == EWindowAction::ClickedNonClientArea)
7619   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
7620     Если (!CVarSlateDismissMenuStacksOnFocusLost->GetBool())
7622       Возвращает bResult
7626   Вызывает DismissAllMenus()
7629 Возвращает bResult
```

<a id="sym-1554688"></a>

## FSlateApplication::OnVirtualDesktopSizeChanged

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7632 · function

```
void FSlateApplication::OnVirtualDesktopSizeChanged(const FDisplayMetrics & NewDisplayMetric)
```

AST · строки 7632–7647

```
7634 Записывает в CachedDisplayMetrics значение NewDisplayMetric
7635 Записывает в CachedDebugTitleSafeRatio значение FDisplayMetrics::GetDebugTitleSafeZoneRatio()
7636 Объявляет — const FPlatformRect& VirtualDisplayRect = NewDisplayMetric.VirtualDisplayRect;
7637 Записывает в VirtualDesktopRect значение FSlateRect( VirtualDisplayRect.Left, VirtualDisplayRect.Top, VirtualDisplayRect.Right, VirtualDisplayRect.Bottom)
7643 Если (Renderer.IsValid())
7645   Вызывает Renderer->OnVirtualDesktopSizeChanged(NewDisplayMetric)
```

<a id="sym-1554689"></a>

## FSlateApplication::InitializeAsStandaloneApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7653 · function

```
TSharedRef<FSlateApplication> FSlateApplication::InitializeAsStandaloneApplication(const TSharedRef<FSlateRenderer> & PlatformRenderer)
```

AST · строки 7653–7656

```
7655 Возвращает InitializeAsStandaloneApplication(PlatformRenderer, MakeShareable(FPlatformApplicationMisc::CreateApplication()))
```

<a id="sym-1554690"></a>

## FSlateApplication::InitializeAsStandaloneApplication

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7659 · function

```
TSharedRef<FSlateApplication> FSlateApplication::InitializeAsStandaloneApplication(const TSharedRef<class FSlateRenderer> & PlatformRenderer,const TSharedRef<class GenericApplication> & InPlatformApplication)
```

AST · строки 7659–7678

```
7661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateApplication::InitializeAsStandaloneApplication)
7665 Объявляет — const bool bForceEnable = false;
7666 Вызывает FSlateApplication::InitHighDPI(bForceEnable)
7669 Объявляет — TSharedRef<FSlateApplication> Slate = FSlateApplication::Create(InPlatformApplication);
7672 Вызывает FSlateApplication::Get().InitializeRenderer(PlatformRenderer)
7675 Вызывает FSlateApplication::Get().SetExitRequestedHandler(FSimpleDelegate::CreateStatic(&OnRequestExit))
7677 Возвращает Slate
```

<a id="sym-1554691"></a>

## FSlateApplication::InitializeCoreStyle

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7680 · function

```
void FSlateApplication::InitializeCoreStyle()
```

AST · строки 7680–7692

```
7682 Если (!FStarshipCoreStyle::IsInitialized())
7684   Ветка препроцессора — #if ALLOW_THEMES
7685     Вызывает USlateThemeManager::Get().LoadThemes()
7687   Вызывает FStarshipCoreStyle::ResetToDefault()
7688   Вызывает FAppStyle::SetAppStyleSet(FStarshipCoreStyle::GetCoreStyle())
7691 Вызывает FUMGCoreStyle::ResetToDefault()
```

<a id="sym-1554692"></a>

## FSlateApplication::SetWidgetReflector

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7694 · function

```
void FSlateApplication::SetWidgetReflector(const TSharedRef<IWidgetReflector> & WidgetReflector)
```

AST · строки 7694–7712

```
7696 Если ( SourceCodeAccessDelegate.IsBound() )
7698   Вызывает WidgetReflector->SetSourceAccessDelegate(SourceCodeAccessDelegate)
7701 Если ( AssetAccessDelegate.IsBound() )
7703   Вызывает WidgetReflector->SetAssetAccessDelegate(AssetAccessDelegate)
7706 Если ( DebugObjectAccessDelegate.IsBound() )
7708   Вызывает WidgetReflector->SetDebugObjectAccessDelegate(DebugObjectAccessDelegate)
7711 Записывает в WidgetReflectorPtr значение WidgetReflector
```

<a id="sym-1554693"></a>

## FSlateApplication::IsDragDropping

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7714 · function

```
bool FSlateApplication::IsDragDropping() const
```

AST · строки 7714–7717

```
7716 Возвращает GetCursorUser()->IsDragDropping()
```

<a id="sym-1554694"></a>

## FSlateApplication::IsDragDroppingAffected

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7719 · function

```
bool FSlateApplication::IsDragDroppingAffected(const FPointerEvent & InPointerEvent) const
```

AST · строки 7719–7722

```
7721 Возвращает GetCursorUser()->IsDragDroppingAffected(InPointerEvent)
```

<a id="sym-1554695"></a>

## FSlateApplication::GetDragDroppingContent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7724 · function

```
TSharedPtr<FDragDropOperation> FSlateApplication::GetDragDroppingContent() const
```

AST · строки 7724–7727

```
7726 Возвращает GetCursorUser()->GetDragDropContent()
```

<a id="sym-1554696"></a>

## FSlateApplication::CancelDragDrop

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7729 · function

```
void FSlateApplication::CancelDragDrop()
```

AST · строки 7729–7732

```
7731 Вызывает GetCursorUser()->CancelDragDrop()
```

<a id="sym-1554697"></a>

## FSlateApplication::NavigateFromWidgetUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7734 · function

```
void FSlateApplication::NavigateFromWidgetUnderCursor(const uint32 InUserIndex,EUINavigation InNavigationType,TSharedRef<SWindow> InWindow)
```

AST · строки 7734–7749

```
7736 Если (InNavigationType != EUINavigation::Invalid)
7738   Объявляет — FWidgetPath PathToLocatedWidget = LocateWidgetInWindow(GetOrCreateUser(InUserIndex)->GetCursorPosition(), InWindow, false, InUserIndex);
7739   Если (PathToLocatedWidget.IsValid())
7741     Объявляет — TSharedPtr<SWidget> WidgetToNavFrom = PathToLocatedWidget.Widgets.Last().Widget;
7743     Если (WidgetToNavFrom.IsValid())
7745       Вызывает ProcessReply(PathToLocatedWidget, FReply::Handled().SetNavigation(InNavigationType, ENavigationGenesis::User, ENavigationSource::WidgetUnderCursor), &PathToLocatedWidget, nullptr, InUserIndex)
```

<a id="sym-1554698"></a>

## FSlateApplication::InputPreProcessorsHelper::Tick

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7751 · function

```
void FSlateApplication::InputPreProcessorsHelper::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Границы Ctags · строки 7751–7759

```
7753 Объявляет — TGuardValue<bool> IteratingGuard(bIsIteratingPreProcessors, true);
7755 Перебор — for (const TSharedPtr<IInputProcessor>& Processor : InputPreProcessorsIteratorList)
7757   Вызывает Processor->Tick(DeltaTime, SlateApp, Cursor)
```

<a id="sym-1554699"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7761 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Границы Ctags · строки 7761–7765

```
7763 Возвращает PreProcessInput(ESlateDebuggingInputEvent::KeyDown , [&SlateApp, &InKeyEvent](IInputProcessor& Processor) { return Processor.HandleKeyDownEvent(SlateApp, InKeyEvent); })
```

<a id="sym-1554700"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent::__anon109c44083302

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7764 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent::__anon109c44083302(IInputProcessor& Processor)
```

Лямбда AST · строки 7764–7764

```
7764 Захват лямбды — [&SlateApp, &InKeyEvent]
7764 Возвращает Processor.HandleKeyDownEvent(SlateApp, InKeyEvent)
```

<a id="sym-1554701"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7767 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Границы Ctags · строки 7767–7771

```
7769 Возвращает PreProcessInput(ESlateDebuggingInputEvent::KeyUp , [&SlateApp, &InKeyEvent](IInputProcessor& Processor) { return Processor.HandleKeyUpEvent(SlateApp, InKeyEvent); })
```

<a id="sym-1554702"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent::__anon109c44083402

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7770 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent::__anon109c44083402(IInputProcessor& Processor)
```

Лямбда AST · строки 7770–7770

```
7770 Захват лямбды — [&SlateApp, &InKeyEvent]
7770 Возвращает Processor.HandleKeyUpEvent(SlateApp, InKeyEvent)
```

<a id="sym-1554703"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7773 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

Границы Ctags · строки 7773–7777

```
7775 Возвращает PreProcessInput(ESlateDebuggingInputEvent::AnalogInput , [&SlateApp, &InAnalogInputEvent](IInputProcessor& Processor) { return Processor.HandleAnalogInputEvent(SlateApp, InAnalogInputEvent); })
```

<a id="sym-1554704"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent::__anon109c44083502

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7776 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent::__anon109c44083502(IInputProcessor& Processor)
```

Лямбда AST · строки 7776–7776

```
7776 Захват лямбды — [&SlateApp, &InAnalogInputEvent]
7776 Возвращает Processor.HandleAnalogInputEvent(SlateApp, InAnalogInputEvent)
```

<a id="sym-1554705"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7779 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 7779–7783

```
7781 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MouseMove , [&SlateApp, &MouseEvent](IInputProcessor& Processor) { return Processor.HandleMouseMoveEvent(SlateApp, MouseEvent); })
```

<a id="sym-1554706"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent::__anon109c44083602

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7782 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent::__anon109c44083602(IInputProcessor& Processor)
```

Лямбда AST · строки 7782–7782

```
7782 Захват лямбды — [&SlateApp, &MouseEvent]
7782 Возвращает Processor.HandleMouseMoveEvent(SlateApp, MouseEvent)
```

<a id="sym-1554707"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7785 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 7785–7789

```
7787 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MouseButtonDown , [&SlateApp, &MouseEvent](IInputProcessor& Processor) { return Processor.HandleMouseButtonDownEvent(SlateApp, MouseEvent); })
```

<a id="sym-1554708"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent::__anon109c44083702

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7788 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent::__anon109c44083702(IInputProcessor& Processor)
```

Лямбда AST · строки 7788–7788

```
7788 Захват лямбды — [&SlateApp, &MouseEvent]
7788 Возвращает Processor.HandleMouseButtonDownEvent(SlateApp, MouseEvent)
```

<a id="sym-1554709"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7791 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 7791–7795

```
7793 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MouseButtonUp , [&SlateApp, &MouseEvent](IInputProcessor& Processor) { return Processor.HandleMouseButtonUpEvent(SlateApp, MouseEvent); })
```

<a id="sym-1554710"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent::__anon109c44083802

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7794 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent::__anon109c44083802(IInputProcessor& Processor)
```

Лямбда AST · строки 7794–7794

```
7794 Захват лямбды — [&SlateApp, &MouseEvent]
7794 Возвращает Processor.HandleMouseButtonUpEvent(SlateApp, MouseEvent)
```

<a id="sym-1554711"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7797 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 7797–7801

```
7799 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MouseButtonDoubleClick , [&SlateApp, &MouseEvent](IInputProcessor& Processor) { return Processor.HandleMouseButtonDoubleClickEvent(SlateApp, MouseEvent); })
```

<a id="sym-1554712"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent::__anon109c44083902

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7800 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent::__anon109c44083902(IInputProcessor& Processor)
```

Лямбда AST · строки 7800–7800

```
7800 Захват лямбды — [&SlateApp, &MouseEvent]
7800 Возвращает Processor.HandleMouseButtonDoubleClickEvent(SlateApp, MouseEvent)
```

<a id="sym-1554713"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7803 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & WheelEvent,const FPointerEvent * GestureEvent)
```

Границы Ctags · строки 7803–7807

```
7805 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MouseWheel , [&SlateApp, &WheelEvent, &GestureEvent](IInputProcessor& Processor) { return Processor.HandleMouseWheelOrGestureEvent(SlateApp, WheelEvent, GestureEvent); })
```

<a id="sym-1554714"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent::__anon109c44083a02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7806 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent::__anon109c44083a02(IInputProcessor& Processor)
```

Лямбда AST · строки 7806–7806

```
7806 Захват лямбды — [&SlateApp, &WheelEvent, &GestureEvent]
7806 Возвращает Processor.HandleMouseWheelOrGestureEvent(SlateApp, WheelEvent, GestureEvent)
```

<a id="sym-1554715"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7809 · function

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent(FSlateApplication & SlateApp,const FMotionEvent & MotionEvent)
```

Границы Ctags · строки 7809–7813

```
7811 Возвращает PreProcessInput(ESlateDebuggingInputEvent::MotionDetected , [&SlateApp, &MotionEvent](IInputProcessor& Processor) { return Processor.HandleMotionDetectedEvent(SlateApp, MotionEvent); })
```

<a id="sym-1554716"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent::__anon109c44083b02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7812 · function

```
FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent::__anon109c44083b02(IInputProcessor& Processor)
```

Лямбда AST · строки 7812–7812

```
7812 Захват лямбды — [&SlateApp, &MotionEvent]
7812 Возвращает Processor.HandleMotionDetectedEvent(SlateApp, MotionEvent)
```

<a id="sym-1554717"></a>

## FSlateApplication::InputPreProcessorsHelper::Add

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7815 · function

```
bool FSlateApplication::InputPreProcessorsHelper::Add(const FInputPreprocessorRegistration & Registration)
```

Границы Ctags · строки 7815–7843

```
7818 Объявляет — bool bAlreadyRegistered = false;
7819 Перебор — for (const FProcessorTypeStorage& Storage : InputPreProcessors)
7821   Если (Storage.Contains(Registration.InputProcessor))
7823     Записывает в bAlreadyRegistered значение true
7824     Выходит из ближайшего цикла или switch — break;
7828 Если (!bAlreadyRegistered)
7830   Если (!bIsIteratingPreProcessors)
7832     Вызывает AddInternal(Registration)
7834   Иначе
7836     Вызывает ProcessorsPendingAddition.Add(Registration)
7840 Вызывает ProcessorsPendingRemoval.Remove(Registration.InputProcessor)
7842 Возвращает !bAlreadyRegistered
```

<a id="sym-1554718"></a>

## FSlateApplication::InputPreProcessorsHelper::AddInternal

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7845 · function

```
void FSlateApplication::InputPreProcessorsHelper::AddInternal(const FInputPreprocessorRegistration & Registration)
```

Границы Ctags · строки 7845–7880

```
7847 Если (!InputPreProcessors.IsValidIndex((uint32)Registration.Info.Type))
7849   Вызывает InputPreProcessors.EmplaceAt((int32)Registration.Info.Type, FProcessorTypeStorage())
7852 Объявляет — FProcessorTypeStorage& Storage = InputPreProcessors[(uint32)Registration.Info.Type];
7854 Если (Registration.Info.Priority == INDEX_NONE)
7856   Вызывает Storage.Add(Registration.InputProcessor)
7858 Иначе
7860   Если (Registration.Info.Priority >= Storage.Num())
7862     Вызывает Storage.SetNum(Registration.Info.Priority)
7864   Вызывает Storage.Insert(Registration.InputProcessor, Registration.Info.Priority)
7868 Вызывает InputPreProcessorsIteratorList.Reset()
7869 Перебор — for (const FProcessorTypeStorage& TypeStorage : InputPreProcessors)
7871   Перебор — for (const TSharedPtr<IInputProcessor>& Processor : TypeStorage)
7874     Если (Processor)
7876       Вызывает InputPreProcessorsIteratorList.Add(Processor)
```

<a id="sym-1554719"></a>

## FSlateApplication::InputPreProcessorsHelper::Remove

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7882 · function

```
void FSlateApplication::InputPreProcessorsHelper::Remove(TSharedPtr<IInputProcessor> InputProcessor)
```

Границы Ctags · строки 7882–7902

```
7884 Если (bIsIteratingPreProcessors)
7886   Вызывает ProcessorsPendingRemoval.Add(InputProcessor)
7888 Иначе
7890   Перебор — for (FProcessorTypeStorage& Storage : InputPreProcessors)
7892     Вызывает Storage.Remove(InputProcessor)
7895   Вызывает InputPreProcessorsIteratorList.Remove(InputProcessor)
7898 Вызывает ProcessorsPendingAddition.RemoveAllSwap([InputProcessor](const FInputPreprocessorRegistration& Registration) { return Registration.InputProcessor == InputProcessor; })
```

<a id="sym-1554720"></a>

## FSlateApplication::InputPreProcessorsHelper::Remove::__anon109c44083c02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7899 · function

```
FSlateApplication::InputPreProcessorsHelper::Remove::__anon109c44083c02(const FInputPreprocessorRegistration& Registration)
```

Лямбда AST · строки 7899–7901

```
7898 Захват лямбды — [InputProcessor]
7900 Возвращает Registration.InputProcessor == InputProcessor
```

<a id="sym-1554721"></a>

## FSlateApplication::InputPreProcessorsHelper::RemoveAll

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7904 · function

```
void FSlateApplication::InputPreProcessorsHelper::RemoveAll()
```

Границы Ctags · строки 7904–7924

```
7906 Если (bIsIteratingPreProcessors)
7908   Перебор — for (const FProcessorTypeStorage& Storage : InputPreProcessors)
7910     Вызывает ProcessorsPendingRemoval.Append(Storage)
7913 Иначе
7915   Перебор — for (FProcessorTypeStorage& Storage : InputPreProcessors)
7917     Вызывает Storage.Reset()
7920   Вызывает InputPreProcessorsIteratorList.Reset()
7923 Вызывает ProcessorsPendingAddition.Reset()
```

<a id="sym-1554722"></a>

## FSlateApplication::InputPreProcessorsHelper::Find

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7926 · function

```
int32 FSlateApplication::InputPreProcessorsHelper::Find(TSharedPtr<IInputProcessor> InputProcessor,const EInputPreProcessorType & Type) const
```

Границы Ctags · строки 7926–7936

```
7928 Объявляет — const uint32 TypeInt = static_cast<uint32>(Type);
7929 Если (InputPreProcessors.IsValidIndex(TypeInt))
7931   Объявляет — const FProcessorTypeStorage& Storage = InputPreProcessors[TypeInt];
7932   Возвращает Storage.Find(InputProcessor)
7935 Возвращает INDEX_NONE
```

<a id="sym-1554723"></a>

## FSlateApplication::InputPreProcessorsHelper::PreProcessInput

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7938 · function

```
bool FSlateApplication::InputPreProcessorsHelper::PreProcessInput(ESlateDebuggingInputEvent InputEvent,TFunctionRef<bool (IInputProcessor &)> InputProcessFunc)
```

Границы Ctags · строки 7938–7975

```
7940 Объявляет — TGuardValue<bool> IteratingGuard(bIsIteratingPreProcessors, true);
7942 Объявляет — bool bShouldExit = false;
7943 Перебор — for (const TSharedPtr<IInputProcessor>& Processor : InputPreProcessorsIteratorList)
7945   Записывает в bShouldExit значение InputProcessFunc(*Processor)
7947   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
7948     Вызывает FSlateDebugging::BroadcastPreProcessInputEvent(InputEvent, Processor->GetDebugName(), bShouldExit)
7950   Если (bShouldExit)
7952     Выходит из ближайшего цикла или switch — break;
7956 Цикл — for (int32 Index = ProcessorsPendingRemoval.Num() - 1; Index >= 0; --Index)
7958   Объявляет — TSharedPtr<IInputProcessor>& Processor = ProcessorsPendingRemoval[Index];
7960   Перебор — for (FProcessorTypeStorage& Storage : InputPreProcessors)
7962     Вызывает Storage.Remove(Processor)
7963     Вызывает InputPreProcessorsIteratorList.Remove(Processor)
7966 Вызывает ProcessorsPendingRemoval.Reset()
7968 Перебор — for (const FInputPreprocessorRegistration& Registration : ProcessorsPendingAddition)
7970   Вызывает AddInternal(Registration)
7972 Вызывает ProcessorsPendingAddition.Reset()
7974 Возвращает bShouldExit
```

<a id="sym-1554724"></a>

## UE::Slate::Private::VerifyParentChildrenRelationship_Recursive

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7982 · function

```
bool UE::Slate::Private::VerifyParentChildrenRelationship_Recursive(SWidget * Parent,TMap<const SWidget *,const SWidget * > & AllWidgets)
```

AST · строки 7982–8013

```
7984 Объявляет — bool bResult = true;
7985 Вызывает Parent->GetAllChildren()->ForEachWidget([&bResult, Parent, &AllWidgets](SWidget& ChildWidget) { if (&ChildWidget != &SNullWidget::NullWidget.Get()) { if (AllWidgets.Find(&ChildWidget)) { bResult = false; UE_LOGF(LogSlate, Warning, "The widget '%ls' is owned by more than one parent. 1:'%ls' 2:'%ls'." , *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget) , *FReflectionMetaData::GetWidgetDebugInfo(AllWidgets[&ChildWidget]) , *FReflectionMetaData::GetWidgetDebugInfo(Parent)); } else { AllWidgets.Add(&ChildWidget, Parent); } if (ChildWidget.GetParentWidget().Get() != Parent) { bResult = false; UE_LOGF(LogSlate, Warning, "The widget '%ls' has the wrong parent.", *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget)); } bResult = bResult && VerifyParentChildrenRelationship_Recursive(&ChildWidget, AllWidgets); } })
8012 Возвращает bResult
```

<a id="sym-1554725"></a>

## UE::Slate::Private::VerifyParentChildrenRelationship_Recursive::__anon109c44083d02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 7986 · function

```
UE::Slate::Private::VerifyParentChildrenRelationship_Recursive::__anon109c44083d02(SWidget& ChildWidget)
```

Лямбда AST · строки 7986–8010

```
7985 Захват лямбды — [&bResult, Parent, &AllWidgets]
7987 Если (&ChildWidget != &SNullWidget::NullWidget.Get())
7989   Если (AllWidgets.Find(&ChildWidget))
7991     Записывает в bResult значение false
7992     Вызывает UE_LOGF(LogSlate, Warning, "The widget '%ls' is owned by more than one parent. 1:'%ls' 2:'%ls'." , *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget) , *FReflectionMetaData::GetWidgetDebugInfo(AllWidgets[&ChildWidget]) , *FReflectionMetaData::GetWidgetDebugInfo(Parent))
7997   Иначе
7999     Вызывает AllWidgets.Add(&ChildWidget, Parent)
8002   Если (ChildWidget.GetParentWidget().Get() != Parent)
8004     Записывает в bResult значение false
8005     Вызывает UE_LOGF(LogSlate, Warning, "The widget '%ls' has the wrong parent.", *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget))
8008   Записывает в bResult значение bResult && VerifyParentChildrenRelationship_Recursive(&ChildWidget, AllWidgets)
```

<a id="sym-1554726"></a>

## UE::Slate::Private::VerifyWidgetLayerId_Recursive

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 8015 · function

```
bool UE::Slate::Private::VerifyWidgetLayerId_Recursive(SWidget & Widget,bool bInsideInvalidationRoot)
```

AST · строки 8015–8081

```
8017 Объявляет — bool bResult = true;
8019 Если (!bInsideInvalidationRoot)
8021   Если (const FSlateInvalidationRoot* AsInvalidationRoot = Widget.Advanced_AsInvalidationRoot())
8023     Записывает в bInsideInvalidationRoot значение AsInvalidationRoot->GetLastPaintType() == ESlateInvalidationPaintType::Fast
8027 Объявляет — const uint32 LastPaintFrame = Widget.Debug_GetLastPaintFrame();
8028 Объявляет — const bool bIsDeferredPaint = Widget.GetPersistentState().bDeferredPainting;
8029 Объявляет — const int32 InLayerId = Widget.GetPersistentState().LayerId;
8030 Объявляет — const int32 OutLayerId = Widget.GetPersistentState().OutgoingLayerId;
8032 Объявляет — int32 PreviousInLayerId = InLayerId;
8033 Объявляет — int32 PreviousOutLayerId = InLayerId;
8035 Вызывает Widget.GetAllChildren()->ForEachWidget([&bResult, bInsideInvalidationRoot, LastPaintFrame, bIsDeferredPaint, InLayerId, OutLayerId](SWidget& ChildWidget) { if (&ChildWidget != &SNullWidget::NullWidget.Get()) { if (ChildWidget.GetVisibility().IsVisible() && (bInsideInvalidationRoot || ChildWidget.Debug_GetLastPaintFrame() == LastPaintFrame)) { const bool bIsChildDeferredPaint = ChildWidget.GetPersistentState().bDeferredPainting; if (bIsChildDeferredPaint == bIsDeferredPaint) { const int32 ChildInLayerId = ChildWidget.GetPersistentState().LayerId; const int32 ChildOutLayerId = ChildWidget.GetPersistentState().OutgoingLayerId; if (ChildInLayerId== 0) { return; } const bool bLayerInIsValid = InLayerId <= ChildInLayerId && InLayerId <= ChildOutLayerId; const bool bLayerOutIsValid = OutLayerId >= ChildInLayerId && OutLayerId >= ChildOutLayerId; if (!bLayerInIsValid || !bLayerOutIsValid) { SWidget* ParentWidget = ChildWidget.GetParentWidget().Get(); check(ParentWidget); // The parent may just have tick and will be painted on the next frame (this is not desired but possible. if (!ParentWidget->GetProxyHandle().HasAnyInvalidationReason(ParentWidget, EInvalidateWidgetReason::Paint)) { bResult = false; UE_LOGF(LogSlate, Warning, "The widget '%ls' LayerId is invalid. Parent: [%d,%d] Child: [%d,%d]." , *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget) , InLayerId , OutLayerId , ChildInLayerId , ChildOutLayerId); } return; } } bResult = bResult && VerifyWidgetLayerId_Recursive(ChildWidget, bInsideInvalidationRoot); } } })
8080 Возвращает bResult
```

<a id="sym-1554727"></a>

## UE::Slate::Private::VerifyWidgetLayerId_Recursive::__anon109c44083e02

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 8036 · function

```
UE::Slate::Private::VerifyWidgetLayerId_Recursive::__anon109c44083e02(SWidget& ChildWidget)
```

Лямбда AST · строки 8036–8078

```
8035 Захват лямбды — [&bResult, bInsideInvalidationRoot, LastPaintFrame, bIsDeferredPaint, InLayerId, OutLayerId]
8037 Если (&ChildWidget != &SNullWidget::NullWidget.Get())
8040   Если (ChildWidget.GetVisibility().IsVisible() && (bInsideInvalidationRoot || ChildWidget.Debug_GetLastPaintFrame() == LastPaintFrame))
8042     Объявляет — const bool bIsChildDeferredPaint = ChildWidget.GetPersistentState().bDeferredPainting;
8043     Если (bIsChildDeferredPaint == bIsDeferredPaint)
8045       Объявляет — const int32 ChildInLayerId = ChildWidget.GetPersistentState().LayerId;
8046       Объявляет — const int32 ChildOutLayerId = ChildWidget.GetPersistentState().OutgoingLayerId;
8048       Если (ChildInLayerId== 0)
8050         Завершает вызов без значения
8053       Объявляет — const bool bLayerInIsValid = InLayerId <= ChildInLayerId && InLayerId <= ChildOutLayerId;
8054       Объявляет — const bool bLayerOutIsValid = OutLayerId >= ChildInLayerId && OutLayerId >= ChildOutLayerId;
8055       Если (!bLayerInIsValid || !bLayerOutIsValid)
8057         Объявляет — SWidget* ParentWidget = ChildWidget.GetParentWidget().Get();
8058         Вызывает check(ParentWidget)
8060         Если (!ParentWidget->GetProxyHandle().HasAnyInvalidationReason(ParentWidget, EInvalidateWidgetReason::Paint))
8062           Записывает в bResult значение false
8063           Вызывает UE_LOGF(LogSlate, Warning, "The widget '%ls' LayerId is invalid. Parent: [%d,%d] Child: [%d,%d]." , *FReflectionMetaData::GetWidgetDebugInfo(ChildWidget) , InLayerId , OutLayerId , ChildInLayerId , ChildOutLayerId)
8071         Завершает вызов без значения
8075     Записывает в bResult значение bResult && VerifyWidgetLayerId_Recursive(ChildWidget, bInsideInvalidationRoot)
```

<a id="sym-1554728"></a>

## UE::Slate::Private::VerifyParentChildrenRelationship

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 8083 · function

```
void UE::Slate::Private::VerifyParentChildrenRelationship(const TSharedRef<SWindow> & WindowToDraw)
```

AST · строки 8083–8095

```
8085 Если (WindowToDraw != SNullWidget::NullWidget)
8087   Объявляет — TMap<const SWidget*, const SWidget*> AllWidgets;
8088   Вызывает AllWidgets.Add(&WindowToDraw.Get(), nullptr)
8089   Если (!Private::VerifyParentChildrenRelationship_Recursive(&WindowToDraw.Get(), AllWidgets))
8091     Вызывает CVarSlateVerifyParentChildrenRelationship->Set(false, CVarSlateVerifyParentChildrenRelationship->GetFlags())
8092     Вызывает ensureAlwaysMsgf(false, TEXT("VerifyParentChildrenRelationship failed. See log for more info."))
```

<a id="sym-1554729"></a>

## UE::Slate::Private::VerifyWidgetLayerId

Source/Runtime/Slate/Private/Framework/Application/SlateApplication.cpp, строка 8098 · function

```
void UE::Slate::Private::VerifyWidgetLayerId(const TSharedRef<SWindow> & WindowToDraw)
```

AST · строки 8098–8110

```
8100 Если (WindowToDraw != SNullWidget::NullWidget)
8102   Если (!Private::VerifyWidgetLayerId_Recursive(WindowToDraw.Get(), false))
8104     Вызывает CVarSlateVerifyWidgetLayerId->Set(false, CVarSlateVerifyWidgetLayerId->GetFlags())
8105     Вызывает ensureAlwaysMsgf(false, TEXT("VerifyWidgetLayerId failed. See log for more info."))
```

<a id="sym-1554730"></a>

## USlateSettings::USlateSettings

Source/Runtime/Slate/Private/Framework/Application/SlateSettings.cpp, строка 11 · function

```
USlateSettings::USlateSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer) , bExplicitCanvasChildZOrder(false)
14 Пустое тело функции.
```

<a id="sym-1554731"></a>

## FSlateVirtualUserHandle::FSlateVirtualUserHandle

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 94 · function

```
FSlateVirtualUserHandle::FSlateVirtualUserHandle(int32 InUserIndex,int32 InVirtualUserIndex)
```

AST · строки 94–98

```
95 Инициализирует — : UserIndex(InUserIndex) , VirtualUserIndex(InVirtualUserIndex)
97 Пустое тело функции.
```

<a id="sym-1554732"></a>

## FSlateVirtualUserHandle::~FSlateVirtualUserHandle

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 100 · function

```
FSlateVirtualUserHandle::~FSlateVirtualUserHandle()
```

AST · строки 100–106

```
102 Если (FSlateApplication::IsInitialized())
104   Вызывает FSlateApplication::Get().UnregisterUser(UserIndex)
```

<a id="sym-1554733"></a>

## FSlateUser::FActiveTooltipInfo::Reset

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 112 · function

```
void FSlateUser::FActiveTooltipInfo::Reset()
```

Границы Ctags · строки 112–128

```
114 Если (SourceWidget.IsValid())
116   Вызывает SourceWidget.Pin()->OnToolTipClosing()
119 Если (Tooltip.IsValid())
121   Вызывает Tooltip.Pin()->OnClosed()
124 Вызывает Tooltip.Reset()
125 Вызывает SourceWidget.Reset()
126 Вызывает TooltipVisualizer.Reset()
127 Записывает в OffsetDirection значение ETooltipOffsetDirection::Undetermined
```

<a id="sym-1554734"></a>

## FSlateUser::Create

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 134 · function

```
TSharedRef<FSlateUser> FSlateUser::Create(int32 InUserIndex,TSharedPtr<ICursor> InCursor)
```

AST · строки 134–137

```
136 Возвращает MakeShareable(new FSlateUser(InUserIndex, InCursor))
```

<a id="sym-1554735"></a>

## FSlateUser::Create

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 139 · function

```
TSharedRef<FSlateUser> FSlateUser::Create(FPlatformUserId InPlatformUserId,TSharedPtr<ICursor> InCursor)
```

AST · строки 139–142

```
141 Возвращает MakeShareable(new FSlateUser(InPlatformUserId, InCursor))
```

<a id="sym-1554736"></a>

## FSlateUser::FSlateUser

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 144 · function

```
FSlateUser::FSlateUser(int32 InUserIndex,TSharedPtr<ICursor> InCursor)
```

AST · строки 144–153

```
145 Инициализирует — : UserIndex(InUserIndex) , Cursor(InCursor)
148 Записывает в PlatformUser значение FPlatformMisc::GetPlatformUserForUserIndex(InUserIndex)
149 Вызывает UE_LOGF(LogSlate, Log, "New Slate User Created. Platform User Id %d, User Index %d, Is Virtual User: %d", PlatformUser.GetInternalId(), UserIndex, IsVirtualUser())
151 Вызывает PointerPositionsByIndex.Add(FSlateApplication::CursorPointerIndex, FVector2f::ZeroVector)
152 Вызывает PreviousPointerPositionsByIndex.Add(FSlateApplication::CursorPointerIndex, FVector2f::ZeroVector)
```

<a id="sym-1554737"></a>

## FSlateUser::FSlateUser

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 155 · function

```
FSlateUser::FSlateUser(FPlatformUserId InPlatformUser,TSharedPtr<ICursor> InCursor)
```

AST · строки 155–166

```
156 Инициализирует — : PlatformUser(InPlatformUser) , Cursor(InCursor)
160 Записывает в UserIndex значение InPlatformUser.GetInternalId()
162 Вызывает UE_LOGF(LogSlate, Log, "New Slate User Created.  Platform User Id %d,  Old User Index: %d  , Is Virtual User: %d", PlatformUser.GetInternalId(), UserIndex, IsVirtualUser())
164 Вызывает PointerPositionsByIndex.Add(FSlateApplication::CursorPointerIndex, FVector2f::ZeroVector)
165 Вызывает PreviousPointerPositionsByIndex.Add(FSlateApplication::CursorPointerIndex, FVector2f::ZeroVector)
```

<a id="sym-1554738"></a>

## FSlateUser::~FSlateUser

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 168 · function

```
FSlateUser::~FSlateUser()
```

AST · строки 168–175

```
170 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
171   Вызывает ClearForceFieldDebug()
174 Вызывает UE_LOGF(LogSlate, Log, "Slate User Destroyed.  User Index %d, Is Virtual User: %d", UserIndex, IsVirtualUser())
```

<a id="sym-1554739"></a>

## FSlateUser::GetFocusedWidget

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 177 · function

```
TSharedPtr<SWidget> FSlateUser::GetFocusedWidget() const
```

AST · строки 177–180

```
179 Возвращает WeakFocusPath.IsValid() ? WeakFocusPath.GetLastWidget().Pin() : nullptr
```

<a id="sym-1554740"></a>

## FSlateUser::HasFocus

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 182 · function

```
TOptional<EFocusCause> FSlateUser::HasFocus(TSharedPtr<const SWidget> Widget) const
```

AST · строки 182–185

```
184 Возвращает Widget && GetFocusedWidget() == Widget ? FocusCause : TOptional<EFocusCause>()
```

<a id="sym-1554741"></a>

## FSlateUser::ShouldShowFocus

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 187 · function

```
bool FSlateUser::ShouldShowFocus(TSharedPtr<const SWidget> Widget) const
```

AST · строки 187–190

```
189 Возвращает HasFocus(Widget).IsSet() && bShowFocus
```

<a id="sym-1554742"></a>

## FSlateUser::HasFocusedDescendants

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 192 · function

```
bool FSlateUser::HasFocusedDescendants(TSharedRef<const SWidget> Widget) const
```

AST · строки 192–195

```
194 Возвращает WeakFocusPath.IsValid() && WeakFocusPath.GetLastWidget().Pin() != Widget && WeakFocusPath.ContainsWidget(&Widget.Get())
```

<a id="sym-1554743"></a>

## FSlateUser::IsWidgetInFocusPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 197 · function

```
bool FSlateUser::IsWidgetInFocusPath(TSharedPtr<const SWidget> Widget) const
```

AST · строки 197–200

```
199 Возвращает Widget && WeakFocusPath.IsValid() && WeakFocusPath.ContainsWidget(Widget.Get())
```

<a id="sym-1554744"></a>

## FSlateUser::SetFocus

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 202 · function

```
bool FSlateUser::SetFocus(const TSharedRef<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging)
```

AST · строки 202–205

```
204 Возвращает FSlateApplication::Get().SetUserFocus(UserIndex, WidgetToFocus, ReasonFocusIsChanging)
```

<a id="sym-1554745"></a>

## FSlateUser::ClearFocus

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 207 · function

```
void FSlateUser::ClearFocus(EFocusCause ReasonFocusIsChanging)
```

AST · строки 207–210

```
209 Вызывает FSlateApplication::Get().ClearUserFocus(UserIndex, ReasonFocusIsChanging)
```

<a id="sym-1554746"></a>

## FSlateUser::HasAnyCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 212 · function

```
bool FSlateUser::HasAnyCapture() const
```

AST · строки 212–215

```
214 Возвращает PointerCaptorPathsByIndex.Num() > 0
```

<a id="sym-1554747"></a>

## FSlateUser::HasCursorCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 217 · function

```
bool FSlateUser::HasCursorCapture() const
```

Возвращает результат HasCapture с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает HasCapture(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554748"></a>

## FSlateUser::HasCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 222 · function

```
bool FSlateUser::HasCapture(uint32 PointerIndex) const
```

AST · строки 222–226

```
224 Объявляет — const FWeakWidgetPath* CaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex);
225 Возвращает CaptorPath && CaptorPath->IsValid()
```

<a id="sym-1554749"></a>

## FSlateUser::DoesWidgetHaveAnyCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 228 · function

```
bool FSlateUser::DoesWidgetHaveAnyCapture(TSharedPtr<const SWidget> Widget) const
```

AST · строки 228–238

```
230 Перебор — for (const auto& IndexPathPair : PointerCaptorPathsByIndex)
232   Если (IndexPathPair.Value.GetLastWidget().Pin() == Widget)
234     Возвращает true
237 Возвращает false
```

<a id="sym-1554750"></a>

## FSlateUser::DoesWidgetHaveCursorCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 240 · function

```
bool FSlateUser::DoesWidgetHaveCursorCapture(TSharedPtr<const SWidget> Widget) const
```

Возвращает результат DoesWidgetHaveCapture с аргументами Widget, FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает DoesWidgetHaveCapture(Widget, FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554751"></a>

## FSlateUser::DoesWidgetHaveCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 245 · function

```
bool FSlateUser::DoesWidgetHaveCapture(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

AST · строки 245–249

```
247 Объявляет — const FWeakWidgetPath* CaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex);
248 Возвращает CaptorPath && CaptorPath->GetLastWidget().Pin() == Widget
```

<a id="sym-1554752"></a>

## FSlateUser::SetCursorCaptor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 251 · function

```
bool FSlateUser::SetCursorCaptor(TSharedRef<const SWidget> Widget,const FWidgetPath & EventPath)
```

Возвращает результат SetPointerCaptor с аргументами FSlateApplication::CursorPointerIndex, Widget, EventPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает SetPointerCaptor(FSlateApplication::CursorPointerIndex, Widget, EventPath)
```

<a id="sym-1554753"></a>

## FSlateUser::SetPointerCaptor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 256 · function

```
bool FSlateUser::SetPointerCaptor(uint32 PointerIndex,TSharedRef<const SWidget> Widget,const FWidgetPath & EventPath)
```

AST · строки 256–282

```
259 Вызывает ReleaseCapture(PointerIndex)
261 Если (ensureMsgf(EventPath.IsValid(), TEXT("An unknown widget is attempting to set capture to %s"), *Widget->ToString()))
263   Объявляет — FWidgetPath NewCaptorPath = EventPath.GetPathDownTo(Widget);
264   Если (!NewCaptorPath.IsValid() || NewCaptorPath.GetLastWidget() != Widget)
267     Записывает в NewCaptorPath значение EventPath.GetPathDownTo(EventPath.GetWindow())
268     Вызывает NewCaptorPath.ExtendPathTo(FWidgetMatcher(Widget))
271   Если (NewCaptorPath.IsValid() && NewCaptorPath.GetLastWidget() == Widget)
273     Вызывает PointerCaptorPathsByIndex.Add(PointerIndex, NewCaptorPath)
275     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
276       Вызывает FSlateDebugging::BroadcastMouseCapture(UserIndex, PointerIndex, Widget)
278     Возвращает true
281 Возвращает false
```

<a id="sym-1554754"></a>

## FSlateUser::ReleaseAllCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 284 · function

```
void FSlateUser::ReleaseAllCapture()
```

AST · строки 284–292

```
286 Объявляет — TArray<uint32> CapturedPointerIndices;
287 Вызывает PointerCaptorPathsByIndex.GenerateKeyArray(CapturedPointerIndices)
288 Перебор — for (uint32 CapturedPointerIdx : CapturedPointerIndices)
290   Вызывает ReleaseCapture(CapturedPointerIdx)
```

<a id="sym-1554755"></a>

## FSlateUser::ReleaseCursorCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 294 · function

```
void FSlateUser::ReleaseCursorCapture()
```

Передаёт управление ReleaseCapture с аргументами FSlateApplication::CursorPointerIndex. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает ReleaseCapture(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554756"></a>

## FSlateUser::ReleaseCapture

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 299 · function

```
void FSlateUser::ReleaseCapture(uint32 PointerIndex)
```

AST · строки 299–326

```
301 Если (const FWeakWidgetPath* CaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex))
303   Вызывает WidgetsUnderPointerLastEventByIndex.Add(PointerIndex, *CaptorPath)
305   Объявляет — TSharedPtr<SWidget> CaptorWidget = CaptorPath->GetLastWidget().Pin();
306   Записывает в CaptorPath значение nullptr
310   Вызывает PointerCaptorPathsByIndex.Remove(PointerIndex)
312   Если (CaptorWidget.IsValid())
314     Вызывает CaptorWidget->OnMouseCaptureLost(FCaptureLostEvent(UserIndex, PointerIndex))
315     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
316       Вызывает FSlateDebugging::BroadcastMouseCaptureLost(UserIndex, PointerIndex, CaptorWidget)
320   Если (PointerIndex == FSlateApplication::CursorPointerIndex)
323     Вызывает RequestCursorQuery()
```

<a id="sym-1554757"></a>

## FSlateUser::GetCaptorPaths

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 328 · function

```
TArray<FWidgetPath> FSlateUser::GetCaptorPaths()
```

AST · строки 328–344

```
330 Объявляет — TArray<FWidgetPath> CaptorPaths;
332 Объявляет — TArray<uint32> CaptureIndices;
333 Вызывает PointerCaptorPathsByIndex.GenerateKeyArray(CaptureIndices)
334 Перебор — for (uint32 PointerIndex : CaptureIndices)
336   Объявляет — FWidgetPath CaptorPath = GetCaptorPath(PointerIndex);
337   Если (CaptorPath.IsValid())
339     Вызывает CaptorPaths.Add(CaptorPath)
343 Возвращает CaptorPaths
```

<a id="sym-1554758"></a>

## FSlateUser::GetCursorCaptorPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 346 · function

```
FWidgetPath FSlateUser::GetCursorCaptorPath(FWeakWidgetPath::EInterruptedPathHandling::Type InterruptedPathHandling,const FPointerEvent * PointerEvent)
```

Возвращает результат GetCaptorPath с аргументами FSlateApplication::CursorPointerIndex, InterruptedPathHandling, PointerEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает GetCaptorPath(FSlateApplication::CursorPointerIndex, InterruptedPathHandling, PointerEvent)
```

<a id="sym-1554759"></a>

## FSlateUser::GetCaptorPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 351 · function

```
FWidgetPath FSlateUser::GetCaptorPath(uint32 PointerIndex,FWeakWidgetPath::EInterruptedPathHandling::Type InterruptedPathHandling,const FPointerEvent * PointerEvent)
```

AST · строки 351–364

```
353 Объявляет — FWidgetPath CaptorPath;
354 Если (const FWeakWidgetPath* WeakCaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex))
356   Если (WeakCaptorPath->ToWidgetPath(CaptorPath, InterruptedPathHandling, PointerEvent) == FWeakWidgetPath::EPathResolutionResult::Truncated)
359     Записывает в WeakCaptorPath значение nullptr
360     Вызывает ReleaseCapture(PointerIndex)
363 Возвращает CaptorPath
```

<a id="sym-1554760"></a>

## FSlateUser::GetWeakCursorCapturePath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 366 · function

```
FWeakWidgetPath FSlateUser::GetWeakCursorCapturePath() const
```

Возвращает результат GetWeakCapturePath с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает GetWeakCapturePath(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554761"></a>

## FSlateUser::GetWeakCapturePath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 371 · function

```
FWeakWidgetPath FSlateUser::GetWeakCapturePath(uint32 PointerIndex) const
```

AST · строки 371–375

```
373 Объявляет — const FWeakWidgetPath* WeakCaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex);
374 Возвращает WeakCaptorPath ? *WeakCaptorPath : FWeakWidgetPath()
```

<a id="sym-1554762"></a>

## FSlateUser::GetCaptorWidgets

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 377 · function

```
TArray<TSharedRef<SWidget>> FSlateUser::GetCaptorWidgets() const
```

AST · строки 377–389

```
379 Объявляет — TArray<TSharedRef<SWidget>> AllCaptors;
380 Вызывает AllCaptors.Reserve(PointerCaptorPathsByIndex.Num())
381 Перебор — for (const auto& IndexPathPair : PointerCaptorPathsByIndex)
383   Если (TSharedPtr<SWidget> CaptorWidget = IndexPathPair.Value.GetLastWidget().Pin())
385     Вызывает AllCaptors.Add(CaptorWidget.ToSharedRef())
388 Возвращает AllCaptors
```

<a id="sym-1554763"></a>

## FSlateUser::GetCursorCaptor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 391 · function

```
TSharedPtr<SWidget> FSlateUser::GetCursorCaptor() const
```

Возвращает результат GetPointerCaptor с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает GetPointerCaptor(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554764"></a>

## FSlateUser::GetPointerCaptor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 396 · function

```
TSharedPtr<SWidget> FSlateUser::GetPointerCaptor(uint32 PointerIndex) const
```

AST · строки 396–400

```
398 Объявляет — const FWeakWidgetPath* WeakCaptorPath = PointerCaptorPathsByIndex.Find(PointerIndex);
399 Возвращает WeakCaptorPath ? WeakCaptorPath->GetLastWidget().Pin() : nullptr
```

<a id="sym-1554765"></a>

## FSlateUser::SetCursorVisibility

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 402 · function

```
void FSlateUser::SetCursorVisibility(bool bDrawCursor)
```

AST · строки 402–419

```
404 Записывает в bCanDrawCursor значение bDrawCursor
406 Если (bCanDrawCursor)
408   Если (bNeedQueryForVisibleCursor)
410     Вызывает RequestCursorQuery()
411     Записывает в bNeedQueryForVisibleCursor значение false
414 Иначе
416   Записывает в bNeedQueryForVisibleCursor значение true
417   Вызывает ProcessCursorReply(FCursorReply::Cursor(EMouseCursor::None))
```

<a id="sym-1554766"></a>

## FSlateUser::IsCursorVisible

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 421 · function

```
bool FSlateUser::IsCursorVisible() const
```

AST · строки 421–425

```
424 Возвращает bCanDrawCursor && Cursor.IsValid() && Cursor->GetType() != EMouseCursor::None
```

<a id="sym-1554767"></a>

## FSlateUser::SetCursorPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 427 · function

```
void FSlateUser::SetCursorPosition(int32 PosX,int32 PosY)
```

Передаёт управление SetPointerPosition с аргументами FSlateApplication::CursorPointerIndex, PosX, PosY. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает SetPointerPosition(FSlateApplication::CursorPointerIndex, PosX, PosY)
```

<a id="sym-1554768"></a>

## FSlateUser::SetCursorPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 432 · function

```
void FSlateUser::SetCursorPosition(const UE::Slate::FDeprecateVector2DParameter & NewCursorPos)
```

AST · строки 432–435

```
434 Вызывает SetCursorPosition((int32)NewCursorPos.X, (int32)NewCursorPos.Y)
```

<a id="sym-1554769"></a>

## FSlateUser::SetPointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 437 · function

```
void FSlateUser::SetPointerPosition(uint32 PointerIndex,int32 PosX,int32 PosY)
```

AST · строки 437–447

```
439 Если (Cursor && PointerIndex == FSlateApplication::CursorPointerIndex)
441   Вызывает UE_LOGF(LogSlate, Verbose, "SlateUser [%d] moving cursor @ (%d, %d)", UserIndex, PosX, PosY )
443   Вызывает Cursor->SetPosition(PosX, PosY)
446 Вызывает UpdatePointerPosition(PointerIndex, FVector2f(PosX, PosY))
```

<a id="sym-1554770"></a>

## FSlateUser::SetPointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 449 · function

```
void FSlateUser::SetPointerPosition(uint32 PointerIndex,const UE::Slate::FDeprecateVector2DParameter & NewPointerPos)
```

AST · строки 449–452

```
451 Вызывает SetPointerPosition(PointerIndex, (int32)NewPointerPos.X, (int32)NewPointerPos.Y)
```

<a id="sym-1554771"></a>

## FSlateUser::GetCursorPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 454 · function

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetCursorPosition() const
```

Возвращает результат GetPointerPosition с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает GetPointerPosition(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554772"></a>

## FSlateUser::GetPreviousCursorPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 459 · function

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPreviousCursorPosition() const
```

Возвращает результат GetPreviousPointerPosition с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает GetPreviousPointerPosition(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554773"></a>

## FSlateUser::GetPointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 464 · function

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPointerPosition(uint32 PointerIndex) const
```

AST · строки 464–472

```
466 Если (Cursor && PointerIndex == FSlateApplication::CursorPointerIndex)
468   Возвращает UE::Slate::CastToVector2f(Cursor->GetPosition())
470 Объявляет — const FVector2f* FoundPosition = PointerPositionsByIndex.Find(PointerIndex);
471 Возвращает FoundPosition ? *FoundPosition : FVector2f::ZeroVector
```

<a id="sym-1554774"></a>

## FSlateUser::GetPreviousPointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 474 · function

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPreviousPointerPosition(uint32 PointerIndex) const
```

AST · строки 474–478

```
476 Объявляет — const FVector2f* FoundPosition = PreviousPointerPositionsByIndex.Find(PointerIndex);
477 Возвращает FoundPosition ? *FoundPosition : GetPointerPosition(PointerIndex)
```

<a id="sym-1554775"></a>

## FSlateUser::IsWidgetUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 480 · function

```
bool FSlateUser::IsWidgetUnderCursor(TSharedPtr<const SWidget> Widget) const
```

Возвращает результат IsWidgetUnderPointer с аргументами Widget, FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает IsWidgetUnderPointer(Widget, FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554776"></a>

## FSlateUser::IsWidgetUnderPointer

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 485 · function

```
bool FSlateUser::IsWidgetUnderPointer(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

AST · строки 485–489

```
487 Объявляет — const FWeakWidgetPath* WidgetsUnderPointer = WidgetsUnderPointerLastEventByIndex.Find(PointerIndex);
488 Возвращает Widget && WidgetsUnderPointer && WidgetsUnderPointer->ContainsWidget(Widget.Get())
```

<a id="sym-1554777"></a>

## FSlateUser::IsWidgetUnderAnyPointer

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 491 · function

```
bool FSlateUser::IsWidgetUnderAnyPointer(TSharedPtr<const SWidget> Widget) const
```

AST · строки 491–504

```
493 Если (Widget)
495   Перебор — for (const auto& IndexPathPair : WidgetsUnderPointerLastEventByIndex)
497     Если (IndexPathPair.Value.ContainsWidget(Widget.Get()))
499       Возвращает true
503 Возвращает false
```

<a id="sym-1554778"></a>

## FSlateUser::IsWidgetDirectlyUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 506 · function

```
bool FSlateUser::IsWidgetDirectlyUnderCursor(TSharedPtr<const SWidget> Widget) const
```

Возвращает результат IsWidgetDirectlyUnderPointer с аргументами Widget, FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает IsWidgetDirectlyUnderPointer(Widget, FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554779"></a>

## FSlateUser::IsWidgetDirectlyUnderPointer

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 511 · function

```
bool FSlateUser::IsWidgetDirectlyUnderPointer(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

AST · строки 511–515

```
513 Объявляет — const FWeakWidgetPath* WidgetsUnderPointer = WidgetsUnderPointerLastEventByIndex.Find(PointerIndex);
514 Возвращает WidgetsUnderPointer && WidgetsUnderPointer->IsValid() && WidgetsUnderPointer->GetLastWidget().Pin() == Widget
```

<a id="sym-1554780"></a>

## FSlateUser::IsWidgetDirectlyUnderAnyPointer

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 517 · function

```
bool FSlateUser::IsWidgetDirectlyUnderAnyPointer(TSharedPtr<const SWidget> Widget) const
```

AST · строки 517–527

```
519 Перебор — for (const auto& IndexPathPair : WidgetsUnderPointerLastEventByIndex)
521   Если (IndexPathPair.Value.IsValid() && IndexPathPair.Value.GetLastWidget().Pin() == Widget)
523     Возвращает true
526 Возвращает false
```

<a id="sym-1554781"></a>

## FSlateUser::GetLastWidgetsUnderCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 529 · function

```
FWeakWidgetPath FSlateUser::GetLastWidgetsUnderCursor() const
```

Возвращает результат GetLastWidgetsUnderPointer с аргументами FSlateApplication::CursorPointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает GetLastWidgetsUnderPointer(FSlateApplication::CursorPointerIndex)
```

<a id="sym-1554782"></a>

## FSlateUser::GetLastWidgetsUnderPointer

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 534 · function

```
FWeakWidgetPath FSlateUser::GetLastWidgetsUnderPointer(uint32 PointerIndex) const
```

Возвращает результат WidgetsUnderPointerLastEventByIndex.FindRef с аргументами PointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает WidgetsUnderPointerLastEventByIndex.FindRef(PointerIndex)
```

<a id="sym-1554783"></a>

## FSlateUser::IsDragDropping

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 539 · function

```
bool FSlateUser::IsDragDropping() const
```

Возвращает результат DragDropContent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает DragDropContent.IsValid()
```

<a id="sym-1554784"></a>

## FSlateUser::IsDragDroppingAffected

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 544 · function

```
bool FSlateUser::IsDragDroppingAffected(const FPointerEvent & InPointerEvent) const
```

AST · строки 544–547

```
546 Возвращает DragDropContent.IsValid() && DragDropContent->AffectedByPointerEvent(InPointerEvent)
```

<a id="sym-1554785"></a>

## FSlateUser::CancelDragDrop

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 549 · function

```
void FSlateUser::CancelDragDrop()
```

AST · строки 549–576

```
551 Если (DragDropContent.IsValid())
553   Объявляет — const FPointerEvent EmptyPointerEvent;
554   Объявляет — const FDragDropEvent DragDropEvent(EmptyPointerEvent, DragDropContent);
556   Перебор — for (const auto& IndexPathPair : WidgetsUnderPointerLastEventByIndex)
558     Объявляет — FWidgetPath WidgetsToDragLeave = IndexPathPair.Value.ToWidgetPath();
559     Если (WidgetsToDragLeave.IsValid())
561       Цикл — for (int32 WidgetIndex = WidgetsToDragLeave.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
563         Вызывает WidgetsToDragLeave.Widgets[WidgetIndex].Widget->OnDragLeave(DragDropEvent)
569   Вызывает DragDropContent->OnDrop(false, EmptyPointerEvent)
572   Вызывает WidgetsUnderPointerLastEventByIndex.Reset()
574   Вызывает DragDropContent.Reset()
```

<a id="sym-1554786"></a>

## FSlateUser::ShowTooltip

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 578 · function

```
void FSlateUser::ShowTooltip(const TSharedRef<IToolTip> & InTooltip,const UE::Slate::FDeprecateVector2DParameter & InLocation,TSharedPtr<SWindow> OwnerWindow)
```

AST · строки 578–603

```
580 Вызывает CloseTooltip()
582 Записывает в ActiveTooltipInfo.Tooltip значение InTooltip
585 Объявляет — TSharedRef<SWindow> TooltipWindow = GetOrCreateTooltipWindow(OwnerWindow);
586 Записывает в TooltipWindowPtr значение TooltipWindow
587 Вызывает TooltipWindow->SetContent( SNew(SWeakWidget) .PossiblyNullContent(InTooltip->AsWidget()))
592 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
593 Вызывает TooltipWindow->SlatePrepass(SlateApp.GetApplicationScale() * TooltipWindow->GetNativeWindow()->GetDPIScaleFactor())
596 Объявляет — const FSlateRect Anchor(InLocation.X, InLocation.Y, InLocation.X, InLocation.Y);
597 Записывает в ActiveTooltipInfo.DesiredLocation значение SlateApp.CalculateTooltipWindowPosition(Anchor, TooltipWindow->GetDesiredSizeDesktopPixels(), /*bAutoAdjustForDPIScale =*/false, (InTooltip->IsInteractive()) ? EPopupCursorOverlapMode::AllowOverlap : EPopupCursorOverlapMode::PreventOverlap)
598 Вызывает TooltipWindow->MoveWindowTo(ActiveTooltipInfo.DesiredLocation)
600 Вызывает TooltipWindow->SetOpacity(0.0f)
601 Вызывает TooltipWindow->ShowWindow()
602 Записывает в ActiveTooltipInfo.SummonTime значение FPlatformTime::Seconds()
```

<a id="sym-1554787"></a>

## FSlateUser::CloseTooltip

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 605 · function

```
void FSlateUser::CloseTooltip()
```

AST · строки 605–615

```
607 Вызывает ActiveTooltipInfo.Reset()
610 Объявляет — TSharedPtr<SWindow> TooltipWindow = TooltipWindowPtr.Pin();
611 Если (TooltipWindow && TooltipWindow->IsVisible())
613   Вызывает TooltipWindow->HideWindow()
```

<a id="sym-1554788"></a>

## FSlateUser::GetTooltipPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 617 · function

```
FVector2f FSlateUser::GetTooltipPosition() const
```

AST · строки 617–624

```
619 Если (TooltipWindowPtr.IsValid())
621   Возвращает TooltipWindowPtr.Pin()->GetPositionInScreen()
623 Возвращает FVector2f::Zero()
```

<a id="sym-1554789"></a>

## FSlateUser::SetUserNavigationConfig

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 626 · function

```
void FSlateUser::SetUserNavigationConfig(TSharedPtr<FNavigationConfig> InNavigationConfig)
```

AST · строки 626–643

```
628 Если (UserNavigationConfig)
630   Вызывает UserNavigationConfig->OnUnregister()
633 Записывает в UserNavigationConfig значение InNavigationConfig
635 Если (InNavigationConfig)
637   Вызывает InNavigationConfig->OnRegister()
640 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
641   Вызывает FSlateApplication::Get().TryDumpNavigationConfig(UserNavigationConfig)
```

<a id="sym-1554790"></a>

## FSlateUser::HasValidFocusPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 645 · function

```
bool FSlateUser::HasValidFocusPath() const
```

Возвращает результат WeakFocusPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает WeakFocusPath.IsValid()
```

<a id="sym-1554791"></a>

## FSlateUser::GetWeakFocusPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 650 · function

```
const FWeakWidgetPath & FSlateUser::GetWeakFocusPath() const
```

Границы Ctags · строки 650–653

```
652 Возвращает WeakFocusPath
```

<a id="sym-1554792"></a>

## FSlateUser::IsTouchPointerActive

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 655 · function

```
bool FSlateUser::IsTouchPointerActive(int32 TouchPointerIndex) const
```

AST · строки 655–658

```
657 Возвращает TouchPointerIndex < (int32)ETouchIndex::CursorPointerIndex && PointerPositionsByIndex.Contains(TouchPointerIndex)
```

<a id="sym-1554793"></a>

## FSlateUser::DrawWindowlessDragDropContent

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 660 · function

```
void FSlateUser::DrawWindowlessDragDropContent(const TSharedRef<SWindow> & WindowToDraw,FSlateWindowElementList & WindowElementList,int32 & MaxLayerId)
```

AST · строки 660–689

```
662 Если (DragDropContent && DragDropContent->IsWindowlessOperation())
664   Объявляет — TSharedPtr<SWindow> DragDropWindow = DragDropWindowPtr.Pin();
665   Если (DragDropWindow && DragDropWindow == WindowToDraw)
667     Объявляет — TSharedPtr<SWidget> DecoratorWidget = DragDropContent->GetDefaultDecorator();
668     Если (DecoratorWidget && DecoratorWidget->GetVisibility().IsVisible())
670       Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
671       Объявляет — const float WindowRootScale = SlateApp.GetApplicationScale() * DragDropWindow->GetNativeWindow()->GetDPIScaleFactor();
673       Вызывает DecoratorWidget->SetVisibility(EVisibility::HitTestInvisible)
674       Вызывает DecoratorWidget->SlatePrepass(WindowRootScale)
676       Объявляет — FVector2f DragDropContentInWindowSpace = WindowToDraw->GetWindowGeometryInScreen().AbsoluteToLocal(DragDropContent->GetDecoratorPosition()) * WindowRootScale;
677       Объявляет — const FGeometry DragDropContentGeometry = FGeometry::MakeRoot(DecoratorWidget->GetDesiredSize(), FSlateLayoutTransform(DragDropContentInWindowSpace));
679       Вызывает DecoratorWidget->Paint( FPaintArgs(&WindowToDraw.Get(), WindowToDraw->GetHittestGrid(), WindowToDraw->GetPositionInScreen(), SlateApp.GetCurrentTime(), SlateApp.GetDeltaTime()), DragDropContentGeometry, WindowToDraw->GetClippingRectangleInWindow(), WindowElementList, ++MaxLayerId, FWidgetStyle(), WindowToDraw->IsEnabled())
```

<a id="sym-1554794"></a>

## FSlateUser::DrawCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 691 · function

```
void FSlateUser::DrawCursor(const TSharedRef<SWindow> & WindowToDraw,FSlateWindowElementList & WindowElementList,int32 & MaxLayerId)
```

AST · строки 691–718

```
693 Объявляет — TSharedPtr<SWindow> CursorWindow = CursorWindowPtr.Pin();
694 Если (bCanDrawCursor && CursorWindow && WindowToDraw == CursorWindow)
696   Если (TSharedPtr<SWidget> CursorWidget = CursorWidgetPtr.Pin())
698     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
699     Объявляет — const float WindowRootScale = FSlateApplication::Get().GetApplicationScale() * CursorWindow->GetNativeWindow()->GetDPIScaleFactor();
701     Вызывает CursorWidget->SetVisibility(EVisibility::HitTestInvisible)
702     Вызывает CursorWidget->SlatePrepass(WindowRootScale)
704     Объявляет — FVector2f CursorInScreen = GetCursorPosition();
705     Объявляет — FVector2f CursorPosInWindowSpace = WindowToDraw->GetWindowGeometryInScreen().AbsoluteToLocal(CursorInScreen) * WindowRootScale;
706     Обновляет CursorPosInWindowSpace операцией += с (CursorWidget->GetDesiredSize() * SoftwareCursorScale * -0.5)
707     Объявляет — const FGeometry CursorGeometry = FGeometry::MakeRoot(CursorWidget->GetDesiredSize() * SoftwareCursorScale, FSlateLayoutTransform(CursorPosInWindowSpace));
709     Вызывает CursorWidget->Paint( FPaintArgs(&WindowToDraw.Get(), WindowToDraw->GetHittestGrid(), WindowToDraw->GetPositionInScreen(), SlateApp.GetCurrentTime(), SlateApp.GetDeltaTime()), CursorGeometry, WindowToDraw->GetClippingRectangleInWindow(), WindowElementList, ++MaxLayerId, FWidgetStyle(), WindowToDraw->IsEnabled())
```

<a id="sym-1554795"></a>

## FSlateUser::QueueSyntheticCursorMove

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 720 · function

```
void FSlateUser::QueueSyntheticCursorMove()
```

Выполняет присваивание NumPendingSyntheticCursorMoves из 2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 720–734

```
733 Записывает в NumPendingSyntheticCursorMoves значение 2
```

<a id="sym-1554796"></a>

## FSlateUser::SynthesizeCursorMoveIfNeeded

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 736 · function

```
bool FSlateUser::SynthesizeCursorMoveIfNeeded()
```

AST · строки 736–776

```
739 Если (bEnableSyntheticCursorMoves && IsInGameThread() && ensure(Cursor) && --NumPendingSyntheticCursorMoves >= 0)
750   Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
752   Объявляет — FInputDeviceId InputDeviceId = IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(GetPlatformUserId());
755   Если (InputDeviceId.IsValid())
757     Объявляет — const bool bHasHardwareCursor = SlateApp.GetPlatformCursor() == Cursor;
758     Объявляет — const TSet<FKey> EmptySet;
759     Объявляет — FPointerEvent SyntheticCursorMoveEvent( InputDeviceId, FSlateApplication::CursorPointerIndex, GetCursorPosition(), GetPreviousCursorPosition(), bHasHardwareCursor ? SlateApp.GetPressedMouseButtons() : EmptySet, EKeys::Invalid, 0, bHasHardwareCursor ? SlateApp.GetPlatformApplication()->GetModifierKeys() : FModifierKeysState(), UserIndex);
770     Вызывает SlateApp.ProcessMouseMoveEvent(SyntheticCursorMoveEvent, true)
771     Возвращает true
775 Возвращает false
```

<a id="sym-1554797"></a>

## FSlateUser::SetFocusPath

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 778 · function

```
void FSlateUser::SetFocusPath(const FWidgetPath & NewFocusPath,EFocusCause InFocusCause,bool bInShowFocus)
```

AST · строки 778–784

```
780 Вызывает StrongFocusPath.Reset()
781 Записывает в WeakFocusPath значение NewFocusPath
782 Записывает в FocusCause значение InFocusCause
783 Записывает в bShowFocus значение bInShowFocus
```

<a id="sym-1554798"></a>

## FSlateUser::FinishFrame

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 786 · function

```
void FSlateUser::FinishFrame()
```

Передаёт управление StrongFocusPath.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает StrongFocusPath.Reset()
```

<a id="sym-1554799"></a>

## FSlateUser::NotifyWindowDestroyed

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 791 · function

```
void FSlateUser::NotifyWindowDestroyed(TSharedRef<SWindow> DestroyedWindow)
```

AST · строки 791–797

```
793 Если (StrongFocusPath && StrongFocusPath->IsValid() && DestroyedWindow == StrongFocusPath->GetWindow())
795   Вызывает StrongFocusPath.Reset()
```

<a id="sym-1554800"></a>

## FSlateUser::QueryCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 799 · function

```
void FSlateUser::QueryCursor()
```

AST · строки 799–909

```
801 Записывает в bQueryCursorRequested значение false
804 Если (bCanDrawCursor && Cursor && IsInGameThread() && FApp::CanEverRender())
806   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateQueryCursor)
808   Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
809   Объявляет — FCursorReply CursorReply = FCursorReply::Unhandled();
812   Если (DragDropContent)
814     Записывает в CursorReply значение DragDropContent->OnCursorQuery()
817   Если (!CursorReply.IsEventHandled())
819     Объявляет — const bool bHasHardwareCursor = SlateApp.GetPlatformCursor() == Cursor;
820     Объявляет — const FVector2f CurrentCursorPosition = GetCursorPosition();
821     Объявляет — const FVector2f LastCursorPosition = GetPreviousCursorPosition();
823     Объявляет — const TSet<FKey> EmptySet;
824     Объявляет — const FPointerEvent CursorEvent( SlateApp.GetUserIndexForMouse(), FSlateApplication::CursorPointerIndex, CurrentCursorPosition, LastCursorPosition, CurrentCursorPosition - LastCursorPosition, bHasHardwareCursor ? SlateApp.GetPressedMouseButtons() : EmptySet, bHasHardwareCursor ? SlateApp.GetModifierKeys() : FModifierKeysState());
833     Объявляет — FWidgetPath WidgetsToQueryForCursor;
834     Если (HasCursorCapture())
837       Объявляет — FWidgetPath MouseCaptorPath = GetCursorCaptorPath(FWeakWidgetPath::EInterruptedPathHandling::Truncate, &CursorEvent);
838       Если (MouseCaptorPath.IsValid())
840         Объявляет — TSharedRef<SWindow> CaptureWindow = MouseCaptorPath.GetWindow();
841         Объявляет — const TSharedPtr<SWindow> ActiveModalWindow = SlateApp.GetActiveModalWindow();
844         Если (!ActiveModalWindow || CaptureWindow == ActiveModalWindow || CaptureWindow->IsDescendantOf(ActiveModalWindow))
846           Записывает в WidgetsToQueryForCursor значение MouseCaptorPath
850     Иначе
852       Записывает в WidgetsToQueryForCursor значение SlateApp.LocateWindowUnderMouse(CurrentCursorPosition, SlateApp.GetInteractiveTopLevelWindows(), false, UserIndex)
855     Если (WidgetsToQueryForCursor.IsValid())
858       Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetsToQueryForCursor);
860       Цикл — for (int32 WidgetIndex = WidgetsToQueryForCursor.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
862         Объявляет — const FArrangedWidget& ArrangedWidget = WidgetsToQueryForCursor.Widgets[WidgetIndex];
864         Записывает в CursorReply значение ArrangedWidget.Widget->OnCursorQuery(ArrangedWidget.Geometry, CursorEvent)
865         Если (CursorReply.IsEventHandled())
867           Ветка препроцессора — #if WITH_SLATE_DEBUGGING
868             Вызывает FSlateDebugging::BroadcastCursorQuery(ArrangedWidget.Widget, CursorReply)
871           Если (!CursorReply.GetCursorWidget().IsValid())
873             Цикл — for (; WidgetIndex >= 0; --WidgetIndex)
875               Объявляет — TOptional<TSharedRef<SWidget>> CursorWidget = WidgetsToQueryForCursor.Widgets[WidgetIndex].Widget->OnMapCursor(CursorReply);
876               Если (CursorWidget.IsSet())
878                 Вызывает CursorReply.SetCursorWidget(WidgetsToQueryForCursor.GetWindow(), CursorWidget.GetValue())
879                 Выходит из ближайшего цикла или switch — break;
883           Выходит из ближайшего цикла или switch — break;
887       Если (!CursorReply.IsEventHandled() && WidgetsToQueryForCursor.IsValid())
890         Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::Default)
892         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
893           Вызывает FSlateDebugging::BroadcastCursorQuery(TSharedPtr<SWidget>(), CursorReply)
897     Иначе
900       Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::Default)
902       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
903         Вызывает FSlateDebugging::BroadcastCursorQuery(TSharedPtr<SWidget>(), CursorReply)
907   Вызывает ProcessCursorReply(CursorReply)
```

<a id="sym-1554801"></a>

## FSlateUser::LockCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 911 · function

```
void FSlateUser::LockCursor(const TSharedRef<SWidget> & Widget)
```

AST · строки 911–923

```
913 Если (Cursor)
916   Объявляет — FWidgetPath WidgetPath;
917   Объявляет — const bool bFoundWidget = FSlateApplication::Get().GeneratePathToWidgetUnchecked(Widget, WidgetPath);
918   Если (ensureMsgf(bFoundWidget, TEXT("Attempting to LockCursor() to widget but could not find widget %s"), *Widget->ToString()))
920     Вызывает LockCursorInternal(WidgetPath)
```

<a id="sym-1554802"></a>

## FSlateUser::UnlockCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 925 · function

```
void FSlateUser::UnlockCursor()
```

AST · строки 925–932

```
927 Если (Cursor)
929   Вызывает Cursor->Lock(nullptr)
930   Записывает в LockingWidgetPath значение FWeakWidgetPath()
```

<a id="sym-1554803"></a>

## FSlateUser::UpdateCursor

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 934 · function

```
void FSlateUser::UpdateCursor()
```

AST · строки 934–972

```
936 Если (!Cursor)
938   Завершает вызов без значения
941 Вызывает Cursor->Tick()
942 Если (LockingWidgetPath.IsValid())
944   Объявляет — const FWidgetPath PathToWidget = LockingWidgetPath.ToWidgetPath(FWeakWidgetPath::EInterruptedPathHandling::ReturnInvalid);
945   Если (PathToWidget.IsValid())
947     Объявляет — const FSlateRect ComputedClipRect = PathToWidget.Widgets.Last().Geometry.GetLayoutBoundingRect();
948     Если (ComputedClipRect != LastComputedLockBounds)
951       Вызывает LockCursorInternal(PathToWidget)
954   Иначе
957     Вызывает UnlockCursor()
962 Если (HasAnyCapture() || bQueryCursorRequested)
964   Вызывает QueryCursor()
967 Объявляет — const double MoveEpsilonSquared = CursorSignificantMoveDetectionThreshold * CursorSignificantMoveDetectionThreshold;
968 Если (FVector2D::DistSquared(GetPreviousCursorPosition(), GetCursorPosition()) > MoveEpsilonSquared)
970   Записывает в LastCursorSignificantMoveTime значение FPlatformTime::Seconds()
```

<a id="sym-1554804"></a>

## FSlateUser::ProcessCursorReply

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 974 · function

```
void FSlateUser::ProcessCursorReply(const FCursorReply & CursorReply)
```

AST · строки 974–1006

```
976 Если (Cursor && CursorReply.IsEventHandled())
978   Если (bCanDrawCursor)
980     Записывает в CursorWidgetPtr значение CursorReply.GetCursorWidget()
981     Если (CursorReply.GetCursorWidget().IsValid())
983       Вызывает CursorReply.GetCursorWidget()->SetVisibility(EVisibility::HitTestInvisible)
984       Записывает в CursorWindowPtr значение CursorReply.GetCursorWindow()
985       Если (!FSlateApplication::Get().IsFakingTouchEvents())
987         Вызывает Cursor->SetType(EMouseCursor::Custom)
990     Иначе
992       Вызывает CursorWindowPtr.Reset()
993       Вызывает Cursor->SetType(CursorReply.GetCursorType())
996   Иначе
998     Вызывает Cursor->SetType(EMouseCursor::None)
1001 Иначе
1003   Вызывает CursorWindowPtr.Reset()
1004   Вызывает CursorWidgetPtr.Reset()
```

<a id="sym-1554805"></a>

## FSlateUser::LockCursorInternal

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1008 · function

```
void FSlateUser::LockCursorInternal(const FWidgetPath & WidgetPath)
```

AST · строки 1008–1048

```
1010 Вызывает check(Cursor)
1011 Вызывает check(WidgetPath.IsValid())
1014 Объявляет — TSharedPtr<const FGenericWindow> NativeWindow = WidgetPath.GetWindow()->GetNativeWindow();
1015 Если (NativeWindow && (NativeWindow->IsForegroundWindow() || NativeWindow->SupportsDynamicCursorLock()))
1018   Объявляет — FSlateRect SlateClipRect = WidgetPath.Widgets.Last().Geometry.GetLayoutBoundingRect();
1019   Записывает в LastComputedLockBounds значение SlateClipRect
1020   Записывает в LockingWidgetPath значение WidgetPath
1024   Если (FSlateApplication::Get().GetTransformFullscreenMouseInput() && !GIsEditor && NativeWindow->GetWindowMode() == EWindowMode::Fullscreen)
1026     Объявляет — const FDisplayMetrics& CachedDisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
1027     Объявляет — const FVector2f DisplaySize = CachedDisplayMetrics.MonitorInfo.IsEmpty() ? FVector2f(CachedDisplayMetrics.PrimaryDisplayWidth, CachedDisplayMetrics.PrimaryDisplayHeight) : WidgetPath.GetWindow()->GetFullScreenInfo().GetSize2f();
1030     Объявляет — FVector2f DisplayDistortion = DisplaySize / SlateClipRect.GetSize();
1032     Записывает в SlateClipRect.Right значение ((SlateClipRect.Right - SlateClipRect.Left) * DisplayDistortion.X) + SlateClipRect.Left
1033     Записывает в SlateClipRect.Bottom значение ((SlateClipRect.Bottom - SlateClipRect.Top) * DisplayDistortion.Y) + SlateClipRect.Top
1039   Объявляет — RECT ClipRect;
1040   Записывает в ClipRect.left значение FMath::RoundToPositiveInfinity(SlateClipRect.Left)
1041   Записывает в ClipRect.top значение FMath::RoundToPositiveInfinity(SlateClipRect.Top)
1042   Записывает в ClipRect.right значение FMath::RoundToNegativeInfinity(SlateClipRect.Right)
1043   Записывает в ClipRect.bottom значение FMath::RoundToNegativeInfinity(SlateClipRect.Bottom)
1046   Вызывает Cursor->Lock(&ClipRect)
```

<a id="sym-1554806"></a>

## FSlateUser::GetOrCreateTooltipWindow

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1050 · function

```
TSharedRef<SWindow> FSlateUser::GetOrCreateTooltipWindow(TSharedPtr<SWindow> OwnerWindow)
```

AST · строки 1050–1103

```
1054 Если (!FSlateApplication::Get().GetPlatformApplication()->RequiresPerWindowTooltips())
1056   Вызывает OwnerWindow.Reset()
1060 Если (OwnerWindow)
1062   Объявляет — TWeakPtr<SWindow>* FoundTooltip = TooltipWindowsByOwner.Find(OwnerWindow);
1063   Если (FoundTooltip && FoundTooltip->IsValid())
1065     Возвращает FoundTooltip->Pin().ToSharedRef()
1068 Иначе
1071   Объявляет — TWeakPtr<SWindow> NullKey;
1072   Объявляет — TWeakPtr<SWindow>* FoundTooltip = TooltipWindowsByOwner.Find(NullKey);
1073   Если (FoundTooltip && FoundTooltip->IsValid())
1075     Возвращает FoundTooltip->Pin().ToSharedRef()
1080 Объявляет — TSharedRef<SWindow> NewTooltipWindow = SWindow::MakeToolTipWindow();
1081 Если (OwnerWindow)
1083   Вызывает TooltipWindowsByOwner.Add(OwnerWindow, NewTooltipWindow)
1085 Иначе
1087   Вызывает TooltipWindowsByOwner.Add(nullptr, NewTooltipWindow)
1093 Если (OwnerWindow.IsValid() && FSlateApplication::Get().GetPlatformApplication()->RequiresPerWindowTooltips())
1096   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewTooltipWindow, OwnerWindow.ToSharedRef(), /*bShowImmediately =*/false)
1098 Иначе
1100   Вызывает FSlateApplication::Get().AddWindow(NewTooltipWindow, /*bShowImmediately =*/false)
1102 Возвращает NewTooltipWindow
```

<a id="sym-1554807"></a>

## FSlateUser::ClearForceFieldDebug

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1106 · function

```
void FSlateUser::ClearForceFieldDebug()
```

AST · строки 1106–1113

```
1108 Если (!DebugForceFieldRects.IsEmpty())
1110   Вызывает DebugForceFieldRects.Reset()
1111   Вызывает FSlateDebugging::PaintDebugElements.RemoveAll(this)
```

<a id="sym-1554808"></a>

## FSlateUser::HandlePaint

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1115 · function

```
void FSlateUser::HandlePaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

AST · строки 1115–1132

```
1118 Перебор — for (const FSlateRect& Rect : DebugForceFieldRects)
1120   Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, ++InOutLayerId, InAllottedGeometry.ToPaintGeometry( Rect.GetSize2f(), FSlateLayoutTransform(Rect.GetTopLeft2f() - InArgs.GetWindowToDesktopTransform()) ), FCoreStyle::Get().GetBrush("Debug.Border"), ESlateDrawEffect::None, FLinearColor::Blue )
```

<a id="sym-1554809"></a>

## FSlateUser::NotifyTouchStarted

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1135 · function

```
void FSlateUser::NotifyTouchStarted(const FPointerEvent & TouchEvent)
```

AST · строки 1135–1141

```
1137 Вызывает UE_CLOGF(PointerPositionsByIndex.Contains(TouchEvent.GetPointerIndex()), LogSlate, Error, "SlateUser [%d] notified of a touch starting for pointer [%d] without finding out it ever ended.", TouchEvent.GetUserIndex(), TouchEvent.GetPointerIndex())
1139 Вызывает GestureDetector.OnTouchStarted(TouchEvent.GetPointerIndex(), TouchEvent.GetScreenSpacePosition())
1140 Записывает в PointerPositionsByIndex.FindOrAdd(TouchEvent.GetPointerIndex()) значение TouchEvent.GetScreenSpacePosition()
```

<a id="sym-1554810"></a>

## FSlateUser::NotifyPointerMoveBegin

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1143 · function

```
void FSlateUser::NotifyPointerMoveBegin(const FPointerEvent & PointerEvent)
```

AST · строки 1143–1150

```
1145 Если (PointerEvent.IsTouchEvent())
1147   Вызывает GestureDetector.OnTouchMoved(PointerEvent.GetPointerIndex(), PointerEvent.GetScreenSpacePosition())
1149 Записывает в PointerPositionsByIndex.FindOrAdd(PointerEvent.GetPointerIndex()) значение PointerEvent.GetScreenSpacePosition()
```

<a id="sym-1554811"></a>

## FSlateUser::NotifyPointerMoveComplete

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1152 · function

```
void FSlateUser::NotifyPointerMoveComplete(const FPointerEvent & PointerEvent,const FWidgetPath & WidgetsUnderPointer)
```

AST · строки 1152–1202

```
1155 Если (IsDragDroppingAffected(PointerEvent))
1157   Объявляет — FDragDropEvent DragDropEvent(PointerEvent, DragDropContent);
1159   Ветка препроцессора — #if WITH_EDITOR
1161     Если (FSlateApplication::Get().OnDragDropCheckOverride.IsBound() && DragDropEvent.GetOperation())
1163       Вызывает DragDropEvent.GetOperation()->SetDecoratorVisibility(false)
1164       Вызывает DragDropEvent.GetOperation()->SetCursorOverride(EMouseCursor::None)
1165       Вызывает DragDropContent->SetCursorOverride(EMouseCursor::None)
1169   Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetsUnderPointer);
1170   Вызывает DragDropContent->OnDragged(DragDropEvent)
1173   Если (WidgetsUnderPointer.IsValid())
1175     Записывает в DragDropWindowPtr значение WidgetsUnderPointer.GetWindow()
1177   Иначе
1179     Вызывает DragDropWindowPtr.Reset()
1182   Если (ensure(Cursor))
1184     Объявляет — FCursorReply CursorReply = DragDropContent->OnCursorQuery();
1185     Если (!CursorReply.IsEventHandled())
1188       Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::Default)
1191     Вызывает ProcessCursorReply(CursorReply)
1195 Иначе
1195   Если (!IsDragDropping())
1197     Вызывает DragDropWindowPtr.Reset()
1200 Вызывает PreviousPointerPositionsByIndex.Add(PointerEvent.GetPointerIndex(), PointerEvent.GetScreenSpacePosition())
1201 Вызывает WidgetsUnderPointerLastEventByIndex.Add(PointerEvent.GetPointerIndex(), FWeakWidgetPath(WidgetsUnderPointer))
```

<a id="sym-1554812"></a>

## FSlateUser::UpdatePointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1204 · function

```
void FSlateUser::UpdatePointerPosition(const FPointerEvent & PointerEvent)
```

AST · строки 1204–1207

```
1206 Вызывает UpdatePointerPosition(PointerEvent.GetPointerIndex(), PointerEvent.GetScreenSpacePosition())
```

<a id="sym-1554813"></a>

## FSlateUser::UpdatePointerPosition

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1209 · function

```
void FSlateUser::UpdatePointerPosition(uint32 PointerIndex,const FVector2f & Position)
```

AST · строки 1209–1213

```
1211 Записывает в PointerPositionsByIndex.FindOrAdd(PointerIndex) значение Position
1212 Записывает в PreviousPointerPositionsByIndex.FindOrAdd(PointerIndex) значение Position
```

<a id="sym-1554814"></a>

## FSlateUser::StartDragDetection

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1215 · function

```
void FSlateUser::StartDragDetection(const FWidgetPath & PathToWidget,int32 PointerIndex,FKey DragButton,UE::Slate::FDeprecateVector2DParameter StartLocation)
```

AST · строки 1215–1218

```
1217 Вызывает DragStatesByPointerIndex.Add(PointerIndex, FDragDetectionState(PathToWidget, PointerIndex, DragButton, StartLocation))
```

<a id="sym-1554815"></a>

## FSlateUser::DetectDrag

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1220 · function

```
FWidgetPath FSlateUser::DetectDrag(const FPointerEvent & PointerEvent,float DragTriggerDistance)
```

AST · строки 1220–1237

```
1222 Если (FDragDetectionState* DragState = DragStatesByPointerIndex.Find(PointerEvent.GetPointerIndex()))
1224   Объявляет — const FVector2f DragDelta = DragState->DragStartLocation - PointerEvent.GetScreenSpacePosition();
1225   Если (DragDelta.SizeSquared() > FMath::Square(DragTriggerDistance))
1227     Объявляет — FWidgetPath DragDetectionPath = DragState->DetectDragForWidget.ToWidgetPath(FWeakWidgetPath::EInterruptedPathHandling::ReturnInvalid);
1228     Если (DragDetectionPath.IsValid())
1230       Вызывает ResetDragDetection()
1231       Возвращает DragDetectionPath
1236 Возвращает FWidgetPath()
```

<a id="sym-1554816"></a>

## FSlateUser::IsDetectingDrag

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1239 · function

```
bool FSlateUser::IsDetectingDrag(uint32 PointerIndex) const
```

Возвращает результат DragStatesByPointerIndex.Contains с аргументами PointerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает DragStatesByPointerIndex.Contains(PointerIndex)
```

<a id="sym-1554817"></a>

## FSlateUser::NotifyPointerReleased

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1244 · function

```
void FSlateUser::NotifyPointerReleased(const FPointerEvent & PointerEvent,const FWidgetPath & WidgetsUnderCursor,TSharedPtr<FDragDropOperation> DroppedContent,bool bWasHandled)
```

AST · строки 1244–1297

```
1246 Объявляет — const int32 PointerIdx = PointerEvent.GetPointerIndex();
1248 Объявляет — const FDragDetectionState* DragState = DragStatesByPointerIndex.Find(PointerIdx);
1249 Если (DragState && DragState->TriggerButton == PointerEvent.GetEffectingButton())
1252   Записывает в DragState значение nullptr
1253   Вызывает DragStatesByPointerIndex.Remove(PointerIdx)
1256 Если (!HasCapture(PointerIdx))
1259   Если (PointerEvent.IsTouchEvent() && !FSlateApplication::Get().IsFakingTouchEvents())
1261     Цикл — for (int32 WidgetIndex = WidgetsUnderCursor.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
1263       Вызывает WidgetsUnderCursor.Widgets[WidgetIndex].Widget->OnMouseLeave(PointerEvent)
1266   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1267     Объявляет — const bool bIsFingerCapturedPostRelease = PointerEvent.IsTouchEvent() && HasCapture(PointerEvent.GetPointerIndex());
1268     Вызывает ensureMsgf(!bIsFingerCapturedPostRelease, TEXT("Touch pointer was captured while in the process of being released. Since touch pointers cease to exist when the touch ends, this makes no sense."))
1274   Если (DroppedContent && DroppedContent->AffectedByPointerEvent(PointerEvent))
1277     Объявляет — FPointerEvent ModifiedEvent(PointerEvent);
1278     Вызывает ModifiedEvent.SetEventPath(WidgetsUnderCursor)
1279     Вызывает DroppedContent->OnDrop(bWasHandled, ModifiedEvent)
1280     Вызывает WidgetsUnderPointerLastEventByIndex.Remove(PointerIdx)
1284 Если (PointerEvent.IsTouchEvent())
1286   Вызывает GestureDetector.OnTouchEnded(PointerIdx, PointerEvent.GetScreenSpacePosition())
1290   Вызывает ReleaseCapture(PointerIdx)
1293   Вызывает PointerPositionsByIndex.Remove(PointerIdx)
1294   Вызывает PreviousPointerPositionsByIndex.Remove(PointerIdx)
1295   Вызывает WidgetsUnderPointerLastEventByIndex.Remove(PointerIdx)
```

<a id="sym-1554818"></a>

## FSlateUser::ResetDragDetection

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1299 · function

```
void FSlateUser::ResetDragDetection()
```

Передаёт управление DragStatesByPointerIndex.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1299–1302

```
1301 Вызывает DragStatesByPointerIndex.Reset()
```

<a id="sym-1554819"></a>

## FSlateUser::SetDragDropContent

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1304 · function

```
void FSlateUser::SetDragDropContent(TSharedRef<FDragDropOperation> InDragDropContent)
```

AST · строки 1304–1308

```
1306 Вызывает checkf(!IsDragDropping(), TEXT("Drag and Drop already in progress!"))
1307 Записывает в DragDropContent значение InDragDropContent
```

<a id="sym-1554820"></a>

## FSlateUser::ResetDragDropContent

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1310 · function

```
void FSlateUser::ResetDragDropContent()
```

Передаёт управление DragDropContent.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1310–1313

```
1312 Вызывает DragDropContent.Reset()
```

<a id="sym-1554821"></a>

## FSlateUser::UpdateTooltip

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1315 · function

```
void FSlateUser::UpdateTooltip(const FMenuStack & MenuStack,bool bCanSpawnNewTooltip)
```

AST · строки 1315–1683

```
1317 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1318   Вызывает ClearForceFieldDebug()
1321 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
1322 Если (!SlateApp.GetAllowTooltips())
1324   Вызывает CloseTooltip()
1325   Завершает вызов без значения
1328 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateUpdateTooltip)
1330 Объявляет — const double MotionLessDurationBeforeAllowingNewToolTip = 0.05;
1331 Записывает в bCanSpawnNewTooltip значение bCanSpawnNewTooltip && (bCanDrawCursor || bAllowTooltipsWithHiddenCursor) && (FPlatformTime::Seconds() - LastCursorSignificantMoveTime > MotionLessDurationBeforeAllowingNewToolTip)
1333 Объявляет — float DPIScaleFactor = 1.0f;
1334 Объявляет — FWidgetPath WidgetsToQueryForTooltip;
1336 Объявляет — const bool bCheckForTooltipChanges = IsInGameThread() && // We should never allow the slate loading thread to create new windows or interact with the hittest grid !SlateApp.IsUsingHighPrecisionMouseMovment() && // If we are using HighPrecision movement then we can't rely on the OS cursor to be accurate !IsDragDropping() && // We must not currently be in the middle of a drag-drop action (!SlateApp.GetPressedMouseButtons().Contains(EKeys::LeftMouseButton) || bAllowTooltipsWhileMouseDown) && // We must not currently be clicking on a widget ( SlateApp.IsActive() || // Assume we need update if app is active //@todo DanH: We need to check if OUR cursor is over a slate window, not just the platform cursor. // See about adding FPlatformApplication::GetSlateWindowUnderPoint(FVector2D) or something. SlateApp.GetPlatformApplication()->IsCursorDirectlyOverSlateWindow() // The cursor must be over a Slate window );
1348 Если (bCheckForTooltipChanges)
1351   Объявляет — FWidgetPath WidgetsUnderCursor = SlateApp.LocateWindowUnderMouse(GetCursorPosition(), SlateApp.GetInteractiveTopLevelWindows(), /*bIgnoreEnabledStatus =*/true, UserIndex);
1352   Если (WidgetsUnderCursor.IsValid())
1355     Объявляет — bool bIsOverTooltipWindow = false;
1356     Перебор — for (const TPair<TWeakPtr<SWindow>, TWeakPtr<SWindow>>& Pair : TooltipWindowsByOwner)
1358       Если (WidgetsUnderCursor.GetWindow() == Pair.Value.Pin())
1360         Записывает в bIsOverTooltipWindow значение true
1361         Выходит из ближайшего цикла или switch — break;
1364     Если (!bIsOverTooltipWindow)
1366       Записывает в WidgetsToQueryForTooltip значение WidgetsUnderCursor
1371 Объявляет — TOptional<FSlateRect> ForceFieldRect;
1372 Объявляет — TSharedPtr<IToolTip> NewTooltip;
1373 Объявляет — TSharedPtr<SWidget> WidgetProvidingNewTooltip;
1374 Цикл — for (int32 WidgetIndex = WidgetsToQueryForTooltip.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
1376   Объявляет — const FArrangedWidget* ArrangedWidget = &WidgetsToQueryForTooltip.Widgets[WidgetIndex];
1377   Объявляет — const TSharedRef<SWidget>& CurWidget = ArrangedWidget->Widget;
1379   Если (!NewTooltip.IsValid())
1382     Объявляет — TSharedPtr<IToolTip> WidgetTooltip = CurWidget->GetToolTip();
1383     Если (WidgetTooltip.IsValid() && !WidgetTooltip->IsEmpty())
1385       Записывает в WidgetProvidingNewTooltip значение CurWidget
1386       Записывает в NewTooltip значение WidgetTooltip
1391   Если (CurWidget->HasToolTipForceField())
1393     Объявляет — const FSlateRect WidgetRect = ArrangedWidget->Geometry.GetLayoutBoundingRect();
1394     Если (!ForceFieldRect.IsSet())
1396       Записывает в ForceFieldRect значение WidgetRect
1398     Иначе
1402       Записывает в ForceFieldRect значение ForceFieldRect->Expand(WidgetRect)
1406     Объявляет — TOptional<FSlateRect> ExpansionRect = CurWidget->GetToolTipForceFieldExpansion();
1407     Если (ExpansionRect.IsSet())
1409       Записывает в ForceFieldRect значение ForceFieldRect->Expand(ExpansionRect.GetValue())
1412     Записывает в ForceFieldRect значение (1.0f / DPIScaleFactor) * ForceFieldRect.GetValue()
1414     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1415       Если (bEnableTooltipForceFieldDraw)
1417         Вызывает DebugForceFieldRects.Add(WidgetRect)
1423 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1424   Если (!DebugForceFieldRects.IsEmpty())
1426     Вызывает FSlateDebugging::PaintDebugElements.AddRaw(this, &FSlateUser::HandlePaint)
1430 Объявляет — TSharedPtr<SWidget> NewTooltipVisualizer;
1431 Объявляет — TSharedPtr<IToolTip> ActiveTooltip = ActiveTooltipInfo.Tooltip.Pin();
1432 Объявляет — bool bTooltipChanged = NewTooltip != ActiveTooltip;
1433 Если (bTooltipChanged)
1436   Если (ActiveTooltipInfo.TooltipVisualizer.IsValid())
1438     Вызывает ActiveTooltipInfo.TooltipVisualizer.Pin()->OnVisualizeTooltip(nullptr)
1442   Если (NewTooltip && bCanSpawnNewTooltip)
1444     Вызывает NewTooltip->OnOpening()
1445     Записывает в ActiveTooltipInfo.HasBeenPositioned значение false
1449   Если (bCanSpawnNewTooltip || !NewTooltip)
1451     Объявляет — TSharedPtr<SWidget> NewTooltipWidget = NewTooltip ? NewTooltip->AsWidget() : TSharedPtr<SWidget>();
1452     Цикл — for (int32 WidgetIndex = WidgetsToQueryForTooltip.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
1454       Объявляет — const TSharedRef<SWidget>& CurWidget = WidgetsToQueryForTooltip.Widgets[WidgetIndex].Widget;
1455       Если (CurWidget->OnVisualizeTooltip(NewTooltipWidget))
1458         Записывает в NewTooltipVisualizer значение CurWidget
1459         Выходит из ближайшего цикла или switch — break;
1469 Если (ForceFieldRect.IsSet() && WidgetsToQueryForTooltip.IsValid())
1471   Если (TSharedPtr<IMenu> MenuInPath = MenuStack.FindMenuInWidgetPath(WidgetsToQueryForTooltip))
1473     Объявляет — FSlateRect MenuStackRectangle;
1474     Объявляет — const bool bWasSolutionFound = MenuStack.GetToolTipForceFieldRect(MenuInPath.ToSharedRef(), WidgetsToQueryForTooltip, MenuStackRectangle);
1475     Если (bWasSolutionFound)
1477       Записывает в ForceFieldRect значение ForceFieldRect->Expand(MenuStackRectangle)
1483 Объявляет — FVector2f DesiredLocation = ActiveTooltipInfo.DesiredLocation;
1489 Объявляет — bool bStillAtInteractiveSize = !bTooltipChanged && ActiveTooltip && ActiveTooltipInfo.WasInteractive && TooltipWindowPtr.IsValid() && ActiveTooltipInfo.DesiredSize == TooltipWindowPtr.Pin()->GetDesiredSizeDesktopPixels();
1495 Если (ActiveTooltip)
1497   Если ((!ActiveTooltip->IsInteractive() && !bStillAtInteractiveSize) || !ActiveTooltipInfo.HasBeenPositioned)
1500     Записывает в DesiredLocation значение GetPreviousCursorPosition() + SlateDefs::TooltipOffsetFromMouse
1501     Записывает в ActiveTooltipInfo.WasInteractive значение false
1502     Записывает в ActiveTooltipInfo.HasBeenPositioned значение true
1505     Если (ActiveTooltip->IsInteractive() && !NewTooltipVisualizer.IsValid())
1507       Объявляет — FVector2D DesiredLocation2d(DesiredLocation);
1508       Вызывает ActiveTooltip->OnSetInteractiveWindowLocation(DesiredLocation2d)
1509       Записывает в DesiredLocation значение UE::Slate::CastToVector2f(DesiredLocation2d)
1515 Объявляет — FVector2f TooltipSize(ForceInitToZero);
1516 Если (TooltipWindowPtr.IsValid())
1518   Записывает в TooltipSize значение TooltipWindowPtr.Pin()->GetDesiredSizeDesktopPixels()
1519   Объявляет — FSlateRect Anchor(DesiredLocation.X, DesiredLocation.Y, DesiredLocation.X, DesiredLocation.Y);
1520   Записывает в DesiredLocation значение SlateApp.CalculatePopupWindowPosition(Anchor, TooltipSize, /*bAutoAdjustForDPIScale =*/false, FVector2f::ZeroVector, EOrientation::Orient_Vertical, EPopupLayoutMode::ToolTip)
1524 Если (ForceFieldRect.IsSet() && !ActiveTooltipInfo.WasInteractive)
1526   Объявляет — FVector2f TooltipShift;
1527   Записывает в TooltipShift.X значение (ForceFieldRect->Right + SlateDefs::TooltipOffsetFromForceField.X) - DesiredLocation.X
1528   Записывает в TooltipShift.Y значение (ForceFieldRect->Bottom + SlateDefs::TooltipOffsetFromForceField.Y) - DesiredLocation.Y
1531   Если (TooltipShift.X != 0.0f || TooltipShift.Y != 0.0f)
1534     Объявляет — const FSlateRect WorkArea = FSlateApplication::Get().GetPreferredWorkArea();
1535     Если (DesiredLocation.X + TooltipShift.X + TooltipSize.X > WorkArea.Right && DesiredLocation.Y + TooltipShift.Y + TooltipSize.Y > WorkArea.Bottom)
1538       Записывает в TooltipShift.Y значение ForceFieldRect->Top - SlateDefs::TooltipOffsetFromForceField.Y - TooltipSize.Y - DesiredLocation.Y
1542     Если (ActiveTooltipInfo.OffsetDirection == ETooltipOffsetDirection::Undetermined)
1544       Объявляет — ETooltipOffsetDirection PotentialOffsetDirection = FMath::Abs(TooltipShift.X) < FMath::Abs(TooltipShift.Y) ? ETooltipOffsetDirection::Right : ETooltipOffsetDirection::Down;
1545       Если (PotentialOffsetDirection == ETooltipOffsetDirection::Right)
1547         Объявляет — FVector2f TentativeDesiredLocation = DesiredLocation + FVector2f(TooltipShift.X, 0);
1548         Объявляет — FSlateRect Anchor(TentativeDesiredLocation.X, TentativeDesiredLocation.Y, TentativeDesiredLocation.X, TentativeDesiredLocation.Y);
1549         Объявляет — FVector2f NewDesiredLocation = SlateApp.CalculatePopupWindowPosition(Anchor, TooltipSize, /*bAutoAdjustForDPIScale =*/false, FVector2f::ZeroVector, EOrientation::Orient_Vertical, EPopupLayoutMode::ToolTip);
1551         Если (FSlateRect::DoRectanglesIntersect(ForceFieldRect.GetValue(), FSlateRect(NewDesiredLocation, NewDesiredLocation + TooltipSize)))
1553           Записывает в PotentialOffsetDirection значение ETooltipOffsetDirection::Down
1557       Если (PotentialOffsetDirection == ETooltipOffsetDirection::Down)
1559         Объявляет — FVector2f TentativeDesiredLocation = DesiredLocation + FVector2f(0, TooltipShift.Y);
1560         Объявляет — FSlateRect Anchor(TentativeDesiredLocation.X, TentativeDesiredLocation.Y, TentativeDesiredLocation.X, TentativeDesiredLocation.Y);
1561         Объявляет — FVector2f NewDesiredLocation = SlateApp.CalculatePopupWindowPosition(Anchor, TooltipSize, /*bAutoAdjustForDPIScale =*/false, FVector2f::ZeroVector, EOrientation::Orient_Vertical, EPopupLayoutMode::ToolTip);
1563         Если (FSlateRect::DoRectanglesIntersect(ForceFieldRect.GetValue(), FSlateRect(NewDesiredLocation, NewDesiredLocation + TooltipSize)))
1565           Записывает в PotentialOffsetDirection значение ETooltipOffsetDirection::Right
1569       Записывает в ActiveTooltipInfo.OffsetDirection значение PotentialOffsetDirection
1572     Вызывает check(ActiveTooltipInfo.OffsetDirection != ETooltipOffsetDirection::Undetermined)
1573     Если (ActiveTooltipInfo.OffsetDirection == ETooltipOffsetDirection::Right)
1576       Обновляет DesiredLocation.X операцией += с TooltipShift.X
1577       Записывает в ActiveTooltipInfo.OffsetDirection значение ETooltipOffsetDirection::Right
1579     Иначе
1582       Обновляет DesiredLocation.Y операцией += с TooltipShift.Y
1583       Записывает в ActiveTooltipInfo.OffsetDirection значение ETooltipOffsetDirection::Down
1589 Записывает в ActiveTooltipInfo.DesiredLocation значение DesiredLocation
1594 Если (SlateApp.GetPlatformApplication()->RequiresPerWindowTooltips())
1596   Объявляет — TSharedPtr<SWindow> CurrentSourceWindow = WidgetsToQueryForTooltip.IsValid() ? WidgetsToQueryForTooltip.GetWindow() : TSharedPtr<SWindow>();
1598   Если (CurrentSourceWindow.IsValid() && ActiveTooltipInfo.SourceWindow.IsValid() && CurrentSourceWindow != ActiveTooltipInfo.SourceWindow.Pin())
1601     Вызывает ResetTooltipWindow()
1602     Записывает в bTooltipChanged значение true
1604   Если (CurrentSourceWindow.IsValid())
1606     Записывает в ActiveTooltipInfo.SourceWindow значение CurrentSourceWindow
1611 Если (bTooltipChanged)
1614   Если (NewTooltip || (ActiveTooltip && !ActiveTooltip->IsInteractive()))
1616     Вызывает CloseTooltip()
1618     Если (NewTooltip && bCanSpawnNewTooltip)
1620       Если (NewTooltipVisualizer)
1622         Записывает в ActiveTooltipInfo.TooltipVisualizer значение NewTooltipVisualizer
1623         Записывает в ActiveTooltipInfo.Tooltip значение NewTooltip
1625       Иначе
1627         Вызывает ShowTooltip(NewTooltip.ToSharedRef(), DesiredLocation, WidgetsToQueryForTooltip.GetWindow())
1628         Записывает в ActiveTooltipInfo.SourceWidget значение WidgetProvidingNewTooltip
1630       Записывает в ActiveTooltip значение NewTooltip
1635 Если (TooltipWindowPtr.IsValid())
1638   Объявляет — const bool bAllowAnimations = FSlateApplication::Get().IsRunningAtTargetFrameRate();
1641   Объявляет — const double PlatformSeconds = FPlatformTime::Seconds();
1642   Объявляет — const float TimeSinceSummon = (float)(PlatformSeconds - TooltipSummonDelay - ActiveTooltipInfo.SummonTime);
1643   Объявляет — const float TooltipOpacity = FMath::Clamp<float>(TimeSinceSummon / TooltipIntroDuration, 0.0f, 1.0f);
1646   Объявляет — TSharedRef<SWindow> TooltipWindow = TooltipWindowPtr.Pin().ToSharedRef();
1647   Вызывает TooltipWindow->SetOpacity(TooltipOpacity)
1650   Объявляет — const FVector2f SlideDistance(30.0f, 5.0f);
1653   Объявляет — const float SlideProgress = bAllowAnimations ? FMath::Pow(1.0f - TooltipOpacity, 3.0f) : 0.0f;
1655   Объявляет — FVector2f WindowLocation = DesiredLocation + (SlideProgress * SlideDistance);
1656   Если (WindowLocation != TooltipWindow->GetPositionInScreen() || TooltipWindow->GetDesiredSize() != ActiveTooltipInfo.DesiredSize)
1660     Объявляет — const bool bAutoAdjustForDPIScale = false;
1663     Объявляет — FSlateRect Anchor(WindowLocation.X, WindowLocation.Y, WindowLocation.X, WindowLocation.Y);
1664     Записывает в WindowLocation значение SlateApp.CalculateTooltipWindowPosition(Anchor, TooltipWindow->GetDesiredSizeDesktopPixels(), bAutoAdjustForDPIScale, (ActiveTooltip && ActiveTooltip->IsInteractive()) ? EPopupCursorOverlapMode::AllowOverlap : EPopupCursorOverlapMode::PreventOverlap)
1667     Записывает в ActiveTooltipInfo.DesiredSize значение TooltipWindow->GetDesiredSize()
1673     Вызывает TooltipWindow->SetCachedScreenPosition(WindowLocation)
1674     Вызывает TooltipWindow->MoveWindowTo(WindowLocation)
1678   Если (ActiveTooltip.IsValid() && ActiveTooltip->IsInteractive())
1680     Записывает в ActiveTooltipInfo.WasInteractive значение true
```

<a id="sym-1554822"></a>

## FSlateUser::ResetTooltipWindow

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1685 · function

```
void FSlateUser::ResetTooltipWindow()
```

AST · строки 1685–1698

```
1688 Перебор — for (TPair<TWeakPtr<SWindow>, TWeakPtr<SWindow>>& Pair : TooltipWindowsByOwner)
1690   Объявляет — TSharedPtr<SWindow> Window = Pair.Value.Pin();
1691   Если (Window)
1693     Вызывает Window->RequestDestroyWindow()
1696 Вызывает TooltipWindowsByOwner.Empty()
1697 Вызывает TooltipWindowPtr.Reset()
```

<a id="sym-1554823"></a>

## FSlateUser::IsWindowHousingInteractiveTooltip

Source/Runtime/Slate/Private/Framework/Application/SlateUser.cpp, строка 1700 · function

```
bool FSlateUser::IsWindowHousingInteractiveTooltip(const TSharedRef<const SWindow> & WindowToTest) const
```

AST · строки 1700–1718

```
1703 Объявляет — bool bIsTooltipWindow = false;
1704 Перебор — for (const TPair<TWeakPtr<SWindow>, TWeakPtr<SWindow>>& Pair : TooltipWindowsByOwner)
1706   Если (WindowToTest == Pair.Value.Pin())
1708     Записывает в bIsTooltipWindow значение true
1709     Выходит из ближайшего цикла или switch — break;
1712 Если (bIsTooltipWindow)
1714   Объявляет — const TSharedPtr<IToolTip> ActiveTooltip = ActiveTooltipInfo.Tooltip.Pin();
1715   Возвращает ActiveTooltip && ActiveTooltip->IsInteractive()
1717 Возвращает false
```

<a id="sym-1554824"></a>

## MakeUICommand_InternalUseOnly

Source/Runtime/Slate/Private/Framework/Commands/Commands.cpp, строка 8 · function

```
void MakeUICommand_InternalUseOnly(FBindingContext * This,TSharedPtr<FUICommandInfo> & OutCommand,const TCHAR * InSubNamespace,const TCHAR * InCommandName,const TCHAR * InCommandNameUnderscoreTooltip,const ANSICHAR * DotCommandName,const TCHAR * FriendlyName,const TCHAR * InDescription,const EUserInterfaceActionType CommandType,const FInputChord & InDefaultChord,const FInputChord & InAlternateDefaultChord)
```

AST · строки 8–24

```
10 Объявляет — static const FString UICommandsStr("UICommands");
11 Объявляет — const FString Namespace = InSubNamespace && FCString::Strlen(InSubNamespace) > 0 ? UICommandsStr + TEXT(".") + InSubNamespace : UICommandsStr;
13 Вызывает FUICommandInfo::MakeCommandInfo( This->AsShared(), OutCommand, InCommandName, FText::AsLocalizable_Advanced( Namespace, InCommandName, FriendlyName ), FText::AsLocalizable_Advanced( Namespace, InCommandNameUnderscoreTooltip, InDescription ), FSlateIcon( This->GetStyleSetName(), ISlateStyle::Join( This->GetContextName(), DotCommandName ) ), CommandType, InDefaultChord, InAlternateDefaultChord )
```

<a id="sym-1554825"></a>

## UE_DEFINE_TCOMMANDS

Source/Runtime/Slate/Private/Framework/Commands/GenericCommands.cpp, строка 7 · function

```
UE_DEFINE_TCOMMANDS(FGenericCommands)
```

Границы Ctags с фрагментами · строки 7–26

```
11 Вызывает UI_COMMAND(Cut, "Cut", "Cut selection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::X))
12 Вызывает UI_COMMAND(Copy, "Copy", "Copy selection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
13 Вызывает UI_COMMAND(Paste, "Paste", "Paste clipboard contents", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::V))
14 Ветка препроцессора — #if PLATFORM_MAC
15   Вызывает UI_COMMAND(Duplicate, "Duplicate", "Duplicate selection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command, EKeys::D))
16   Ветка препроцессора — #else
17     Вызывает UI_COMMAND(Duplicate, "Duplicate", "Duplicate selection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D))
19 Вызывает UI_COMMAND(Undo, "Undo", "Undo last action", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Z))
20 Вызывает UI_COMMAND(Redo, "Redo", "Redo last action", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Y), FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::Z))
22 Вызывает UI_COMMAND(Delete, "Delete", "Delete current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete), FInputChord(EKeys::BackSpace))
24 Вызывает UI_COMMAND(Rename, "Rename", "Rename current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
25 Вызывает UI_COMMAND(SelectAll, "Select All", "Select everything in the current scope", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
```

<a id="sym-1554826"></a>

## FUserDefinedChordKey::FUserDefinedChordKey

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 24 · function

```
FUserDefinedChordKey::FUserDefinedChordKey()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1554827"></a>

## FUserDefinedChordKey::FUserDefinedChordKey

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 28 · function

```
FUserDefinedChordKey::FUserDefinedChordKey(const FName InBindingContext,const FName InCommandName,const EMultipleKeyBindingIndex InChordIndex)
```

AST · строки 28–33

```
29 Инициализирует — : BindingContext(InBindingContext) , CommandName(InCommandName) , ChordIndex(InChordIndex)
32 Пустое тело функции.
```

<a id="sym-1554828"></a>

## FUserDefinedChordKey::operator ==

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 35 · function

```
bool FUserDefinedChordKey::operator ==(const FUserDefinedChordKey & Other) const
```

AST · строки 35–38

```
37 Возвращает BindingContext == Other.BindingContext && CommandName == Other.CommandName && ChordIndex == Other.ChordIndex
```

<a id="sym-1554829"></a>

## FUserDefinedChordKey::operator !=

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 40 · function

```
bool FUserDefinedChordKey::operator !=(const FUserDefinedChordKey & Other) const
```

AST · строки 40–43

```
42 Возвращает !(*this == Other)
```

<a id="sym-1554830"></a>

## GetTypeHash

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 51 · function

```
uint32 GetTypeHash(const FUserDefinedChordKey & Key)
```

AST · строки 51–54

```
53 Возвращает GetTypeHash(Key.BindingContext) ^ GetTypeHash(Key.CommandName)
```

<a id="sym-1554831"></a>

## FUserDefinedChords::LoadChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 59 · prototype

```
void FUserDefinedChords::LoadChords()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554842)

<a id="sym-1554832"></a>

## FUserDefinedChords::SaveChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 60 · prototype

```
void FUserDefinedChords::SaveChords() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554843)

<a id="sym-1554833"></a>

## FUserDefinedChords::GetUserDefinedChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 61 · prototype

```
bool FUserDefinedChords::GetUserDefinedChord(const FName BindingContext,const FName CommandName,const EMultipleKeyBindingIndex ChordIndex,FInputChord & OutUserDefinedChord) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554844)

<a id="sym-1554834"></a>

## FUserDefinedChords::SetUserDefinedChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 62 · prototype

```
void FUserDefinedChords::SetUserDefinedChords(const FUICommandInfo & CommandInfo)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554845)

<a id="sym-1554835"></a>

## FUserDefinedChords::RemoveAll

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 64 · prototype

```
void FUserDefinedChords::RemoveAll()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554846)

Комментарий исходника

```
Remove all user defined chords
```

<a id="sym-1554836"></a>

## FUserDefinedChords::LoadKey

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 67 · prototype

```
FUserDefinedChordKey FUserDefinedChords::LoadKey(const TSharedPtr<FJsonObject> & ChordInfoObject)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554839)

<a id="sym-1554837"></a>

## FUserDefinedChords::LoadChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 68 · prototype

```
FInputChord FUserDefinedChords::LoadChord(const TSharedPtr<FJsonObject> & ChordInfoObject)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554840)

<a id="sym-1554838"></a>

## FUserDefinedChords::LoadFromCurrentJsonConfig

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 69 · prototype

```
void FUserDefinedChords::LoadFromCurrentJsonConfig(const TArray<FString> & ChordJsonArray,bool bFromProjectSettings)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554841)

<a id="sym-1554839"></a>

## FUserDefinedChords::LoadKey

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 76 · function

```
FUserDefinedChordKey FUserDefinedChords::LoadKey(const TSharedPtr<FJsonObject> & ChordInfoObject)
```

AST · строки 76–87

```
78 Объявляет — const TSharedPtr<FJsonValue> BindingContextObj = ChordInfoObject->Values.FindRef(TEXT("BindingContext"));
79 Объявляет — const TSharedPtr<FJsonValue> CommandNameObj = ChordInfoObject->Values.FindRef(TEXT("CommandName"));
80 Объявляет — const TSharedPtr<FJsonValue> ChordIndexObj = ChordInfoObject->Values.FindRef(TEXT("ChordIndex"));
82 Объявляет — const FName BindingContext = *BindingContextObj->AsString();
83 Объявляет — const FName CommandName = *CommandNameObj->AsString();
84 Объявляет — const EMultipleKeyBindingIndex ChordIndex = ChordIndexObj.IsValid() ? static_cast<EMultipleKeyBindingIndex>(static_cast<uint32>(ChordIndexObj->AsNumber())) : EMultipleKeyBindingIndex::Primary;
86 Возвращает FUserDefinedChordKey(BindingContext, CommandName, ChordIndex)
```

<a id="sym-1554840"></a>

## FUserDefinedChords::LoadChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 89 · function

```
FInputChord FUserDefinedChords::LoadChord(const TSharedPtr<FJsonObject> & ChordInfoObject)
```

AST · строки 89–115

```
91 Объявляет — const TSharedPtr<FJsonValue> CtrlObj = ChordInfoObject->Values.FindRef(TEXT("Control"));
92 Объявляет — const TSharedPtr<FJsonValue> AltObj = ChordInfoObject->Values.FindRef( TEXT("Alt") );
93 Объявляет — const TSharedPtr<FJsonValue> ShiftObj = ChordInfoObject->Values.FindRef( TEXT("Shift") );
94 Объявляет — const TSharedPtr<FJsonValue> CmdObj = ChordInfoObject->Values.FindRef(TEXT("Command"));
95 Объявляет — const TSharedPtr<FJsonValue> KeyObj = ChordInfoObject->Values.FindRef( TEXT("Key") );
97 Ветка препроцессора — #if PLATFORM_MAC
99   Объявляет — EModifierKey::Type Modifiers = EModifierKey::FromBools( CmdObj.IsValid() ? CmdObj->AsBool() : false, AltObj->AsBool(), ShiftObj->AsBool(), CtrlObj->AsBool() );
105   Ветка препроцессора — #else
106     Объявляет — EModifierKey::Type Modifiers = EModifierKey::FromBools( CtrlObj->AsBool(), AltObj->AsBool(), ShiftObj->AsBool(), CmdObj.IsValid() ? CmdObj->AsBool() : false );
114 Возвращает FInputChord(*KeyObj->AsString(), Modifiers)
```

<a id="sym-1554841"></a>

## FUserDefinedChords::LoadFromCurrentJsonConfig

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 117 · function

```
void FUserDefinedChords::LoadFromCurrentJsonConfig(const TArray<FString> & ChordJsonArray,bool bFromProjectSettings)
```

AST · строки 117–134

```
120 Перебор — for (const FString& ChordJson : ChordJsonArray)
122   Объявляет — const FString UnescapedContent = FRemoteConfig::ReplaceIniSpecialCharWithChar(ChordJson).ReplaceEscapedCharWithChar();
124   Объявляет — TSharedPtr<FJsonObject> ChordInfoObj;
125   Объявляет — auto JsonReader = TJsonReaderFactory<>::Create(UnescapedContent);
126   Если (FJsonSerializer::Deserialize(JsonReader, ChordInfoObj))
128     Объявляет — FUserDefinedChordKey ChordKey = LoadKey(ChordInfoObj);
129     Записывает в ChordKey.bIsFromProjectSetting значение bFromProjectSettings
130     Вызывает Chords->Remove(ChordKey)
131     Объявляет — FInputChord& UserDefinedChord = Chords->FindOrAdd(ChordKey, LoadChord(ChordInfoObj));
```

<a id="sym-1554842"></a>

## FUserDefinedChords::LoadChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 136 · function

```
void FUserDefinedChords::LoadChords()
```

AST · строки 136–212

```
138 Если ( !Chords.IsValid() )
140   Записывает в Chords значение MakeShareable( new FChordsMap )
143   Объявляет — TArray<FString> ChordJsonArray;
144   Объявляет — bool bFoundProjectChords = (GConfig->GetArray(TEXT("ProjectDefinedChords"), TEXT("ProjectDefinedChords"), ChordJsonArray, GEditorSettingsIni) > 0);
145   Вызывает LoadFromCurrentJsonConfig(ChordJsonArray, true)
149   Объявляет — bool bFoundChords = (GConfig->GetArray(TEXT("UserDefinedChords"), TEXT("UserDefinedChords"), ChordJsonArray, GEditorKeyBindingsIni) > 0);
150   Если (!bFoundChords)
153     Записывает в bFoundChords значение (GConfig->GetArray(TEXT("UserDefinedGestures"), TEXT("UserDefinedGestures"), ChordJsonArray, GEditorKeyBindingsIni) > 0)
156   Если (bFoundChords)
158     Вызывает LoadFromCurrentJsonConfig(ChordJsonArray, false)
160   Иначе
162     Объявляет — TSharedPtr<FJsonObject> ChordsObj;
165     Объявляет — FString Content;
166     Объявляет — bool bFoundContent = (GConfig->GetArray(TEXT("UserDefinedChords"), TEXT("Content"), ChordJsonArray, GEditorKeyBindingsIni) > 0);
167     Если (!bFoundContent)
170       Записывает в bFoundChords значение (GConfig->GetArray(TEXT("UserDefinedGestures"), TEXT("Content"), ChordJsonArray, GEditorKeyBindingsIni) > 0)
172     Если (bFoundContent)
174       Объявляет — const FString UnescapedContent = FRemoteConfig::ReplaceIniSpecialCharWithChar(Content).ReplaceEscapedCharWithChar();
176       Объявляет — auto JsonReader = TJsonReaderFactory<>::Create( UnescapedContent );
177       Вызывает FJsonSerializer::Deserialize( JsonReader, ChordsObj )
180     Если (!ChordsObj.IsValid())
183       Объявляет — TSharedPtr<FArchive> Ar = MakeShareable( IFileManager::Get().CreateFileReader( *( FPaths::ProjectSavedDir() / TEXT("Preferences/EditorKeyBindings.txt") ) ) );
184       Если ( Ar.IsValid() )
186         Объявляет — auto TextReader = TJsonReaderFactory<ANSICHAR>::Create( Ar.Get() );
187         Вызывает FJsonSerializer::Deserialize( TextReader, ChordsObj )
191     Если (ChordsObj.IsValid())
193       Перебор — for(const auto& BindingContextInfo : ChordsObj->Values)
195         Объявляет — const FName BindingContext(BindingContextInfo.Key);
196         Объявляет — TSharedPtr<FJsonObject> BindingContextObj = BindingContextInfo.Value->AsObject();
197         Перебор — for (const auto& CommandInfo : BindingContextObj->Values)
199           Объявляет — const FName CommandName(CommandInfo.Key);
200           Объявляет — TSharedPtr<FJsonObject> CommandObj = CommandInfo.Value->AsObject();
201           Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
203             Объявляет — FUserDefinedChordKey ChordKey(BindingContext, CommandName, static_cast<EMultipleKeyBindingIndex>(i));
204             Вызывает Chords->Remove(ChordKey)
205             Вызывает Chords->FindOrAdd(ChordKey, LoadChord(CommandObj))
```

<a id="sym-1554843"></a>

## FUserDefinedChords::SaveChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 214 · function

```
void FUserDefinedChords::SaveChords() const
```

AST · строки 214–281

```
216 Если ( Chords.IsValid() )
218   Объявляет — FString ChordRawJsonContent;
219   Объявляет — TArray<FString> ChordJsonArray;
220   Перебор — for(const TPair<FUserDefinedChordKey, FInputChord>& ChordInfo : *Chords)
223     Если (ChordInfo.Key.bIsFromProjectSetting)
225       Переходит к следующей итерации — continue;
228     Объявляет — TSharedPtr<FJsonValueObject> ChordInfoValueObj = MakeShareable( new FJsonValueObject( MakeShareable( new FJsonObject ) ) );
229     Объявляет — TSharedPtr<FJsonObject> ChordInfoObj = ChordInfoValueObj->AsObject();
232     Вызывает ChordInfoObj->SetField( TEXT("BindingContext"), MakeShareable( new FJsonValueString( ChordInfo.Key.BindingContext.ToString() ) ) )
233     Вызывает ChordInfoObj->SetField( TEXT("CommandName"), MakeShareable( new FJsonValueString( ChordInfo.Key.CommandName.ToString() ) ) )
234     Вызывает ChordInfoObj->SetField(TEXT("ChordIndex"), MakeShareable(new FJsonValueNumber(static_cast<uint8>(ChordInfo.Key.ChordIndex))))
235     Вызывает ChordInfoObj->SetField( TEXT("Control"), MakeShareable( new FJsonValueBoolean( ChordInfo.Value.NeedsControl() ) ) )
236     Вызывает ChordInfoObj->SetField( TEXT("Alt"), MakeShareable( new FJsonValueBoolean( ChordInfo.Value.NeedsAlt() ) ) )
237     Вызывает ChordInfoObj->SetField( TEXT("Shift"), MakeShareable( new FJsonValueBoolean( ChordInfo.Value.NeedsShift() ) ) )
238     Вызывает ChordInfoObj->SetField( TEXT("Command"), MakeShareable( new FJsonValueBoolean( ChordInfo.Value.NeedsCommand() ) ) )
239     Вызывает ChordInfoObj->SetField( TEXT("Key"), MakeShareable( new FJsonValueString( ChordInfo.Value.Key.ToString() ) ) )
241     Объявляет — auto JsonWriter = TJsonWriterFactory< TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create( &ChordRawJsonContent );
242     Вызывает FJsonSerializer::Serialize( ChordInfoObj.ToSharedRef(), JsonWriter )
244     Объявляет — const FString EscapedContent = FRemoteConfig::ReplaceIniCharWithSpecialChar(ChordRawJsonContent).ReplaceCharWithEscapedChar();
245     Вызывает ChordJsonArray.Add(EscapedContent)
249   Объявляет — const bool bFileOperationsDisabled = GConfig->AreFileOperationsDisabled();
250   Если (!bFileOperationsDisabled)
252     Вызывает GConfig->DisableFileOperations()
256   Объявляет — TArray<FString> SectionNames;
257   Если (GConfig->GetSectionNames(GEditorKeyBindingsIni, SectionNames))
259     Перебор — for (const FString& SectionKey : SectionNames)
261       Вызывает GConfig->EmptySection(*SectionKey, GEditorKeyBindingsIni)
265   Если (!bFileOperationsDisabled)
267     Вызывает GConfig->EnableFileOperations()
270   Вызывает GConfig->SetArray(TEXT("UserDefinedChords"), TEXT("UserDefinedChords"), ChordJsonArray, GEditorKeyBindingsIni)
273   Вызывает GConfig->RemoveKey(TEXT("UserDefinedGestures"), TEXT("UserDefinedGestures"), GEditorKeyBindingsIni)
274   Вызывает GConfig->RemoveKey(TEXT("UserDefinedChords"), TEXT("Content"), GEditorKeyBindingsIni)
275   Вызывает GConfig->RemoveKey(TEXT("UserDefinedChords"), TEXT("Content"), GEditorKeyBindingsIni)
278   Объявляет — const bool bRemoveFromCache = false;
279   Вызывает GConfig->Flush(bRemoveFromCache, GEditorKeyBindingsIni)
```

<a id="sym-1554844"></a>

## FUserDefinedChords::GetUserDefinedChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 283 · function

```
bool FUserDefinedChords::GetUserDefinedChord(const FName BindingContext,const FName CommandName,const EMultipleKeyBindingIndex ChordIndex,FInputChord & OutUserDefinedChord) const
```

AST · строки 283–299

```
285 Объявляет — bool bResult = false;
287 Если ( Chords.IsValid() )
289   Объявляет — const FUserDefinedChordKey ChordKey(BindingContext, CommandName, ChordIndex);
290   Объявляет — const FInputChord* const UserDefinedChordPtr = Chords->Find(ChordKey);
291   Если ( UserDefinedChordPtr )
293     Записывает в OutUserDefinedChord значение *UserDefinedChordPtr
294     Записывает в bResult значение true
298 Возвращает bResult
```

<a id="sym-1554845"></a>

## FUserDefinedChords::SetUserDefinedChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 301 · function

```
void FUserDefinedChords::SetUserDefinedChords(const FUICommandInfo & CommandInfo)
```

AST · строки 301–322

```
303 Если ( Chords.IsValid() )
305   Объявляет — const FName BindingContext = CommandInfo.GetBindingContext();
306   Объявляет — const FName CommandName = CommandInfo.GetCommandName();
308   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
310     Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
312     Объявляет — const FUserDefinedChordKey ChordKey(BindingContext, CommandName, ChordIndex);
313     Вызывает Chords->Remove(ChordKey)
314     Объявляет — FInputChord& UserDefinedChord = Chords->FindOrAdd(ChordKey);
318     Объявляет — const TSharedPtr<const FInputChord> InputChord = CommandInfo.GetActiveChord(ChordIndex);
319     Записывает в UserDefinedChord значение (InputChord.IsValid()) ? *InputChord : FInputChord()
```

<a id="sym-1554846"></a>

## FUserDefinedChords::RemoveAll

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 324 · function

```
void FUserDefinedChords::RemoveAll()
```

AST · строки 324–327

```
326 Записывает в Chords значение MakeShareable( new FChordsMap )
```

<a id="sym-1554847"></a>

## FInputBindingManager::Get

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 333 · function

```
FInputBindingManager & FInputBindingManager::Get()
```

Границы Ctags · строки 333–337

```
335 Объявляет — static FInputBindingManager Instance;
336 Возвращает Instance
```

<a id="sym-1554848"></a>

## FInputBindingManager::GetUserDefinedChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 349 · function

```
bool FInputBindingManager::GetUserDefinedChord(const FName InBindingContext,const FName InCommandName,const EMultipleKeyBindingIndex InChordIndex,FInputChord & OutUserDefinedChord)
```

AST · строки 349–358

```
351 Если ( !UserDefinedChords.IsValid() )
353   Записывает в UserDefinedChords значение MakeShareable( new FUserDefinedChords )
354   Вызывает UserDefinedChords->LoadChords()
357 Возвращает UserDefinedChords->GetUserDefinedChord( InBindingContext, InCommandName, InChordIndex, OutUserDefinedChord )
```

<a id="sym-1554849"></a>

## FInputBindingManager::CheckForDuplicateDefaultChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 360 · function

```
void FInputBindingManager::CheckForDuplicateDefaultChords(const FBindingContext & InBindingContext,TSharedPtr<FUICommandInfo> InCommandInfo) const
```

AST · строки 360–384

```
362 Объявляет — const bool bCheckDefault = true;
363 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
365   Если (!InCommandInfo->DefaultChords[i].IsValidChord())
367     Переходит к следующей итерации — continue;
369   Объявляет — TSharedPtr<FUICommandInfo> ExistingInfo = GetCommandInfoFromInputChord(InBindingContext.GetContextName(), InCommandInfo->DefaultChords[i], bCheckDefault);
370   Если (ExistingInfo.IsValid())
372     Если (ExistingInfo->CommandName != InCommandInfo->CommandName)
375       Вызывает UE_LOGF(LogSlate, Warning, "The command '%ls.%ls' has the same default chord as '%ls.%ls' [%ls]", *InCommandInfo->BindingContext.ToString(), *InCommandInfo->CommandName.ToString(), *ExistingInfo->BindingContext.ToString(), *ExistingInfo->CommandName.ToString(), *InCommandInfo->DefaultChords[i].GetInputText().ToString())
```

<a id="sym-1554850"></a>

## FInputBindingManager::NotifyActiveChordChanged

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 387 · function

```
void FInputBindingManager::NotifyActiveChordChanged(const FUICommandInfo & CommandInfo,const EMultipleKeyBindingIndex InChordIndex)
```

AST с фрагментами · строки 387–430

```
389 Объявляет — FContextEntry& ContextEntry = ContextMap.FindChecked( CommandInfo.GetBindingContext() );
391 Объявляет — FChordMap& ActualChordMap = ContextEntry.ChordToCommandInfoMaps[static_cast<uint8>(InChordIndex)];
392 Цикл — for( FChordMap::TIterator It(ActualChordMap); It; ++It )
395   Если ( It.Value() == CommandInfo.GetCommandName() )
397     Вызывает It.RemoveCurrent()
399     Выходит из ближайшего цикла или switch — break;
403 Если ( CommandInfo.GetActiveChord(InChordIndex)->IsValidChord() )
405   Вызывает checkSlow( !ActualChordMap.Contains( *CommandInfo.GetActiveChord(InChordIndex) ) )
406   Вызывает ActualChordMap.Add( *CommandInfo.GetActiveChord(InChordIndex), CommandInfo.GetCommandName() )
424 Вызывает check( UserDefinedChords.IsValid() )
426 Вызывает UserDefinedChords->SetUserDefinedChords( CommandInfo )
429 Вызывает OnUserDefinedChordChanged.Broadcast(CommandInfo)
```

<a id="sym-1554851"></a>

## FInputBindingManager::SaveInputBindings

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 432 · function

```
void FInputBindingManager::SaveInputBindings()
```

AST · строки 432–438

```
434 Если ( UserDefinedChords.IsValid() )
436   Вызывает UserDefinedChords->SaveChords()
```

<a id="sym-1554852"></a>

## FInputBindingManager::RemoveUserDefinedChords

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 440 · function

```
void FInputBindingManager::RemoveUserDefinedChords()
```

AST · строки 440–447

```
442 Если ( UserDefinedChords.IsValid() )
444   Вызывает UserDefinedChords->RemoveAll()
445   Вызывает UserDefinedChords->SaveChords()
```

<a id="sym-1554853"></a>

## FInputBindingManager::GetCommandInfosFromContext

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 449 · function

```
void FInputBindingManager::GetCommandInfosFromContext(const FName InBindingContext,TArray<TSharedPtr<FUICommandInfo>> & OutCommandInfos) const
```

AST · строки 449–452

```
451 Вызывает ContextMap.FindRef( InBindingContext ).CommandInfoMap.GenerateValueArray( OutCommandInfos )
```

<a id="sym-1554854"></a>

## FInputBindingManager::CreateInputCommand

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 454 · function

```
void FInputBindingManager::CreateInputCommand(const TSharedRef<FBindingContext> & InBindingContext,TSharedRef<FUICommandInfo> InCommandInfo)
```

AST · строки 454–563

```
456 Вызывает check( InCommandInfo->BindingContext == InBindingContext->GetContextName() )
459 Вызывает check( InCommandInfo->CommandName != NAME_None )
461 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
464 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
466   Вызывает check(!InCommandInfo->ActiveChords[i]->IsValidChord())
469 Объявляет — const FName ContextName = InBindingContext->GetContextName();
471 Объявляет — FContextEntry& ContextEntry = ContextMap.FindOrAdd( ContextName );
474 Вызывает check( InBindingContext->GetContextParent() == NAME_None || ContextMap.Find( InBindingContext->GetContextParent() ) != NULL )
476 Объявляет — FCommandInfoMap& CommandInfoMap = ContextEntry.CommandInfoMap;
478 Если ( !ContextEntry.BindingContext.IsValid() )
480   Записывает в ContextEntry.BindingContext значение InBindingContext
483 Если ( InBindingContext->GetContextParent() != NAME_None )
485   Вызывает check( InBindingContext->GetContextName() != InBindingContext->GetContextParent() )
487   Вызывает ParentToChildMap.AddUnique( InBindingContext->GetContextParent(), InBindingContext->GetContextName() )
490 Вызывает CheckForDuplicateDefaultChords( *InBindingContext, InCommandInfo )
492 Объявляет — TSharedPtr<FUICommandInfo> ExistingInfo = CommandInfoMap.FindRef( InCommandInfo->CommandName );
493 Вызывает ensureMsgf( !ExistingInfo.IsValid(), TEXT("A command with name %s already exists in context %s"), *InCommandInfo->CommandName.ToString(), *InBindingContext->GetContextName().ToString() )
496 Вызывает CommandInfoMap.Add( InCommandInfo->CommandName, InCommandInfo )
500 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
502   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex> (i);
503   Объявляет — FInputChord UserDefinedChord;
504   Объявляет — bool bFoundUserDefinedChord = GetUserDefinedChord(ContextName, InCommandInfo->CommandName, ChordIndex, UserDefinedChord);
507   Если (!bFoundUserDefinedChord && InCommandInfo->DefaultChords[i].IsValidChord())
513     Объявляет — FName ExisingCommand = NAME_None;
514     Цикл — for (uint32 j = 0; j < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords) && ExisingCommand == NAME_None; ++j)
516       Записывает в ExisingCommand значение ContextEntry.ChordToCommandInfoMaps[j].FindRef(InCommandInfo->DefaultChords[i])
518     Если (ExisingCommand == NAME_None)
521       Объявляет — TSharedRef<FInputChord> NewChord = MakeShareable(new FInputChord(InCommandInfo->DefaultChords[i]));
522       Записывает в InCommandInfo->ActiveChords[i] значение NewChord
526   Иначе
526     Если (bFoundUserDefinedChord)
531       Объявляет — FName ExisingCommandName = NAME_None;
532       Цикл — for (uint32 j = 0; j < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords) && ExisingCommandName == NAME_None; ++j)
534         Записывает в ExisingCommandName значение ContextEntry.ChordToCommandInfoMaps[j].FindRef(UserDefinedChord)
537       Если (ExisingCommandName != NAME_None)
540         Объявляет — TSharedPtr<FUICommandInfo> PreviousInfo = CommandInfoMap.FindRef(ExisingCommandName);
541         Если (*PreviousInfo->ActiveChords[i] != PreviousInfo->DefaultChords[i])
544           Вызывает UE_LOGF(LogSlate, Error, "Duplicate user defined chords found: [%ls,%ls].  Chord for %ls being removed", *InCommandInfo->GetLabel().ToString(), *PreviousInfo->GetLabel().ToString(), (ExistingInfo ? *ExistingInfo->GetLabel().ToString() : TEXT("")))
546         Вызывает ContextEntry.ChordToCommandInfoMaps[i].Remove(*PreviousInfo->ActiveChords[i])
548         Записывает в PreviousInfo->ActiveChords[i] значение MakeShareable(new FInputChord())
551       Объявляет — TSharedRef<FInputChord> NewChord = MakeShareable(new FInputChord(UserDefinedChord));
553       Записывает в InCommandInfo->ActiveChords[i] значение NewChord
557   Если (InCommandInfo->ActiveChords[i]->IsValidChord())
559     Вызывает checkSlow(!ContextEntry.ChordToCommandInfoMaps[i].Contains(*InCommandInfo->GetActiveChord(ChordIndex)))
560     Вызывает ContextEntry.ChordToCommandInfoMaps[i].Add(*InCommandInfo->GetActiveChord(ChordIndex), InCommandInfo->GetCommandName())
```

<a id="sym-1554855"></a>

## FInputBindingManager::RemoveInputCommand

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 565 · function

```
void FInputBindingManager::RemoveInputCommand(const TSharedRef<FBindingContext> & InBindingContext,TSharedRef<FUICommandInfo> InUICommandInfo)
```

AST · строки 565–590

```
567 Вызывает check(InUICommandInfo->BindingContext == InBindingContext->GetContextName())
570 Вызывает check(InUICommandInfo->CommandName != NAME_None)
572 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
574 Объявляет — const FName ContextName = InBindingContext->GetContextName();
576 Объявляет — FContextEntry& ContextEntry = ContextMap.FindOrAdd(ContextName);
579 Вызывает check(InBindingContext->GetContextParent() == NAME_None || ContextMap.Find(InBindingContext->GetContextParent()) != NULL)
582 Вызывает ContextEntry.CommandInfoMap.Remove(InUICommandInfo->CommandName)
583 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
585   Если (InUICommandInfo->ActiveChords[i]->IsValidChord())
587     Вызывает ContextEntry.ChordToCommandInfoMaps[i].Remove(*InUICommandInfo->GetActiveChord(static_cast<EMultipleKeyBindingIndex> (i)))
```

<a id="sym-1554856"></a>

## FInputBindingManager::CommandPassesFilter

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 592 · function

```
bool FInputBindingManager::CommandPassesFilter(const FName InBindingContext,const FName InCommandName) const
```

AST · строки 592–607

```
594 Если (const FCommandFilterForContext* CommandFilterForContext = CommandFiltersByContext.Find(InBindingContext))
596   Если (CommandFilterForContext->CommandDenyList.Contains(InCommandName))
598     Возвращает false
600   Иначе
600     Если (!CommandFilterForContext->CommandAllowList.Contains(InCommandName) && CommandFilterForContext->CommandAllowList.Num() > 0)
602       Возвращает false
606 Возвращает true
```

<a id="sym-1554857"></a>

## FInputBindingManager::RegisterCommandList

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 609 · function

```
bool FInputBindingManager::RegisterCommandList(const FName InBindingContext,const TSharedRef<FUICommandList> CommandList) const
```

AST · строки 609–617

```
611 Если (ContextMap.Contains(InBindingContext) && OnRegisterCommandList.IsBound())
613   Вызывает OnRegisterCommandList.Broadcast(InBindingContext, CommandList)
614   Возвращает true
616 Возвращает false
```

<a id="sym-1554858"></a>

## FInputBindingManager::RegisterNewCommandList

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 619 · function

```
TSharedPtr<FUICommandList> FInputBindingManager::RegisterNewCommandList(const FName InBindingContext) const
```

AST · строки 619–624

```
621 Объявляет — const TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
623 Возвращает RegisterCommandList(InBindingContext, CommandList.ToSharedRef()) ? CommandList : nullptr
```

<a id="sym-1554859"></a>

## FInputBindingManager::UnregisterCommandList

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 626 · function

```
bool FInputBindingManager::UnregisterCommandList(const FName InBindingContext,TSharedRef<FUICommandList> CommandList) const
```

AST · строки 626–634

```
628 Если (ContextMap.Contains(InBindingContext) && OnUnregisterCommandList.IsBound())
630   Вызывает OnUnregisterCommandList.Broadcast(InBindingContext, CommandList)
631   Возвращает true
633 Возвращает false
```

<a id="sym-1554860"></a>

## FInputBindingManager::AddCommandFilter

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 636 · function

```
void FInputBindingManager::AddCommandFilter(const FName InOwnerName,const FName InBindingContext,const FName InCommandName,const ECommandFilterType FilterType)
```

AST · строки 636–646

```
638 Если (FilterType == ECommandFilterType::DenyList)
640   Вызывает CommandFiltersByContext.FindOrAdd(InBindingContext).CommandDenyList.FindOrAdd(InCommandName).OwnerNames.AddUnique(InOwnerName)
642 Иначе
642   Если (FilterType == ECommandFilterType::AllowList)
644     Вызывает CommandFiltersByContext.FindOrAdd(InBindingContext).CommandAllowList.FindOrAdd(InCommandName).OwnerNames.AddUnique(InOwnerName)
```

<a id="sym-1554861"></a>

## FInputBindingManager::UnregisterCommandFilterOwner

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 648 · function

```
void FInputBindingManager::UnregisterCommandFilterOwner(const FName InOwnerName)
```

AST · строки 648–679

```
650 Цикл — for (auto CommandFiltersByContextIt = CommandFiltersByContext.CreateIterator(); CommandFiltersByContextIt; ++CommandFiltersByContextIt)
652   Объявляет — FCommandFilterForContext& CommandFilterForContext = CommandFiltersByContextIt->Value;
654   Цикл — for (auto CommandIt = CommandFilterForContext.CommandDenyList.CreateIterator(); CommandIt; ++CommandIt)
656     Объявляет — FCommandFilterOwners& CommandFilterOwners = CommandIt->Value;
657     Вызывает CommandFilterOwners.OwnerNames.Remove(InOwnerName)
658     Если (CommandFilterOwners.OwnerNames.Num() == 0)
660       Вызывает CommandIt.RemoveCurrent()
664   Цикл — for (auto CommandIt = CommandFilterForContext.CommandAllowList.CreateIterator(); CommandIt; ++CommandIt)
666     Объявляет — FCommandFilterOwners& CommandFilterOwners = CommandIt->Value;
667     Вызывает CommandFilterOwners.OwnerNames.Remove(InOwnerName)
668     Если (CommandFilterOwners.OwnerNames.Num() == 0)
670       Вызывает CommandIt.RemoveCurrent()
674   Если (CommandFilterForContext.CommandDenyList.Num() == 0 && CommandFilterForContext.CommandAllowList.Num() == 0)
676     Вызывает CommandFiltersByContextIt.RemoveCurrent()
```

<a id="sym-1554862"></a>

## FInputBindingManager::FindCommandInContext

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 681 · function

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::FindCommandInContext(const FName InBindingContext,const FInputChord & InChord,bool bCheckDefault) const
```

AST · строки 681–719

```
683 Объявляет — const FContextEntry& ContextEntry = ContextMap.FindRef( InBindingContext );
685 Объявляет — TSharedPtr<FUICommandInfo> FoundCommand = NULL;
687 Если ( bCheckDefault )
689   Объявляет — const FCommandInfoMap& InfoMap = ContextEntry.CommandInfoMap;
690   Цикл — for( FCommandInfoMap::TConstIterator It(InfoMap); It && !FoundCommand.IsValid(); ++It )
692     Объявляет — const FUICommandInfo& CommandInfo = *It.Value();
693     Если ( CommandInfo.HasDefaultChord(InChord))
695       Записывает в FoundCommand значение It.Value()
699 Иначе
702   Объявляет — FName CommandName = NAME_None;
703   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords) && CommandName == NAME_None; ++i)
705     Записывает в CommandName значение ContextEntry.ChordToCommandInfoMaps[i].FindRef(InChord)
707   Если (CommandName != NAME_None)
709     Записывает в FoundCommand значение ContextEntry.CommandInfoMap.FindChecked(CommandName)
713 Если (FoundCommand.IsValid() && !CommandPassesFilter(InBindingContext, FoundCommand->GetCommandName()))
715   Возвращает TSharedPtr<FUICommandInfo>()
718 Возвращает FoundCommand
```

<a id="sym-1554863"></a>

## FInputBindingManager::FindCommandInContext

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 721 · function

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::FindCommandInContext(const FName InBindingContext,const FName CommandName) const
```

AST · строки 721–726

```
723 Объявляет — const FContextEntry& ContextEntry = ContextMap.FindRef( InBindingContext );
725 Возвращает ContextEntry.CommandInfoMap.FindRef( CommandName )
```

<a id="sym-1554864"></a>

## FInputBindingManager::GetAllChildContexts

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 729 · function

```
void FInputBindingManager::GetAllChildContexts(const FName InBindingContext,TArray<FName> & AllChildren) const
```

AST · строки 729–739

```
731 Вызывает AllChildren.Add( InBindingContext )
733 Объявляет — TArray<FName> TempChildren;
734 Вызывает ParentToChildMap.MultiFind( InBindingContext, TempChildren )
735 Цикл — for( int32 ChildIndex = 0; ChildIndex < TempChildren.Num(); ++ChildIndex )
737   Вызывает GetAllChildContexts( TempChildren[ChildIndex], AllChildren )
```

<a id="sym-1554865"></a>

## FInputBindingManager::GetCommandInfoFromInputChord

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 741 · function

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::GetCommandInfoFromInputChord(const FName InBindingContext,const FInputChord & InChord,bool bCheckDefault) const
```

AST · строки 741–768

```
743 Объявляет — TSharedPtr<FUICommandInfo> FoundCommand = NULL;
745 Объявляет — FName CurrentContext = InBindingContext;
746 Цикл с условием — while( CurrentContext != NAME_None && !FoundCommand.IsValid() )
748   Объявляет — const FContextEntry& ContextEntry = ContextMap.FindRef( CurrentContext );
750   Записывает в FoundCommand значение FindCommandInContext( CurrentContext, InChord, bCheckDefault )
752   Записывает в CurrentContext значение ContextEntry.BindingContext->GetContextParent()
755 Если ( !FoundCommand.IsValid() )
757   Объявляет — TArray<FName> Children;
758   Вызывает GetAllChildContexts( InBindingContext, Children )
760   Цикл — for( int32 ContextIndex = 0; ContextIndex < Children.Num() && !FoundCommand.IsValid(); ++ContextIndex )
762     Записывает в FoundCommand значение FindCommandInContext( Children[ContextIndex], InChord, bCheckDefault )
767 Возвращает FoundCommand
```

<a id="sym-1554866"></a>

## FInputBindingManager::GetKnownInputContexts

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 776 · function

```
void FInputBindingManager::GetKnownInputContexts(TArray<TSharedPtr<FBindingContext>> & OutInputContexts) const
```

AST · строки 776–782

```
778 Цикл — for( TMap< FName, FContextEntry >::TConstIterator It(ContextMap); It; ++It )
780   Вызывает OutInputContexts.Add( It.Value().BindingContext )
```

<a id="sym-1554867"></a>

## FInputBindingManager::GetContextByName

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 784 · function

```
TSharedPtr<FBindingContext> FInputBindingManager::GetContextByName(const FName & InContextName)
```

AST · строки 784–795

```
786 Объявляет — FContextEntry* FindResult = ContextMap.Find( InContextName );
787 Если ( FindResult == NULL )
789   Возвращает TSharedPtr<FBindingContext>()
791 Иначе
793   Возвращает FindResult->BindingContext
```

<a id="sym-1554868"></a>

## FInputBindingManager::RemoveContextByName

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 797 · function

```
void FInputBindingManager::RemoveContextByName(const FName & InContextName)
```

Передаёт управление ContextMap.Remove с аргументами InContextName. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает ContextMap.Remove(InContextName)
```

<a id="sym-1554869"></a>

## FInputBindingManager::PrintAllInputCommands

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 802 · function

```
void FInputBindingManager::PrintAllInputCommands(bool bBoundOnly)
```

AST · строки 802–860

```
804 Ветка препроцессора — #if WITH_EDITOR
806   Вызывает UE_LOGF(LogSlate, Log, "UIContext List  ---------------")
807   Объявляет — TArray<FName> ContextNames;
809   Цикл — for (TMap< FName, FContextEntry >::TConstIterator It(ContextMap); It; ++It)
811     Вызывает ContextNames.Add(It.Key())
814   Вызывает Algo::Sort(ContextNames, [](const FName& A, const FName& B) { return A.Compare(B) < 0; })
816   Если (!bBoundOnly)
818     Перебор — for (const FName& ContextName : ContextNames)
820       Вызывает UE_LOGF(LogSlate, Log, "%ls", *ContextName.ToString())
825   Вызывает UE_LOGF(LogSlate, Log, "UICommand List ---------------")
826   Перебор — for (const FName& ContextName : ContextNames)
828     Объявляет — TArray<FString> Commands;
829     Объявляет — const FContextEntry& ContextEntry = ContextMap.FindChecked(ContextName);
830     Объявляет — const FCommandInfoMap& InfoMap = ContextEntry.CommandInfoMap;
831     Цикл — for (FCommandInfoMap::TConstIterator CommandInfoIt(InfoMap); CommandInfoIt; ++CommandInfoIt)
833       Объявляет — const FName CommandName = CommandInfoIt.Key();
834       Если (bBoundOnly)
836         Объявляет — TSharedPtr<FUICommandInfo> CommandInfo = CommandInfoIt.Value();
837         Если (CommandInfo.IsValid())
839           Объявляет — const TSharedRef<const FInputChord> FirstValidChord = CommandInfo->GetFirstValidChord();
840           Если (FirstValidChord->IsValidChord())
842             Вызывает Commands.Add(CommandName.ToString() + TEXT("\t[") + FirstValidChord->GetInputText().ToString() + TEXT("]"))
846       Иначе
848         Вызывает Commands.Add(CommandName.ToString())
852     Вызывает Algo::Sort(Commands)
854     Перебор — for (const FString& CommandName : Commands)
856       Вызывает UE_LOGF(LogSlate, Log, "%ls.%ls", *ContextName.ToString(), *CommandName)
```

<a id="sym-1554870"></a>

## FInputBindingManager::PrintAllInputCommands::__anond68e6fff0102

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 814 · function

```
FInputBindingManager::PrintAllInputCommands::__anond68e6fff0102(const FName& A, const FName& B)
```

Лямбда AST · строки 814–814

```
814 Захват лямбды — []
814 Возвращает A.Compare(B) < 0
```

<a id="sym-1554871"></a>

## FInputBindingManager::FInputBindingManager

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 862 · function

```
FInputBindingManager::FInputBindingManager()
```

AST · строки 862–885

```
864 Ветка препроцессора — #if WITH_EDITOR
866   Объявляет — static FAutoConsoleCommand CVarListKeyboundCommands = FAutoConsoleCommand( TEXT("Slate.Commands.ListBound"), TEXT(""), FConsoleCommandDelegate::CreateLambda([]() { FInputBindingManager::Get().PrintAllInputCommands(true); }) );
875   Объявляет — static FAutoConsoleCommand CVarListAllCommands = FAutoConsoleCommand( TEXT("Slate.Commands.ListAll"), TEXT(""), FConsoleCommandDelegate::CreateLambda([]() { FInputBindingManager::Get().PrintAllInputCommands(false); }) );
```

<a id="sym-1554872"></a>

## FInputBindingManager::FInputBindingManager::__anond68e6fff0202

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 870 · function

```
FInputBindingManager::FInputBindingManager::__anond68e6fff0202()
```

Лямбда AST · строки 870–872

```
869 Захват лямбды — []
871 Вызывает FInputBindingManager::Get().PrintAllInputCommands(true)
```

<a id="sym-1554873"></a>

## FInputBindingManager::FInputBindingManager::__anond68e6fff0302

Source/Runtime/Slate/Private/Framework/Commands/InputBindingManager.cpp, строка 879 · function

```
FInputBindingManager::FInputBindingManager::__anond68e6fff0302()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — []
880 Вызывает FInputBindingManager::Get().PrintAllInputCommands(false)
```

<a id="sym-1554874"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 12 · function

```
FInputChord::FInputChord()
```

AST · строки 12–19

```
13 Инициализирует — : Key(EKeys::Invalid) , bShift(false) , bCtrl(false) , bAlt(false) , bCmd(false)
18 Пустое тело функции.
```

<a id="sym-1554875"></a>

## FInputChord::GetModifierKey

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 21 · function

```
EModifierKey::Type FInputChord::GetModifierKey() const
```

Возвращает результат EModifierKey::FromBools с аргументами bCtrl, bAlt, bShift, bCmd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает EModifierKey::FromBools(bCtrl, bAlt, bShift, bCmd)
```

<a id="sym-1554876"></a>

## FInputChord::GetInputText

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 29 · function

```
FText FInputChord::GetInputText(const bool bLongDisplayName) const
```

AST · строки 29–36

```
31 Объявляет — FFormatNamedArguments Args;
32 Вызывает Args.Add(TEXT("Modifiers"), GetModifierText())
33 Вызывает Args.Add(TEXT("Key"), GetKeyText(bLongDisplayName))
35 Возвращает FText::Format(LOCTEXT("InputText", "{Modifiers}{Key}"), Args)
```

<a id="sym-1554877"></a>

## FInputChord::GetKeyText

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 39 · function

```
FText FInputChord::GetKeyText(const bool bLongDisplayName) const
```

AST · строки 39–49

```
41 Объявляет — FText OutString;
43 Если (Key.IsValid() && !Key.IsModifierKey())
45   Записывает в OutString значение Key.GetDisplayName(bLongDisplayName)
48 Возвращает OutString
```

<a id="sym-1554878"></a>

## FInputChord::GetModifierText

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 51 · function

```
FText FInputChord::GetModifierText(TOptional<FText> ModifierAppender) const
```

AST · строки 51–109

```
53 Ветка препроцессора — #if PLATFORM_MAC
54   Объявляет — const FText CommandText = LOCTEXT("KeyName_Control", "Ctrl");
55   Объявляет — const FText ControlText = LOCTEXT("KeyName_Command", "Cmd");
56   Объявляет — const FText OptionText = LOCTEXT("KeyName_Option", "Option");
57   Ветка препроцессора — #else
58     Объявляет — const FText ControlText = LOCTEXT("KeyName_Control", "Ctrl");
59     Объявляет — const FText CommandText = LOCTEXT("KeyName_Command", "Cmd");
61 Объявляет — const FText AltText = LOCTEXT("KeyName_Alt", "Alt");
62 Объявляет — const FText ShiftText = LOCTEXT("KeyName_Shift", "Shift");
65 Объявляет — const FText AppenderText = Key != EKeys::Invalid ? ModifierAppender.Get(LOCTEXT("ModAppender", "+")) : FText::GetEmpty();
67 Объявляет — FFormatNamedArguments Args;
68 Объявляет — int32 ModCount = 0;
70 Если (bCtrl)
72   Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), ControlText)
75 Если (bCmd)
77   Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), CommandText)
80 Если (bAlt)
82   Ветка препроцессора — #if PLATFORM_MAC
83     Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), OptionText)
84     Ветка препроцессора — #else
85       Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), AltText)
89 Если (bShift)
91   Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), ShiftText)
94 Цикл — for (int32 i = 1; i <= 4; ++i)
96   Если (i > ModCount)
98     Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), i), FText::GetEmpty())
99     Вызывает Args.Add(FString::Printf(TEXT("Appender%d"), i), FText::GetEmpty())
101   Иначе
103     Вызывает Args.Add(FString::Printf(TEXT("Appender%d"), i), AppenderText)
108 Возвращает FText::Format(LOCTEXT("FourModifiers", "{Mod1}{Appender1}{Mod2}{Appender2}{Mod3}{Appender3}{Mod4}{Appender4}"), Args)
```

<a id="sym-1554879"></a>

## FInputChord::GetRelationship

Source/Runtime/Slate/Private/Framework/Commands/InputChord.cpp, строка 111 · function

```
FInputChord::ERelationshipType FInputChord::GetRelationship(const FInputChord & OtherChord) const
```

AST · строки 111–141

```
113 Объявляет — ERelationshipType Relationship = ERelationshipType::None;
115 Если (Key == OtherChord.Key)
117   Если ((bAlt == OtherChord.bAlt) && (bCtrl == OtherChord.bCtrl) && (bShift == OtherChord.bShift) && (bCmd == OtherChord.bCmd))
122     Записывает в Relationship значение ERelationshipType::Same
124   Иначе
124     Если ((bAlt || !OtherChord.bAlt) && (bCtrl || !OtherChord.bCtrl) && (bShift || !OtherChord.bShift) && (bCmd || !OtherChord.bCmd))
129       Записывает в Relationship значение ERelationshipType::Masks
131     Иначе
131       Если ((!bAlt || OtherChord.bAlt) && (!bCtrl || OtherChord.bCtrl) && (!bShift || OtherChord.bShift) && (!bCmd || OtherChord.bCmd))
136         Записывает в Relationship значение ERelationshipType::Masked
140 Возвращает Relationship
```

<a id="sym-1554880"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 7 · function

```
FUIAction::FUIAction()
```

AST · строки 7–14

```
8 Инициализирует — : ExecuteAction() , CanExecuteAction() , GetActionCheckState() , IsActionVisibleDelegate() , RepeatMode(EUIActionRepeatMode::RepeatDisabled)
13 Пустое тело функции.
```

<a id="sym-1554881"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 16 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 16–28

```
17 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction() , GetActionCheckState() , IsActionVisibleDelegate() , RepeatMode(InitRepeatMode)
23 Записывает в CanExecuteAction значение FCanExecuteAction::CreateStatic([]() { return FSlateApplication::IsInitialized() && FSlateApplication::Get().IsNormalExecution(); })
```

<a id="sym-1554882"></a>

## FUIAction::FUIAction::__anond38c8e950102

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 24 · function

```
FUIAction::FUIAction::__anond38c8e950102()
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — []
25 Возвращает FSlateApplication::IsInitialized() && FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1554883"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 30 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 30–37

```
31 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction(InitCanExecuteAction) , GetActionCheckState() , IsActionVisibleDelegate() , RepeatMode(InitRepeatMode)
36 Пустое тело функции.
```

<a id="sym-1554884"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 39 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FIsActionChecked InitIsCheckedDelegate,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 39–46

```
40 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction(InitCanExecuteAction) , GetActionCheckState(FGetActionCheckState::CreateStatic(&FUIAction::IsActionCheckedPassthrough, InitIsCheckedDelegate)) , IsActionVisibleDelegate() , RepeatMode(InitRepeatMode)
45 Пустое тело функции.
```

<a id="sym-1554885"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 48 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FGetActionCheckState InitGetActionCheckStateDelegate,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 48–55

```
49 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction(InitCanExecuteAction) , GetActionCheckState(InitGetActionCheckStateDelegate) , IsActionVisibleDelegate() , RepeatMode(InitRepeatMode)
54 Пустое тело функции.
```

<a id="sym-1554886"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 57 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FIsActionChecked InitIsCheckedDelegate,FIsActionButtonVisible InitIsActionVisibleDelegate,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 57–64

```
58 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction(InitCanExecuteAction) , GetActionCheckState(FGetActionCheckState::CreateStatic(&FUIAction::IsActionCheckedPassthrough, InitIsCheckedDelegate)) , IsActionVisibleDelegate(InitIsActionVisibleDelegate) , RepeatMode(InitRepeatMode)
63 Пустое тело функции.
```

<a id="sym-1554887"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 66 · function

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FGetActionCheckState InitGetActionCheckStateDelegate,FIsActionButtonVisible InitIsActionVisibleDelegate,EUIActionRepeatMode InitRepeatMode)
```

AST · строки 66–73

```
67 Инициализирует — : ExecuteAction(InitExecuteAction) , CanExecuteAction(InitCanExecuteAction) , GetActionCheckState(InitGetActionCheckStateDelegate) , IsActionVisibleDelegate(InitIsActionVisibleDelegate) , RepeatMode(InitRepeatMode)
72 Пустое тело функции.
```

<a id="sym-1554888"></a>

## FUIActionContext::FindContext

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 78 · function

```
TSharedPtr<IUIActionContextBase> FUIActionContext::FindContext(const FName InName) const
```

AST · строки 78–89

```
80 Перебор — for (const TSharedPtr<IUIActionContextBase>& Context : Contexts)
82   Если (Context && Context->GetContextName().IsEqual(InName))
84     Возвращает Context
88 Возвращает nullptr
```

<a id="sym-1554889"></a>

## FUIActionContext::AddContext

Source/Runtime/Slate/Private/Framework/Commands/UIAction.cpp, строка 91 · function

```
void FUIActionContext::AddContext(const TSharedPtr<IUIActionContextBase> & InContext)
```

Передаёт управление Contexts.Add с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Contexts.Add(InContext)
```

<a id="sym-1554890"></a>

## FUICommandDragDropOp::New

Source/Runtime/Slate/Private/Framework/Commands/UICommandDragDropOp.cpp, строка 11 · function

```
TSharedRef<FUICommandDragDropOp> FUICommandDragDropOp::New(FName InItemName,EMultiBlockType InBlockType,bool bInIsDraggingSection,FName InOriginMultiBox,TSharedPtr<SWidget> CustomDectorator,FVector2D DecoratorOffset)
```

AST · строки 11–17

```
13 Объявляет — TSharedRef<FUICommandDragDropOp> Operation = MakeShareable(new FUICommandDragDropOp(InItemName, InBlockType, bInIsDraggingSection, InOriginMultiBox, CustomDectorator, DecoratorOffset));
14 Вызывает Operation->Construct()
16 Возвращает Operation
```

<a id="sym-1554891"></a>

## FUICommandDragDropOp::OnDragged

Source/Runtime/Slate/Private/Framework/Commands/UICommandDragDropOp.cpp, строка 20 · function

```
void FUICommandDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 20–24

```
22 Вызывает CursorDecoratorWindow->SetOpacity(0.85f)
23 Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() + Offset)
```

<a id="sym-1554892"></a>

## FUICommandDragDropOp::OnDrop

Source/Runtime/Slate/Private/Framework/Commands/UICommandDragDropOp.cpp, строка 27 · function

```
void FUICommandDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 27–31

```
29 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
30 Вызывает OnDropNotification.ExecuteIfBound()
```

<a id="sym-1554893"></a>

## FUICommandDragDropOp::GetDefaultDecorator

Source/Runtime/Slate/Private/Framework/Commands/UICommandDragDropOp.cpp, строка 34 · function

```
TSharedPtr<SWidget> FUICommandDragDropOp::GetDefaultDecorator() const
```

AST · строки 34–55

```
36 Объявляет — TSharedPtr<SWidget> Content;
38 Если (CustomDecorator.IsValid())
40   Записывает в Content значение CustomDecorator
42 Иначе
44   Записывает в Content значение SNew(STextBlock) .Text(FText::FromName(ItemName))
49 Возвращает SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Content() [ Content.ToSharedRef() ]
```

<a id="sym-1554894"></a>

## FBindingContext::NewCommand

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 20 · function

```
FUICommandInfoDecl FBindingContext::NewCommand(const FName InCommandName,const FText & InCommandLabel,const FText & InCommandDesc)
```

AST · строки 20–24

```
22 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
23 Возвращает FUICommandInfoDecl( this->AsShared(), InCommandName, InCommandLabel, InCommandDesc )
```

<a id="sym-1554895"></a>

## FBindingContext::AddBundle

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 26 · function

```
void FBindingContext::AddBundle(const FName Name,const FText & Desc)
```

AST · строки 26–40

```
28 Если (Bundles.Contains(Name))
30   Вызывает UE_LOGF(LogSlate, Warning, "Ignoring attempt to add bundle %ls because it already exists in context %ls", *Name.ToString(), *ContextName.ToString())
32 Иначе
32   Если (Name == NAME_None)
34     Вызывает UE_LOGF(LogSlate, Warning, "Ignoring attempt to add bundle to context %ls because no name was given", *ContextName.ToString())
36   Иначе
38     Вызывает Bundles.Add(Name, Desc)
```

<a id="sym-1554896"></a>

## FBindingContext::GetBundleLabel

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 42 · function

```
const FText & FBindingContext::GetBundleLabel(const FName Name)
```

Границы Ctags · строки 42–53

```
44 Объявляет — const FText* Found = Bundles.Find(Name);
45 Если (Found)
47   Возвращает *Found
49 Иначе
51   Возвращает FText::GetEmpty()
```

<a id="sym-1554897"></a>

## FUICommandInfoDecl::FUICommandInfoDecl

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 58 · function

```
FUICommandInfoDecl::FUICommandInfoDecl(const TSharedRef<FBindingContext> & InContext,const FName InCommandName,const FText & InLabel,const FText & InDesc,const FName InBundle)
```

AST · строки 58–67

```
59 Инициализирует — : Context( InContext )
61 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
62 Записывает в Info значение MakeShareable( new FUICommandInfo( InContext->GetContextName() ) )
63 Записывает в Info->CommandName значение InCommandName
64 Записывает в Info->Label значение InLabel
65 Записывает в Info->Description значение InDesc
66 Записывает в Info->Bundle значение InBundle
```

<a id="sym-1554898"></a>

## FUICommandInfoDecl::DefaultChord

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 69 · function

```
FUICommandInfoDecl & FUICommandInfoDecl::DefaultChord(const FInputChord & InDefaultChord,const EMultipleKeyBindingIndex InChordIndex)
```

Границы Ctags · строки 69–73

```
71 Записывает в Info->DefaultChords[static_cast<uint8>(InChordIndex)] значение InDefaultChord
72 Возвращает *this
```

<a id="sym-1554899"></a>

## FUICommandInfoDecl::UserInterfaceType

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 74 · function

```
FUICommandInfoDecl & FUICommandInfoDecl::UserInterfaceType(EUserInterfaceActionType InType)
```

Границы Ctags · строки 74–78

```
76 Записывает в Info->UserInterfaceType значение InType
77 Возвращает *this
```

<a id="sym-1554900"></a>

## FUICommandInfoDecl::Icon

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 80 · function

```
FUICommandInfoDecl & FUICommandInfoDecl::Icon(const FSlateIcon & InIcon)
```

Границы Ctags · строки 80–84

```
82 Записывает в Info->Icon значение InIcon
83 Возвращает *this
```

<a id="sym-1554901"></a>

## FUICommandInfoDecl::Description

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 86 · function

```
FUICommandInfoDecl & FUICommandInfoDecl::Description(const FText & InDescription)
```

Границы Ctags · строки 86–90

```
88 Записывает в Info->Description значение InDescription
89 Возвращает *this
```

<a id="sym-1554902"></a>

## FUICommandInfoDecl::operator TSharedPtr<FUICommandInfo>

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 92 · function

```
FUICommandInfoDecl::operator TSharedPtr<FUICommandInfo>() const
```

Границы Ctags · строки 92–96

```
94 Вызывает FInputBindingManager::Get().CreateInputCommand( Context, Info.ToSharedRef() )
95 Возвращает Info
```

<a id="sym-1554903"></a>

## FUICommandInfoDecl::operator TSharedRef<FUICommandInfo>

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 98 · function

```
FUICommandInfoDecl::operator TSharedRef<FUICommandInfo>() const
```

Границы Ctags · строки 98–102

```
100 Вызывает FInputBindingManager::Get().CreateInputCommand( Context, Info.ToSharedRef() )
101 Возвращает Info.ToSharedRef()
```

<a id="sym-1554904"></a>

## FUICommandInfo::FUICommandInfo

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 104 · function

```
FUICommandInfo::FUICommandInfo(const FName InBindingContext)
```

AST · строки 104–116

```
105 Инициализирует — : BindingContext( InBindingContext ) , UserInterfaceType( EUserInterfaceActionType::Button ) , bUseLongDisplayName( true )
109 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
111 Вызывает ActiveChords.Empty(2)
112 Вызывает ActiveChords.Add(TSharedRef<FInputChord>(new FInputChord))
113 Вызывает ActiveChords.Add(TSharedRef<FInputChord>(new FInputChord))
115 Вызывает DefaultChords.Init(FInputChord(EKeys::Invalid, EModifierKey::None), 2)
```

<a id="sym-1554905"></a>

## FUICommandInfo::GetInputText

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 119 · function

```
const FText FUICommandInfo::GetInputText() const
```

AST · строки 119–123

```
122 Возвращает GetFirstValidChord()->GetInputText(bUseLongDisplayName)
```

<a id="sym-1554906"></a>

## FUICommandInfo::MakeCommandInfo

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 126 · function

```
void FUICommandInfo::MakeCommandInfo(const TSharedRef<class FBindingContext> & InContext,TSharedPtr<FUICommandInfo> & OutCommand,const FName InCommandName,const FText & InCommandLabel,const FText & InCommandDesc,const FSlateIcon & InIcon,const EUserInterfaceActionType InUserInterfaceType,const FInputChord & InDefaultChord,const FInputChord & InAlternateDefaultChord,const FName InBundle)
```

AST · строки 126–142

```
128 Вызывает ensureMsgf( !InCommandLabel.IsEmpty(), TEXT("Command labels cannot be empty") )
130 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
132 Записывает в OutCommand значение MakeShareable( new FUICommandInfo( InContext->GetContextName() ) )
133 Записывает в OutCommand->CommandName значение InCommandName
134 Записывает в OutCommand->Label значение InCommandLabel
135 Записывает в OutCommand->Description значение InCommandDesc
136 Записывает в OutCommand->Icon значение InIcon
137 Записывает в OutCommand->UserInterfaceType значение InUserInterfaceType
138 Записывает в OutCommand->DefaultChords[static_cast<uint8>(EMultipleKeyBindingIndex::Primary)] значение InDefaultChord
139 Записывает в OutCommand->DefaultChords[static_cast<uint8>(EMultipleKeyBindingIndex::Secondary)] значение InAlternateDefaultChord
140 Записывает в OutCommand->Bundle значение InBundle
141 Вызывает FInputBindingManager::Get().CreateInputCommand( InContext, OutCommand.ToSharedRef() )
```

<a id="sym-1554907"></a>

## FUICommandInfo::UnregisterCommandInfo

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 144 · function

```
void FUICommandInfo::UnregisterCommandInfo(const TSharedRef<class FBindingContext> & InContext,const TSharedRef<FUICommandInfo> & InCommand)
```

AST · строки 144–147

```
146 Вызывает FInputBindingManager::Get().RemoveInputCommand(InContext, InCommand)
```

<a id="sym-1554908"></a>

## FUICommandInfo::SetActiveChord

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 149 · function

```
void FUICommandInfo::SetActiveChord(const FInputChord & NewChord,const EMultipleKeyBindingIndex InChordIndex)
```

AST · строки 149–156

```
151 Вызывает ActiveChords[static_cast<uint8>(InChordIndex)]->Set(NewChord)
155 Вызывает FInputBindingManager::Get().NotifyActiveChordChanged( *this, InChordIndex)
```

<a id="sym-1554909"></a>

## FUICommandInfo::RemoveActiveChord

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 158 · function

```
void FUICommandInfo::RemoveActiveChord(const EMultipleKeyBindingIndex InChordIndex)
```

AST · строки 158–166

```
163 Записывает в ActiveChords[static_cast<uint8>(InChordIndex)] значение MakeShareable(new FInputChord())
165 Вызывает FInputBindingManager::Get().NotifyActiveChordChanged( *this, InChordIndex)
```

<a id="sym-1554910"></a>

## FUICommandInfo::MakeTooltip

Source/Runtime/Slate/Private/Framework/Commands/UICommandInfo.cpp, строка 168 · function

```
TSharedRef<SToolTip> FUICommandInfo::MakeTooltip(const TAttribute<FText> & InText,const TAttribute<EVisibility> & InToolTipVisibility) const
```

AST · строки 168–192

```
170 Возвращает SNew(SToolTip) .Visibility(InToolTipVisibility.IsBound() ? InToolTipVisibility : EVisibility::Visible) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(InText.IsBound() ? InText : GetDescription()) .Font(FCoreStyle::Get().GetFontStyle( "ToolTip.Font" )) .ColorAndOpacity( FSlateColor::UseForeground() ) ] +SVerticalBox::Slot() [ SNew(STextBlock) .Text(GetInputText()) .Font(FCoreStyle::Get().GetFontStyle( "ToolTip.Font" )) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) ] ]
```

<a id="sym-1554911"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 11 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,EUIActionRepeatMode RepeatMode)
```

AST · строки 11–14

```
13 Вызывает MapAction( InUICommandInfo, ExecuteAction, FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible(), RepeatMode )
```

<a id="sym-1554912"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 17 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,EUIActionRepeatMode RepeatMode)
```

AST · строки 17–20

```
19 Вызывает MapAction( InUICommandInfo, ExecuteAction, CanExecuteAction, FGetActionCheckState(), FIsActionButtonVisible(), RepeatMode )
```

<a id="sym-1554913"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 23 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FIsActionChecked IsCheckedDelegate,EUIActionRepeatMode RepeatMode)
```

AST · строки 23–26

```
25 Вызывает MapAction( InUICommandInfo, ExecuteAction, CanExecuteAction, IsCheckedDelegate, FIsActionButtonVisible(), RepeatMode )
```

<a id="sym-1554914"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 29 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FGetActionCheckState GetActionCheckState,EUIActionRepeatMode RepeatMode)
```

AST · строки 29–32

```
31 Вызывает MapAction( InUICommandInfo, ExecuteAction, CanExecuteAction, GetActionCheckState, FIsActionButtonVisible(), RepeatMode )
```

<a id="sym-1554915"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 35 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FIsActionChecked IsCheckedDelegate,FIsActionButtonVisible IsVisibleDelegate,EUIActionRepeatMode RepeatMode)
```

AST · строки 35–38

```
37 Вызывает MapAction( InUICommandInfo, ExecuteAction, CanExecuteAction, FGetActionCheckState::CreateStatic(&FUIAction::IsActionCheckedPassthrough, IsCheckedDelegate), IsVisibleDelegate, RepeatMode )
```

<a id="sym-1554916"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 41 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FGetActionCheckState GetActionCheckState,FIsActionButtonVisible IsVisibleDelegate,EUIActionRepeatMode RepeatMode)
```

AST · строки 41–51

```
43 Объявляет — FUIAction Action;
44 Записывает в Action.ExecuteAction значение ExecuteAction
45 Записывает в Action.CanExecuteAction значение CanExecuteAction
46 Записывает в Action.GetActionCheckState значение GetActionCheckState
47 Записывает в Action.IsActionVisibleDelegate значение IsVisibleDelegate
48 Записывает в Action.RepeatMode значение RepeatMode
50 Вызывает MapAction( InUICommandInfo, Action )
```

<a id="sym-1554917"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 54 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction)
```

AST · строки 54–65

```
56 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
58 Если (!ensure(InUICommandInfo.IsValid()))
60   Завершает вызов без значения
63 Вызывает ContextsInList.Add( InUICommandInfo->GetBindingContext() )
64 Вызывает UICommandBindingMap.Add( InUICommandInfo, InUIAction )
```

<a id="sym-1554918"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 67 · function

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction,const FUIActionContext & InUIActionContext)
```

AST · строки 67–79

```
69 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
71 Если (!ensure(InUICommandInfo.IsValid()))
73   Завершает вызов без значения
76 Вызывает ContextsInList.Add(InUICommandInfo->GetBindingContext())
77 Вызывает UICommandBindingMap.Add(InUICommandInfo, InUIAction)
78 Вызывает UICommandContextMap.Add(InUICommandInfo, InUIActionContext)
```

<a id="sym-1554919"></a>

## FUICommandList::Append

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 81 · function

```
void FUICommandList::Append(const TSharedRef<FUICommandList> & InCommandsToAppend)
```

AST · строки 81–94

```
83 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
85 Вызывает check( &InCommandsToAppend.Get() != this )
88 Вызывает CleanupPointerArray(ParentUICommandLists)
89 Вызывает CleanupPointerArray(ChildUICommandLists)
92 Вызывает ParentUICommandLists.AddUnique( InCommandsToAppend )
93 Вызывает InCommandsToAppend->ChildUICommandLists.AddUnique( this->AsShared() )
```

<a id="sym-1554920"></a>

## FUICommandList::UnmapAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 96 · function

```
void FUICommandList::UnmapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo)
```

AST · строки 96–100

```
98 Вызывает UICommandBindingMap.Remove( InUICommandInfo )
99 Вызывает UICommandContextMap.Remove( InUICommandInfo )
```

<a id="sym-1554921"></a>

## FUICommandList::IsActionMapped

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 102 · function

```
bool FUICommandList::IsActionMapped(const TSharedPtr<const FUICommandInfo> InUICommandInfo) const
```

Возвращает результат UICommandBindingMap.Contains с аргументами InUICommandInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–106

```
105 Возвращает UICommandBindingMap.Contains(InUICommandInfo)
```

<a id="sym-1554922"></a>

## FUICommandList::ExecuteAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 108 · function

```
bool FUICommandList::ExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 108–122

```
110 Объявляет — const FUIAction* Action = GetActionForCommand(InUICommandInfo);
112 Если ( Action )
114   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
115     Вызывает FSlateDebugging::CommandRun.Broadcast(InUICommandInfo->GetCommandName(), InUICommandInfo->GetLabel())
117   Вызывает Action->Execute()
118   Возвращает true
121 Возвращает false
```

<a id="sym-1554923"></a>

## FUICommandList::CanExecuteAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 124 · function

```
bool FUICommandList::CanExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 124–135

```
126 Объявляет — const FUIAction* Action = GetActionForCommand(InUICommandInfo);
128 Если ( Action )
130   Возвращает Action->CanExecute()
134 Возвращает true
```

<a id="sym-1554924"></a>

## FUICommandList::TryExecuteAction

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 138 · function

```
bool FUICommandList::TryExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 138–146

```
140 Если ( !CanExecuteAction( InUICommandInfo ) )
142   Возвращает false
145 Возвращает ExecuteAction( InUICommandInfo )
```

<a id="sym-1554925"></a>

## FUICommandList::GetVisibility

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 149 · function

```
EVisibility FUICommandList::GetVisibility(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 149–160

```
151 Объявляет — const FUIAction* Action = GetActionForCommand(InUICommandInfo);
153 Если (Action)
155   Возвращает Action->IsVisible()
159 Возвращает EVisibility::Visible
```

<a id="sym-1554926"></a>

## FUICommandList::GetCheckState

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 163 · function

```
ECheckBoxState FUICommandList::GetCheckState(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 163–173

```
165 Объявляет — const FUIAction* Action = GetActionForCommand(InUICommandInfo);
167 Если ( Action )
169   Возвращает Action->GetCheckState()
172 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1554927"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 176 · function

```
bool FUICommandList::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

AST · строки 176–179

```
178 Возвращает ConditionalProcessCommandBindings( InKeyEvent.GetKey(), InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown(), InKeyEvent.IsRepeat() )
```

<a id="sym-1554928"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 182 · function

```
bool FUICommandList::ProcessCommandBindings(const FPointerEvent & InMouseEvent) const
```

AST · строки 182–185

```
184 Возвращает ConditionalProcessCommandBindings( InMouseEvent.GetEffectingButton(), InMouseEvent.IsControlDown(), InMouseEvent.IsAltDown(), InMouseEvent.IsShiftDown(), InMouseEvent.IsCommandDown(), InMouseEvent.IsRepeat() )
```

<a id="sym-1554929"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 188 · function

```
bool FUICommandList::ProcessCommandBindings(const FKey Key,const FModifierKeysState & ModifierKeysState,const bool bRepeat) const
```

AST · строки 188–197

```
190 Возвращает ConditionalProcessCommandBindings( Key, ModifierKeysState.IsControlDown(), ModifierKeysState.IsAltDown(), ModifierKeysState.IsShiftDown(), ModifierKeysState.IsCommandDown(), bRepeat )
```

<a id="sym-1554930"></a>

## FUICommandList::ConditionalProcessCommandBindings

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 203 · function

```
bool FUICommandList::ConditionalProcessCommandBindings(const FKey Key,bool bCtrl,bool bAlt,bool bShift,bool bCmd,bool bRepeat) const
```

AST · строки 203–251

```
205 Если ( !FSlateApplication::Get().IsDragDropping() )
207   Объявляет — FInputChord CheckChord( Key, EModifierKey::FromBools(bCtrl, bAlt, bShift, bCmd) );
209   Если ( CheckChord.IsValidChord() )
211     Объявляет — TSet<FName> AllContextsToCheck;
212     Вызывает GatherContextsForList(AllContextsToCheck)
214     Цикл — for( TSet<FName>::TConstIterator It(AllContextsToCheck); It; ++It )
216       Объявляет — FName Context = *It;
219       Объявляет — const bool bCheckDefault = false;
222       Объявляет — TSharedPtr<FUICommandInfo> Command = FInputBindingManager::Get().FindCommandInContext( Context, CheckChord, bCheckDefault );
224       Если ( Command.IsValid() && Command->HasActiveChord(CheckChord) )
227         Объявляет — const FUIAction* Action = GetActionForCommand(Command);
230         Если ( Action )
232           Если (Action->CanExecute() && (!bRepeat || Action->CanRepeat()))
235             Вызывает Action->Execute()
236             Возвращает true
238           Иначе
241             Возвращает false
250 Возвращает false
```

<a id="sym-1554931"></a>

## FUICommandList::GetActionForCommand

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 254 · function

```
const FUIAction * FUICommandList::GetActionForCommand(TSharedPtr<const FUICommandInfo> Command) const
```

AST · строки 254–276

```
257 Если ( !ensure(Command.IsValid()) )
259   Возвращает NULL
264 Объявляет — const FUIAction* Action = UICommandBindingMap.Find( Command );
266 Если ( !Action )
269   Объявляет — const bool bIncludeChildren = true;
270   Объявляет — const bool bIncludeParents = true;
271   Объявляет — TSet<TSharedRef<const FUICommandList>> VisitedLists;
272   Записывает в Action значение GetActionForCommandRecursively(Command.ToSharedRef(), bIncludeChildren, bIncludeParents, VisitedLists)
275 Возвращает Action
```

<a id="sym-1554932"></a>

## FUICommandList::GetContextForCommand

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 279 · function

```
const FUIActionContext * FUICommandList::GetContextForCommand(TSharedPtr<const FUICommandInfo> Command) const
```

AST · строки 279–301

```
282 Если (!ensure(Command.IsValid()))
284   Возвращает NULL
289 Объявляет — const FUIActionContext* Context = UICommandContextMap.Find(Command);
291 Если (!Context)
294   Объявляет — const bool bIncludeChildren = true;
295   Объявляет — const bool bIncludeParents = true;
296   Объявляет — TSet<TSharedRef<const FUICommandList>> VisitedLists;
297   Записывает в Context значение GetContextForCommandRecursively(Command.ToSharedRef(), bIncludeChildren, bIncludeParents, VisitedLists)
300 Возвращает Context
```

<a id="sym-1554933"></a>

## FUICommandList::GetActionForCommandRecursively

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 304 · function

```
const FUIAction * FUICommandList::GetActionForCommandRecursively(const TSharedRef<const FUICommandInfo> & Command,bool bIncludeChildren,bool bIncludeParents,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

AST · строки 304–372

```
308 Объявляет — const TSharedRef<const FUICommandList>& ListAsShared = AsShared();
309 Если ( InOutVisitedLists.Contains(ListAsShared) )
312   Возвращает NULL
315 Вызывает InOutVisitedLists.Add( ListAsShared )
318 Объявляет — const FUIAction* Action = NULL;
321 Объявляет — bool bCapableOfCommand = true;
322 Если ( CanProduceActionForCommand.IsBound() )
324   Записывает в bCapableOfCommand значение CanProduceActionForCommand.Execute(Command)
327 Если ( bCapableOfCommand )
330   Записывает в Action значение UICommandBindingMap.Find( Command )
333   Если ( !Action && bIncludeChildren )
335     Цикл — for ( auto ChildIt = ChildUICommandLists.CreateConstIterator(); ChildIt; ++ChildIt )
337       Объявляет — TWeakPtr<FUICommandList> Child = *ChildIt;
338       Если ( Child.IsValid() )
340         Объявляет — const bool bShouldIncludeChildrenOfChild = true;
341         Объявляет — const bool bShouldIncludeParentsOfChild = false;
342         Записывает в Action значение Child.Pin()->GetActionForCommandRecursively(Command, bShouldIncludeChildrenOfChild, bShouldIncludeParentsOfChild, InOutVisitedLists)
343         Если ( Action )
345           Выходит из ближайшего цикла или switch — break;
353 Если ( !Action && bIncludeParents )
355   Цикл — for ( auto ParentIt = ParentUICommandLists.CreateConstIterator(); ParentIt; ++ParentIt )
357     Объявляет — TWeakPtr<FUICommandList> Parent = *ParentIt;
358     Если ( Parent.IsValid() )
360       Объявляет — const bool bShouldIncludeChildrenOfParent = false;
361       Объявляет — const bool bShouldIncludeParentsOfParent = true;
362       Записывает в Action значение Parent.Pin()->GetActionForCommandRecursively(Command, bShouldIncludeChildrenOfParent, bShouldIncludeParentsOfParent, InOutVisitedLists)
363       Если ( Action )
365         Выходит из ближайшего цикла или switch — break;
371 Возвращает Action
```

<a id="sym-1554934"></a>

## FUICommandList::GetContextForCommandRecursively

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 375 · function

```
const FUIActionContext * FUICommandList::GetContextForCommandRecursively(const TSharedRef<const FUICommandInfo> & Command,bool bIncludeChildren,bool bIncludeParents,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

AST · строки 375–443

```
379 Объявляет — const TSharedRef<const FUICommandList>& ListAsShared = AsShared();
380 Если ( InOutVisitedLists.Contains(ListAsShared) )
383   Возвращает NULL
386 Вызывает InOutVisitedLists.Add( ListAsShared )
389 Объявляет — const FUIActionContext* Context = nullptr;
392 Объявляет — bool bCapableOfCommand = true;
393 Если ( CanProduceActionForCommand.IsBound() )
395   Записывает в bCapableOfCommand значение CanProduceActionForCommand.Execute(Command)
398 Если ( bCapableOfCommand )
401   Записывает в Context значение UICommandContextMap.Find(Command)
404   Если ( !Context && bIncludeChildren )
406     Цикл — for ( auto ChildIt = ChildUICommandLists.CreateConstIterator(); ChildIt; ++ChildIt )
408       Объявляет — TWeakPtr<FUICommandList> Child = *ChildIt;
409       Если ( Child.IsValid() )
411         Объявляет — const bool bShouldIncludeChildrenOfChild = true;
412         Объявляет — const bool bShouldIncludeParentsOfChild = false;
413         Записывает в Context значение Child.Pin()->GetContextForCommandRecursively(Command, bShouldIncludeChildrenOfChild, bShouldIncludeParentsOfChild, InOutVisitedLists)
414         Если (Context)
416           Выходит из ближайшего цикла или switch — break;
424 Если ( !Context && bIncludeParents )
426   Цикл — for ( auto ParentIt = ParentUICommandLists.CreateConstIterator(); ParentIt; ++ParentIt )
428     Объявляет — TWeakPtr<FUICommandList> Parent = *ParentIt;
429     Если ( Parent.IsValid() )
431       Объявляет — const bool bShouldIncludeChildrenOfParent = false;
432       Объявляет — const bool bShouldIncludeParentsOfParent = true;
433       Записывает в Context значение Parent.Pin()->GetContextForCommandRecursively(Command, bShouldIncludeChildrenOfParent, bShouldIncludeParentsOfParent, InOutVisitedLists)
434       Если (Context)
436         Выходит из ближайшего цикла или switch — break;
442 Возвращает Context
```

<a id="sym-1554935"></a>

## FUICommandList::GatherContextsForList

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 446 · function

```
void FUICommandList::GatherContextsForList(TSet<FName> & OutAllContexts) const
```

AST · строки 446–450

```
448 Объявляет — TSet<TSharedRef<const FUICommandList>> VisitedLists;
449 Вызывает GatherContextsForListRecursively(OutAllContexts, VisitedLists)
```

<a id="sym-1554936"></a>

## FUICommandList::GatherContextsForListRecursively

Source/Runtime/Slate/Private/Framework/Commands/UICommandList.cpp, строка 453 · function

```
void FUICommandList::GatherContextsForListRecursively(TSet<FName> & OutAllContexts,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

AST · строки 453–479

```
457 Объявляет — const TSharedRef<const FUICommandList>& ListAsShared = AsShared();
458 Если ( InOutVisitedLists.Contains(ListAsShared) )
461   Завершает вызов без значения
464 Вызывает InOutVisitedLists.Add( ListAsShared )
468 Вызывает OutAllContexts.Append(ContextsInList)
471 Цикл — for ( auto ParentIt = ParentUICommandLists.CreateConstIterator(); ParentIt; ++ParentIt )
473   Объявляет — TWeakPtr<FUICommandList> Parent = *ParentIt;
474   Если ( Parent.IsValid() )
476     Вызывает Parent.Pin()->GatherContextsForListRecursively(OutAllContexts, InOutVisitedLists)
```

<a id="sym-1554937"></a>

## IsParentWidgetOf

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 10 · function

```
bool IsParentWidgetOf(const TSharedPtr<SWidget> & PotentialParent,const TSharedPtr<SWidget> & PotentialChild)
```

AST · строки 10–23

```
12 Объявляет — const SWidget* Parent = PotentialChild->GetParentWidget().Get();
13 Цикл с условием — while (Parent != nullptr)
15   Если (PotentialParent.Get() == Parent)
17     Возвращает true
19   Записывает в Parent значение Parent->GetParentWidget().Get()
22 Возвращает false
```

<a id="sym-1554938"></a>

## FDockingDragOperation::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 30 · function

```
void FDockingDragOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 30–56

```
32 Вызывает check(CursorDecoratorWindow.IsValid())
34 Объявляет — const FVector2D WindowSize = CursorDecoratorWindow->GetSizeInScreen();
36 Вызывает TabBeingDragged->SetDraggedOverDockArea( NULL )
38 Если (!bDropWasHandled)
40   Вызывает DroppedOntoNothing()
42 Иначе
45   Объявляет — TSharedRef<SWindow> WindowDroppedInto = MouseEvent.GetWindow();
47   Вызывает TabOwnerAreaOfOrigin->GetTabManager()->GetPrivateApi().SetCanDoDeferredLayoutSave(true)
49   Вызывает TabOwnerAreaOfOrigin->GetTabManager()->GetPrivateApi().OnTabRelocated(TabBeingDragged.ToSharedRef(), WindowDroppedInto)
53 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
55 Вызывает TabBeingDragged.Reset()
```

<a id="sym-1554939"></a>

## FDockingDragOperation::OnDragged

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 63 · function

```
void FDockingDragOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 63–73

```
65 Объявляет — const bool bPreviewingTarget = HoveredDockTarget.TargetNode.IsValid();
66 Если ( !bPreviewingTarget )
69   Объявляет — FVector2D TargetPosition = DragDropEvent.GetScreenSpacePosition() - GetDecoratorOffsetFromCursor();
70   Вызывает CursorDecoratorWindow->UpdateMorphTargetShape( FSlateRect(TargetPosition.X, TargetPosition.Y, TargetPosition.X + LastContentSize.X, TargetPosition.Y + LastContentSize.Y) )
71   Вызывает CursorDecoratorWindow->MoveWindowTo( TargetPosition )
```

<a id="sym-1554940"></a>

## FDockingDragOperation::OnTabWellEntered

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 80 · function

```
void FDockingDragOperation::OnTabWellEntered(const TSharedRef<class SDockingTabWell> & ThePanel)
```

AST · строки 80–93

```
82 Если (IsParentWidgetOf(this->TabOwnerAreaOfOrigin, ThePanel->GetDockArea()))
84   Завершает вызов без значения
89 Записывает в HoveredTabPanelPtr значение ThePanel
90 Вызывает CursorDecoratorWindow->HideWindow()
92 Вызывает TabBeingDragged->SetDraggedOverDockArea( ThePanel->GetDockArea() )
```

<a id="sym-1554941"></a>

## FDockingDragOperation::OnTabWellLeft

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 100 · function

```
void FDockingDragOperation::OnTabWellLeft(const TSharedRef<class SDockingTabWell> & ThePanel,const FGeometry & DockNodeGeometry)
```

AST · строки 100–118

```
103 Вызывает HoveredTabPanelPtr.Reset()
105 Вызывает CursorDecoratorWindow->Resize( DockNodeGeometry.GetLocalSize() )
106 Вызывает CursorDecoratorWindow->ShowWindow()
107 Вызывает CursorDecoratorWindow->ReshapeWindow( DockNodeGeometry.GetLayoutBoundingRect() )
109 Объявляет — FCurveSequence Sequence;
110 Вызывает Sequence.AddCurve( 0, 0.05f, ECurveEaseFunction::QuadOut )
111 Вызывает CursorDecoratorWindow->MorphToShape( Sequence, CursorDecoratorWindow->GetOpacity(), CursorDecoratorWindow->GetMorphTargetShape() )
113 Записывает в LastContentSize значение DesiredSizeFrom( DockNodeGeometry.GetLocalSize() )
115 Вызывает CursorDecoratorStackNode->OpenTab(TabBeingDragged.ToSharedRef())
117 Вызывает TabBeingDragged->SetDraggedOverDockArea( NULL )
```

<a id="sym-1554942"></a>

## FDockingDragOperation::GetPreviewAreaForDirection

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 121 · function

```
FSlateRect FDockingDragOperation::GetPreviewAreaForDirection(const FSlateRect & DockableArea,SDockingArea::RelativeDirection DockingDirection)
```

AST · строки 121–144

```
123 Объявляет — FSlateRect TargetRect = DockableArea;
124 Объявляет — const FVector2D Size (TargetRect.Right-TargetRect.Left, TargetRect.Bottom-TargetRect.Top);
126 Выбор ветви — switch( DockingDirection )
128   Ветка SDockingNode::LeftOf
129     Записывает в TargetRect.Right значение TargetRect.Left + Size.X * 0.5f
130     Выходит из ближайшего цикла или switch — break;
131   Ветка SDockingNode::Above
132     Записывает в TargetRect.Bottom значение TargetRect.Top + Size.Y * 0.5f
133     Выходит из ближайшего цикла или switch — break;
134   Ветка SDockingNode::RightOf
135     Записывает в TargetRect.Left значение TargetRect.Left + Size.X * 0.5f
136     Выходит из ближайшего цикла или switch — break;
137   Ветка SDockingNode::Below
138     Записывает в TargetRect.Top значение TargetRect.Top + Size.Y * 0.5f
139     Выходит из ближайшего цикла или switch — break;
140   Ветка SDockingNode::Center
141     Выходит из ближайшего цикла или switch — break;
143 Возвращает TargetRect
```

<a id="sym-1554943"></a>

## FDockingDragOperation::SetHoveredTarget

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 147 · function

```
void FDockingDragOperation::SetHoveredTarget(const FDockTarget & InTarget,const FInputEvent & InputEvent)
```

AST · строки 147–180

```
149 Если ( HoveredDockTarget != InTarget )
151   Записывает в HoveredDockTarget значение InTarget
152   Объявляет — TSharedPtr<SDockingNode> HoveredTargetNode = InTarget.TargetNode.Pin();
154   Объявляет — FCurveSequence Sequence;
155   Вызывает Sequence.AddCurve( 0, 0.1f, ECurveEaseFunction::QuadOut )
157   Если ( HoveredTargetNode.IsValid() )
159     Объявляет — const FGeometry TargetDockNodeGeometry = InputEvent.FindGeometry( HoveredTargetNode.ToSharedRef() );
160     Объявляет — FSlateRect TabStackArea = GetPreviewAreaForDirection( TargetDockNodeGeometry.GetLayoutBoundingRect(), InTarget.DockDirection );
164     Объявляет — const float TargetOpacity = CursorDecoratorWindow->GetOpacity();
166     Вызывает CursorDecoratorWindow->MorphToShape( Sequence, TargetOpacity, TabStackArea )
168     Вызывает CursorDecoratorWindow->SetColorAndOpacity( FCoreStyle::Get().GetColor( TEXT("Docking.Cross.PreviewWindowTint") ) )
170     Вызывает TabBeingDragged->SetDraggedOverDockArea( HoveredTargetNode->GetDockArea() )
172   Иначе
174     Вызывает CursorDecoratorWindow->MorphToShape( Sequence, CursorDecoratorWindow->GetOpacity(), CursorDecoratorWindow->GetMorphTargetShape() )
175     Вызывает CursorDecoratorWindow->SetColorAndOpacity( FLinearColor::White )
177     Вызывает TabBeingDragged->SetDraggedOverDockArea( NULL )
```

<a id="sym-1554944"></a>

## FDockingDragOperation::New

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 183 · function

```
TSharedRef<FDockingDragOperation> FDockingDragOperation::New(const TSharedRef<class SDockTab> & InTabToBeDragged,const FVector2D InTabGrabOffset,TSharedRef<class SDockingArea> InTabOwnerArea,const FVector2D & OwnerAreaSize)
```

AST · строки 183–187

```
185 Объявляет — const TSharedRef<FDockingDragOperation> Operation = MakeShareable( new FDockingDragOperation( InTabToBeDragged, InTabGrabOffset, InTabOwnerArea, OwnerAreaSize ) );
186 Возвращает Operation
```

<a id="sym-1554945"></a>

## FDockingDragOperation::GetTabBeingDragged

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 190 · function

```
TSharedPtr<class SDockTab> FDockingDragOperation::GetTabBeingDragged()
```

AST · строки 190–193

```
192 Возвращает TabBeingDragged
```

<a id="sym-1554946"></a>

## FDockingDragOperation::GetTabGrabOffsetFraction

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 196 · function

```
FVector2D FDockingDragOperation::GetTabGrabOffsetFraction() const
```

AST · строки 196–199

```
198 Возвращает TabGrabOffsetFraction
```

<a id="sym-1554947"></a>

## FDockingDragOperation::CanDockInNode

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 202 · function

```
bool FDockingDragOperation::CanDockInNode(const TSharedRef<SDockingNode> & DockNode,EViaTabwell IsDockingViaTabwell) const
```

AST · строки 202–246

```
204 Объявляет — const TSharedRef<FTabManager> TargetTabManager = DockNode->GetDockArea()->GetTabManager();
205 Объявляет — TSharedRef<FTabManager> TabManagerOfOriginToUse = this->TabOwnerAreaOfOrigin->GetTabManager();
209 Если (TabBeingDragged->GetTabRole() == ETabRole::NomadTab)
211   Записывает в TabManagerOfOriginToUse значение FGlobalTabmanager::Get()
214 Если (IsParentWidgetOf(TabBeingDragged->GetContent(), DockNode))
216   Возвращает false
219 Если (TabBeingDragged->GetTabRole() == ETabRole::NomadTab)
221   Если ( IsDockingViaTabwell == FDockingDragOperation::DockingViaTabWell )
224     Возвращает true
226   Иначе
228     Возвращает TargetTabManager != FGlobalTabmanager::Get()
231 Иначе
231   Если (TabBeingDragged->GetTabRole() == ETabRole::MajorTab)
237     Объявляет — const bool bTabManagerMatches = TargetTabManager == TabManagerOfOriginToUse;
238     Объявляет — const bool bCanDockInEmptyArea = DockNode->GetNodeType() == SDockingNode::DockArea && StaticCastSharedRef<SDockingArea>(DockNode)->GetChildNodes().Num() == 0;
239     Возвращает bTabManagerMatches && (IsDockingViaTabwell == FDockingDragOperation::DockingViaTabWell || bCanDockInEmptyArea)
241   Иначе
244     Возвращает (TargetTabManager == TabManagerOfOriginToUse)
```

<a id="sym-1554948"></a>

## FDockingDragOperation::~FDockingDragOperation

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 249 · function

```
FDockingDragOperation::~FDockingDragOperation()
```

AST · строки 249–255

```
251 Если (TabBeingDragged.IsValid())
253   Вызывает DroppedOntoNothing()
```

<a id="sym-1554949"></a>

## FDockingDragOperation::FDockingDragOperation

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 259 · function

```
FDockingDragOperation::FDockingDragOperation(const TSharedRef<SDockTab> & InTabToBeDragged,const FVector2D InTabGrabOffsetFraction,TSharedRef<class SDockingArea> InTabOwnerArea,const FVector2D & OwnerAreaSize)
```

AST · строки 259–311

```
260 Инициализирует — : TabBeingDragged( InTabToBeDragged ) , TabGrabOffsetFraction( InTabGrabOffsetFraction ) , TabOwnerAreaOfOrigin( InTabOwnerArea ) , TabStackOfOrigin(InTabToBeDragged->GetParent() ? InTabToBeDragged->GetParent()->GetParentDockTabStack() : nullptr) , HoveredTabPanelPtr( ) , HoveredDockTarget() , LastContentSize( OwnerAreaSize )
273 Объявляет — const bool bShowImmediately = false;
274 Записывает в CursorDecoratorWindow значение FSlateApplication::Get().AddWindow( SWindow::MakeCursorDecorator(), bShowImmediately )
277 Вызывает CursorDecoratorWindow->SetSizingRule( ESizingRule::FixedSize )
278 Вызывает CursorDecoratorWindow->SetOpacity(0.45f)
280 Вызывает CursorDecoratorWindow->SetContent ( SNew(SBorder) . BorderImage(FCoreStyle::Get().GetBrush("Docking.Background")) [ SNew(SDockingArea, TabBeingDragged->GetTabManagerPtr().ToSharedRef(), FTabManager::NewPrimaryArea()) //. OriginalDockArea(OriginalDockArea) . InitialContent ( SAssignNew(CursorDecoratorStackNode, SDockingTabStack, FTabManager::NewStack()) ) ] )
294 Вызывает TabOwnerAreaOfOrigin->GetTabManager()->GetPrivateApi().SetCanDoDeferredLayoutSave(false)
296 Если ( TabBeingDragged->IsActive() )
298   Вызывает FGlobalTabmanager::Get()->SetActiveTab(NULL)
301 Если (!TabStackOfOrigin.IsValid())
304   Вызывает CursorDecoratorWindow->Resize(OwnerAreaSize)
305   Вызывает CursorDecoratorWindow->ShowWindow()
306   Вызывает CursorDecoratorWindow->ReshapeWindow(FSlateRect(FVector2D(0.0, 0.0), OwnerAreaSize))
308   Вызывает CursorDecoratorStackNode->OpenTab(TabBeingDragged.ToSharedRef())
309   Вызывает TabBeingDragged->SetDraggedOverDockArea(NULL)
```

<a id="sym-1554950"></a>

## FDockingDragOperation::GetDecoratorOffsetFromCursor

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 314 · function

```
const FVector2D FDockingDragOperation::GetDecoratorOffsetFromCursor()
```

AST · строки 314–324

```
316 Объявляет — const ETabRole RoleToUse = TabBeingDragged->GetVisualTabRole();
317 Объявляет — const FVector2D TabDesiredSize = TabBeingDragged->GetDesiredSize();
318 Объявляет — const FVector2D MaxTabSize = FDockingConstants::GetMaxTabSizeFor(RoleToUse);
320 Возвращает TabGrabOffsetFraction * FVector2D ( FMath::Min( TabDesiredSize.X, MaxTabSize.X ), FMath::Min( TabDesiredSize.Y, MaxTabSize.Y ) )
```

<a id="sym-1554951"></a>

## FDockingDragOperation::DesiredSizeFrom

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 327 · function

```
FVector2D FDockingDragOperation::DesiredSizeFrom(const FVector2D & InitialTabSize)
```

AST · строки 327–333

```
330 Объявляет — const float MaxSideSizeAllowed = 800;
331 Объявляет — const float SizeCoefficient = FMath::Clamp( MaxSideSizeAllowed / InitialTabSize.GetMax(), 0.1f, 1.0f );
332 Возвращает InitialTabSize * SizeCoefficient
```

<a id="sym-1554952"></a>

## FDockingDragOperation::DroppedOntoNothing

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.cpp, строка 335 · function

```
void FDockingDragOperation::DroppedOntoNothing()
```

AST с фрагментами · строки 335–424

```
339 Объявляет — TSharedPtr<FTabManager> MyTabManager = TabBeingDragged->GetTabManagerPtr();
340 Если (!MyTabManager.IsValid())
342   Завершает вызов без значения
345 Объявляет — const FVector2D PositionToDrop = CursorDecoratorWindow->GetPositionInScreen();
347 Объявляет — const float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(PositionToDrop.X, PositionToDrop.Y);
349 Объявляет — TSharedPtr<SWindow> NewWindowParent = MyTabManager->GetPrivateApi().GetParentWindow();
351 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow)
352 Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
355   Фрагмент с неоднозначным синтаксисом — .
355   Вызывает SupportsTransparency(EWindowTransparency::PerPixel) #endif .Title(FGlobalTabmanager::Get()->GetApplicationTitle()) .AutoCenter(EAutoCenter::None) // Divide out scale, it is already factored into position .ScreenPosition(PositionToDrop/DPIScale) // Make room for the title bar; otherwise windows will get progressive smaller whenver you float them. .ClientSize(SWindow::ComputeWindowSizeForContent(CursorDecoratorWindow->GetSizeInScreen())) .CreateTitleBar(false)
365   Объявляет — TSharedPtr<SDockingTabStack> NewDockNode;
367   Объявляет — TSharedPtr<FTabManager> TabManagerToUse;
369   Если (TabBeingDragged->GetTabRole() == ETabRole::NomadTab)
371     Записывает в TabManagerToUse значение FGlobalTabmanager::Get()
372     Вызывает TabBeingDragged->SetTabManager(TabManagerToUse)
374   Иначе
376     Записывает в TabManagerToUse значение MyTabManager
380   Объявляет — TSharedRef<SDockingArea> NewDockArea = SNew(SDockingArea, TabManagerToUse.ToSharedRef(), FTabManager::NewPrimaryArea()) .ParentWindow(NewWindow) .InitialContent ( SAssignNew(NewDockNode, SDockingTabStack, FTabManager::NewStack()) );
388   Если (TabBeingDragged->GetTabRole() == ETabRole::MajorTab || TabBeingDragged->GetTabRole() == ETabRole::NomadTab)
390     Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
391     Если (RootWindow.IsValid())
394       Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())->SetContent(NewDockArea)
396     Иначе
399       Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
402   Иначе
407     Если (NewWindowParent.IsValid())
409       Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, NewWindowParent.ToSharedRef())->SetContent(NewDockArea)
411     Иначе
413       Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
418   Вызывает NewDockNode->OpenTab(TabBeingDragged.ToSharedRef())
420   Вызывает TabOwnerAreaOfOrigin->GetTabManager()->GetPrivateApi().SetCanDoDeferredLayoutSave(true)
423   Вызывает TabOwnerAreaOfOrigin->GetTabManager()->GetPrivateApi().OnTabRelocated(TabBeingDragged.ToSharedRef(), NewWindow)
```

<a id="sym-1554953"></a>

## FDockingDragOperation::FDockTarget::FDockTarget

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 28 · function

```
FDockingDragOperation::FDockTarget::FDockTarget()
```

AST · строки 28–32

```
29 Инициализирует — : TargetNode() , DockDirection()
31 Пустое тело функции.
```

<a id="sym-1554954"></a>

## FDockingDragOperation::FDockTarget::FDockTarget

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 34 · function

```
FDockingDragOperation::FDockTarget::FDockTarget(const TSharedPtr<class SDockingNode> & InTargetNode,SDockingNode::RelativeDirection InDockDirection)
```

AST · строки 34–38

```
35 Инициализирует — : TargetNode( InTargetNode ) , DockDirection( InDockDirection )
37 Пустое тело функции.
```

<a id="sym-1554955"></a>

## FDockingDragOperation::FDockTarget::operator ==

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 40 · function

```
bool FDockingDragOperation::FDockTarget::operator ==(const FDockTarget & Other)
```

AST · строки 40–45

```
42 Возвращает this->TargetNode == Other.TargetNode && this->DockDirection == Other.DockDirection
```

<a id="sym-1554956"></a>

## FDockingDragOperation::FDockTarget::operator !=

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 47 · function

```
bool FDockingDragOperation::FDockTarget::operator !=(const FDockTarget & Other)
```

AST · строки 47–50

```
49 Возвращает !((*this)==Other)
```

<a id="sym-1554957"></a>

## FDockingDragOperation::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 63 · prototype

```
void FDockingDragOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554938)

Комментарий исходника

```
Invoked when the drag and drop operation has ended.

@param bDropWasHandled   true when the drop was handled by some widget; false otherwise
```

<a id="sym-1554958"></a>

## FDockingDragOperation::OnDragged

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 70 · prototype

```
void FDockingDragOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554939)

Комментарий исходника

```
Called when the mouse was moved during a drag and drop operation

@param DragDropEvent    The event that describes this drag drop operation.
```

<a id="sym-1554959"></a>

## FDockingDragOperation::OnTabWellEntered

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 77 · prototype

```
void FDockingDragOperation::OnTabWellEntered(const TSharedRef<class SDockingTabWell> & ThePanel)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554940)

Комментарий исходника

```
DragTestArea widgets invoke this method when a drag enters them

@param ThePanel   That tab well that we just dragged something into.
```

<a id="sym-1554960"></a>

## FDockingDragOperation::OnTabWellLeft

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 84 · prototype

```
void FDockingDragOperation::OnTabWellLeft(const TSharedRef<class SDockingTabWell> & ThePanel,const FGeometry & DockNodeGeometry)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554941)

Комментарий исходника

```
DragTestArea widgets invoke this method when a drag leaves them

@param ThePanel   That tab well that we just dragged something out of.
```

<a id="sym-1554961"></a>

## FDockingDragOperation::GetPreviewAreaForDirection

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 94 · prototype

```
FSlateRect FDockingDragOperation::GetPreviewAreaForDirection(const FSlateRect & DockableArea,SDockingArea::RelativeDirection DockingDirection)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554942)

Комментарий исходника

```
Given a docking direction and the geometry of the dockable area, figure out the area that will be occupied by a new tab if it is docked there.

@param DockableArea       The area of a TabStack that you're hovering
@param DockingDirection   Where relative to this TabStack you want to dock: e.g. to the right.

@return The area that the new tab will occupy.
```

<a id="sym-1554962"></a>

## FDockingDragOperation::SetHoveredTarget

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 97 · prototype

```
void FDockingDragOperation::SetHoveredTarget(const FDockTarget & InTarget,const FInputEvent & InputEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554943)

Комментарий исходника

```
Update which dock target, if any, is currently hovered as a result of the InputEvent
```

<a id="sym-1554963"></a>

## FDockingDragOperation::New

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 109 · prototype

```
TSharedRef<FDockingDragOperation> FDockingDragOperation::New(const TSharedRef<SDockTab> & InTabToBeDragged,const FVector2D InTabGrabOffset,TSharedRef<class SDockingArea> InTabOwnerArea,const FVector2D & OwnerAreaSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554944)

Комментарий исходника

```
Create this Drag and Drop Content

@param InTabToBeDragged    The tab being dragged (dragged within or outside of a tabwell).
@param InTabGrabOffset     Where within the tab we grabbed, so we're not dragging by the upper left of the tab.
@param InTabOwnerArea      The DockArea that owns this tab until it is relocated.
@param OwnerAreaSize       Size of the DockArea at the time when we start dragging.

@return a new FDockingDragOperation
```

<a id="sym-1554964"></a>

## FDockingDragOperation::GetTabBeingDragged

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 112 · prototype

```
TSharedPtr<SDockTab> FDockingDragOperation::GetTabBeingDragged()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554945)

Комментарий исходника

```
@return the widget being dragged
```

<a id="sym-1554965"></a>

## FDockingDragOperation::GetTabGrabOffsetFraction

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 115 · prototype

```
FVector2D FDockingDragOperation::GetTabGrabOffsetFraction() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554946)

Комментарий исходника

```
@return location where the user grabbed within the tab as a fraction of the tab's size
```

<a id="sym-1554966"></a>

## FDockingDragOperation::CanDockInNode

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 125 · prototype

```
bool FDockingDragOperation::CanDockInNode(const TSharedRef<SDockingNode> & DockNode,EViaTabwell IsDockingViaTabwell) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554947)

Комментарий исходника

```
Checks to see if this tab can dock in this node. Some tabs can only dock via the tab well.
```

<a id="sym-1554967"></a>

## FDockingDragOperation::~FDockingDragOperation

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 127 · prototype

```
FDockingDragOperation::~FDockingDragOperation()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554948)

<a id="sym-1554968"></a>

## FDockingDragOperation::FDockingDragOperation

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 131 · prototype

```
FDockingDragOperation::FDockingDragOperation(const TSharedRef<class SDockTab> & InTabToBeDragged,const FVector2D InTabGrabOffsetFraction,TSharedRef<class SDockingArea> InTabOwnerArea,const FVector2D & OwnerAreaSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554949)

Комментарий исходника

```
The constructor is protected, so that this class can only be instantiated as a shared pointer.
```

<a id="sym-1554969"></a>

## FDockingDragOperation::GetDecoratorOffsetFromCursor

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 134 · prototype

```
const FVector2D FDockingDragOperation::GetDecoratorOffsetFromCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554950)

Комментарий исходника

```
@return The offset into the tab where the user grabbed in Slate Units.
```

<a id="sym-1554970"></a>

## FDockingDragOperation::DesiredSizeFrom

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 137 · prototype

```
FVector2D FDockingDragOperation::DesiredSizeFrom(const FVector2D & InitialTabSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554951)

Комментарий исходника

```
@return the size of the DockNode that looks good in a preview given the initial size of the tab that we grabbed.
```

<a id="sym-1554971"></a>

## FDockingDragOperation::DroppedOntoNothing

Source/Runtime/Slate/Private/Framework/Docking/FDockingDragOperation.h, строка 140 · prototype

```
void FDockingDragOperation::DroppedOntoNothing()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554952)

Комментарий исходника

```
The tab was dropped onto nothing or someone interrupted the drag drop operation.
```

<a id="sym-1554972"></a>

## FLayoutExtender::ExtendLayout

Source/Runtime/Slate/Private/Framework/Docking/LayoutExtender.cpp, строка 5 · function

```
void FLayoutExtender::ExtendLayout(FTabId PredicateTabId,ELayoutExtensionPosition Position,FTabManager::FTab TabToAdd)
```

AST · строки 5–8

```
7 Вызывает TabExtensions.Add(PredicateTabId, FExtendedTab(Position, TabToAdd))
```

<a id="sym-1554973"></a>

## FLayoutExtender::ExtendArea

Source/Runtime/Slate/Private/Framework/Docking/LayoutExtender.cpp, строка 10 · function

```
void FLayoutExtender::ExtendArea(FName ExtensionId,const FAreaExtension & AreaExtension)
```

AST · строки 10–13

```
12 Вызывает AreaExtensions.Add(ExtensionId, FExtendedArea(AreaExtension))
```

<a id="sym-1554974"></a>

## FLayoutExtender::ExtendStack

Source/Runtime/Slate/Private/Framework/Docking/LayoutExtender.cpp, строка 15 · function

```
void FLayoutExtender::ExtendStack(FName ExtensionId,ELayoutExtensionPosition Position,FTabManager::FTab TabToAdd,bool bShouldBeForegrounded)
```

AST · строки 15–18

```
17 Вызывает StackExtensions.Add(ExtensionId, FExtendedTab(Position, TabToAdd, bShouldBeForegrounded))
```

<a id="sym-1554975"></a>

## FLayoutExtender::ExtendAreaRecursive

Source/Runtime/Slate/Private/Framework/Docking/LayoutExtender.cpp, строка 20 · function

```
void FLayoutExtender::ExtendAreaRecursive(const TSharedRef<FTabManager::FArea> & Area) const
```

AST · строки 20–41

```
22 Объявляет — FName ExtensionId = Area->GetExtensionId();
23 Если (ExtensionId == NAME_None)
25   Завершает вызов без значения
28 Цикл — for (auto It = AreaExtensions.CreateConstKeyIterator(ExtensionId); It; ++It)
30   Вызывает It.Value().ExtensionCallback(Area)
33 Перебор — for (TSharedRef<FTabManager::FLayoutNode>& ChildNode : Area->ChildNodes)
35   Объявляет — TSharedPtr<FTabManager::FArea> ChildArea = ChildNode->AsArea();
36   Если (ChildArea)
38     Вызывает ExtendAreaRecursive(ChildArea.ToSharedRef())
```

<a id="sym-1554976"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLayoutService,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1554977"></a>

## GetEditorLayoutsSectionName

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 19 · function

```
const TCHAR * GetEditorLayoutsSectionName()
```

AST · строки 19–34

```
21 Объявляет — static FString EditorLayoutsSectionName;
23 Если (EditorLayoutsSectionName.IsEmpty())
25   Вызывает GConfig->GetString(TEXT("Slate"), TEXT("EditorLayoutsSectionName"), EditorLayoutsSectionName, GEditorIni)
26   Вызывает EditorLayoutsSectionName.TrimStartAndEndInline()
27   Если (EditorLayoutsSectionName.IsEmpty())
29     Записывает в EditorLayoutsSectionName значение DefaultEditorLayoutsSectionName
33 Возвращает *EditorLayoutsSectionName
```

<a id="sym-1554978"></a>

## GetConfigString

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 36 · function

```
bool GetConfigString(const TCHAR * Key,FString & Value,const FString & Filename,bool bAllowFallback=true)
```

AST · строки 36–71

```
38 Если (!GConfig->GetString(GetEditorLayoutsSectionName(), Key, Value, Filename))
40   Если (bAllowFallback && GetEditorLayoutsSectionName() != DefaultEditorLayoutsSectionName)
42     Возвращает GConfig->GetString(DefaultEditorLayoutsSectionName, Key, Value, Filename)
44   Возвращает false
48 Если (const bool bIsUserLayout = Filename.StartsWith(FPaths::EngineUserLayoutDir()))
51   Объявляет — FRegexPattern Pattern(TEXT("\"\\w+\""));
52   Объявляет — FRegexMatcher Matcher(Pattern, Value);
54   Объявляет — int32 MatchStart = INDEX_NONE;
55   Объявляет — int32 MatchEnd = INDEX_NONE;
58   Цикл с условием — while (Matcher.FindNext())
60     Записывает в MatchStart значение Matcher.GetMatchBeginning()
61     Записывает в MatchEnd значение Matcher.GetMatchEnding()
64   Если (MatchStart != INDEX_NONE && MatchEnd != INDEX_NONE)
66     Записывает в Value значение Value.Left(MatchStart + 1) + FString(WriteToString<16>(UE::String::PascalCase(FPaths::GetBaseFilename(Filename)))) + Value.Right(Value.Len() - MatchEnd + 1)
70 Возвращает true
```

<a id="sym-1554979"></a>

## GetConfigSection

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 73 · function

```
bool GetConfigSection(TArray<FString> & Result,const FString & Filename,bool bAllowFallback=true)
```

AST · строки 73–84

```
75 Если (!GConfig->GetSection(GetEditorLayoutsSectionName(), Result, Filename))
77   Если (bAllowFallback && GetEditorLayoutsSectionName() != DefaultEditorLayoutsSectionName)
79     Возвращает GConfig->GetSection(DefaultEditorLayoutsSectionName, Result, Filename)
81   Возвращает false
83 Возвращает true
```

<a id="sym-1554980"></a>

## GetConfigSectionPrivate

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 86 · function

```
const FConfigSection * GetConfigSectionPrivate(const bool Force,const FString & Filename,bool bAllowFallback=true)
```

AST · строки 86–97

```
88 Объявляет — const FConfigSection* FoundSection = GConfig->GetSection(GetEditorLayoutsSectionName(), /*Force*/false, Filename);
89 Если (FoundSection)
91   Если (bAllowFallback && GetEditorLayoutsSectionName() != DefaultEditorLayoutsSectionName)
93     Записывает в FoundSection значение GConfig->GetSection(DefaultEditorLayoutsSectionName, /*Force*/false, Filename)
96 Возвращает FoundSection
```

<a id="sym-1554981"></a>

## PrepareLayoutStringForIni

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 99 · function

```
FString PrepareLayoutStringForIni(const FString & LayoutString)
```

AST · строки 99–108

```
102 Возвращает LayoutString .Replace(TEXT("{"), TEXT("(")) .Replace(TEXT("}"), TEXT(")")) .Replace(TEXT("\r"), TEXT("")) .Replace(TEXT("\n"), TEXT("")) .Replace(TEXT("\t"), TEXT(""))
```

<a id="sym-1554982"></a>

## GetLayoutStringFromIni

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 110 · function

```
FString GetLayoutStringFromIni(const FString & LayoutString,bool & bOutIsJson)
```

AST · строки 110–126

```
112 Если (FTextStringHelper::IsComplexText(*LayoutString))
114   Записывает в bOutIsJson значение false
115   Возвращает LayoutString
119 Записывает в bOutIsJson значение true
120 Возвращает LayoutString .Replace(TEXT("("), TEXT("{")) .Replace(TEXT(")"), TEXT("}")) // Consider line terminators from any supported platform, as the ini may have been saved on a different platform. .Replace(TEXT("\\\n"), LINE_TERMINATOR) .Replace(TEXT("\\\r\n"), LINE_TERMINATOR)
```

<a id="sym-1554983"></a>

## FLayoutSaveRestore::GetAdditionalLayoutConfigIni

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 129 · function

```
const FString & FLayoutSaveRestore::GetAdditionalLayoutConfigIni()
```

Границы Ctags · строки 129–133

```
131 Объявляет — static const FString IniSectionAdditionalConfig = "SlateAdditionalLayoutConfig";
132 Возвращает IniSectionAdditionalConfig
```

<a id="sym-1554984"></a>

## ConvertSectionToJson

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 135 · function

```
TSharedPtr<FJsonObject> ConvertSectionToJson(const TArray<FString> & SectionStrings)
```

AST · строки 135–169

```
137 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
139 Перебор — for (const FString& SectionPair : SectionStrings)
141   Объявляет — FString Key, Value;
142   Если (SectionPair.Split(TEXT("="), &Key, &Value))
144     Объявляет — bool bIsJson = true;
145     Записывает в Value значение GetLayoutStringFromIni(Value, bIsJson)
147     Если (bIsJson)
149       Объявляет — TSharedPtr<FJsonObject> ChildObject = MakeShared<FJsonObject>();
150       Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Value);
151       Если (FJsonSerializer::Deserialize(Reader, ChildObject))
153         Вызывает RootObject->SetObjectField(Key, ChildObject)
155       Иначе
157         Записывает в bIsJson значение false
161     Если (!bIsJson)
163       Вызывает RootObject->SetStringField(Key, Value)
168 Возвращает RootObject
```

<a id="sym-1554985"></a>

## GetLayoutJsonFileName

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 171 · function

```
FString GetLayoutJsonFileName(const FString & InConfigFileName)
```

AST · строки 171–180

```
173 Объявляет — const FString JsonFileName = FPaths::GetBaseFilename(InConfigFileName) + TEXT(".json");
174 Ветка препроцессора — #ifdef UE_SAVED_DIR_OVERRIDE
175   Объявляет — const FString UserSettingsPath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), TEXT(UE_STRINGIZE(UE_SAVED_DIR_OVERRIDE)), TEXT("Editor"), JsonFileName);
176   Ветка препроцессора — #else
177     Объявляет — const FString UserSettingsPath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), FApp::GetEpicProductIdentifier(), TEXT("Editor"), JsonFileName);
179 Возвращает UserSettingsPath
```

<a id="sym-1554986"></a>

## LoadJsonFile

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 182 · function

```
TSharedPtr<FJsonObject> LoadJsonFile(const FString & InFileName)
```

AST · строки 182–194

```
184 Объявляет — TSharedPtr<FJsonObject> JsonObject;
186 Объявляет — FString JsonContents;
187 Если (FFileHelper::LoadFileToString(JsonContents, *InFileName))
189   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonContents);
190   Вызывает FJsonSerializer::Deserialize(Reader, JsonObject)
193 Возвращает JsonObject
```

<a id="sym-1554987"></a>

## SaveJsonFile

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 196 · function

```
bool SaveJsonFile(const FString & InFileName,TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 196–206

```
198 Объявляет — FString NewJsonContents;
199 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&NewJsonContents);
200 Если (FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer))
202   Возвращает FFileHelper::SaveStringToFile(NewJsonContents, *InFileName)
205 Возвращает false
```

<a id="sym-1554988"></a>

## SaveLayoutToJson

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 208 · function

```
void SaveLayoutToJson(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InLayoutToSave)
```

AST · строки 208–222

```
210 Объявляет — const FString UserSettingsPath = GetLayoutJsonFileName(InConfigFileName);
212 Объявляет — TSharedPtr<FJsonObject> AllLayoutsObject = LoadJsonFile(UserSettingsPath);
213 Если (!AllLayoutsObject.IsValid())
216   Записывает в AllLayoutsObject значение MakeShared<FJsonObject>()
219 Вызывает AllLayoutsObject->SetObjectField(InLayoutToSave->GetLayoutName().ToString(), InLayoutToSave->ToJson())
221 Вызывает SaveJsonFile(UserSettingsPath, AllLayoutsObject)
```

<a id="sym-1554989"></a>

## LoadLayoutFromJson

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 224 · function

```
bool LoadLayoutFromJson(const FString & InConfigFileName,const FString & InLayoutName,TSharedPtr<FTabManager::FLayout> & OutLayout)
```

AST · строки 224–242

```
226 Объявляет — const FString LayoutJsonFile = GetLayoutJsonFileName(InConfigFileName);
228 Объявляет — TSharedPtr<FJsonObject> JsonObject = LoadJsonFile(LayoutJsonFile);
229 Если (!JsonObject.IsValid())
231   Возвращает false
234 Объявляет — const TSharedPtr<FJsonObject>* LayoutJson = nullptr;
235 Если (JsonObject->TryGetObjectField(InLayoutName, LayoutJson))
237   Записывает в OutLayout значение FTabManager::FLayout::NewFromJson(*LayoutJson)
238   Возвращает true
241 Возвращает false
```

<a id="sym-1554990"></a>

## FLayoutSaveRestore::SaveToConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 244 · function

```
void FLayoutSaveRestore::SaveToConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InLayoutToSave)
```

AST · строки 244–257

```
246 Если (FGlobalTabmanager::Get()->CanSavePersistentLayouts())
249   Если (InLayoutToSave->GetLayoutName() != FTabManager::FLayout::NullLayout->GetLayoutName())
251     Объявляет — const FString LayoutAsString = PrepareLayoutStringForIni(InLayoutToSave->ToString());
252     Вызывает GConfig->SetString(GetEditorLayoutsSectionName(), *InLayoutToSave->GetLayoutName().ToString(), *LayoutAsString, InConfigFileName)
254     Вызывает SaveLayoutToJson(InConfigFileName, InLayoutToSave)
```

<a id="sym-1554991"></a>

## FLayoutSaveRestore::LoadFromConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 259 · function

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr)
```

AST · строки 259–264

```
262 Объявляет — TArray<FString> DummyArray;
263 Возвращает FLayoutSaveRestore::LoadFromConfigPrivate(InConfigFileName, InDefaultLayout, InPrimaryAreaOutputCanBeNullptr, false, DummyArray)
```

<a id="sym-1554992"></a>

## FLayoutSaveRestore::LoadFromConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 267 · function

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr,TArray<FString> & OutRemovedOlderLayoutVersions)
```

Возвращает результат FLayoutSaveRestore::LoadFromConfigPrivate с аргументами InConfigFileName, InDefaultLayout, InPrimaryAreaOutputCanBeNullptr, true, OutRemovedOlderLayoutVersions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–271

```
270 Возвращает FLayoutSaveRestore::LoadFromConfigPrivate(InConfigFileName, InDefaultLayout, InPrimaryAreaOutputCanBeNullptr, true, OutRemovedOlderLayoutVersions)
```

<a id="sym-1554993"></a>

## FLayoutSaveRestore::LoadFromConfigPrivate

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 274 · function

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfigPrivate(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr,const bool bInRemoveOlderLayoutVersions,TArray<FString> & OutRemovedOlderLayoutVersions)
```

AST · строки 274–351

```
277 Объявляет — const FString LayoutNameString = InDefaultLayout->GetLayoutName().ToString();
279 Объявляет — TSharedPtr<FTabManager::FLayout> UserLayout;
282 Если (!LoadLayoutFromJson(InConfigFileName, LayoutNameString, UserLayout))
284   Объявляет — FString IniLayoutString;
286   Вызывает GetConfigString(*LayoutNameString, IniLayoutString, InConfigFileName)
287   Объявляет — bool bIsJson = false;
288   Записывает в UserLayout значение FTabManager::FLayout::NewFromString( GetLayoutStringFromIni( IniLayoutString, bIsJson ) )
291 Если (UserLayout.IsValid())
296   Объявляет — TSharedPtr<FTabManager::FArea> PrimaryArea = UserLayout->GetPrimaryArea().Pin();
297   Если (PrimaryArea.IsValid() && (InPrimaryAreaOutputCanBeNullptr != EOutputCanBeNullptr::IfNoOpenTabValid || FGlobalTabmanager::Get()->HasValidOpenTabs(PrimaryArea.ToSharedRef())))
299     Возвращает UserLayout.ToSharedRef()
303 Иначе
303   Если (bInRemoveOlderLayoutVersions)
306     Если (const FConfigSection* ConfigSection = GetConfigSectionPrivate(/*Force*/false, InConfigFileName))
309       Если (!ConfigSection->Find(*LayoutNameString))
312         Объявляет — FString LayoutKeyToRemove;
313         Цикл — for (int32 Index = LayoutNameString.Len() - 1; Index > 0; --Index)
315           Если (LayoutNameString[Index] != TCHAR('.') && (LayoutNameString[Index] < TCHAR('0') || LayoutNameString[Index] > TCHAR('9')))
317             Записывает в LayoutKeyToRemove значение LayoutNameString.Left(Index+1)
318             Выходит из ближайшего цикла или switch — break;
322         Вызывает OutRemovedOlderLayoutVersions.Empty()
323         Перебор — for (const auto& SectionPair : *ConfigSection/*->ArrayOfStructKeys*/)
325           Объявляет — FString CurrentKey = SectionPair.Key.ToString();
326           Если (CurrentKey.Len() > LayoutKeyToRemove.Len() && CurrentKey.Left(LayoutKeyToRemove.Len()) == LayoutKeyToRemove)
328             Вызывает OutRemovedOlderLayoutVersions.Emplace(std::move(CurrentKey))
332         Перебор — for (const FString& KeyToRemove : OutRemovedOlderLayoutVersions)
334           Если (GConfig->RemoveKey(GetEditorLayoutsSectionName(), *KeyToRemove, InConfigFileName))
336             Вызывает UE_LOGF(LogLayoutService, Warning, "While key \"%ls\" was not found, and older version exists (key \"%ls\"). This means section \"%ls\" was" " created with a previous version of UE and is no longer compatible. The old key has been removed and updated with the new one.", *LayoutNameString, *KeyToRemove, GetEditorLayoutsSectionName())
340           Иначе
342             Вызывает UE_LOGF(LogLayoutService, Warning, "Could not remove old layout key %ls because it exists in the fallback section %ls instead of the current section %ls", *KeyToRemove, DefaultEditorLayoutsSectionName, GetEditorLayoutsSectionName())
350 Возвращает InDefaultLayout
```

<a id="sym-1554994"></a>

## FLayoutSaveRestore::SaveSectionToConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 353 · function

```
void FLayoutSaveRestore::SaveSectionToConfig(const FString & InConfigFileName,const FString & InSectionName,const FText & InSectionValue)
```

AST · строки 353–356

```
355 Вызывает SaveSectionToConfig(InConfigFileName, InSectionName, InSectionValue.ToString())
```

<a id="sym-1554995"></a>

## FLayoutSaveRestore::SaveSectionToConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 358 · function

```
void FLayoutSaveRestore::SaveSectionToConfig(const FString & InConfigFileName,const FString & InSectionName,const FString & InSectionValue)
```

AST · строки 358–369

```
360 Вызывает GConfig->SetString(GetEditorLayoutsSectionName(), *InSectionName, *InSectionValue, InConfigFileName)
362 Объявляет — const FString JsonFileName = GetLayoutJsonFileName(InConfigFileName);
363 Объявляет — TSharedPtr<FJsonObject> JsonObject = LoadJsonFile(JsonFileName);
364 Если (JsonObject.IsValid())
366   Вызывает JsonObject->SetStringField(InSectionName, *InSectionValue)
367   Вызывает SaveJsonFile(JsonFileName, JsonObject)
```

<a id="sym-1554996"></a>

## FLayoutSaveRestore::LoadSectionFromConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 371 · function

```
FText FLayoutSaveRestore::LoadSectionFromConfig(const FString & InConfigFileName,const FString & InSectionName,const bool bIsOptional)
```

AST · строки 371–395

```
373 Объявляет — FString ValueString;
374 Объявляет — const FString JsonFileName = GetLayoutJsonFileName(InConfigFileName);
375 Объявляет — TSharedPtr<FJsonObject> JsonObject = LoadJsonFile(JsonFileName);
376 Если (JsonObject.IsValid())
379   Если (!bIsOptional || (bIsOptional && JsonObject->HasTypedField(InSectionName, EJson::String)))
382     Записывает в ValueString значение JsonObject->GetStringField(InSectionName)
386 Если (ValueString.IsEmpty())
388   Вызывает GetConfigString(*InSectionName, ValueString, InConfigFileName)
391 Объявляет — FText ValueText;
392 Вызывает FTextStringHelper::ReadFromBuffer(*ValueString, ValueText, GetEditorLayoutsSectionName())
394 Возвращает ValueText
```

<a id="sym-1554997"></a>

## FLayoutSaveRestore::DuplicateConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 397 · function

```
bool FLayoutSaveRestore::DuplicateConfig(const FString & SourceConfigFileName,const FString & TargetConfigFileName)
```

AST · строки 397–430

```
399 Объявляет — const bool bShouldReplace = true;
400 Объявляет — const bool bCopyEvenIfReadOnly = true;
401 Объявляет — const bool bCopyAttributes = false;
403 Если (IFileManager::Get().Copy(*TargetConfigFileName, *SourceConfigFileName, bShouldReplace, bCopyEvenIfReadOnly, bCopyAttributes) == COPY_Fail)
405   Возвращает false
409 Объявляет — TSharedPtr<FJsonObject> RootObject;
413 Если (TSharedPtr<FJsonObject> SourceJson = LoadJsonFile(GetLayoutJsonFileName(SourceConfigFileName)))
415   Записывает в RootObject значение SourceJson
417 Иначе
421   Объявляет — TArray<FString> SectionPairs;
422   Вызывает GetConfigSection(SectionPairs, TargetConfigFileName)
423   Записывает в RootObject значение ConvertSectionToJson(SectionPairs)
426 Объявляет — const FString TargetJsonFilename = GetLayoutJsonFileName(TargetConfigFileName);
427 Вызывает SaveJsonFile(TargetJsonFilename, RootObject)
429 Возвращает true
```

<a id="sym-1554998"></a>

## FLayoutSaveRestore::MigrateConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 432 · function

```
void FLayoutSaveRestore::MigrateConfig(const FString & OldConfigFileName,const FString & NewConfigFileName)
```

AST · строки 432–475

```
434 Объявляет — TArray<FString> OldSectionStrings;
437 Если (!GetConfigSection(OldSectionStrings, OldConfigFileName) || (OldSectionStrings.Num() == 0))
439   Завершает вызов без значения
442 Объявляет — TArray<FString> NewSectionStrings;
445 Если (!GConfig->GetSection(GetEditorLayoutsSectionName(), NewSectionStrings, NewConfigFileName) || (NewSectionStrings.Num() == 0))
447   Объявляет — FString Key, Value;
449   Перебор — for (const FString& SectionString : OldSectionStrings)
451     Если (SectionString.Split(TEXT("="), &Key, &Value))
453       Вызывает GConfig->SetString(GetEditorLayoutsSectionName(), *Key, *Value, NewConfigFileName)
459 Если (!GConfig->EmptySection(GetEditorLayoutsSectionName(), OldConfigFileName))
461   Вызывает UE_LOGF(LogLayoutService, Warning, "Could not remove old layout in %ls because it is using the fallback section %ls instead of the current section %ls. New layout file will still be created.", *OldConfigFileName, DefaultEditorLayoutsSectionName, GetEditorLayoutsSectionName())
464 Вызывает GConfig->Flush(false, OldConfigFileName)
465 Вызывает GConfig->Flush(false, NewConfigFileName)
468 Объявляет — const FString NewLayoutJsonFileName = GetLayoutJsonFileName(NewConfigFileName);
469 Объявляет — TSharedPtr<FJsonObject> JsonObject = LoadJsonFile(NewLayoutJsonFileName);
470 Если (!JsonObject.IsValid() || JsonObject->Values.Num() == 0)
472   Объявляет — TSharedPtr<FJsonObject> RootObject = ConvertSectionToJson(OldSectionStrings);
473   Вызывает SaveJsonFile(NewLayoutJsonFileName, RootObject)
```

<a id="sym-1554999"></a>

## FLayoutSaveRestore::IsValidConfig

Source/Runtime/Slate/Private/Framework/Docking/LayoutService.cpp, строка 478 · function

```
bool FLayoutSaveRestore::IsValidConfig(const FString & InConfigFileName,bool bAllowFallback)
```

AST · строки 478–491

```
480 Если (GConfig->DoesSectionExist(GetEditorLayoutsSectionName(), *InConfigFileName))
482   Возвращает true
484 Иначе
484   Если (bAllowFallback && GConfig->DoesSectionExist(DefaultEditorLayoutsSectionName, *InConfigFileName))
486     Возвращает true
489 Объявляет — const FString JsonFileName = GetLayoutJsonFileName(InConfigFileName);
490 Возвращает IFileManager::Get().FileExists(*JsonFileName)
```

<a id="sym-1555000"></a>

## UE::Slate::Private::SetAreaNodeWindowPlacementValues

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 19 · function

```
void UE::Slate::Private::SetAreaNodeWindowPlacementValues(TSharedPtr<FTabManager::FArea> & AreaToSet,const SWindow & InWindow)
```

AST · строки 19–54

```
21 Объявляет — bool bIsWindowMaximized = InWindow.IsWindowMaximized();
22 Объявляет — FSlateRect WindowRect;
23 Если (bIsWindowMaximized || InWindow.IsWindowMinimized() || !InWindow.IsVisible())
26   Записывает в WindowRect значение InWindow.GetNonMaximizedRectInScreen()
28 Иначе
30   Записывает в WindowRect значение InWindow.GetRectInScreen()
35 Если (!InWindow.HasOSWindowBorder())
37   Объявляет — const FMargin WindowBorder = InWindow.GetWindowBorderSize();
38   Обновляет WindowRect.Right операцией -= с WindowBorder.Left + WindowBorder.Right
39   Обновляет WindowRect.Bottom операцией -= с WindowBorder.Top + WindowBorder.Bottom
43 Объявляет — float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowRect.Left, WindowRect.Top);
45 Если (AreaToSet)
47   Вызывает AreaToSet->SetWindowSize(WindowRect.GetSize() / DPIScale)
49 Иначе
51   Записывает в AreaToSet значение FTabManager::NewArea(WindowRect.GetSize() / DPIScale)
53 Вызывает AreaToSet->SetWindow(FVector2D(WindowRect.Left, WindowRect.Top) / DPIScale, bIsWindowMaximized)
```

