# Записи 30001–31000

[По модулям](README.md) · [Предыдущий том](symbols-0030.md) · [Следующий том](symbols-0032.md)

<a id="sym-30001"></a>

## FACLDatabaseCompressedAnimData::GetCompressedTracks

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 40 · function

```
const acl::compressed_tracks * FACLDatabaseCompressedAnimData::GetCompressedTracks() const
```

AST · строки 40–40

```
40 Возвращает acl::make_compressed_tracks(CompressedByteStream.GetData())
```

<a id="sym-30002"></a>

## FACLDatabaseCompressedAnimData::SerializeCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 48 · prototype

```
void FACLDatabaseCompressedAnimData::SerializeCompressedData(UObject * DataOwner,FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-30003"></a>

## FACLDatabaseCompressedAnimData::Bind

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 49 · prototype

```
void FACLDatabaseCompressedAnimData::Bind(const TArrayView<uint8> BulkData)
```

[Разбор связанной реализации](symbols-0031.md#sym-30143)

<a id="sym-30004"></a>

## FACLDatabaseCompressedAnimData::GetApproxCompressedSize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 50 · prototype

```
int64 FACLDatabaseCompressedAnimData::GetApproxCompressedSize() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30145)

<a id="sym-30005"></a>

## FACLDatabaseCompressedAnimData::IsValid

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 51 · prototype

```
bool FACLDatabaseCompressedAnimData::IsValid() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30146)

<a id="sym-30006"></a>

## UAnimBoneCompressionCodec_ACLDatabase::GetPreloadDependencies

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 75 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0031.md#sym-30149)

Комментарий исходника

```

UObject
```

<a id="sym-30007"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PreSave

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 76 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0031.md#sym-30150)

<a id="sym-30008"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 79 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30153)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-30009"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PostCompression

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 82 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::PostCompression(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30151)

Комментарий исходника

```
UAnimBoneCompressionCodec_ACLBase implementation
```

<a id="sym-30010"></a>

## UAnimBoneCompressionCodec_ACLDatabase::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 83 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30152)

<a id="sym-30011"></a>

## UAnimBoneCompressionCodec_ACLDatabase::GetOptimizationTargets

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 84 · function

```
TArray<class USkeletalMesh * > UAnimBoneCompressionCodec_ACLDatabase::GetOptimizationTargets() const
```

AST · строки 84–84

```
84 Возвращает OptimizationTargets
```

<a id="sym-30012"></a>

## UAnimBoneCompressionCodec_ACLDatabase::AllocateAnimData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 88 · prototype

```
TUniquePtr<ICompressedAnimData> UAnimBoneCompressionCodec_ACLDatabase::AllocateAnimData() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30154)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-30013"></a>

## UAnimBoneCompressionCodec_ACLDatabase::ByteSwapIn

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 89 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30155)

<a id="sym-30014"></a>

## UAnimBoneCompressionCodec_ACLDatabase::ByteSwapOut

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 90 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30156)

<a id="sym-30015"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 91 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30157)

<a id="sym-30016"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 92 · prototype

```
void UAnimBoneCompressionCodec_ACLDatabase::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30159)

<a id="sym-30017"></a>

## UAnimBoneCompressionCodec_ACLSafe::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLSafe.h, строка 19 · prototype

```
void UAnimBoneCompressionCodec_ACLSafe::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30163)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-30018"></a>

## UAnimBoneCompressionCodec_ACLSafe::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLSafe.h, строка 22 · prototype

```
void UAnimBoneCompressionCodec_ACLSafe::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30162)

Комментарий исходника

```
UAnimBoneCompressionCodec_ACLBase implementation
```

<a id="sym-30019"></a>

## UAnimBoneCompressionCodec_ACLSafe::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLSafe.h, строка 26 · prototype

```
void UAnimBoneCompressionCodec_ACLSafe::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30164)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-30020"></a>

## UAnimBoneCompressionCodec_ACLSafe::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLSafe.h, строка 27 · prototype

```
void UAnimBoneCompressionCodec_ACLSafe::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30165)

<a id="sym-30021"></a>

## UAnimCurveCompressionCodec_ACL::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 34 · prototype

```
void UAnimCurveCompressionCodec_ACL::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30167)

Комментарий исходника

```

UAnimCurveCompressionCodec implementation
```

<a id="sym-30022"></a>

## UAnimCurveCompressionCodec_ACL::Compress

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 35 · prototype

```
bool UAnimCurveCompressionCodec_ACL::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

[Разбор связанной реализации](symbols-0031.md#sym-30170)

<a id="sym-30023"></a>

## UAnimCurveCompressionCodec_ACL::EstimateCompressionMemoryUsage

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 36 · prototype

```
int64 UAnimCurveCompressionCodec_ACL::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30171)

<a id="sym-30024"></a>

## UAnimCurveCompressionCodec_ACL::ValidateCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 40 · prototype

```
bool UAnimCurveCompressionCodec_ACL::ValidateCompressedData(UObject * DataOwner,const FCompressedAnimSequence & AnimSeq) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30172)

Комментарий исходника

```
UAnimCurveCompressionCodec implementation
```

<a id="sym-30025"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurves

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 41 · prototype

```
void UAnimCurveCompressionCodec_ACL::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30177)

<a id="sym-30026"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurve

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimCurveCompressionCodec_ACL.h, строка 42 · prototype

```
float UAnimCurveCompressionCodec_ACL::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30182)

<a id="sym-30027"></a>

## UAnimationCompressionLibraryDatabase::PostEditChangeProperty

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 163 · prototype

```
void UAnimationCompressionLibraryDatabase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0031.md#sym-30185)

Комментарий исходника

```

UObject implementation
```

<a id="sym-30028"></a>

## UAnimationCompressionLibraryDatabase::PreSave

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 164 · prototype

```
void UAnimationCompressionLibraryDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0031.md#sym-30186)

<a id="sym-30029"></a>

## UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 167 · prototype

```
bool UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList()
```

[Разбор связанной реализации](symbols-0031.md#sym-30192)

Комментарий исходника

```
Updates the internal list of anim sequences that reference this database. Returns whether or not anything changed.
```

<a id="sym-30030"></a>

## UAnimationCompressionLibraryDatabase::BeginDestroy

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 172 · prototype

```
void UAnimationCompressionLibraryDatabase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0031.md#sym-30195)

Комментарий исходника

```
UObject implementation
```

<a id="sym-30031"></a>

## UAnimationCompressionLibraryDatabase::PostLoad

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 173 · prototype

```
void UAnimationCompressionLibraryDatabase::PostLoad()
```

[Разбор связанной реализации](symbols-0031.md#sym-30196)

<a id="sym-30032"></a>

## UAnimationCompressionLibraryDatabase::Serialize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 174 · prototype

```
void UAnimationCompressionLibraryDatabase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30197)

<a id="sym-30033"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 177 · prototype

```
void UAnimationCompressionLibraryDatabase::SetVisualFidelity(ACLVisualFidelity VisualFidelity)
```

[Разбор связанной реализации](symbols-0031.md#sym-30198)

Комментарий исходника

```
Initiate a latent database change in visual fidelity by streaming in/out as necessary.
```

<a id="sym-30034"></a>

## UAnimationCompressionLibraryDatabase::GetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 180 · function

```
ACLVisualFidelity UAnimationCompressionLibraryDatabase::GetVisualFidelity() const
```

AST · строки 180–180

```
180 Возвращает CurrentVisualFidelity
```

<a id="sym-30035"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 184 · prototype

```
void UAnimationCompressionLibraryDatabase::SetVisualFidelity(UObject * WorldContextObject,FLatentActionInfo LatentInfo,UAnimationCompressionLibraryDatabase * DatabaseAsset,ACLVisualFidelityChangeResult & Result,ACLVisualFidelity VisualFidelity=ACLVisualFidelity::Highest)
```

[Разбор связанной реализации](symbols-0031.md#sym-30210)

Комментарий исходника

```
Initiate a latent database change in quality by streaming in/out as necessary.
```

<a id="sym-30036"></a>

## UAnimationCompressionLibraryDatabase::GetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 187 · prototype

```
ACLVisualFidelity UAnimationCompressionLibraryDatabase::GetVisualFidelity(UAnimationCompressionLibraryDatabase * DatabaseAsset)
```

[Разбор связанной реализации](symbols-0031.md#sym-30211)

<a id="sym-30037"></a>

## UAnimationCompressionLibraryDatabase::BuildDatabase

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 192 · prototype

```
void UAnimationCompressionLibraryDatabase::BuildDatabase(TArray<uint8> & OutCompressedBytes,TArray<uint64> & OutAnimSequenceMappings,TArray<uint8> & OutBulkData,bool bStripLowestTier=false)
```

[Разбор связанной реализации](symbols-0031.md#sym-30187)

Комментарий исходника

```
Builds our database and its related mappings as well as the new anim sequence data.
```

<a id="sym-30038"></a>

## UAnimationCompressionLibraryDatabase::UpdatePreviewState

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 195 · prototype

```
void UAnimationCompressionLibraryDatabase::UpdatePreviewState(bool bBuildDatabase)
```

[Разбор связанной реализации](symbols-0031.md#sym-30191)

Комментарий исходника

```
Updates the internal preview state and optionally builds the database when requested.
```

<a id="sym-30039"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 199 · prototype

```
uint32 UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl(ACLVisualFidelity VisualFidelity,ACLVisualFidelityChangeResult * OutResult)
```

[Разбор связанной реализации](symbols-0031.md#sym-30199)

Комментарий исходника

```
Shared implementation between C++ and blueprint interfaces. Returns the request ID necessary to abort or ~0 if no change is required.
```

<a id="sym-30040"></a>

## UAnimationCompressionLibraryDatabase::CancelVisualFidelityRequestImpl

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 202 · prototype

```
void UAnimationCompressionLibraryDatabase::CancelVisualFidelityRequestImpl(uint32 RequestID)
```

[Разбор связанной реализации](symbols-0031.md#sym-30201)

Комментарий исходника

```
Cancels an ongoing visual fidelity request. Only supported if the request hasn't completed. Will not update the ACLVisualFidelityChangeResult of the request.
```

<a id="sym-30041"></a>

## UAnimationCompressionLibraryDatabase::UpdateVisualFidelityTicker

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimationCompressionLibraryDatabase.h, строка 205 · prototype

```
bool UAnimationCompressionLibraryDatabase::UpdateVisualFidelityTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0031.md#sym-30204)

Комментарий исходника

```
Core ticker update function to update our visual fidelity state.
```

<a id="sym-30042"></a>

## get_rounding_policy

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 19 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END acl::sample_rounding_policy get_rounding_policy(EAnimInterpolationType InterpType)
```

AST · строки 19–19

```
19 Возвращает InterpType == EAnimInterpolationType::Step ? acl::sample_rounding_policy::floor : acl::sample_rounding_policy::none
```

<a id="sym-30043"></a>

## FACLTransform::SetRotationRaw

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 29 · function

```
void RTM_SIMD_CALL FACLTransform::SetRotationRaw(rtm::quatf_arg0 Rotation_)
```

AST · строки 29–38

```
31 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
32   Записывает в Rotation значение Rotation_
33   Ветка препроцессора — #else
34     Объявляет — FQuat4f T;
35     Вызывает rtm::quat_store(Rotation_, &T.X)
36     Записывает в Rotation значение (FQuat)T
```

<a id="sym-30044"></a>

## FACLTransform::SetTranslationRaw

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 40 · function

```
void RTM_SIMD_CALL FACLTransform::SetTranslationRaw(rtm::vector4f_arg0 Translation_)
```

AST · строки 40–49

```
42 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
43   Записывает в Translation значение VectorSet_W0(Translation_)
44   Ветка препроцессора — #else
45     Объявляет — FVector3f T;
46     Вызывает rtm::vector_store3(Translation_, &T.X)
47     Записывает в Translation значение (FVector)T
```

<a id="sym-30045"></a>

## FACLTransform::SetScale3DRaw

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 51 · function

```
void RTM_SIMD_CALL FACLTransform::SetScale3DRaw(rtm::vector4f_arg0 Scale_)
```

AST · строки 51–60

```
53 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
54   Записывает в Scale3D значение VectorSet_W0(Scale_)
55   Ветка препроцессора — #else
56     Объявляет — FVector3f S;
57     Вызывает rtm::vector_store3(Scale_, &S.X)
58     Записывает в Scale3D значение (FVector)S
```

<a id="sym-30046"></a>

## FUEOutputWriter::FUEOutputWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 91 · function

```
FUEOutputWriter::FUEOutputWriter(const FAtomIndices * TrackToAtomsMap_,TArrayView<FTransform> & Atoms_)
```

AST · строки 91–96

```
92 Инициализирует — : RefPoses(nullptr) , TrackToBoneMapping(nullptr) , TrackToAtomsMap(TrackToAtomsMap_) , Atoms(static_cast<FACLTransform*>(Atoms_.GetData()))
96 Пустое тело функции.
```

<a id="sym-30047"></a>

## FUEOutputWriter::FUEOutputWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 98 · function

```
FUEOutputWriter::FUEOutputWriter(const TArrayView<const FTransform> & RefPoses_,const TArrayView<const FTrackToSkeletonMap> & TrackToSkeletonMap,const FAtomIndices * TrackToAtomsMap_,TArrayView<FTransform> & Atoms_)
```

AST · строки 98–103

```
99 Инициализирует — : RefPoses(RefPoses_.GetData()) , TrackToBoneMapping(TrackToSkeletonMap.GetData()) , TrackToAtomsMap(TrackToAtomsMap_) , Atoms(static_cast<FACLTransform*>(Atoms_.GetData()))
103 Пустое тело функции.
```

<a id="sym-30048"></a>

## FUEOutputWriter::skip_track_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 109 · function

```
bool FUEOutputWriter::skip_track_rotation(uint32_t BoneIndex) const
```

AST · строки 109–109

```
109 Возвращает TrackToAtomsMap[BoneIndex].Rotation == 0xFFFF
```

<a id="sym-30049"></a>

## FUEOutputWriter::skip_track_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 110 · function

```
bool FUEOutputWriter::skip_track_translation(uint32_t BoneIndex) const
```

AST · строки 110–110

```
110 Возвращает TrackToAtomsMap[BoneIndex].Translation == 0xFFFF
```

<a id="sym-30050"></a>

## FUEOutputWriter::skip_track_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 111 · function

```
bool FUEOutputWriter::skip_track_scale(uint32_t BoneIndex) const
```

AST · строки 111–111

```
111 Возвращает TrackToAtomsMap[BoneIndex].Scale == 0xFFFF
```

<a id="sym-30051"></a>

## FUEOutputWriter::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 113 · function

```
acl::default_sub_track_mode FUEOutputWriter::get_default_rotation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 113–113

```
113 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30052"></a>

## FUEOutputWriter::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 114 · function

```
acl::default_sub_track_mode FUEOutputWriter::get_default_translation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 114–114

```
114 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30053"></a>

## FUEOutputWriter::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 115 · function

```
acl::default_sub_track_mode FUEOutputWriter::get_default_scale_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::legacy.

AST · строки 115–115

```
115 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::legacy
```

<a id="sym-30054"></a>

## FUEOutputWriter::get_variable_default_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 118 · function

```
rtm::quatf RTM_SIMD_CALL FUEOutputWriter::get_variable_default_rotation(uint32_t TrackIndex) const
```

AST · строки 118–121

```
120 Возвращает UEQuatToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetRotation())
```

<a id="sym-30055"></a>

## FUEOutputWriter::get_variable_default_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 123 · function

```
rtm::vector4f RTM_SIMD_CALL FUEOutputWriter::get_variable_default_translation(uint32_t TrackIndex) const
```

AST · строки 123–126

```
125 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetTranslation())
```

<a id="sym-30056"></a>

## FUEOutputWriter::get_variable_default_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 128 · function

```
rtm::vector4f RTM_SIMD_CALL FUEOutputWriter::get_variable_default_scale(uint32_t TrackIndex) const
```

AST · строки 128–131

```
130 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetScale3D())
```

<a id="sym-30057"></a>

## FUEOutputWriter::write_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 135 · function

```
void RTM_SIMD_CALL FUEOutputWriter::write_rotation(uint32_t BoneIndex,rtm::quatf_arg0 Rotation)
```

AST · строки 135–141

```
137 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Rotation;
139 Объявляет — FACLTransform& BoneAtom = Atoms[AtomIndex];
140 Вызывает BoneAtom.SetRotationRaw(Rotation)
```

<a id="sym-30058"></a>

## FUEOutputWriter::write_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 145 · function

```
void RTM_SIMD_CALL FUEOutputWriter::write_translation(uint32_t BoneIndex,rtm::vector4f_arg0 Translation)
```

AST · строки 145–151

```
147 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Translation;
149 Объявляет — FACLTransform& BoneAtom = Atoms[AtomIndex];
150 Вызывает BoneAtom.SetTranslationRaw(Translation)
```

<a id="sym-30059"></a>

## FUEOutputWriter::write_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 155 · function

```
void RTM_SIMD_CALL FUEOutputWriter::write_scale(uint32_t BoneIndex,rtm::vector4f_arg0 Scale)
```

AST · строки 155–161

```
157 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Scale;
159 Объявляет — FACLTransform& BoneAtom = Atoms[AtomIndex];
160 Вызывает BoneAtom.SetScale3DRaw(Scale)
```

<a id="sym-30060"></a>

## FUEOutputWriterSoA::FUEOutputWriterSoA

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 186 · function

```
FUEOutputWriterSoA::FUEOutputWriterSoA(const FAtomIndices * InTrackToAtomsMap,TArrayView<FQuat> & InRotations,TArrayView<FVector> & InTranslations,TArrayView<FVector> & InScales3D)
```

AST · строки 186–197

```
191 Инициализирует — : RefPoses(nullptr) , TrackToBoneMapping(nullptr) , TrackToAtomsMap(InTrackToAtomsMap) , Rotations(InRotations.GetData()) , Translations(InTranslations.GetData()) , Scales3D(InScales3D.GetData())
197 Пустое тело функции.
```

<a id="sym-30061"></a>

## FUEOutputWriterSoA::FUEOutputWriterSoA

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 199 · function

```
FUEOutputWriterSoA::FUEOutputWriterSoA(const TArrayView<const FTransform> & InRefPoses,const TArrayView<const FTrackToSkeletonMap> & TrackToSkeletonMap,const FAtomIndices * InTrackToAtomsMap,TArrayView<FQuat> & InRotations,TArrayView<FVector> & InTranslations,TArrayView<FVector> & InScales3D)
```

AST · строки 199–212

```
206 Инициализирует — : RefPoses(InRefPoses.GetData()) , TrackToBoneMapping(TrackToSkeletonMap.GetData()) , TrackToAtomsMap(InTrackToAtomsMap) , Rotations(InRotations.GetData()) , Translations(InTranslations.GetData()) , Scales3D(InScales3D.GetData())
212 Пустое тело функции.
```

<a id="sym-30062"></a>

## FUEOutputWriterSoA::skip_track_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 218 · function

```
bool FUEOutputWriterSoA::skip_track_rotation(uint32_t BoneIndex) const
```

AST · строки 218–218

```
218 Возвращает TrackToAtomsMap[BoneIndex].Rotation == 0xFFFF
```

<a id="sym-30063"></a>

## FUEOutputWriterSoA::skip_track_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 219 · function

```
bool FUEOutputWriterSoA::skip_track_translation(uint32_t BoneIndex) const
```

AST · строки 219–219

```
219 Возвращает TrackToAtomsMap[BoneIndex].Translation == 0xFFFF
```

<a id="sym-30064"></a>

## FUEOutputWriterSoA::skip_track_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 220 · function

```
bool FUEOutputWriterSoA::skip_track_scale(uint32_t BoneIndex) const
```

AST · строки 220–220

```
220 Возвращает TrackToAtomsMap[BoneIndex].Scale == 0xFFFF
```

<a id="sym-30065"></a>

## FUEOutputWriterSoA::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 222 · function

```
acl::default_sub_track_mode FUEOutputWriterSoA::get_default_rotation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 222–222

```
222 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30066"></a>

## FUEOutputWriterSoA::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 223 · function

```
acl::default_sub_track_mode FUEOutputWriterSoA::get_default_translation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 223–223

```
223 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30067"></a>

## FUEOutputWriterSoA::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 224 · function

```
acl::default_sub_track_mode FUEOutputWriterSoA::get_default_scale_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::legacy.

AST · строки 224–224

```
224 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::legacy
```

<a id="sym-30068"></a>

## FUEOutputWriterSoA::get_variable_default_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 227 · function

```
rtm::quatf RTM_SIMD_CALL FUEOutputWriterSoA::get_variable_default_rotation(uint32_t TrackIndex) const
```

AST · строки 227–230

```
229 Возвращает UEQuatToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetRotation())
```

<a id="sym-30069"></a>

## FUEOutputWriterSoA::get_variable_default_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 232 · function

```
rtm::vector4f RTM_SIMD_CALL FUEOutputWriterSoA::get_variable_default_translation(uint32_t TrackIndex) const
```

AST · строки 232–235

```
234 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetTranslation())
```

<a id="sym-30070"></a>

## FUEOutputWriterSoA::get_variable_default_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 237 · function

```
rtm::vector4f RTM_SIMD_CALL FUEOutputWriterSoA::get_variable_default_scale(uint32_t TrackIndex) const
```

AST · строки 237–240

```
239 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetScale3D())
```

<a id="sym-30071"></a>

## FUEOutputWriterSoA::write_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 244 · function

```
void RTM_SIMD_CALL FUEOutputWriterSoA::write_rotation(uint32_t BoneIndex,rtm::quatf_arg0 Rotation)
```

AST · строки 244–250

```
246 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Rotation;
248 Объявляет — FQuat& OutRotation = Rotations[AtomIndex];
249 Записывает в OutRotation значение (FQuat)ACLQuatToUE(Rotation)
```

<a id="sym-30072"></a>

## FUEOutputWriterSoA::write_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 254 · function

```
void RTM_SIMD_CALL FUEOutputWriterSoA::write_translation(uint32_t BoneIndex,rtm::vector4f_arg0 Translation)
```

AST · строки 254–260

```
256 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Translation;
258 Объявляет — FVector& OutTranslation = Translations[AtomIndex];
259 Записывает в OutTranslation значение (FVector)ACLVector3ToUE(Translation)
```

<a id="sym-30073"></a>

## FUEOutputWriterSoA::write_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 264 · function

```
void RTM_SIMD_CALL FUEOutputWriterSoA::write_scale(uint32_t BoneIndex,rtm::vector4f_arg0 Scale)
```

AST · строки 264–270

```
266 Объявляет — const uint32 AtomIndex = TrackToAtomsMap[BoneIndex].Scale;
268 Объявляет — FVector& OutScale = Scales3D[AtomIndex];
269 Записывает в OutScale значение (FVector)ACLVector3ToUE(Scale)
```

<a id="sym-30074"></a>

## UEOutputTrackWriter::UEOutputTrackWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 288 · function

```
UEOutputTrackWriter::UEOutputTrackWriter(FTransform & Atom_)
```

AST · строки 288–292

```
289 Инициализирует — : RefPoses(nullptr) , TrackToBoneMapping(nullptr) , Atom(static_cast<FACLTransform&>(Atom_))
292 Пустое тело функции.
```

<a id="sym-30075"></a>

## UEOutputTrackWriter::UEOutputTrackWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 294 · function

```
UEOutputTrackWriter::UEOutputTrackWriter(const TArrayView<const FTransform> & RefPoses_,const TArrayView<const FTrackToSkeletonMap> & TrackToSkeletonMap,FTransform & Atom_)
```

AST · строки 294–298

```
295 Инициализирует — : RefPoses(RefPoses_.GetData()) , TrackToBoneMapping(TrackToSkeletonMap.GetData()) , Atom(static_cast<FACLTransform&>(Atom_))
298 Пустое тело функции.
```

<a id="sym-30076"></a>

## UEOutputTrackWriter::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 310 · function

```
acl::default_sub_track_mode UEOutputTrackWriter::get_default_rotation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 310–310

```
310 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30077"></a>

## UEOutputTrackWriter::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 311 · function

```
acl::default_sub_track_mode UEOutputTrackWriter::get_default_translation_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::constant.

AST · строки 311–311

```
311 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::constant
```

<a id="sym-30078"></a>

## UEOutputTrackWriter::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 312 · function

```
acl::default_sub_track_mode UEOutputTrackWriter::get_default_scale_mode()
```

Выбирает возвращаемое выражение по условию bUseBindPose. При истинном условии вычисляется acl::default_sub_track_mode::variable, при ложном — acl::default_sub_track_mode::legacy.

AST · строки 312–312

```
312 Возвращает bUseBindPose ? acl::default_sub_track_mode::variable : acl::default_sub_track_mode::legacy
```

<a id="sym-30079"></a>

## UEOutputTrackWriter::get_variable_default_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 315 · function

```
rtm::quatf RTM_SIMD_CALL UEOutputTrackWriter::get_variable_default_rotation(uint32_t TrackIndex) const
```

AST · строки 315–318

```
317 Возвращает UEQuatToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetRotation())
```

<a id="sym-30080"></a>

## UEOutputTrackWriter::get_variable_default_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 320 · function

```
rtm::vector4f RTM_SIMD_CALL UEOutputTrackWriter::get_variable_default_translation(uint32_t TrackIndex) const
```

AST · строки 320–323

```
322 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetTranslation())
```

<a id="sym-30081"></a>

## UEOutputTrackWriter::get_variable_default_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 325 · function

```
rtm::vector4f RTM_SIMD_CALL UEOutputTrackWriter::get_variable_default_scale(uint32_t TrackIndex) const
```

AST · строки 325–328

```
327 Возвращает UEVector3ToACL(RefPoses[TrackToBoneMapping[TrackIndex].BoneTreeIndex].GetScale3D())
```

<a id="sym-30082"></a>

## UEOutputTrackWriter::write_rotation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 332 · function

```
void RTM_SIMD_CALL UEOutputTrackWriter::write_rotation(uint32_t BoneIndex,rtm::quatf_arg0 Rotation)
```

Передаёт управление Atom.SetRotationRaw с аргументами Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Atom.SetRotationRaw(Rotation)
```

<a id="sym-30083"></a>

## UEOutputTrackWriter::write_translation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 339 · function

```
void RTM_SIMD_CALL UEOutputTrackWriter::write_translation(uint32_t BoneIndex,rtm::vector4f_arg0 Translation)
```

Передаёт управление Atom.SetTranslationRaw с аргументами Translation. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает Atom.SetTranslationRaw(Translation)
```

<a id="sym-30084"></a>

## UEOutputTrackWriter::write_scale

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 346 · function

```
void RTM_SIMD_CALL UEOutputTrackWriter::write_scale(uint32_t BoneIndex,rtm::vector4f_arg0 Scale)
```

Передаёт управление Atom.SetScale3DRaw с аргументами Scale. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Atom.SetScale3DRaw(Scale)
```

<a id="sym-30085"></a>

## DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 353 · function

```
void DecompressBone(FAnimSequenceDecompressionContext & DecompContext,ACLContextType & ACLContext,int32 TrackIndex,FTransform & OutAtom)
```

AST · строки 353–385

```
355 Объявляет — const float Time = DecompContext.GetEvaluationTime();
357 Вызывает ACLContext.seek(Time, get_rounding_policy(DecompContext.Interpolation))
359 Объявляет — const acl::compressed_tracks* CompressedClipData = ACLContext.get_compressed_tracks();
363 Если (CompressedClipData->get_default_scale() != 0)
368   Объявляет — constexpr bool bUseBindPose = true;
370   Вызывает checkf(DecompContext.GetRefLocalPoses().Num() > 0, TEXT("Reference pose must be provided in the FAnimSequenceDecompressionContext constructor to use bind pose stripping"))
371   Вызывает checkf(DecompContext.GetTrackToSkeletonMap().Num() > 0, TEXT("TrackToSkeletonMap must be provided in the FAnimSequenceDecompressionContext constructor to use bind pose stripping"))
373   Объявляет — UEOutputTrackWriter<bUseBindPose> Writer(DecompContext.GetRefLocalPoses(), DecompContext.GetTrackToSkeletonMap(), OutAtom);
374   Вызывает ACLContext.decompress_track(TrackIndex, Writer)
376 Иначе
380   Объявляет — constexpr bool bUseBindPose = false;
382   Объявляет — UEOutputTrackWriter<bUseBindPose> Writer(OutAtom);
383   Вызывает ACLContext.decompress_track(TrackIndex, Writer)
```

<a id="sym-30086"></a>

## DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 388 · function

```
void DecompressPose(FAnimSequenceDecompressionContext & DecompContext,ACLContextType & ACLContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms)
```

AST · строки 388–493

```
392 Объявляет — const float Time = DecompContext.GetEvaluationTime();
395 Вызывает ACLContext.seek(Time, get_rounding_policy(DecompContext.Interpolation))
397 Объявляет — const acl::compressed_tracks* CompressedClipData = ACLContext.get_compressed_tracks();
398 Объявляет — const int32 ACLBoneCount = CompressedClipData->get_num_tracks();
401 Объявляет — FAtomIndices* TrackToAtomsMap = new(FMemStack::Get()) FAtomIndices[ACLBoneCount];
402 Вызывает FMemory::Memset(TrackToAtomsMap, 0xFF, sizeof(FAtomIndices) * ACLBoneCount)
414 Ветка препроцессора — #if DO_CHECK
415   Объявляет — int32 MinAtomIndex = OutAtoms.Num();
416   Объявляет — int32 MaxAtomIndex = -1;
417   Объявляет — int32 MinTrackIndex = INT_MAX;
418   Объявляет — int32 MaxTrackIndex = -1;
421 Перебор — for (const BoneTrackPair& Pair : RotationPairs)
423   Записывает в TrackToAtomsMap[Pair.TrackIndex].Rotation значение (uint16)Pair.AtomIndex
425   Ветка препроцессора — #if DO_CHECK
426     Записывает в MinAtomIndex значение FMath::Min(MinAtomIndex, Pair.AtomIndex)
427     Записывает в MaxAtomIndex значение FMath::Max(MaxAtomIndex, Pair.AtomIndex)
428     Записывает в MinTrackIndex значение FMath::Min(MinTrackIndex, Pair.TrackIndex)
429     Записывает в MaxTrackIndex значение FMath::Max(MaxTrackIndex, Pair.TrackIndex)
433 Перебор — for (const BoneTrackPair& Pair : TranslationPairs)
435   Записывает в TrackToAtomsMap[Pair.TrackIndex].Translation значение (uint16)Pair.AtomIndex
437   Ветка препроцессора — #if DO_CHECK
438     Записывает в MinAtomIndex значение FMath::Min(MinAtomIndex, Pair.AtomIndex)
439     Записывает в MaxAtomIndex значение FMath::Max(MaxAtomIndex, Pair.AtomIndex)
440     Записывает в MinTrackIndex значение FMath::Min(MinTrackIndex, Pair.TrackIndex)
441     Записывает в MaxTrackIndex значение FMath::Max(MaxTrackIndex, Pair.TrackIndex)
445 Объявляет — const acl::acl_impl::tracks_header& TracksHeader = acl::acl_impl::get_tracks_header(*CompressedClipData);
446 Если (TracksHeader.get_has_scale())
448   Перебор — for (const BoneTrackPair& Pair : ScalePairs)
450     Записывает в TrackToAtomsMap[Pair.TrackIndex].Scale значение (uint16)Pair.AtomIndex
452     Ветка препроцессора — #if DO_CHECK
453       Записывает в MinAtomIndex значение FMath::Min(MinAtomIndex, Pair.AtomIndex)
454       Записывает в MaxAtomIndex значение FMath::Max(MaxAtomIndex, Pair.AtomIndex)
455       Записывает в MinTrackIndex значение FMath::Min(MinTrackIndex, Pair.TrackIndex)
456       Записывает в MaxTrackIndex значение FMath::Max(MaxTrackIndex, Pair.TrackIndex)
461 Ветка препроцессора — #if DO_CHECK
463   Вызывает checkf(OutAtoms.IsValidIndex(MinAtomIndex), TEXT("Invalid atom index: %d"), MinAtomIndex)
464   Вызывает checkf(OutAtoms.IsValidIndex(MaxAtomIndex), TEXT("Invalid atom index: %d"), MaxAtomIndex)
465   Вызывает checkf(MinTrackIndex >= 0, TEXT("Invalid track index: %d"), MinTrackIndex)
466   Вызывает checkf(MaxTrackIndex < ACLBoneCount, TEXT("Invalid track index: %d"), MaxTrackIndex)
474 Если (CompressedClipData->get_default_scale() != 0)
479   Объявляет — constexpr bool bUseBindPose = true;
481   Объявляет — FUEOutputWriter<bUseBindPose> PoseWriter(DecompContext.GetRefLocalPoses(), DecompContext.GetTrackToSkeletonMap(), TrackToAtomsMap, OutAtoms);
482   Вызывает ACLContext.decompress_tracks(PoseWriter)
484 Иначе
488   Объявляет — constexpr bool bUseBindPose = false;
490   Объявляет — FUEOutputWriter<bUseBindPose> PoseWriter(TrackToAtomsMap, OutAtoms);
491   Вызывает ACLContext.decompress_tracks(PoseWriter)
```

<a id="sym-30087"></a>

## DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLDecompressionImpl.h, строка 496 · function

```
void DecompressPose(const FAnimSequenceDecompressionContext & DecompContext,ACLContextType & ACLContext,const UE::Anim::FAnimPoseDecompressionData & DecompressionData)
```

AST · строки 496–566

```
501 Объявляет — const float Time = DecompContext.GetEvaluationTime();
504 Вызывает ACLContext.seek(Time, get_rounding_policy(DecompContext.Interpolation))
506 Объявляет — const acl::compressed_tracks* CompressedClipData = ACLContext.get_compressed_tracks();
507 Объявляет — const int32 TrackCount = CompressedClipData->get_num_tracks();
510 Объявляет — FAtomIndices* TrackToAtomsMap = new(FMemStack::Get()) FAtomIndices[TrackCount];
511 Вызывает FMemory::Memset(TrackToAtomsMap, 0xFF, sizeof(FAtomIndices) * TrackCount)
523 Перебор — for (const BoneTrackPair& Pair : DecompressionData.GetRotationPairs())
525   Записывает в TrackToAtomsMap[Pair.TrackIndex].Rotation значение (uint16)Pair.AtomIndex
528 Перебор — for (const BoneTrackPair& Pair : DecompressionData.GetTranslationPairs())
530   Записывает в TrackToAtomsMap[Pair.TrackIndex].Translation значение (uint16)Pair.AtomIndex
533 Объявляет — const acl::acl_impl::tracks_header& TracksHeader = acl::acl_impl::get_tracks_header(*CompressedClipData);
534 Если (TracksHeader.get_has_scale())
536   Перебор — for (const BoneTrackPair& Pair : DecompressionData.GetScalePairs())
538     Записывает в TrackToAtomsMap[Pair.TrackIndex].Scale значение (uint16)Pair.AtomIndex
547 Если (CompressedClipData->get_default_scale() != 0)
552   Объявляет — constexpr bool bUseBindPose = true;
554   Объявляет — FUEOutputWriterSoA<bUseBindPose> PoseWriter(DecompContext.GetRefLocalPoses(), DecompContext.GetTrackToSkeletonMap(), TrackToAtomsMap, DecompressionData.GetOutAtomRotations(), DecompressionData.GetOutAtomTranslations(), DecompressionData.GetOutAtomScales3D());
555   Вызывает ACLContext.decompress_tracks(PoseWriter)
557 Иначе
561   Объявляет — constexpr bool bUseBindPose = false;
563   Объявляет — FUEOutputWriterSoA<bUseBindPose> PoseWriter(TrackToAtomsMap, DecompressionData.GetOutAtomRotations(), DecompressionData.GetOutAtomTranslations(), DecompressionData.GetOutAtomScales3D());
564   Вызывает ACLContext.decompress_tracks(PoseWriter)
```

<a id="sym-30088"></a>

## GetRotationFormat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 16 · function

```
acl::rotation_format8 GetRotationFormat(ACLRotationFormat Format)
```

AST · строки 16–25

```
18 Выбор ветви — switch (Format)
20   Ветка default
21   Ветка ACLRF_Quat_128
21     Возвращает acl::rotation_format8::quatf_full
22   Ветка ACLRF_QuatDropW_96
22     Возвращает acl::rotation_format8::quatf_drop_w_full
23   Ветка ACLRF_QuatDropW_Variable
23     Возвращает acl::rotation_format8::quatf_drop_w_variable
```

<a id="sym-30089"></a>

## GetVectorFormat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 27 · function

```
acl::vector_format8 GetVectorFormat(ACLVectorFormat Format)
```

AST · строки 27–35

```
29 Выбор ветви — switch (Format)
31   Ветка default
32   Ветка ACLVF_Vector3_96
32     Возвращает acl::vector_format8::vector3f_full
33   Ветка ACLVF_Vector3_Variable
33     Возвращает acl::vector_format8::vector3f_variable
```

<a id="sym-30090"></a>

## GetCompressionLevel

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 37 · function

```
acl::compression_level8 GetCompressionLevel(ACLCompressionLevel Level)
```

AST · строки 37–49

```
39 Выбор ветви — switch (Level)
41   Ветка default
42   Ветка ACLCL_Lowest
42     Возвращает acl::compression_level8::lowest
43   Ветка ACLCL_Low
43     Возвращает acl::compression_level8::low
44   Ветка ACLCL_Medium
44     Возвращает acl::compression_level8::medium
45   Ветка ACLCL_High
45     Возвращает acl::compression_level8::high
46   Ветка ACLCL_Highest
46     Возвращает acl::compression_level8::highest
47   Ветка ACLCL_Automatic
47     Возвращает acl::compression_level8::automatic
```

<a id="sym-30091"></a>

## FindAnimationTrackIndex

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 51 · function

```
int32 FindAnimationTrackIndex(const FCompressibleAnimData & CompressibleAnimData,int32 BoneIndex)
```

AST · строки 51–65

```
53 Объявляет — const TArray<FTrackToSkeletonMap>& TrackToSkelMap = CompressibleAnimData.TrackToSkeletonMapTable;
54 Если (BoneIndex != INDEX_NONE)
56   Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackToSkelMap.Num(); ++TrackIndex)
58     Объявляет — const FTrackToSkeletonMap& TrackToSkeleton = TrackToSkelMap[TrackIndex];
59     Если (TrackToSkeleton.BoneTreeIndex == BoneIndex)
60       Возвращает TrackIndex
64 Возвращает INDEX_NONE
```

<a id="sym-30092"></a>

## IsAdditiveBakedIntoRaw

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 67 · function

```
bool IsAdditiveBakedIntoRaw(const FCompressibleAnimData & CompressibleAnimData)
```

AST · строки 67–85

```
69 Если (!CompressibleAnimData.bIsValidAdditive)
71   Возвращает true
74 Если (CompressibleAnimData.RawAnimationData.Num() == 0)
76   Возвращает true
79 Если (CompressibleAnimData.AdditiveBaseAnimationData.Num() != 0)
81   Возвращает true
84 Возвращает false
```

<a id="sym-30093"></a>

## GetMappedUETracks

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 88 · function

```
TBitArray<> GetMappedUETracks(const FCompressibleAnimData & CompressibleAnimData)
```

AST · строки 88–107

```
90 Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
91 Объявляет — const int32 NumUETracks = CompressibleAnimData.TrackToSkeletonMapTable.Num();
93 Объявляет — TBitArray<> MappedUETracks(false, NumUETracks);
95 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
97   Объявляет — const int32 UETrackIndex = FindAnimationTrackIndex(CompressibleAnimData, BoneIndex);
99   Если (UETrackIndex >= 0)
102     Записывает в MappedUETracks[UETrackIndex] значение true
106 Возвращает MappedUETracks
```

<a id="sym-30094"></a>

## BuildACLTransformTrackArray

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 109 · function

```
acl::track_array_qvvf BuildACLTransformTrackArray(ACLAllocator & AllocatorImpl,const FCompressibleAnimData & CompressibleAnimData,float DefaultVirtualVertexDistance,float SafeVirtualVertexDistance,bool bBuildAdditiveBase,ACLPhantomTrackMode PhantomTrackMode)
```

AST · строки 109–307

```
113 Объявляет — const bool bIsAdditive = bBuildAdditiveBase ? false : CompressibleAnimData.bIsValidAdditive;
114 Объявляет — const bool bIsAdditiveBakedIntoRaw = IsAdditiveBakedIntoRaw(CompressibleAnimData);
115 Вызывает check(!bIsAdditive || bIsAdditiveBakedIntoRaw)
116 Если (bIsAdditive && !bIsAdditiveBakedIntoRaw)
118   Вызывает UE_LOGF(LogAnimationCompression, Fatal, "Animation sequence is additive but it is not baked into the raw data, this is not supported. [%ls]", *CompressibleAnimData.FullName)
119   Возвращает acl::track_array_qvvf()
133 Объявляет — const TArray<FRawAnimSequenceTrack>& RawTracks = bBuildAdditiveBase ? CompressibleAnimData.AdditiveBaseAnimationData : CompressibleAnimData.RawAnimationData;
134 Объявляет — const uint32 NumSamples = GetNumSamples(CompressibleAnimData);
135 Объявляет — const bool bIsStaticPose = NumSamples <= 1 || CompressibleAnimData.SequenceLength < 0.0001f;
136 Объявляет — const float SampleRate = bIsStaticPose ? 30.0f : (float(NumSamples - 1) / CompressibleAnimData.SequenceLength);
137 Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
138 Объявляет — const int32 NumUETracks = CompressibleAnimData.TrackToSkeletonMapTable.Num();
141 Объявляет — const FVector3f UEDefaultScale(bIsAdditive ? 0.0f : 1.0f);
142 Объявляет — const rtm::vector4f ACLDefaultScale = rtm::vector_set(bIsAdditive ? 0.0f : 1.0f);
144 Объявляет — rtm::qvvf ACLDefaultAdditiveBindTransform = rtm::qvv_identity();
145 Записывает в ACLDefaultAdditiveBindTransform.scale значение ACLDefaultScale
148 Объявляет — const TBitArray<> MappedUETracks = GetMappedUETracks(CompressibleAnimData);
157 Объявляет — const int32 NumUnmappedUETracks = NumUETracks - MappedUETracks.CountSetBits();
158 Объявляет — const int32 NumInputACLTracks = NumBones + NumUnmappedUETracks;
159 Объявляет — int32 NumOutputACLTracks = 0;
161 Объявляет — acl::track_array_qvvf Tracks(AllocatorImpl, NumInputACLTracks);
162 Вызывает Tracks.set_name(acl::string(AllocatorImpl, TCHAR_TO_ANSI(*CompressibleAnimData.FullName)))
165 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
167   Объявляет — const FBoneData& UEBone = CompressibleAnimData.BoneData[BoneIndex];
169   Объявляет — acl::track_desc_transformf Desc;
172   Записывает в Desc.shell_distance значение (UEBone.bHasSocket || UEBone.bKeyEndEffector) ? SafeVirtualVertexDistance : DefaultVirtualVertexDistance
174   Объявляет — const int32 ParentBoneIndex = UEBone.GetParent();
175   Записывает в Desc.parent_index значение ParentBoneIndex >= 0 ? ParentBoneIndex : acl::k_invalid_track_index
177   Объявляет — const int32 UETrackIndex = FindAnimationTrackIndex(CompressibleAnimData, BoneIndex);
181   Если (UETrackIndex >= 0)
183     Записывает в Desc.output_index значение UETrackIndex
184     Операция — NumOutputACLTracks++
186   Иначе
188     Записывает в Desc.output_index значение acl::k_invalid_track_index
192   Записывает в Desc.default_value.scale значение ACLDefaultScale
194   Объявляет — acl::track_qvvf Track = acl::track_qvvf::make_reserve(Desc, AllocatorImpl, NumSamples, SampleRate);
195   Вызывает Track.set_name(acl::string(AllocatorImpl, TCHAR_TO_ANSI(*UEBone.Name.ToString())))
197   Если (UETrackIndex >= 0)
200     Объявляет — const FRawAnimSequenceTrack& RawTrack = RawTracks[UETrackIndex];
202     Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
204       Объявляет — const FRawAnimTrackQuat& RotationSample = RawTrack.RotKeys.Num() == 1 ? RawTrack.RotKeys[0] : RawTrack.RotKeys[SampleIndex];
205       Записывает в Track[SampleIndex].rotation значение UEQuatToACL(RotationSample)
207       Объявляет — const FRawAnimTrackVector3& TranslationSample = RawTrack.PosKeys.Num() == 1 ? RawTrack.PosKeys[0] : RawTrack.PosKeys[SampleIndex];
208       Записывает в Track[SampleIndex].translation значение UEVector3ToACL(TranslationSample)
210       Объявляет — const FRawAnimTrackVector3& ScaleSample = RawTrack.ScaleKeys.Num() == 0 ? UEDefaultScale : (RawTrack.ScaleKeys.Num() == 1 ? RawTrack.ScaleKeys[0] : RawTrack.ScaleKeys[SampleIndex]);
211       Записывает в Track[SampleIndex].scale значение UEVector3ToACL(ScaleSample)
214   Иначе
218     Объявляет — rtm::qvvf BindTransform;
219     Если (bIsAdditive)
221       Записывает в BindTransform значение ACLDefaultAdditiveBindTransform
223     Иначе
225       Записывает в BindTransform значение rtm::qvv_set(UEQuatToACL(UEBone.Orientation), UEVector3ToACL(UEBone.Position), UEVector3ToACL(UEBone.Scale))
228     Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
230       Записывает в Track[SampleIndex] значение BindTransform
234   Записывает в Tracks[BoneIndex] значение MoveTemp(Track)
240 Объявляет — int32 ACLTrackIndex = NumBones;
241 Цикл — for (int32 UETrackIndex = 0; UETrackIndex < NumUETracks; ++UETrackIndex)
243   Если (MappedUETracks[UETrackIndex])
246     Переходит к следующей итерации — continue;
250   Объявляет — acl::track_desc_transformf Desc;
253   Записывает в Desc.shell_distance значение DefaultVirtualVertexDistance
256   Записывает в Desc.parent_index значение acl::k_invalid_track_index
259   Записывает в Desc.output_index значение UETrackIndex
260   Операция — NumOutputACLTracks++
262   Объявляет — acl::track_qvvf Track = acl::track_qvvf::make_reserve(Desc, AllocatorImpl, NumSamples, SampleRate);
264   Если (PhantomTrackMode == ACLPhantomTrackMode::Strip)
268     Объявляет — const rtm::qvvf IdentityTransform = bIsAdditive ? ACLDefaultAdditiveBindTransform : rtm::qvv_identity();
270     Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
272       Записывает в Track[SampleIndex] значение IdentityTransform
275   Иначе
277     Если (PhantomTrackMode == ACLPhantomTrackMode::Warn)
279       Вызывает UE_LOGF(LogAnimationCompression, Warning, "Animation sequence has phantom tracks that do not map to any skeleton bone. Track %d in [%ls]", UETrackIndex, *CompressibleAnimData.FullName)
283     Объявляет — const FRawAnimSequenceTrack& RawTrack = RawTracks[UETrackIndex];
285     Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
287       Объявляет — const FRawAnimTrackQuat& RotationSample = RawTrack.RotKeys.Num() == 1 ? RawTrack.RotKeys[0] : RawTrack.RotKeys[SampleIndex];
288       Записывает в Track[SampleIndex].rotation значение UEQuatToACL(RotationSample)
290       Объявляет — const FRawAnimTrackVector3& TranslationSample = RawTrack.PosKeys.Num() == 1 ? RawTrack.PosKeys[0] : RawTrack.PosKeys[SampleIndex];
291       Записывает в Track[SampleIndex].translation значение UEVector3ToACL(TranslationSample)
293       Объявляет — const FRawAnimTrackVector3& ScaleSample = RawTrack.ScaleKeys.Num() == 0 ? UEDefaultScale : (RawTrack.ScaleKeys.Num() == 1 ? RawTrack.ScaleKeys[0] : RawTrack.ScaleKeys[SampleIndex]);
294       Записывает в Track[SampleIndex].scale значение UEVector3ToACL(ScaleSample)
299   Записывает в Tracks[ACLTrackIndex] значение MoveTemp(Track)
300   Операция — ACLTrackIndex++
304 Вызывает check(NumOutputACLTracks == NumUETracks)
306 Возвращает Tracks
```

<a id="sym-30095"></a>

## GetNumSamples

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 309 · function

```
uint32 GetNumSamples(const FCompressibleAnimData & CompressibleAnimData)
```

AST · строки 309–312

```
311 Возвращает CompressibleAnimData.NumberOfKeys
```

<a id="sym-30096"></a>

## GetSequenceLength

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 314 · function

```
float GetSequenceLength(const UAnimSequence & AnimSeq)
```

AST · строки 314–317

```
316 Возвращает AnimSeq.GetDataModel()->GetPlayLength()
```

<a id="sym-30097"></a>

## ACL::Private::GetPerPlatformFloat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLImpl.cpp, строка 323 · function

```
float ACL::Private::GetPerPlatformFloat(const FPerPlatformFloat & PerPlatformFloat,const ITargetPlatform * TargetPlatform)
```

AST · строки 323–332

```
325 Если (TargetPlatform == nullptr)
328   Возвращает PerPlatformFloat.Default
331 Возвращает PerPlatformFloat.GetValueForPlatform(*TargetPlatform->IniPlatformName())
```

<a id="sym-30098"></a>

## FACLPlugin::StartupModule

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 36 · prototype

```
void FACLPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0031.md#sym-30115)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-30099"></a>

## FACLPlugin::ShutdownModule

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 37 · prototype

```
void FACLPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0031.md#sym-30116)

<a id="sym-30100"></a>

## FACLPlugin::ListCodecs

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 41 · prototype

```
void FACLPlugin::ListCodecs(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0031.md#sym-30111)

Комментарий исходника

```
Console commands
```

<a id="sym-30101"></a>

## FACLPlugin::ListAnimSequences

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 42 · prototype

```
void FACLPlugin::ListAnimSequences(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0031.md#sym-30112)

<a id="sym-30102"></a>

## FACLPlugin::SetDatabaseVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 43 · prototype

```
void FACLPlugin::SetDatabaseVisualFidelity(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0031.md#sym-30113)

<a id="sym-30103"></a>

## FACLPlugin::OnPostEngineInit

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 49 · prototype

```
void FACLPlugin::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0031.md#sym-30114)

<a id="sym-30104"></a>

## IMPLEMENT_MODULE

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 53 · function

```
IMPLEMENT_MODULE(FACLPlugin,ACLPlugin)
```

Границы Ctags с фрагментами · строки 53–78

```
61 Объявляет — TArray<ClassType*> Results;
63 Цикл — for (TObjectIterator<ClassType> It; It; ++It)
65   Вызывает Results.Add(*It)
68 Операция — struct FCompareObjectNames { FORCEINLINE bool operator()(const ClassType& Lhs, const ClassType& Rhs) const { return Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0; } }
75 Вызывает Results.Sort(FCompareObjectNames())
77 Возвращает Results
```

<a id="sym-30105"></a>

## IMPLEMENT_MODULE::FCompareObjectNames::operator ()

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 70 · function

```
bool IMPLEMENT_MODULE::FCompareObjectNames::operator ()(const ClassType & Lhs,const ClassType & Rhs) const
```

AST · строки 70–73

```
72 Возвращает Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0
```

<a id="sym-30106"></a>

## BytesToKB

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 80 · function

```
double BytesToKB(SIZE_T NumBytes)
```

AST · строки 80–83

```
82 Возвращает (double)NumBytes / 1024.0
```

<a id="sym-30107"></a>

## BytesToMB

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 85 · function

```
double BytesToMB(SIZE_T NumBytes)
```

AST · строки 85–88

```
87 Возвращает (double)NumBytes / (1024.0 * 1024.0)
```

<a id="sym-30108"></a>

## Percentage

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 91 · function

```
double Percentage(SizeType Part,SizeType Whole)
```

AST · строки 91–94

```
93 Возвращает Whole != 0 ? (((double)Part / (double)Whole) * 100.0) : 0.0
```

<a id="sym-30109"></a>

## GetCompressedBoneSize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 96 · function

```
SIZE_T GetCompressedBoneSize(const FCompressedAnimSequence & CompressedData)
```

AST · строки 96–104

```
98 Объявляет — SIZE_T Size = CompressedData.CompressedTrackToSkeletonMapTable.GetAllocatedSize();
99 Если (CompressedData.CompressedDataStructure)
101   Обновляет Size операцией += с CompressedData.CompressedDataStructure->GetApproxCompressedSize()
103 Возвращает Size
```

<a id="sym-30110"></a>

## GetCompressedCurveSize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 106 · function

```
SIZE_T GetCompressedCurveSize(const FCompressedAnimSequence & CompressedData)
```

AST · строки 106–111

```
108 Объявляет — SIZE_T Size = CompressedData.IndexedCurveNames.GetAllocatedSize();
109 Обновляет Size операцией += с CompressedData.CompressedCurveByteStream.GetAllocatedSize()
110 Возвращает Size
```

<a id="sym-30111"></a>

## FACLPlugin::ListCodecs

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 113 · function

```
void FACLPlugin::ListCodecs(const TArray<FString> & Args)
```

AST · строки 113–259

```
116 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
119 Объявляет — const ELogVerbosity::Type OldVerbosity = LogAnimationCompression.GetVerbosity();
120 Вызывает LogAnimationCompression.SetVerbosity(ELogVerbosity::All)
122 Объявляет — const TArray<UAnimBoneCompressionSettings*> BoneSettings = GetObjectInstancesSorted<UAnimBoneCompressionSettings>();
123 Объявляет — const TArray<UAnimBoneCompressionCodec*> BoneCodecs = GetObjectInstancesSorted<UAnimBoneCompressionCodec>();
124 Объявляет — const TArray<UAnimCurveCompressionSettings*> CurveSettings = GetObjectInstancesSorted<UAnimCurveCompressionSettings>();
125 Объявляет — const TArray<UAnimCurveCompressionCodec*> CurveCodecs = GetObjectInstancesSorted<UAnimCurveCompressionCodec>();
126 Объявляет — const TArray<UAnimSequence*> AnimSequences = GetObjectInstancesSorted<UAnimSequence>();
127 Объявляет — const TArray<UAnimationCompressionLibraryDatabase*> Databases = GetObjectInstancesSorted<UAnimationCompressionLibraryDatabase>();
129 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Bone Compression Setting Assets =====")
130 Перебор — for (const UAnimBoneCompressionSettings* Settings : BoneSettings)
132   Объявляет — int32 NumReferences = 0;
133   Объявляет — SIZE_T TotalSize = 0;
134   Объявляет — SIZE_T UsedSize = 0;
135   Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
137     Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
138     Объявляет — const SIZE_T Size = GetCompressedBoneSize(CompressedAnimSequence.Get());
139     Если (AnimSeq->BoneCompressionSettings == Settings)
141       Операция — NumReferences++
142       Обновляет UsedSize операцией += с Size
144     Обновляет TotalSize операцией += с Size
147   Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *Settings->GetPathName())
148   Вызывает UE_LOGF(LogAnimationCompression, Log, "    used by %d / %d (%.1f %%) anim sequences", NumReferences, AnimSequences.Num(), Percentage(NumReferences, AnimSequences.Num()))
149   Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses %.2f MB / %.2f MB (%.1f %%)", BytesToMB(UsedSize), BytesToMB(TotalSize), Percentage(UsedSize, TotalSize))
152 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Bone Compression Codecs =====")
153 Перебор — for (const UAnimBoneCompressionCodec* Codec : BoneCodecs)
155   Объявляет — int32 NumReferences = 0;
156   Объявляет — SIZE_T TotalSize = 0;
157   Объявляет — SIZE_T UsedSize = 0;
158   Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
160     Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
161     Объявляет — const SIZE_T Size = GetCompressedBoneSize(CompressedAnimSequence.Get());
162     Если (CompressedAnimSequence.Get().BoneCompressionCodec == Codec)
164       Операция — NumReferences++
165       Обновляет UsedSize операцией += с Size
167     Обновляет TotalSize операцией += с Size
170   Если (Codec->Description.IsEmpty())
172     Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *Codec->GetPathName())
174   Иначе
176     Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls (%ls) ...", *Codec->GetPathName(), *Codec->Description)
179   Вызывает UE_LOGF(LogAnimationCompression, Log, "    used by %d / %d (%.1f %%) anim sequences", NumReferences, AnimSequences.Num(), Percentage(NumReferences, AnimSequences.Num()))
180   Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses %.2f MB / %.2f MB (%.1f %%)", BytesToMB(UsedSize), BytesToMB(TotalSize), Percentage(UsedSize, TotalSize))
183 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Curve Compression Setting Assets =====")
184 Перебор — for (const UAnimCurveCompressionSettings* Settings : CurveSettings)
186   Объявляет — int32 NumReferences = 0;
187   Объявляет — SIZE_T TotalSize = 0;
188   Объявляет — SIZE_T UsedSize = 0;
189   Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
191     Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
192     Объявляет — const SIZE_T Size = GetCompressedCurveSize(CompressedAnimSequence.Get());
193     Если (AnimSeq->CurveCompressionSettings == Settings)
195       Операция — NumReferences++
196       Обновляет UsedSize операцией += с Size
198     Обновляет TotalSize операцией += с Size
201   Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *Settings->GetPathName())
202   Вызывает UE_LOGF(LogAnimationCompression, Log, "    used by %d / %d (%.1f %%) anim sequences", NumReferences, AnimSequences.Num(), Percentage(NumReferences, AnimSequences.Num()))
203   Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses %.2f MB / %.2f MB (%.1f %%)", BytesToMB(UsedSize), BytesToMB(TotalSize), Percentage(UsedSize, TotalSize))
206 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Curve Compression Codecs =====")
207 Перебор — for (const UAnimCurveCompressionCodec* Codec : CurveCodecs)
209   Объявляет — int32 NumReferences = 0;
210   Объявляет — SIZE_T TotalSize = 0;
211   Объявляет — SIZE_T UsedSize = 0;
212   Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
214     Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
215     Объявляет — const SIZE_T Size = GetCompressedCurveSize(CompressedAnimSequence.Get());
216     Если (CompressedAnimSequence.Get().CurveCompressionCodec == Codec)
218       Операция — NumReferences++
219       Обновляет UsedSize операцией += с Size
221     Обновляет TotalSize операцией += с Size
224   Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *Codec->GetPathName())
225   Вызывает UE_LOGF(LogAnimationCompression, Log, "    used by %d / %d (%.1f %%) anim sequences", NumReferences, AnimSequences.Num(), Percentage(NumReferences, AnimSequences.Num()))
226   Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses %.2f MB / %.2f MB (%.1f %%)", BytesToMB(UsedSize), BytesToMB(TotalSize), Percentage(UsedSize, TotalSize))
229 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Animation Compression Library Database Assets =====")
230 Перебор — for (const UAnimationCompressionLibraryDatabase* Database : Databases)
232   Объявляет — int32 NumReferences = 0;
233   Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
235     Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
236     Объявляет — UAnimBoneCompressionCodec_ACLDatabase* Codec = Cast<UAnimBoneCompressionCodec_ACLDatabase>(CompressedAnimSequence.Get().BoneCompressionCodec);
237     Если (Codec != nullptr && Codec->DatabaseAsset == Database)
239       Операция — NumReferences++
243   Объявляет — const acl::compressed_database* CompressedDatabase = acl::make_compressed_database(Database->CookedCompressedBytes.GetData());
245   Объявляет — const uint32 DatabaseTotalSize = CompressedDatabase != nullptr ? CompressedDatabase->get_total_size() : 0;
246   Объявляет — const uint32 DatabaseSize = CompressedDatabase != nullptr ? CompressedDatabase->get_size() : 0;
247   Объявляет — const uint32 DatabaseBulkDataSizeMedium = CompressedDatabase != nullptr ? CompressedDatabase->get_bulk_data_size(acl::quality_tier::medium_importance) : 0;
248   Объявляет — const uint32 DatabaseBulkDataSizeLow = CompressedDatabase != nullptr ? CompressedDatabase->get_bulk_data_size(acl::quality_tier::lowest_importance) : 0;
249   Объявляет — const uint32 DatabaseBulkDataSize = DatabaseBulkDataSizeMedium + DatabaseBulkDataSizeLow;
250   Объявляет — const uint32 SequencesSize = Database->CookedCompressedBytes.Num() - DatabaseSize;
252   Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *Database->GetPathName())
253   Вызывает UE_LOGF(LogAnimationCompression, Log, "    used by %d / %d (%.1f %%) anim sequences", NumReferences, AnimSequences.Num(), Percentage(NumReferences, AnimSequences.Num()))
254   Вызывает UE_LOGF(LogAnimationCompression, Log, "    sequences use %.2f MB", BytesToMB(SequencesSize))
255   Вызывает UE_LOGF(LogAnimationCompression, Log, "    database uses %.2f MB (%.2f MB streamable)", BytesToMB(DatabaseTotalSize), BytesToMB(DatabaseBulkDataSize))
258 Вызывает LogAnimationCompression.SetVerbosity(OldVerbosity)
```

<a id="sym-30112"></a>

## FACLPlugin::ListAnimSequences

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 261 · function

```
void FACLPlugin::ListAnimSequences(const TArray<FString> & Args)
```

AST · строки 261–314

```
264 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
267 Объявляет — const ELogVerbosity::Type OldVerbosity = LogAnimationCompression.GetVerbosity();
268 Вызывает LogAnimationCompression.SetVerbosity(ELogVerbosity::All)
270 Объявляет — const TArray<UAnimSequence*> AnimSequences = GetObjectInstancesSorted<UAnimSequence>();
272 Объявляет — SIZE_T BoneDataTotalSize = 0;
273 Объявляет — SIZE_T CurveDataTotalSize = 0;
275 Вызывает UE_LOGF(LogAnimationCompression, Log, "===== Anim Sequence Assets =====")
276 Перебор — for (const UAnimSequence* AnimSeq : AnimSequences)
278   Вызывает UE_LOGF(LogAnimationCompression, Log, "%ls ...", *AnimSeq->GetPathName())
280   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
281   Объявляет — const FCompressedAnimSequence& CompressedData = CompressedAnimSequence.Get();
282   Если (CompressedData.BoneCompressionCodec->Description.IsEmpty())
284     Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses bone codec %ls", *CompressedData.BoneCompressionCodec->GetPathName())
286   Иначе
288     Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses bone codec %ls (%ls)", *CompressedData.BoneCompressionCodec->GetPathName(), *CompressedData.BoneCompressionCodec->Description)
291   Объявляет — const SIZE_T BoneDataSize = GetCompressedBoneSize(CompressedData);
292   Вызывает UE_LOGF(LogAnimationCompression, Log, "    has %.2f KB of bone data", BytesToKB(BoneDataSize))
294   Ветка препроцессора — #if WITH_EDITORONLY_DATA
295     Если (CompressedData.CompressedDataStructure)
297       Вызывает UE_LOGF(LogAnimationCompression, Log, "    has a bone error of %.4f cm", CompressedData.CompressedDataStructure->BoneCompressionErrorStats.MaxError)
301   Вызывает UE_LOGF(LogAnimationCompression, Log, "    uses curve codec %ls", *CompressedData.CurveCompressionCodec->GetPathName())
303   Объявляет — const SIZE_T CurveDataSize = GetCompressedCurveSize(CompressedData);
304   Вызывает UE_LOGF(LogAnimationCompression, Log, "    has %.2f KB of curve data", BytesToKB(CurveDataSize))
306   Обновляет BoneDataTotalSize операцией += с BoneDataSize
307   Обновляет CurveDataTotalSize операцией += с CurveDataSize
310 Вызывает UE_LOGF(LogAnimationCompression, Log, "Total bone data size: %.2f MB", BytesToMB(BoneDataTotalSize))
311 Вызывает UE_LOGF(LogAnimationCompression, Log, "Total curve data size: %.2f MB", BytesToMB(CurveDataTotalSize))
313 Вызывает LogAnimationCompression.SetVerbosity(OldVerbosity)
```

<a id="sym-30113"></a>

## FACLPlugin::SetDatabaseVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 316 · function

```
void FACLPlugin::SetDatabaseVisualFidelity(const TArray<FString> & Args)
```

AST · строки 316–347

```
319 Объявляет — const ELogVerbosity::Type OldVerbosity = LogAnimationCompression.GetVerbosity();
320 Вызывает LogAnimationCompression.SetVerbosity(ELogVerbosity::All)
322 Объявляет — ACLVisualFidelity Fidelity = ACLVisualFidelity::Highest;
323 Если (Args.Contains(TEXT("Highest")))
325   Записывает в Fidelity значение ACLVisualFidelity::Highest
327 Иначе
327   Если (Args.Contains(TEXT("Medium")))
329     Записывает в Fidelity значение ACLVisualFidelity::Medium
331   Иначе
331     Если (Args.Contains(TEXT("Lowest")))
333       Записывает в Fidelity значение ACLVisualFidelity::Lowest
335     Иначе
335       Если (Args.Num() != 0)
337         Вызывает UE_LOGF(LogAnimationCompression, Warning, "Invalid visual fidelity: %ls", *Args[0])
340 Объявляет — const TArray<UAnimationCompressionLibraryDatabase*> DatabaseAssets = GetObjectInstancesSorted<UAnimationCompressionLibraryDatabase>();
341 Перебор — for (UAnimationCompressionLibraryDatabase* DatabaseAsset : DatabaseAssets)
343   Вызывает DatabaseAsset->SetVisualFidelity(Fidelity)
346 Вызывает LogAnimationCompression.SetVerbosity(OldVerbosity)
```

<a id="sym-30114"></a>

## FACLPlugin::OnPostEngineInit

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 351 · function

```
void FACLPlugin::OnPostEngineInit()
```

Передаёт управление EditorDatabaseMonitor::RegisterMonitor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает EditorDatabaseMonitor::RegisterMonitor()
```

<a id="sym-30115"></a>

## FACLPlugin::StartupModule

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 357 · function

```
void FACLPlugin::StartupModule()
```

AST · строки 357–388

```
359 Ветка препроцессора — #if WITH_ACL_CONSOLE_COMMANDS
360   Если (!IsRunningCommandlet())
362     Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ACL.ListCodecs"), TEXT("Dumps statistics about animation codecs to the log."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FACLPlugin::ListCodecs), ECVF_Default ))
369     Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ACL.ListAnimSequences"), TEXT("Dumps statistics about animation sequences to the log."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FACLPlugin::ListAnimSequences), ECVF_Default ))
376     Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ACL.SetDatabaseVisualFidelity"), TEXT("Sets the visual fidelity of all ACL databases. Argument: Highest (default if no argument is provided), Medium, Lowest"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FACLPlugin::SetDatabaseVisualFidelity), ECVF_Default ))
385 Ветка препроцессора — #if WITH_EDITORONLY_DATA
386   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FACLPlugin::OnPostEngineInit)
```

<a id="sym-30116"></a>

## FACLPlugin::ShutdownModule

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/ACLPluginModule.cpp, строка 390 · function

```
void FACLPlugin::ShutdownModule()
```

AST · строки 390–405

```
392 Ветка препроцессора — #if WITH_EDITORONLY_DATA
393   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
395   Вызывает EditorDatabaseMonitor::UnregisterMonitor()
398 Ветка препроцессора — #if WITH_ACL_CONSOLE_COMMANDS
399   Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
401     Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
403   Вызывает ConsoleCommands.Empty()
```

<a id="sym-30117"></a>

## UAnimBoneCompressionCodec_ACL::UAnimBoneCompressionCodec_ACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 24 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END UAnimBoneCompressionCodec_ACL::UAnimBoneCompressionCodec_ACL(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–31

```
25 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , KeyframeStrippingProportion(0.0f) // Strip nothing by default since it is destructive , KeyframeStrippingThreshold(0.0f)
30 Пустое тело функции.
```

<a id="sym-30118"></a>

## UAnimBoneCompressionCodec_ACL::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 34 · function

```
void UAnimBoneCompressionCodec_ACL::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

AST · строки 34–42

```
36 Записывает в OutSettings значение acl::get_default_compression_settings()
38 Записывает в OutSettings.level значение GetCompressionLevel(CompressionLevel)
40 Записывает в OutSettings.keyframe_stripping.proportion значение ACL::Private::GetPerPlatformFloat(KeyframeStrippingProportion, TargetPlatform)
41 Записывает в OutSettings.keyframe_stripping.threshold значение ACL::Private::GetPerPlatformFloat(KeyframeStrippingThreshold, TargetPlatform)
```

<a id="sym-30119"></a>

## UAnimBoneCompressionCodec_ACL::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 44 · function

```
void UAnimBoneCompressionCodec_ACL::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 44–64

```
46 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
48 Объявляет — acl::compression_settings Settings;
49 Вызывает GetCompressionSettings(KeyArgs.TargetPlatform, Settings)
51 Объявляет — uint32 ForceRebuildVersion = 1;
52 Объявляет — uint32 SettingsHash = Settings.get_hash();
54 Операция — Ar << ForceRebuildVersion << SettingsHash
56 Перебор — for (USkeletalMesh* SkelMesh : OptimizationTargets)
58   Объявляет — FSkeletalMeshModel* MeshModel = SkelMesh != nullptr ? SkelMesh->GetImportedModel() : nullptr;
59   Если (MeshModel != nullptr)
61     Операция — Ar << MeshModel->SkeletalMeshModelGUID
```

<a id="sym-30120"></a>

## UAnimBoneCompressionCodec_ACL::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 67 · function

```
void UAnimBoneCompressionCodec_ACL::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

AST · строки 67–77

```
69 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
70 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
71 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
73 Объявляет — acl::decompression_context<UEDefaultDecompressionSettings> ACLContext;
74 Вызывает ACLContext.initialize(*CompressedClipData)
76 Вызывает ::DecompressPose(DecompContext, ACLContext, RotationPairs, TranslationPairs, ScalePairs, OutAtoms)
```

<a id="sym-30121"></a>

## UAnimBoneCompressionCodec_ACL::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 79 · function

```
void UAnimBoneCompressionCodec_ACL::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const UE::Anim::FAnimPoseDecompressionData & DecompressionData) const
```

AST · строки 79–89

```
81 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
82 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
83 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
85 Объявляет — acl::decompression_context<UEDefaultDecompressionSettings> ACLContext;
86 Вызывает ACLContext.initialize(*CompressedClipData)
88 Вызывает ::DecompressPose(DecompContext, ACLContext, DecompressionData)
```

<a id="sym-30122"></a>

## UAnimBoneCompressionCodec_ACL::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACL.cpp, строка 91 · function

```
void UAnimBoneCompressionCodec_ACL::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 91–101

```
93 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
94 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
95 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
97 Объявляет — acl::decompression_context<UEDefaultDecompressionSettings> ACLContext;
98 Вызывает ACLContext.initialize(*CompressedClipData)
100 Вызывает ::DecompressBone(DecompContext, ACLContext, TrackIndex, OutAtom)
```

<a id="sym-30123"></a>

## FACLCompressedAnimDataBase::SerializeCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 33 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FACLCompressedAnimDataBase::SerializeCompressedData(UObject * DataOwner,FArchive & Ar)
```

AST · строки 33–48

```
35 Вызывает ICompressedAnimData::SerializeCompressedData(DataOwner, Ar)
37 Операция — Ar << bCompressionFailed
39 Если (bCompressionFailed && (Ar.IsLoading() || Ar.IsCooking()))
44   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to compress an anim sequence and will output the bind pose at runtime: %ls", DataOwner != nullptr ? *DataOwner->GetPathName() : TEXT("[Unknown Sequence]"))
```

<a id="sym-30124"></a>

## FACLCompressedAnimData::IsValid

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 50 · function

```
bool FACLCompressedAnimData::IsValid() const
```

AST · строки 50–59

```
52 Если (CompressedByteStream.Num() == 0)
54   Возвращает false
57 Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedByteStream.GetData());
58 Возвращает CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty()
```

<a id="sym-30125"></a>

## UAnimBoneCompressionCodec_ACLBase::UAnimBoneCompressionCodec_ACLBase

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 61 · function

```
UAnimBoneCompressionCodec_ACLBase::UAnimBoneCompressionCodec_ACLBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–76

```
62 Инициализирует — : Super(ObjectInitializer)
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Записывает в CompressionLevel значение ACLCL_Automatic
66   Записывает в PhantomTrackMode значение ACLPhantomTrackMode::Ignore
71   Записывает в DefaultVirtualVertexDistance значение 3.0f
72   Записывает в SafeVirtualVertexDistance значение 100.0f
74   Записывает в ErrorThreshold значение 0.01f
```

<a id="sym-30126"></a>

## UAnimBoneCompressionCodec_ACLBase::IsHighFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 79 · function

```
bool UAnimBoneCompressionCodec_ACLBase::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–83

```
82 Возвращает true
```

<a id="sym-30127"></a>

## AppendMaxVertexDistances

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 85 · function

```
void AppendMaxVertexDistances(USkeletalMesh * OptimizationTarget,TMap<FName,float> & BoneMaxVertexDistanceMap)
```

AST · строки 85–167

```
87 Ветка препроцессора — #if (ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION >= 27) || ENGINE_MAJOR_VERSION >= 5
88   Объявляет — USkeleton* Skeleton = OptimizationTarget != nullptr ? OptimizationTarget->GetSkeleton() : nullptr;
89   Ветка препроцессора — #else
90     Объявляет — USkeleton* Skeleton = OptimizationTarget != nullptr ? OptimizationTarget->Skeleton : nullptr;
93 Если (Skeleton == nullptr)
95   Завершает вызов без значения
98 Объявляет — const FSkeletalMeshModel* MeshModel = OptimizationTarget->GetImportedModel();
99 Если (MeshModel == nullptr || MeshModel->LODModels.Num() == 0)
101   Завершает вызов без значения
104 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
105 Объявляет — const TArray<FTransform>& RefSkeletonPose = RefSkeleton.GetRefBonePose();
106 Объявляет — const uint32 NumBones = RefSkeletonPose.Num();
108 Объявляет — TArray<FTransform> RefSkeletonObjectSpacePose;
109 Вызывает RefSkeletonObjectSpacePose.AddUninitialized(NumBones)
110 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
112   Объявляет — const int32 ParentBoneIndex = RefSkeleton.GetParentIndex(BoneIndex);
113   Если (ParentBoneIndex != INDEX_NONE)
115     Записывает в RefSkeletonObjectSpacePose[BoneIndex] значение RefSkeletonPose[BoneIndex] * RefSkeletonObjectSpacePose[ParentBoneIndex]
117   Иначе
119     Записывает в RefSkeletonObjectSpacePose[BoneIndex] значение RefSkeletonPose[BoneIndex]
124 Объявляет — TArray<float> MostDistantVertexDistancePerBone;
125 Вызывает MostDistantVertexDistancePerBone.AddZeroed(NumBones)
127 Объявляет — const uint32 NumSections = MeshModel->LODModels[0].Sections.Num();
128 Цикл — for (uint32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
130   Объявляет — const FSkelMeshSection& Section = MeshModel->LODModels[0].Sections[SectionIndex];
131   Объявляет — const uint32 NumVertices = Section.SoftVertices.Num();
133   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
135     Объявляет — const FSoftSkinVertex& VertexInfo = Section.SoftVertices[VertexIndex];
136     Объявляет — const FVector VertexPosition = UEVector3Cast(VertexInfo.Position);
138     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
140       Если (VertexInfo.InfluenceWeights[InfluenceIndex] != 0)
142         Объявляет — const uint32 SectionBoneIndex = VertexInfo.InfluenceBones[InfluenceIndex];
143         Объявляет — const uint32 BoneIndex = Section.BoneMap[SectionBoneIndex];
145         Объявляет — const FTransform& BoneTransform = RefSkeletonObjectSpacePose[BoneIndex];
146         Объявляет — const FVector BoneTranslation = UEVector3Cast(BoneTransform.GetTranslation());
148         Объявляет — const float VertexDistanceToBone = FVector::Distance(VertexPosition, BoneTranslation);
150         Объявляет — float& MostDistantVertexDistance = MostDistantVertexDistancePerBone[BoneIndex];
151         Записывает в MostDistantVertexDistance значение FMath::Max(MostDistantVertexDistance, VertexDistanceToBone)
159 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
161   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
162   Объявляет — const float MostDistantVertexDistance = MostDistantVertexDistancePerBone[BoneIndex];
164   Объявляет — float& BoneMaxVertexDistance = BoneMaxVertexDistanceMap.FindOrAdd(BoneName, 0.0f);
165   Записывает в BoneMaxVertexDistance значение FMath::Max(BoneMaxVertexDistance, MostDistantVertexDistance)
```

<a id="sym-30128"></a>

## PopulateShellDistanceFromOptimizationTargets

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 169 · function

```
void PopulateShellDistanceFromOptimizationTargets(const FCompressibleAnimData & CompressibleAnimData,const TArray<USkeletalMesh * > & OptimizationTargets,acl::track_array_qvvf & ACLTracks)
```

AST · строки 169–213

```
172 Объявляет — TMap<FName, float> BoneMaxVertexDistanceMap;
173 Перебор — for (USkeletalMesh* OptimizationTarget : OptimizationTargets)
175   Вызывает AppendMaxVertexDistances(OptimizationTarget, BoneMaxVertexDistanceMap)
178 Объявляет — const uint32 NumBones = ACLTracks.get_num_tracks();
179 Цикл — for (uint32 ACLBoneIndex = 0; ACLBoneIndex < NumBones; ++ACLBoneIndex)
181   Объявляет — acl::track_qvvf& ACLTrack = ACLTracks[ACLBoneIndex];
182   Объявляет — const FName BoneName(ACLTrack.get_name().c_str());
184   Объявляет — const float* MostDistantVertexDistance = BoneMaxVertexDistanceMap.Find(BoneName);
185   Если (MostDistantVertexDistance == nullptr || *MostDistantVertexDistance <= 0.0F)
187     Переходит к следующей итерации — continue;
190   Объявляет — const FBoneData& UEBone = CompressibleAnimData.BoneData[ACLBoneIndex];
192   Объявляет — acl::track_desc_transformf& Desc = ACLTrack.get_description();
199   Если (UEBone.bHasSocket || UEBone.bKeyEndEffector)
204     Записывает в Desc.shell_distance значение FMath::Max(Desc.shell_distance, *MostDistantVertexDistance)
206   Иначе
210     Записывает в Desc.shell_distance значение *MostDistantVertexDistance
```

<a id="sym-30129"></a>

## StripBindPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 215 · function

```
void StripBindPose(const FCompressibleAnimData & CompressibleAnimData,acl::track_array_qvvf & ACLTracks)
```

AST · строки 215–245

```
218 Вызывает check(!CompressibleAnimData.bIsValidAdditive)
220 Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
222 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
224   Объявляет — const FBoneData& UEBone = CompressibleAnimData.BoneData[BoneIndex];
226   Объявляет — acl::track_qvvf& Track = ACLTracks[BoneIndex];
227   Объявляет — acl::track_desc_transformf& Desc = Track.get_description();
243   Записывает в Desc.default_value значение rtm::qvv_set(UEQuatToACL(UEBone.Orientation), UEVector3ToACL(UEBone.Position), UEVector3ToACL(UEBone.Scale))
```

<a id="sym-30130"></a>

## ResetTracksToIdentity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 247 · function

```
void ResetTracksToIdentity(const FCompressibleAnimData & CompressibleAnimData,bool bBuildAdditiveBase,acl::track_array_qvvf & ACLTracks)
```

AST · строки 247–277

```
250 Объявляет — const uint32 NumSamples = 1;
251 Объявляет — const float SampleRate = 30.0f;
254 Объявляет — const bool bIsAdditive = bBuildAdditiveBase ? false : CompressibleAnimData.bIsValidAdditive;
255 Объявляет — const FVector3f UE4DefaultScale(bIsAdditive ? 0.0f : 1.0f);
256 Объявляет — const rtm::vector4f ACLDefaultScale = rtm::vector_set(bIsAdditive ? 0.0f : 1.0f);
258 Объявляет — rtm::qvvf ACLIdentityTransform = rtm::qvv_identity();
259 Записывает в ACLIdentityTransform.scale значение ACLDefaultScale
261 Объявляет — const acl::track_desc_transformf DefaultDesc;
263 Перебор — for (acl::track_qvvf& ACLTrack : ACLTracks)
267   Объявляет — acl::track_desc_transformf Desc = ACLTrack.get_description();
268   Записывает в Desc.default_value значение ACLIdentityTransform
269   Записывает в Desc.precision значение DefaultDesc.precision
270   Записывает в Desc.shell_distance значение DefaultDesc.shell_distance
271   Записывает в Desc.parent_index значение acl::k_invalid_track_index
274   Записывает в ACLTrack значение acl::track_qvvf::make_reserve(Desc, ACLAllocatorImpl, NumSamples, SampleRate)
275   Записывает в ACLTrack[0] значение ACLIdentityTransform
```

<a id="sym-30131"></a>

## UAnimBoneCompressionCodec_ACLBase::Compress

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 279 · function

```
bool UAnimBoneCompressionCodec_ACLBase::Compress(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 279–440

```
281 Объявляет — acl::track_array_qvvf ACLTracks = BuildACLTransformTrackArray(ACLAllocatorImpl, CompressibleAnimData, DefaultVirtualVertexDistance, SafeVirtualVertexDistance, false, PhantomTrackMode);
283 Объявляет — acl::track_array_qvvf ACLBaseTracks;
284 Если (CompressibleAnimData.bIsValidAdditive)
286   Записывает в ACLBaseTracks значение BuildACLTransformTrackArray(ACLAllocatorImpl, CompressibleAnimData, DefaultVirtualVertexDistance, SafeVirtualVertexDistance, true, PhantomTrackMode)
289 Вызывает UE_LOGF(LogAnimationCompression, Verbose, "ACL Animation raw size: %u bytes [%ls]", ACLTracks.get_raw_size(), *CompressibleAnimData.FullName)
292 Объявляет — TArray<USkeletalMesh*> OptimizationTargets = GetOptimizationTargets();
293 Если (OptimizationTargets.Num() != 0)
295   Вызывает PopulateShellDistanceFromOptimizationTargets(CompressibleAnimData, OptimizationTargets, ACLTracks)
299 Перебор — for (acl::track_qvvf& Track : ACLTracks)
301   Записывает в Track.get_description().precision значение ErrorThreshold
308 Объявляет — const bool bUsesBindPoseStripping = !CompressibleAnimData.bIsValidAdditive;
309 Если (bUsesBindPoseStripping)
311   Вызывает StripBindPose(CompressibleAnimData, ACLTracks)
314 Объявляет — acl::compression_settings Settings;
315 Вызывает GetCompressionSettings(CompressibleAnimData.TargetPlatform, Settings)
317 Объявляет — constexpr acl::additive_clip_format8 AdditiveFormat = acl::additive_clip_format8::additive1;
319 Объявляет — acl::qvvf_transform_error_metric DefaultErrorMetric;
320 Объявляет — acl::additive_qvvf_transform_error_metric<AdditiveFormat> AdditiveErrorMetric;
321 Если (!ACLBaseTracks.is_empty())
323   Записывает в Settings.error_metric значение &AdditiveErrorMetric
325 Иначе
327   Записывает в Settings.error_metric значение &DefaultErrorMetric
332 Объявляет — acl::pre_process_settings_t PreProcessSettings;
333 Записывает в PreProcessSettings.actions значение acl::pre_process_actions::recommended
336 Если (Settings.rotation_format == acl::rotation_format8::quatf_full || Settings.rotation_format == acl::rotation_format8::quatf_drop_w_full || Settings.translation_format == acl::vector_format8::vector3f_full || Settings.scale_format == acl::vector_format8::vector3f_full)
341   Записывает в PreProcessSettings.precision_policy значение acl::pre_process_precision_policy::lossless
343 Иначе
345   Записывает в PreProcessSettings.precision_policy значение acl::pre_process_precision_policy::lossy
348 Записывает в PreProcessSettings.error_metric значение Settings.error_metric
350 Если (!ACLBaseTracks.is_empty())
352   Записывает в PreProcessSettings.additive_base значение &ACLBaseTracks
353   Записывает в PreProcessSettings.additive_format значение AdditiveFormat
356 Вызывает acl::pre_process_track_list(ACLAllocatorImpl, PreProcessSettings, ACLTracks)
359 Объявляет — acl::output_stats Stats;
360 Объявляет — acl::compressed_tracks* CompressedTracks = nullptr;
361 Объявляет — acl::error_result CompressionResult = acl::compress_track_list(ACLAllocatorImpl, ACLTracks, Settings, ACLBaseTracks, AdditiveFormat, CompressedTracks, Stats);
363 Объявляет — bool bEnableErrorReporting = true;
364 Объявляет — bool bCompressionFailed = false;
366 Если (!CompressionResult.empty())
378   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to compress anim sequence: %ls [%ls]", ANSI_TO_TCHAR(CompressionResult.c_str()), *CompressibleAnimData.FullName)
384   Вызывает ResetTracksToIdentity(CompressibleAnimData, false, ACLTracks)
385   Если (CompressibleAnimData.bIsValidAdditive)
387     Вызывает ResetTracksToIdentity(CompressibleAnimData, true, ACLBaseTracks)
390   Записывает в CompressionResult значение acl::compress_track_list(ACLAllocatorImpl, ACLTracks, Settings, ACLBaseTracks, AdditiveFormat, CompressedTracks, Stats)
393   Вызывает check(CompressionResult.empty() && CompressedTracks != nullptr)
396   Записывает в bEnableErrorReporting значение false
397   Записывает в bCompressionFailed значение true
400 Вызывает checkSlow(CompressedTracks->is_valid(true).empty())
402 Объявляет — const uint32 CompressedClipDataSize = CompressedTracks->get_size();
404 Вызывает OutResult.CompressedByteStream.Empty(CompressedClipDataSize)
405 Вызывает OutResult.CompressedByteStream.AddUninitialized(CompressedClipDataSize)
406 Вызывает FMemory::Memcpy(OutResult.CompressedByteStream.GetData(), CompressedTracks, CompressedClipDataSize)
408 Записывает в OutResult.Codec значение this
410 Записывает в OutResult.AnimData значение AllocateAnimData()
412 Записывает в OutResult.AnimData->CompressedNumberOfKeys значение GetNumSamples(CompressibleAnimData)
414 Объявляет — FACLCompressedAnimDataBase& AnimData = static_cast<FACLCompressedAnimDataBase&>(*OutResult.AnimData);
415 Записывает в AnimData.bCompressionFailed значение bCompressionFailed
417 Ветка препроцессора — #if !NO_LOGGING
418   Если (bEnableErrorReporting && LogAnimationCompression.GetVerbosity() >= ELogVerbosity::Verbose)
421     Объявляет — acl::decompression_context<UEDebugDecompressionSettings> Context;
422     Вызывает Context.initialize(*CompressedTracks)
424     Объявляет — const acl::track_error TrackError = acl::calculate_compression_error(ACLAllocatorImpl, ACLTracks, Context, *Settings.error_metric, ACLBaseTracks);
426     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "ACL Animation compressed size: %u bytes [%ls]", CompressedClipDataSize, *CompressibleAnimData.FullName)
427     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "ACL Animation error: %.4f cm (bone %u @ %.3f) [%ls]", TrackError.error, TrackError.index, TrackError.sample_time, *CompressibleAnimData.FullName)
431 Вызывает ACLAllocatorImpl.deallocate(CompressedTracks, CompressedClipDataSize)
434 Вызывает PostCompression(CompressibleAnimData, OutResult)
437 Вызывает OutResult.AnimData->Bind(OutResult.CompressedByteStream)
439 Возвращает true
```

<a id="sym-30132"></a>

## UAnimBoneCompressionCodec_ACLBase::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 444 · function

```
void UAnimBoneCompressionCodec_ACLBase::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 444–489

```
446 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
448 Объявляет — uint32 ForceRebuildVersion = 20;
450 Операция — Ar << ForceRebuildVersion << DefaultVirtualVertexDistance << SafeVirtualVertexDistance << ErrorThreshold
451 Операция — Ar << CompressionLevel
452 Операция — Ar << PhantomTrackMode
454 Объявляет — uint16 LatestACLVersion = static_cast<uint16>(acl::compressed_tracks_version16::latest);
455 Операция — Ar << LatestACLVersion
458 Объявляет — const TArray<FString>& KeyEndEffectorsMatchNameArray = UAnimationSettings::Get()->KeyEndEffectorsMatchNameArray;
459 Перебор — for (const FString& MatchName : KeyEndEffectorsMatchNameArray)
461   Объявляет — uint32 MatchNameHash = GetTypeHash(MatchName);
462   Операция — Ar << MatchNameHash
466 Если (!KeyArgs.AnimSequence.IsValidAdditive())
475   Объявляет — const USkeleton* Skeleton = KeyArgs.AnimSequence.GetSkeleton();
476   Объявляет — const TArray<FTransform>& BindPose = Skeleton->GetRefLocalPoses();
477   Перебор — for (const FTransform& BoneBindTransform : BindPose)
479     Объявляет — FQuat Rotation = BoneBindTransform.GetRotation();
480     Операция — Ar << Rotation
482     Объявляет — FVector Translation = BoneBindTransform.GetTranslation();
483     Операция — Ar << Translation
485     Объявляет — FVector Scale = BoneBindTransform.GetScale3D();
486     Операция — Ar << Scale
```

<a id="sym-30133"></a>

## UAnimBoneCompressionCodec_ACLBase::EstimateCompressionMemoryUsage

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 491 · function

```
int64 UAnimBoneCompressionCodec_ACLBase::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 491–519

```
493 Объявляет — const int64 AnimSeqRawSize = AnimSequence.GetApproxBoneRawSize();
495 Объявляет — int64 EstimatedMemoryUsage = 0;
496 Обновляет EstimatedMemoryUsage операцией += с AnimSeqRawSize
498 Если (AnimSequence.IsValidAdditive())
500   Если (AnimSequence.RefPoseSeq)
503     Обновляет EstimatedMemoryUsage операцией += с AnimSequence.RefPoseSeq->GetApproxBoneRawSize()
505   Иначе
508     Обновляет EstimatedMemoryUsage операцией += с AnimSeqRawSize
512 Обновляет EstimatedMemoryUsage операцией *= с 2
514 Обновляет EstimatedMemoryUsage операцией += с AnimSeqRawSize
515 Обновляет EstimatedMemoryUsage операцией += с AnimSeqRawSize
516 Обновляет EstimatedMemoryUsage операцией += с 100 * 1024
518 Возвращает EstimatedMemoryUsage
```

<a id="sym-30134"></a>

## UAnimBoneCompressionCodec_ACLBase::AllocateAnimData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 522 · function

```
TUniquePtr<ICompressedAnimData> UAnimBoneCompressionCodec_ACLBase::AllocateAnimData() const
```

AST · строки 522–525

```
524 Возвращает MakeUnique<FACLCompressedAnimData>()
```

<a id="sym-30135"></a>

## UAnimBoneCompressionCodec_ACLBase::ByteSwapIn

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 527 · function

```
void UAnimBoneCompressionCodec_ACLBase::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

AST · строки 527–537

```
529 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
530   Операция — #error "ACL does not currently support big-endian platforms"
536 Вызывает MemoryStream.Serialize(CompressedData.GetData(), CompressedData.Num())
```

<a id="sym-30136"></a>

## UAnimBoneCompressionCodec_ACLBase::ByteSwapOut

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLBase.cpp, строка 539 · function

```
void UAnimBoneCompressionCodec_ACLBase::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

AST · строки 539–549

```
541 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
542   Операция — #error "ACL does not currently support big-endian platforms"
548 Вызывает MemoryStream.Serialize(CompressedData.GetData(), CompressedData.Num())
```

<a id="sym-30137"></a>

## UAnimBoneCompressionCodec_ACLCustom::UAnimBoneCompressionCodec_ACLCustom

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLCustom.cpp, строка 19 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END UAnimBoneCompressionCodec_ACLCustom::UAnimBoneCompressionCodec_ACLCustom(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–29

```
20 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , RotationFormat(ACLRotationFormat::ACLRF_QuatDropW_Variable) , TranslationFormat(ACLVectorFormat::ACLVF_Vector3_Variable) , ScaleFormat(ACLVectorFormat::ACLVF_Vector3_Variable) , KeyframeStrippingProportion(0.0f) // Strip nothing by default since it is destructive , KeyframeStrippingThreshold(0.0f)
28 Пустое тело функции.
```

<a id="sym-30138"></a>

## UAnimBoneCompressionCodec_ACLCustom::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLCustom.cpp, строка 32 · function

```
void UAnimBoneCompressionCodec_ACLCustom::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

AST · строки 32–44

```
34 Записывает в OutSettings значение acl::compression_settings()
36 Записывает в OutSettings.rotation_format значение GetRotationFormat(RotationFormat)
37 Записывает в OutSettings.translation_format значение GetVectorFormat(TranslationFormat)
38 Записывает в OutSettings.scale_format значение GetVectorFormat(ScaleFormat)
40 Записывает в OutSettings.level значение GetCompressionLevel(CompressionLevel)
42 Записывает в OutSettings.keyframe_stripping.proportion значение ACL::Private::GetPerPlatformFloat(KeyframeStrippingProportion, TargetPlatform)
43 Записывает в OutSettings.keyframe_stripping.threshold значение ACL::Private::GetPerPlatformFloat(KeyframeStrippingThreshold, TargetPlatform)
```

<a id="sym-30139"></a>

## UAnimBoneCompressionCodec_ACLCustom::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLCustom.cpp, строка 46 · function

```
void UAnimBoneCompressionCodec_ACLCustom::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 46–66

```
48 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
50 Объявляет — acl::compression_settings Settings;
51 Вызывает GetCompressionSettings(KeyArgs.TargetPlatform, Settings)
53 Объявляет — uint32 ForceRebuildVersion = 1;
54 Объявляет — uint32 SettingsHash = Settings.get_hash();
56 Операция — Ar << ForceRebuildVersion << SettingsHash
58 Перебор — for (USkeletalMesh* SkelMesh : OptimizationTargets)
60   Объявляет — FSkeletalMeshModel* MeshModel = SkelMesh != nullptr ? SkelMesh->GetImportedModel() : nullptr;
61   Если (MeshModel != nullptr)
63     Операция — Ar << MeshModel->SkeletalMeshModelGUID
```

<a id="sym-30140"></a>

## UAnimBoneCompressionCodec_ACLCustom::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLCustom.cpp, строка 69 · function

```
void UAnimBoneCompressionCodec_ACLCustom::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

AST · строки 69–79

```
71 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
72 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
73 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
75 Объявляет — acl::decompression_context<UECustomDecompressionSettings> ACLContext;
76 Вызывает ACLContext.initialize(*CompressedClipData)
78 Вызывает ::DecompressPose(DecompContext, ACLContext, RotationPairs, TranslationPairs, ScalePairs, OutAtoms)
```

<a id="sym-30141"></a>

## UAnimBoneCompressionCodec_ACLCustom::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLCustom.cpp, строка 81 · function

```
void UAnimBoneCompressionCodec_ACLCustom::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 81–91

```
83 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
84 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
85 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
87 Объявляет — acl::decompression_context<UECustomDecompressionSettings> ACLContext;
88 Вызывает ACLContext.initialize(*CompressedClipData)
90 Вызывает ::DecompressBone(DecompContext, ACLContext, TrackIndex, OutAtom)
```

<a id="sym-30142"></a>

## FACLDatabaseCompressedAnimData::SerializeCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 29 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FACLDatabaseCompressedAnimData::SerializeCompressedData(UObject * DataOwner,FArchive & Ar)
```

AST · строки 29–41

```
31 Вызывает FACLCompressedAnimDataBase::SerializeCompressedData(DataOwner, Ar)
33 Операция — Ar << SequenceNameHash
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Если (!Ar.IsFilterEditorOnly())
38     Операция — Ar << CompressedClip
```

<a id="sym-30143"></a>

## FACLDatabaseCompressedAnimData::Bind

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 43 · function

```
void FACLDatabaseCompressedAnimData::Bind(const TArrayView<uint8> BulkData)
```

AST · строки 43–76

```
45 Вызывает check(BulkData.Num() == 0)
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Вызывает EditorDatabaseMonitor::MarkDirty(Codec->DatabaseAsset)
51   Ветка препроцессора — #else
54     Объявляет — const int32 SequenceIndex = Algo::BinarySearchBy(Codec->DatabaseAsset->CookedAnimSequenceMappings, SequenceNameHash, [](uint64 InValue) { return uint32(InValue >> 32); });
55     Если (SequenceIndex != INDEX_NONE)
57       Объявляет — const uint32 CompressedClipOffset = uint32(Codec->DatabaseAsset->CookedAnimSequenceMappings[SequenceIndex]);
58       Объявляет — uint8* CompressedBytes = Codec->DatabaseAsset->CookedCompressedBytes.GetData() + CompressedClipOffset;
60       Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedBytes);
61       Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
63       Объявляет — const uint32 CompressedSize = CompressedClipData->get_size();
65       Записывает в CompressedByteStream значение TArrayView<uint8>(CompressedBytes, CompressedSize)
66       Записывает в DatabaseContext значение &Codec->DatabaseAsset->DatabaseContext
68     Иначе
71       Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL Database mapping is stale. [0x%X] should be contained but isn't.", SequenceNameHash)
```

<a id="sym-30144"></a>

## FACLDatabaseCompressedAnimData::Bind::__anon23f89b590102

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 54 · function

```
FACLDatabaseCompressedAnimData::Bind::__anon23f89b590102(uint64 InValue)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает uint32(InValue >> 32)
```

<a id="sym-30145"></a>

## FACLDatabaseCompressedAnimData::GetApproxCompressedSize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 78 · function

```
int64 FACLDatabaseCompressedAnimData::GetApproxCompressedSize() const
```

AST · строки 78–85

```
80 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Возвращает CompressedClip.Num()
82   Ветка препроцессора — #else
83     Возвращает CompressedByteStream.Num()
```

<a id="sym-30146"></a>

## FACLDatabaseCompressedAnimData::IsValid

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 87 · function

```
bool FACLDatabaseCompressedAnimData::IsValid() const
```

AST · строки 87–103

```
89 Объявляет — const acl::compressed_tracks* CompressedClipData = GetCompressedTracks();
90 Если (CompressedClipData == nullptr || CompressedClipData->is_valid(false).any())
92   Возвращает false
95 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
96   Если (DatabaseContext == nullptr)
98     Возвращает false
102 Возвращает true
```

<a id="sym-30147"></a>

## FACLDatabaseCompressedAnimData::~FACLDatabaseCompressedAnimData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 106 · function

```
FACLDatabaseCompressedAnimData::~FACLDatabaseCompressedAnimData()
```

Передаёт управление EditorDatabaseMonitor::MarkDirty с аргументами Codec->DatabaseAsset. Сам вызов записан как отдельная инструкция.

AST · строки 106–112

```
111 Вызывает EditorDatabaseMonitor::MarkDirty(Codec->DatabaseAsset)
```

<a id="sym-30148"></a>

## UAnimBoneCompressionCodec_ACLDatabase::UAnimBoneCompressionCodec_ACLDatabase

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 115 · function

```
UAnimBoneCompressionCodec_ACLDatabase::UAnimBoneCompressionCodec_ACLDatabase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 115–119

```
116 Инициализирует — : Super(ObjectInitializer) , DatabaseAsset(nullptr)
118 Пустое тело функции.
```

<a id="sym-30149"></a>

## UAnimBoneCompressionCodec_ACLDatabase::GetPreloadDependencies

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 122 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 122–131

```
124 Вызывает Super::GetPreloadDependencies(OutDeps)
127 Если (DatabaseAsset != nullptr)
129   Вызывает OutDeps.Add(DatabaseAsset)
```

<a id="sym-30150"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PreSave

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 133 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 133–142

```
135 Вызывает Super::PreSave(ObjectSaveContext)
137 Объявляет — UAnimBoneCompressionSettings* Settings = Cast<UAnimBoneCompressionSettings>(GetOuter());
138 Если (Settings != nullptr && Settings->Codecs.Num() != 1)
140   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL database codec must be the only codec in its parent bone compression settings asset. [%ls]", *Settings->GetPathName())
```

<a id="sym-30151"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PostCompression

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 144 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::PostCompression(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult) const
```

AST · строки 144–171

```
160 Объявляет — FACLDatabaseCompressedAnimData& AnimData = static_cast<FACLDatabaseCompressedAnimData&>(*OutResult.AnimData);
163 Записывает в AnimData.SequenceNameHash значение GetTypeHash(CompressibleAnimData.FullName)
166 Записывает в AnimData.CompressedClip значение OutResult.CompressedByteStream
170 Вызывает OutResult.CompressedByteStream.Empty(0)
```

<a id="sym-30152"></a>

## UAnimBoneCompressionCodec_ACLDatabase::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 173 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

AST · строки 173–182

```
175 Записывает в OutSettings значение acl::get_default_compression_settings()
177 Записывает в OutSettings.level значение GetCompressionLevel(CompressionLevel)
178 Записывает в OutSettings.enable_database_support значение true
181 Записывает в OutSettings.keyframe_stripping.strip_trivial значение false
```

<a id="sym-30153"></a>

## UAnimBoneCompressionCodec_ACLDatabase::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 184 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 184–204

```
186 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
188 Объявляет — acl::compression_settings Settings;
189 Вызывает GetCompressionSettings(KeyArgs.TargetPlatform, Settings)
191 Объявляет — uint32 ForceRebuildVersion = 4;
192 Объявляет — uint32 SettingsHash = Settings.get_hash();
194 Операция — Ar << ForceRebuildVersion << SettingsHash
196 Перебор — for (USkeletalMesh* SkelMesh : OptimizationTargets)
198   Объявляет — FSkeletalMeshModel* MeshModel = SkelMesh != nullptr ? SkelMesh->GetImportedModel() : nullptr;
199   Если (MeshModel != nullptr)
201     Операция — Ar << MeshModel->SkeletalMeshModelGUID
```

<a id="sym-30154"></a>

## UAnimBoneCompressionCodec_ACLDatabase::AllocateAnimData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 207 · function

```
TUniquePtr<ICompressedAnimData> UAnimBoneCompressionCodec_ACLDatabase::AllocateAnimData() const
```

AST · строки 207–214

```
209 Объявляет — TUniquePtr<FACLDatabaseCompressedAnimData> AnimData = MakeUnique<FACLDatabaseCompressedAnimData>();
211 Записывает в AnimData->Codec значение const_cast<UAnimBoneCompressionCodec_ACLDatabase*>(this)
213 Возвращает AnimData
```

<a id="sym-30155"></a>

## UAnimBoneCompressionCodec_ACLDatabase::ByteSwapIn

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 216 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

AST · строки 216–228

```
218 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
219   Операция — #error "ACL does not currently support big-endian platforms"
227 Вызывает check(CompressedData.Num() == 0)
```

<a id="sym-30156"></a>

## UAnimBoneCompressionCodec_ACLDatabase::ByteSwapOut

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 230 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

AST · строки 230–252

```
232 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
233   Операция — #error "ACL does not currently support big-endian platforms"
240 Ветка препроцессора — #if WITH_EDITORONLY_DATA
246   Вызывает check(CompressedData.Num() == 0)
247   Ветка препроцессора — #else
```

<a id="sym-30157"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 254 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

AST · строки 254–308

```
256 Объявляет — const FACLDatabaseCompressedAnimData& AnimData = static_cast<const FACLDatabaseCompressedAnimData&>(DecompContext.CompressedAnimData);
258 Объявляет — acl::decompression_context<UEDefaultDBDecompressionSettings> ACLContext;
260 Ветка препроцессора — #if WITH_EDITORONLY_DATA
261   Объявляет — acl::database_context<UEDefaultDatabaseSettings>* DatabaseContext = DatabaseAsset != nullptr ? &DatabaseAsset->DatabaseContext : nullptr;
262   Если (DatabaseContext != nullptr && DatabaseContext->is_initialized())
268     Объявляет — const int32 SequenceIndex = Algo::BinarySearchBy(DatabaseAsset->PreviewAnimSequenceMappings, AnimData.SequenceNameHash, [](uint64 InValue) { return uint32(InValue >> 32); });
269     Если (SequenceIndex != INDEX_NONE)
271       Объявляет — const uint32 CompressedClipOffset = uint32(DatabaseAsset->PreviewAnimSequenceMappings[SequenceIndex]);
272       Объявляет — const uint8* CompressedBytes = DatabaseAsset->PreviewCompressedBytes.GetData() + CompressedClipOffset;
274       Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedBytes);
275       Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
277       Вызывает ACLContext.initialize(*CompressedClipData, *DatabaseContext)
281   Если (!ACLContext.is_initialized())
285     Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
286     Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
288     Вызывает ACLContext.initialize(*CompressedClipData)
290   Ветка препроцессора — #else
291     Если (AnimData.CompressedByteStream.Num() == 0)
293       Завершает вызов без значения
296     Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
297     Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
299     Если (AnimData.DatabaseContext == nullptr || !ACLContext.initialize(*CompressedClipData, *AnimData.DatabaseContext))
301       Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL failed initialize decompression context, database won't be used")
303       Вызывает ACLContext.initialize(*CompressedClipData)
307 Вызывает ::DecompressPose(DecompContext, ACLContext, RotationPairs, TranslationPairs, ScalePairs, OutAtoms)
```

<a id="sym-30158"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressPose::__anon23f89b590202

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 268 · function

```
UAnimBoneCompressionCodec_ACLDatabase::DecompressPose::__anon23f89b590202(uint64 InValue)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — []
268 Возвращает uint32(InValue >> 32)
```

<a id="sym-30159"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 310 · function

```
void UAnimBoneCompressionCodec_ACLDatabase::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 310–364

```
312 Объявляет — const FACLDatabaseCompressedAnimData& AnimData = static_cast<const FACLDatabaseCompressedAnimData&>(DecompContext.CompressedAnimData);
314 Объявляет — acl::decompression_context<UEDefaultDBDecompressionSettings> ACLContext;
316 Ветка препроцессора — #if WITH_EDITORONLY_DATA
317   Объявляет — acl::database_context<UEDefaultDatabaseSettings>* DatabaseContext = DatabaseAsset != nullptr ? &DatabaseAsset->DatabaseContext : nullptr;
318   Если (DatabaseContext != nullptr && DatabaseContext->is_initialized())
324     Объявляет — const int32 SequenceIndex = Algo::BinarySearchBy(DatabaseAsset->PreviewAnimSequenceMappings, AnimData.SequenceNameHash, [](uint64 InValue) { return uint32(InValue >> 32); });
325     Если (SequenceIndex != INDEX_NONE)
327       Объявляет — const uint32 CompressedClipOffset = uint32(DatabaseAsset->PreviewAnimSequenceMappings[SequenceIndex]);
328       Объявляет — const uint8* CompressedBytes = DatabaseAsset->PreviewCompressedBytes.GetData() + CompressedClipOffset;
330       Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedBytes);
331       Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
333       Вызывает ACLContext.initialize(*CompressedClipData, *DatabaseContext)
337   Если (!ACLContext.is_initialized())
341     Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
342     Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
344     Вызывает ACLContext.initialize(*CompressedClipData)
346   Ветка препроцессора — #else
347     Если (AnimData.CompressedByteStream.Num() == 0)
349       Завершает вызов без значения
352     Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
353     Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
355     Если (AnimData.DatabaseContext == nullptr || !ACLContext.initialize(*CompressedClipData, *AnimData.DatabaseContext))
357       Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL failed initialize decompression context, database won't be used")
359       Вызывает ACLContext.initialize(*CompressedClipData)
363 Вызывает ::DecompressBone(DecompContext, ACLContext, TrackIndex, OutAtom)
```

<a id="sym-30160"></a>

## UAnimBoneCompressionCodec_ACLDatabase::DecompressBone::__anon23f89b590302

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLDatabase.cpp, строка 324 · function

```
UAnimBoneCompressionCodec_ACLDatabase::DecompressBone::__anon23f89b590302(uint64 InValue)
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Возвращает uint32(InValue >> 32)
```

<a id="sym-30161"></a>

## UAnimBoneCompressionCodec_ACLSafe::UAnimBoneCompressionCodec_ACLSafe

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLSafe.cpp, строка 16 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END UAnimBoneCompressionCodec_ACLSafe::UAnimBoneCompressionCodec_ACLSafe(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-30162"></a>

## UAnimBoneCompressionCodec_ACLSafe::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLSafe.cpp, строка 22 · function

```
void UAnimBoneCompressionCodec_ACLSafe::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

AST · строки 22–28

```
24 Записывает в OutSettings значение acl::get_default_compression_settings()
27 Записывает в OutSettings.rotation_format значение acl::rotation_format8::quatf_full
```

<a id="sym-30163"></a>

## UAnimBoneCompressionCodec_ACLSafe::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLSafe.cpp, строка 31 · function

```
void UAnimBoneCompressionCodec_ACLSafe::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 31–43

```
33 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
35 Объявляет — acl::compression_settings Settings;
36 Вызывает GetCompressionSettings(KeyArgs.TargetPlatform, Settings)
38 Объявляет — uint32 ForceRebuildVersion = 1;
39 Объявляет — uint32 SettingsHash = Settings.get_hash();
41 Операция — Ar << DefaultVirtualVertexDistance << SafeVirtualVertexDistance << ForceRebuildVersion << SettingsHash
```

<a id="sym-30164"></a>

## UAnimBoneCompressionCodec_ACLSafe::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLSafe.cpp, строка 46 · function

```
void UAnimBoneCompressionCodec_ACLSafe::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

AST · строки 46–56

```
48 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
49 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
50 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
52 Объявляет — acl::decompression_context<UESafeDecompressionSettings> ACLContext;
53 Вызывает ACLContext.initialize(*CompressedClipData)
55 Вызывает ::DecompressPose(DecompContext, ACLContext, RotationPairs, TranslationPairs, ScalePairs, OutAtoms)
```

<a id="sym-30165"></a>

## UAnimBoneCompressionCodec_ACLSafe::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimBoneCompressionCodec_ACLSafe.cpp, строка 58 · function

```
void UAnimBoneCompressionCodec_ACLSafe::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 58–68

```
60 Объявляет — const FACLCompressedAnimData& AnimData = static_cast<const FACLCompressedAnimData&>(DecompContext.CompressedAnimData);
61 Объявляет — const acl::compressed_tracks* CompressedClipData = AnimData.GetCompressedTracks();
62 Вызывает check(CompressedClipData != nullptr && CompressedClipData->is_valid(false).empty())
64 Объявляет — acl::decompression_context<UESafeDecompressionSettings> ACLContext;
65 Вызывает ACLContext.initialize(*CompressedClipData)
67 Вызывает ::DecompressBone(DecompContext, ACLContext, TrackIndex, OutAtom)
```

<a id="sym-30166"></a>

## UAnimCurveCompressionCodec_ACL::UAnimCurveCompressionCodec_ACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 33 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END UAnimCurveCompressionCodec_ACL::UAnimCurveCompressionCodec_ACL(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–40

```
34 Инициализирует — : Super(ObjectInitializer)
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Записывает в CurvePrecision значение 0.001f
38   Записывает в MorphTargetPositionPrecision значение 0.01f
```

<a id="sym-30167"></a>

## UAnimCurveCompressionCodec_ACL::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 43 · function

```
void UAnimCurveCompressionCodec_ACL::PopulateDDCKey(FArchive & Ar)
```

AST · строки 43–68

```
45 Вызывает Super::PopulateDDCKey(Ar)
47 Операция — Ar << CurvePrecision
48 Операция — Ar << MorphTargetPositionPrecision
50 Если (MorphTargetSource != nullptr)
52   Объявляет — FSkeletalMeshModel* MeshModel = MorphTargetSource->GetImportedModel();
53   Если (MeshModel != nullptr)
55     Операция — Ar << MeshModel->SkeletalMeshModelGUID
59 Объявляет — uint32 ForceRebuildVersion = 3;
60 Операция — Ar << ForceRebuildVersion
62 Объявляет — uint16 LatestACLVersion = static_cast<uint16>(acl::compressed_tracks_version16::latest);
63 Операция — Ar << LatestACLVersion
65 Объявляет — acl::compression_settings Settings;
66 Объявляет — uint32 SettingsHash = Settings.get_hash();
67 Операция — Ar << SettingsHash
```

<a id="sym-30168"></a>

## GetMorphTargetMaxPositionDeltas

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 71 · function

```
TArray<float> GetMorphTargetMaxPositionDeltas(const FCompressibleAnimData & AnimSeq,const USkeletalMesh * MorphTargetSource)
```

AST · строки 71–103

```
73 Объявляет — const int32 NumCurves = AnimSeq.RawFloatCurves.Num();
75 Объявляет — TArray<float> MorphTargetMaxPositionDeltas;
76 Вызывает MorphTargetMaxPositionDeltas.AddZeroed(NumCurves)
78 Если (MorphTargetSource == nullptr)
80   Возвращает MorphTargetMaxPositionDeltas
83 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
85   Объявляет — float MaxDeltaPosition = 0.0f;
87   Объявляет — const FFloatCurve& Curve = AnimSeq.RawFloatCurves[CurveIndex];
88   Объявляет — UMorphTarget* Target = MorphTargetSource->FindMorphTarget(Curve.GetName());
89   Если (Target != nullptr)
92     Объявляет — constexpr int32 LODIndex = 0;
93     Перебор — for (const FMorphTargetDelta& Delta: Target->GetMorphTargetDeltas(LODIndex))
95       Записывает в MaxDeltaPosition значение FMath::Max(MaxDeltaPosition, Delta.PositionDelta.Size())
99   Записывает в MorphTargetMaxPositionDeltas[CurveIndex] значение MaxDeltaPosition
102 Возвращает MorphTargetMaxPositionDeltas
```

<a id="sym-30169"></a>

## ResetTracksToIdentity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 105 · function

```
void ResetTracksToIdentity(acl::track_array_float1f & ACLTracks)
```

AST · строки 105–126

```
108 Объявляет — const uint32 NumSamples = 1;
109 Объявляет — const float SampleRate = 30.0f;
111 Объявляет — const float IdentityValue = 0.0f;
113 Объявляет — const acl::track_desc_scalarf DefaultDesc;
115 Перебор — for (acl::track_float1f& ACLTrack : ACLTracks)
119   Объявляет — acl::track_desc_scalarf Desc = ACLTrack.get_description();
120   Записывает в Desc.precision значение DefaultDesc.precision
123   Записывает в ACLTrack значение acl::track_float1f::make_reserve(Desc, ACLAllocatorImpl, NumSamples, SampleRate)
124   Записывает в ACLTrack[0] значение IdentityValue
```

<a id="sym-30170"></a>

## UAnimCurveCompressionCodec_ACL::Compress

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 128 · function

```
bool UAnimCurveCompressionCodec_ACL::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

AST · строки 128–271

```
130 Объявляет — const TArray<float> MorphTargetMaxPositionDeltas = GetMorphTargetMaxPositionDeltas(AnimSeq, MorphTargetSource);
132 Объявляет — const int32 NumCurves = AnimSeq.RawFloatCurves.Num();
133 Если (NumCurves == 0)
136   Вызывает OutResult.CompressedBytes.Empty(0)
137   Записывает в OutResult.Codec значение this
138   Возвращает true
141 Объявляет — const int32 NumSamples = AnimSeq.NumberOfKeys;
142 Объявляет — const float SequenceLength = AnimSeq.SequenceLength;
144 Объявляет — const bool bIsStaticPose = NumSamples <= 1 || SequenceLength < 0.0001f;
145 Объявляет — const float SampleRate = bIsStaticPose ? 30.0f : (float(NumSamples - 1) / SequenceLength);
146 Объявляет — const float InvSampleRate = 1.0f / SampleRate;
148 Объявляет — acl::track_array_float1f Tracks(ACLAllocatorImpl, NumCurves);
150 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
152   Объявляет — const FFloatCurve& Curve = AnimSeq.RawFloatCurves[CurveIndex];
153   Объявляет — const float MaxPositionDelta = MorphTargetMaxPositionDeltas[CurveIndex];
182   Объявляет — const float Precision = MaxPositionDelta > 0.0f ? (MorphTargetPositionPrecision / MaxPositionDelta) : CurvePrecision;
184   Объявляет — acl::track_desc_scalarf Desc;
185   Записывает в Desc.output_index значение CurveIndex
186   Записывает в Desc.precision значение Precision
188   Объявляет — acl::track_float1f Track = acl::track_float1f::make_reserve(Desc, ACLAllocatorImpl, NumSamples, SampleRate);
189   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
191     Объявляет — const float SampleTime = FMath::Clamp(SampleIndex * InvSampleRate, 0.0f, SequenceLength);
192     Объявляет — const float SampleValue = Curve.FloatCurve.Eval(SampleTime);
194     Записывает в Track[SampleIndex] значение SampleValue
197   Записывает в Tracks[CurveIndex] значение MoveTemp(Track)
200 Объявляет — acl::compression_settings Settings;
202 Объявляет — acl::compressed_tracks* CompressedTracks = nullptr;
203 Объявляет — acl::output_stats Stats;
204 Объявляет — acl::error_result CompressionResult = acl::compress_track_list(ACLAllocatorImpl, Tracks, Settings, CompressedTracks, Stats);
206 Объявляет — bool bEnableErrorReporting = true;
207 Объявляет — bool bCompressionFailed = false;
209 Если (CompressionResult.any())
221   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to compress curves: %ls [%ls]", ANSI_TO_TCHAR(CompressionResult.c_str()), *AnimSeq.FullName)
224   Вызывает ResetTracksToIdentity(Tracks)
226   Записывает в CompressionResult значение acl::compress_track_list(ACLAllocatorImpl, Tracks, Settings, CompressedTracks, Stats)
229   Вызывает check(CompressionResult.empty() && CompressedTracks != nullptr)
232   Записывает в bEnableErrorReporting значение false
233   Записывает в bCompressionFailed значение true
236 Вызывает checkSlow(CompressedTracks->is_valid(true).empty())
238 Объявляет — const uint32 CompressedDataSize = CompressedTracks->get_size();
242 Объявляет — const uint32 ErrorPaddingValue = 0xFAFACDCD;
243 Объявляет — const uint32 ErrorPaddingSize = bCompressionFailed ? sizeof(ErrorPaddingValue) : 0;
245 Вызывает OutResult.CompressedBytes.Empty(CompressedDataSize + ErrorPaddingSize)
246 Вызывает OutResult.CompressedBytes.AddUninitialized(CompressedDataSize + ErrorPaddingSize)
247 Вызывает FMemory::Memcpy(OutResult.CompressedBytes.GetData(), CompressedTracks, CompressedDataSize)
249 Если (bCompressionFailed)
252   Вызывает FMemory::Memcpy(OutResult.CompressedBytes.GetData() + CompressedDataSize, &ErrorPaddingValue, sizeof(ErrorPaddingValue))
255 Записывает в OutResult.Codec значение this
257 Ветка препроцессора — #if !NO_LOGGING
258   Если (bEnableErrorReporting && LogAnimationCompression.GetVerbosity() >= ELogVerbosity::Verbose)
260     Объявляет — acl::decompression_context<acl::debug_scalar_decompression_settings> Context;
261     Вызывает Context.initialize(*CompressedTracks)
262     Объявляет — const acl::track_error Error = acl::calculate_compression_error(ACLAllocatorImpl, Tracks, Context);
264     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "ACL Curves compressed size: %u bytes [%ls]", CompressedDataSize, *AnimSeq.FullName)
265     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "ACL Curves error: %.4f (curve %u @ %.3f) [%ls]", Error.error, Error.index, Error.sample_time, *AnimSeq.FullName)
269 Вызывает ACLAllocatorImpl.deallocate(CompressedTracks, CompressedDataSize)
270 Возвращает true
```

<a id="sym-30171"></a>

## UAnimCurveCompressionCodec_ACL::EstimateCompressionMemoryUsage

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 273 · function

```
int64 UAnimCurveCompressionCodec_ACL::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 273–288

```
275 Объявляет — const int64 NumCurves = AnimSequence.GetDataModelInterface()->GetFloatCurves().Num();
276 Объявляет — const int64 NumSamples = AnimSequence.GetNumberOfSampledKeys();
278 Объявляет — const int64 RawDataSize = NumCurves * NumSamples;
280 Объявляет — int64 EstimatedMemoryUsage = 0;
281 Обновляет EstimatedMemoryUsage операцией += с RawDataSize
282 Обновляет EstimatedMemoryUsage операцией *= с 2
283 Обновляет EstimatedMemoryUsage операцией += с RawDataSize
284 Обновляет EstimatedMemoryUsage операцией += с RawDataSize
285 Обновляет EstimatedMemoryUsage операцией += с 100 * 1024
287 Возвращает EstimatedMemoryUsage
```

<a id="sym-30172"></a>

## UAnimCurveCompressionCodec_ACL::ValidateCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 291 · function

```
bool UAnimCurveCompressionCodec_ACL::ValidateCompressedData(UObject * DataOwner,const FCompressedAnimSequence & AnimSeq) const
```

AST · строки 291–322

```
293 Если (AnimSeq.IndexedCurveNames.Num() == 0)
295   Возвращает true
298 Объявляет — const acl::compressed_tracks* CompressedTracks = acl::make_compressed_tracks(AnimSeq.CompressedCurveByteStream.GetData());
299 Если (CompressedTracks == nullptr || CompressedTracks->is_valid(false).any())
301   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL compressed curve data is missing or corrupted for an anim sequence: %ls", DataOwner != nullptr ? *DataOwner->GetPathName() : TEXT("[Unknown Sequence]"))
304   Возвращает false
308 Объявляет — const uint32 CompressedSize = CompressedTracks->get_size();
309 Объявляет — const uint32 CompressedCurveByteStreamSize = AnimSeq.CompressedCurveByteStream.Num();
310 Объявляет — const uint32 ErrorPaddingValue = (CompressedSize + sizeof(uint32)) <= CompressedCurveByteStreamSize ? *reinterpret_cast<const uint32*>(&AnimSeq.CompressedCurveByteStream[CompressedSize]) : 0;
312 Если (ErrorPaddingValue == 0xFAFACDCD)
314   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to compress curves for an anim sequence and will output the default curve values at runtime: %ls", DataOwner != nullptr ? *DataOwner->GetPathName() : TEXT("[Unknown Sequence]"))
317   Возвращает false
321 Возвращает true
```

<a id="sym-30173"></a>

## UECurveDecompressionSettings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 326 · function

```
bool UECurveDecompressionSettings::is_track_type_supported(acl::track_type8 type)
```

Результат определяет оператор == для левого операнда type и правого операнда acl::track_type8::float1f.

AST · строки 326–326

```
326 Возвращает type == acl::track_type8::float1f
```

<a id="sym-30174"></a>

## UECurveDecompressionSettings::version_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 329 · function

```
acl::compressed_tracks_version16 UECurveDecompressionSettings::version_supported()
```

AST · строки 329–329

```
329 Возвращает acl::compressed_tracks_version16::latest
```

<a id="sym-30175"></a>

## UECurveWriter::UECurveWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 345 · function

```
UECurveWriter::UECurveWriter(TArray<float,FAnimStackAllocator> & Buffer_)
```

AST · строки 345–348

```
346 Инициализирует — : Buffer(Buffer_)
347 Пустое тело функции.
```

<a id="sym-30176"></a>

## UECurveWriter::write_float1

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 350 · function

```
void RTM_SIMD_CALL UECurveWriter::write_float1(uint32_t TrackIndex,rtm::scalarf_arg0 Value)
```

AST · строки 350–353

```
352 Записывает в Buffer[TrackIndex] значение rtm::scalar_cast(Value)
```

<a id="sym-30177"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurves

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 356 · function

```
void UAnimCurveCompressionCodec_ACL::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

AST · строки 356–390

```
358 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
359 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
361 Если (NumCurves == 0)
363   Завершает вызов без значения
366 Объявляет — const acl::compressed_tracks* CompressedTracks = acl::make_compressed_tracks(AnimSeq.CompressedCurveByteStream.GetData());
367 Вызывает check(CompressedTracks != nullptr && CompressedTracks->is_valid(false).empty())
369 Объявляет — acl::decompression_context<UECurveDecompressionSettings> Context;
370 Вызывает Context.initialize(*CompressedTracks)
371 Вызывает Context.seek(CurrentTime, acl::sample_rounding_policy::none)
373 Объявляет — TArray<float, FAnimStackAllocator> DecompressionBuffer;
374 Вызывает DecompressionBuffer.SetNumUninitialized(NumCurves)
376 Объявляет — UECurveWriter TrackWriter(DecompressionBuffer);
377 Вызывает Context.decompress_tracks(TrackWriter)
379 Объявляет — auto GetNameFromIndex = [&IndexedCurveNames](int32 InCurveIndex) { return IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName; };
384 Объявляет — auto GetValueFromIndex = [&DecompressionBuffer, &IndexedCurveNames](int32 InCurveIndex) { return DecompressionBuffer[IndexedCurveNames[InCurveIndex].CurveIndex]; };
389 Вызывает UE::Anim::FCurveUtils::BuildSorted(Curves, NumCurves, GetNameFromIndex, GetValueFromIndex, Curves.GetFilter())
```

<a id="sym-30178"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurves::__anoncbfa8e050102

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 380 · function

```
UAnimCurveCompressionCodec_ACL::DecompressCurves::__anoncbfa8e050102(int32 InCurveIndex)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [&IndexedCurveNames]
381 Возвращает IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName
```

<a id="sym-30179"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurves::__anoncbfa8e050202

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 385 · function

```
UAnimCurveCompressionCodec_ACL::DecompressCurves::__anoncbfa8e050202(int32 InCurveIndex)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [&DecompressionBuffer, &IndexedCurveNames]
386 Возвращает DecompressionBuffer[IndexedCurveNames[InCurveIndex].CurveIndex]
```

<a id="sym-30180"></a>

## UEScalarCurveWriter::UEScalarCurveWriter

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 396 · function

```
UEScalarCurveWriter::UEScalarCurveWriter()
```

AST · строки 396–399

```
397 Инициализирует — : SampleValue(0.0f)
398 Пустое тело функции.
```

<a id="sym-30181"></a>

## UEScalarCurveWriter::write_float1

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 401 · function

```
void RTM_SIMD_CALL UEScalarCurveWriter::write_float1(uint32_t,rtm::scalarf_arg0 Value)
```

AST · строки 401–404

```
403 Записывает в SampleValue значение rtm::scalar_cast(Value)
```

<a id="sym-30182"></a>

## UAnimCurveCompressionCodec_ACL::DecompressCurve

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimCurveCompressionCodec_ACL.cpp, строка 407 · function

```
float UAnimCurveCompressionCodec_ACL::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

AST · строки 407–443

```
409 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
410 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
412 Если (NumCurves == 0)
414   Возвращает 0.0f
417 Объявляет — const acl::compressed_tracks* CompressedTracks = acl::make_compressed_tracks(AnimSeq.CompressedCurveByteStream.GetData());
418 Вызывает check(CompressedTracks != nullptr && CompressedTracks->is_valid(false).empty())
420 Объявляет — acl::decompression_context<UECurveDecompressionSettings> Context;
421 Вызывает Context.initialize(*CompressedTracks)
422 Вызывает Context.seek(CurrentTime, acl::sample_rounding_policy::none)
424 Объявляет — int32 TrackIndex = -1;
425 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
427   Если (IndexedCurveNames[CurveIndex].CurveName == CurveName)
429     Записывает в TrackIndex значение CurveIndex
430     Выходит из ближайшего цикла или switch — break;
434 Если (TrackIndex < 0)
436   Возвращает 0.0f
439 Объявляет — UEScalarCurveWriter TrackWriter;
440 Вызывает Context.decompress_track(TrackIndex, TrackWriter)
442 Возвращает TrackWriter.SampleValue
```

<a id="sym-30183"></a>

## VisualFidelityToString

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 31 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END const TCHAR * VisualFidelityToString(ACLVisualFidelity Fidelity)
```

AST · строки 31–44

```
33 Выбор ветви — switch (Fidelity)
35   Ветка ACLVisualFidelity::Highest
36     Возвращает TEXT("Highest")
37   Ветка ACLVisualFidelity::Medium
38     Возвращает TEXT("Medium")
39   Ветка ACLVisualFidelity::Lowest
40     Возвращает TEXT("Lowest")
41   Ветка default
42     Возвращает TEXT("Unknown visual fidelity")
```

<a id="sym-30184"></a>

## UAnimationCompressionLibraryDatabase::UAnimationCompressionLibraryDatabase

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 46 · function

```
UAnimationCompressionLibraryDatabase::UAnimationCompressionLibraryDatabase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–71

```
47 Инициализирует — : Super(ObjectInitializer) , CurrentVisualFidelity(ACLVisualFidelity::Lowest) , NextFidelityChangeRequestID(0) #if WITH_EDITORONLY_DATA , HighestImportanceProportion(0.5f) // The rest remains in the anim sequences , MediumImportanceProportion(0.0f) // No medium quality tier by default , LowestImportanceProportion(0.5f) // By default we move 50% of the key frames to the database , StripLowestImportanceTier(false) // By default we don't strip the lowest tier
#endif
	, MaxStreamRequestSizeKB(1024)		// By default we stream 1 MB (1 chunk) at a time
	, DefaultVisualFidelity(ACLVisualFidelity::Lowest)
#if WITH_EDITORONLY_DATA
	// By default, in the editor we preview the full quality.
	// Our database context won't be used until we need to build the database for preview if we change this value. , PreviewVisualFidelity(ACLVisualFidelity::Highest) , NumAnimSequences(0) , AnimSequencesOldSizeKB(0) , AnimSequencesNewSizeKB(0) , DatabaseSizeKB(0) , DatabaseMetadataSizeKB(0) , MediumImportanceSizeKB(0) , LowImportanceSizeSizeKB(0)
70 Пустое тело функции.
```

<a id="sym-30185"></a>

## UAnimationCompressionLibraryDatabase::PostEditChangeProperty

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 74 · function

```
void UAnimationCompressionLibraryDatabase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–127

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
78 Если (PropertyChangedEvent.Property == nullptr)
80   Завершает вызов без значения
83 Объявляет — const FName ChangedPropertyName = PropertyChangedEvent.Property->GetFName();
85 Объявляет — bool bBuildDatabaseForPreview = false;
86 Объявляет — bool bUpdateStreaming = false;
88 Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UAnimationCompressionLibraryDatabase, LowestImportanceProportion))
91   Записывает в MediumImportanceProportion значение FMath::Clamp(MediumImportanceProportion, 0.0f, FMath::Clamp(1.0f - LowestImportanceProportion, 0.0f, 1.0f))
94   Записывает в HighestImportanceProportion значение FMath::Clamp(1.0f - LowestImportanceProportion - MediumImportanceProportion, 0.0f, 1.0f)
97   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
99     Записывает в bBuildDatabaseForPreview значение PreviewDatabaseStreamer != nullptr
102 Иначе
102   Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UAnimationCompressionLibraryDatabase, MediumImportanceProportion))
105     Записывает в LowestImportanceProportion значение FMath::Clamp(LowestImportanceProportion, 0.0f, FMath::Clamp(1.0f - MediumImportanceProportion, 0.0f, 1.0f))
108     Записывает в HighestImportanceProportion значение FMath::Clamp(1.0f - LowestImportanceProportion - MediumImportanceProportion, 0.0f, 1.0f)
111     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
113       Записывает в bBuildDatabaseForPreview значение PreviewDatabaseStreamer != nullptr
116   Иначе
116     Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UAnimationCompressionLibraryDatabase, PreviewVisualFidelity))
119       Записывает в bBuildDatabaseForPreview значение PreviewDatabaseStreamer == nullptr
120       Записывает в bUpdateStreaming значение true
123 Если (bBuildDatabaseForPreview || bUpdateStreaming)
125   Вызывает UpdatePreviewState(bBuildDatabaseForPreview)
```

<a id="sym-30186"></a>

## UAnimationCompressionLibraryDatabase::PreSave

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 129 · function

```
void UAnimationCompressionLibraryDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 129–154

```
131 Вызывает Super::PreSave(ObjectSaveContext)
134 Вызывает CookedCompressedBytes.Empty(0)
135 Вызывает CookedAnimSequenceMappings.Empty(0)
136 Вызывает CookedBulkData.RemoveBulkData()
138 Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
139 Если (TargetPlatform != nullptr && TargetPlatform->RequiresCookedData())
141   Объявляет — const bool bStripLowestTier = StripLowestImportanceTier.GetValueForPlatform(*TargetPlatform->IniPlatformName());
143   Объявляет — TArray<uint8> BulkData;
144   Вызывает BuildDatabase(CookedCompressedBytes, CookedAnimSequenceMappings, BulkData, bStripLowestTier)
146   Вызывает CookedBulkData.Lock(LOCK_READ_WRITE)
148   Объявляет — const uint32 BulkDataSize = BulkData.Num();
149   Объявляет — void* BulkDataToSave = CookedBulkData.Realloc(BulkDataSize);
150   Вызывает FMemory::Memcpy(BulkDataToSave, BulkData.GetData(), BulkDataSize)
152   Вызывает CookedBulkData.Unlock()
```

<a id="sym-30187"></a>

## UAnimationCompressionLibraryDatabase::BuildDatabase

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 156 · function

```
void UAnimationCompressionLibraryDatabase::BuildDatabase(TArray<uint8> & OutCompressedBytes,TArray<uint64> & OutAnimSequenceMappings,TArray<uint8> & OutBulkData,bool bStripLowestTier)
```

AST · строки 156–453

```
159 Вызывает OutCompressedBytes.Empty(0)
160 Вызывает OutAnimSequenceMappings.Empty(0)
161 Вызывает OutBulkData.Empty(0)
162 Записывает в NumAnimSequences значение 0
163 Записывает в AnimSequencesOldSizeKB значение 0
164 Записывает в AnimSequencesNewSizeKB значение 0
165 Записывает в DatabaseSizeKB значение 0
166 Записывает в DatabaseMetadataSizeKB значение 0
167 Записывает в MediumImportanceSizeKB значение 0
168 Записывает в LowImportanceSizeSizeKB значение 0
175 Объявляет — TArray<UAnimSequence*> CookedSequences;
176 Вызывает CookedSequences.Empty(AnimSequences.Num())
179 Объявляет — TSet<uint32> SequenceHashes;
180 Вызывает SequenceHashes.Empty(AnimSequences.Num())
182 Объявляет — const ITargetPlatform* CurrentPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
183 Объявляет — const uint32 LibraryHash = GetTypeHash(this);
189 Объявляет — TGuardValue<int32> FrameStrippingGuard(GPerformFrameStripping, 0);
191 Перебор — for (UAnimSequence* AnimSeq : AnimSequences)
193   Вызывает AnimSeq->RequestResidency(CurrentPlatform, LibraryHash)
196 Вызывает UE::Anim::IAnimSequenceCompilingManager::FinishCompilation(AnimSequences)
198 Объявляет — auto ReleaseResidency = [this, CurrentPlatform, &LibraryHash]() { for (UAnimSequence* AnimSeq : AnimSequences) { AnimSeq->ReleaseResidency(CurrentPlatform, LibraryHash); } };
206 Перебор — for (UAnimSequence* AnimSeq : AnimSequences)
208   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
209   Вызывает check(CompressedAnimSequence.Get().IsValid(AnimSeq))
211   Объявляет — UAnimBoneCompressionCodec_ACLDatabase* DatabaseCodec = Cast<UAnimBoneCompressionCodec_ACLDatabase>(CompressedAnimSequence.Get().BoneCompressionCodec);
212   Если (DatabaseCodec == nullptr || DatabaseCodec->DatabaseAsset != this)
214     Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL Database mapping is stale. '%ls' no longer references it. [%ls]", *AnimSeq->GetPathName(), *GetPathName())
215     Переходит к следующей итерации — continue;
218   Объявляет — const FACLDatabaseCompressedAnimData& AnimData = static_cast<const FACLDatabaseCompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
219   Если (!AnimData.IsValid())
221     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Cannot include a invalid sequence '%ls' in the ACL database. [%ls]", *AnimSeq->GetPathName(), *GetPathName())
222     Переходит к следующей итерации — continue;
225   Объявляет — bool bIsAlreadyInSet = false;
226   Вызывает SequenceHashes.Add(AnimData.SequenceNameHash, &bIsAlreadyInSet)
227   Если (bIsAlreadyInSet)
232     Переходит к следующей итерации — continue;
235   Вызывает CookedSequences.Add(AnimSeq)
238 Если (CookedSequences.Num() == 0)
240   Завершает вызов без значения
243 Объявляет — TArray<const acl::compressed_tracks*> ACLCompressedTracks;
244 Перебор — for (const UAnimSequence* AnimSeq : CookedSequences)
246   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
247   Объявляет — const FACLDatabaseCompressedAnimData& AnimData = static_cast<const FACLDatabaseCompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
248   Вызывает ACLCompressedTracks.Add(AnimData.GetCompressedTracks())
251 Объявляет — const int32 NumSequences = ACLCompressedTracks.Num();
253 Объявляет — acl::compression_database_settings Settings;
254 Записывает в Settings.low_importance_tier_proportion значение LowestImportanceProportion
255 Записывает в Settings.medium_importance_tier_proportion значение MediumImportanceProportion
257 Объявляет — TArray<acl::compressed_tracks*> ACLDBCompressedTracks;
258 Вызывает ACLDBCompressedTracks.AddZeroed(NumSequences)
260 Объявляет — acl::compressed_database* MergedDB = nullptr;
261 Объявляет — acl::error_result MergeResult = acl::build_database(ACLAllocatorImpl, Settings, ACLCompressedTracks.GetData(), NumSequences, ACLDBCompressedTracks.GetData(), MergedDB);
263 Если (MergeResult.any())
266   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to merge databases: %ls [%ls]", ANSI_TO_TCHAR(MergeResult.c_str()), *GetPathName())
267   Завершает вызов без значения
270 Ветка препроцессора — #if DO_GUARD_SLOW
273   Вызывает checkSlow(MergedDB->is_valid(true).empty())
275   Объявляет — acl::database_context<UEDefaultDatabaseSettings> DebugDatabaseContext;
276   Объявляет — const bool ContextInitResult = DebugDatabaseContext.initialize(ACLAllocatorImpl, *MergedDB);
277   Вызывает checkf(ContextInitResult, TEXT("ACL failed to initialize the database context"))
279   Перебор — for (const acl::compressed_tracks* CompressedTracks : ACLDBCompressedTracks)
281     Вызывает checkSlow(CompressedTracks->is_valid(true).empty())
282     Вызывает checkSlow(MergedDB->contains(*CompressedTracks))
283     Вызывает checkSlow(DebugDatabaseContext.contains(*CompressedTracks))
289 Объявляет — acl::compressed_database* SplitDB = nullptr;
290 Объявляет — uint8* SplitDBBulkDataMedium = nullptr;
291 Объявляет — uint8* SplitDBBulkDataLow = nullptr;
292 Объявляет — const acl::error_result SplitResult = acl::split_database_bulk_data(ACLAllocatorImpl, *MergedDB, SplitDB, SplitDBBulkDataMedium, SplitDBBulkDataLow);
295 Вызывает ACLAllocatorImpl.deallocate(MergedDB, MergedDB->get_size())
296 Записывает в MergedDB значение nullptr
298 Если (SplitResult.any())
301   Перебор — for (acl::compressed_tracks* CompressedTracks : ACLDBCompressedTracks)
303     Вызывает ACLAllocatorImpl.deallocate(CompressedTracks, CompressedTracks->get_size())
306   Вызывает UE_LOGF(LogAnimationCompression, Error, "ACL failed to split database: %ls [%ls]", ANSI_TO_TCHAR(SplitResult.c_str()), *GetPathName())
308   Вызывает ReleaseResidency()
309   Завершает вызов без значения
312 Вызывает checkSlow(SplitDB->is_valid(true).empty())
314 Объявляет — const uint32 BulkDataSizeMedium = SplitDB->get_bulk_data_size(acl::quality_tier::medium_importance);
315 Объявляет — const uint32 BulkDataSizeLow = SplitDB->get_bulk_data_size(acl::quality_tier::lowest_importance);
316 Объявляет — uint32 BulkDataEffectiveSizeLow = BulkDataSizeLow;
319 Если (bStripLowestTier && SplitDB->has_bulk_data(acl::quality_tier::lowest_importance))
321   Объявляет — acl::compressed_database* StrippedDB = nullptr;
322   Объявляет — const acl::error_result StripResult = acl::strip_database_quality_tier(ACLAllocatorImpl, *SplitDB, acl::quality_tier::lowest_importance, StrippedDB);
324   Если (StripResult.any())
327     Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL failed to strip lowest database tier: %ls [%ls]", ANSI_TO_TCHAR(StripResult.c_str()), *GetPathName())
329   Иначе
332     Вызывает check(BulkDataSizeMedium == StrippedDB->get_bulk_data_size(acl::quality_tier::medium_importance))
335     Вызывает ACLAllocatorImpl.deallocate(SplitDB, SplitDB->get_size())
338     Записывает в SplitDB значение StrippedDB
341     Записывает в BulkDataEffectiveSizeLow значение 0
345 Объявляет — const uint32 CompressedDatabaseSize = SplitDB->get_size();
348 Объявляет — uint32 CompressedSequenceOffset = acl::align_to(CompressedDatabaseSize, 16);
356 Объявляет — SIZE_T TotalSizeSeqOld = 0;
357 Объявляет — SIZE_T TotalSizeSeqNew = 0;
359 Вызывает OutAnimSequenceMappings.Empty(NumSequences)
360 Цикл — for (int32 MappingIndex = 0; MappingIndex < NumSequences; ++MappingIndex)
362   Объявляет — UAnimSequence* AnimSeq = CookedSequences[MappingIndex];
364   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = const_cast<const UAnimSequence*>(AnimSeq)->GetCompressedData();
365   Объявляет — const acl::compressed_tracks* CompressedTracks = ACLDBCompressedTracks[MappingIndex];
366   Объявляет — FACLDatabaseCompressedAnimData& AnimData = static_cast<FACLDatabaseCompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
369   Записывает в CompressedSequenceOffset значение acl::align_to(CompressedSequenceOffset, 16)
372   Вызывает OutAnimSequenceMappings.Add((uint64(AnimData.SequenceNameHash) << 32) | uint64(CompressedSequenceOffset))
375   Обновляет CompressedSequenceOffset операцией += с CompressedTracks->get_size()
377   Обновляет TotalSizeSeqOld операцией += с ACLCompressedTracks[MappingIndex]->get_size()
378   Обновляет TotalSizeSeqNew операцией += с CompressedTracks->get_size()
381 Объявляет — auto BytesToMB = [](SIZE_T NumBytes) { return (double)NumBytes / (1024.0 * 1024.0); };
383 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL DB [%ls] Sequences (%u) went from %.2f MB -> %.2f MB. DB is %.2f MB", *GetPathName(), NumSequences, BytesToMB(TotalSizeSeqOld), BytesToMB(TotalSizeSeqNew), BytesToMB(SplitDB->get_total_size()))
385 Вызывает UE_LOGF(LogAnimationCompression, Log, "    DB metadata is %.2f MB", BytesToMB(SplitDB->get_size()))
386 Вызывает UE_LOGF(LogAnimationCompression, Log, "    DB medium tier is %.2f MB", BytesToMB(BulkDataSizeMedium))
387 Вызывает UE_LOGF(LogAnimationCompression, Log, "    DB lowest tier is %.2f MB%ls", BytesToMB(BulkDataSizeLow), bStripLowestTier ? TEXT(" (stripped)") : TEXT(""))
389 Объявляет — auto BytesToCeilKB = [](SIZE_T NumBytes) { return int32((NumBytes + 1023) / 1024); };
391 Записывает в NumAnimSequences значение NumSequences
392 Записывает в AnimSequencesOldSizeKB значение BytesToCeilKB(TotalSizeSeqOld)
393 Записывает в AnimSequencesNewSizeKB значение BytesToCeilKB(TotalSizeSeqNew)
394 Записывает в DatabaseSizeKB значение BytesToCeilKB(SplitDB->get_total_size())
395 Записывает в DatabaseMetadataSizeKB значение BytesToCeilKB(SplitDB->get_size())
396 Записывает в MediumImportanceSizeKB значение BytesToCeilKB(BulkDataSizeMedium)
397 Записывает в LowImportanceSizeSizeKB значение BytesToCeilKB(BulkDataSizeLow)
400 Вызывает OutAnimSequenceMappings.Sort()
403 Объявляет — const uint32 CompressedBytesSize = CompressedSequenceOffset;
406 Вызывает OutCompressedBytes.Empty(CompressedBytesSize)
407 Вызывает OutCompressedBytes.AddZeroed(CompressedBytesSize)
408 Вызывает FMemory::Memcpy(OutCompressedBytes.GetData(), SplitDB, CompressedDatabaseSize)
411 Записывает в CompressedSequenceOffset значение acl::align_to(CompressedDatabaseSize, 16)
413 Перебор — for (const acl::compressed_tracks* CompressedTracks : ACLDBCompressedTracks)
416   Записывает в CompressedSequenceOffset значение acl::align_to(CompressedSequenceOffset, 16)
419   Вызывает FMemory::Memcpy(OutCompressedBytes.GetData() + CompressedSequenceOffset, CompressedTracks, CompressedTracks->get_size())
422   Обновляет CompressedSequenceOffset операцией += с CompressedTracks->get_size()
426 Объявляет — uint32 BulkDataSize = BulkDataSizeMedium;
427 Если (!bStripLowestTier && BulkDataEffectiveSizeLow != 0)
429   Обновляет BulkDataSize операцией += с BulkDataEffectiveSizeLow
432 Вызывает OutBulkData.Empty(BulkDataSize)
433 Вызывает OutBulkData.AddZeroed(BulkDataSize)
434 Вызывает FMemory::Memcpy(OutBulkData.GetData(), SplitDBBulkDataMedium, BulkDataSizeMedium)
436 Если (!bStripLowestTier && BulkDataEffectiveSizeLow != 0)
438   Вызывает FMemory::Memcpy(OutBulkData.GetData() + BulkDataSizeMedium, SplitDBBulkDataLow, BulkDataEffectiveSizeLow)
442 Вызывает ACLAllocatorImpl.deallocate(SplitDB, CompressedDatabaseSize)
443 Вызывает ACLAllocatorImpl.deallocate(SplitDBBulkDataMedium, BulkDataSizeMedium)
444 Вызывает ACLAllocatorImpl.deallocate(SplitDBBulkDataLow, BulkDataSizeLow)
447 Перебор — for (acl::compressed_tracks* CompressedTracks : ACLDBCompressedTracks)
449   Вызывает ACLAllocatorImpl.deallocate(CompressedTracks, CompressedTracks->get_size())
452 Вызывает ReleaseResidency()
```

<a id="sym-30188"></a>

## UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380102

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 199 · function

```
UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380102()
```

Лямбда AST · строки 199–204

```
198 Захват лямбды — [this, CurrentPlatform, &LibraryHash]
200 Перебор — for (UAnimSequence* AnimSeq : AnimSequences)
202   Вызывает AnimSeq->ReleaseResidency(CurrentPlatform, LibraryHash)
```

<a id="sym-30189"></a>

## UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380202

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 381 · function

```
UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380202(SIZE_T NumBytes)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает (double)NumBytes / (1024.0 * 1024.0)
```

<a id="sym-30190"></a>

## UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380302

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 389 · function

```
UAnimationCompressionLibraryDatabase::BuildDatabase::__anon23c285380302(SIZE_T NumBytes)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — []
389 Возвращает int32((NumBytes + 1023) / 1024)
```

<a id="sym-30191"></a>

## UAnimationCompressionLibraryDatabase::UpdatePreviewState

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 455 · function

```
void UAnimationCompressionLibraryDatabase::UpdatePreviewState(bool bBuildDatabase)
```

AST · строки 455–487

```
458 Если (bBuildDatabase)
461   Вызывает PreviewDatabaseStreamer.Reset()
462   Вызывает DatabaseContext.reset()
464   Вызывает BuildDatabase(PreviewCompressedBytes, PreviewAnimSequenceMappings, PreviewBulkData)
466   Если (PreviewCompressedBytes.Num() != 0)
469     Объявляет — const acl::compressed_database* CompressedDatabase = acl::make_compressed_database(PreviewCompressedBytes.GetData());
470     Вызывает check(CompressedDatabase != nullptr && CompressedDatabase->is_valid(false).empty())
472     Записывает в PreviewDatabaseStreamer значение MakeUnique<UEDatabasePreviewStreamer>(*CompressedDatabase, PreviewBulkData)
474     Объявляет — const bool ContextInitResult = DatabaseContext.initialize(ACLAllocatorImpl, *CompressedDatabase, *PreviewDatabaseStreamer, *PreviewDatabaseStreamer);
475     Вызывает checkf(ContextInitResult, TEXT("ACL failed to initialize the database context"))
478     Записывает в CurrentVisualFidelity значение ACLVisualFidelity::Lowest
483 Если (DatabaseContext.is_initialized())
485   Вызывает SetVisualFidelity(PreviewVisualFidelity)
```

<a id="sym-30192"></a>

## UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 489 · function

```
bool UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList()
```

AST с фрагментами · строки 489–560

```
492 Объявляет — TArray<TObjectPtr<UAnimSequence>> ReferencingAnimSequences;
493 Цикл — for (TObjectIterator<UAnimSequence> It; It; ++It)
495   Объявляет — UAnimSequence* AnimSeq = *It;
496   Если (AnimSeq->GetOutermost() == GetTransientPackage())
498     Переходит к следующей итерации — continue;
501   Объявляет — UAnimBoneCompressionSettings* Settings = AnimSeq->BoneCompressionSettings;
502   Если (Settings == nullptr || Settings->Codecs.Num() != 1)
504     Переходит к следующей итерации — continue;
507   Объявляет — UAnimBoneCompressionCodec_ACLDatabase* DatabaseCodec = Cast<UAnimBoneCompressionCodec_ACLDatabase>(Settings->Codecs[0]);
508   Если (DatabaseCodec != nullptr && DatabaseCodec->DatabaseAsset == this)
510     Вызывает ReferencingAnimSequences.Add(AnimSeq)
515 Операция — struct FCompareObjectNames { FORCEINLINE bool operator()(const UAnimSequence& Lhs, const UAnimSequence& Rhs) const { return Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0; } }
522 Вызывает ReferencingAnimSequences.Sort(FCompareObjectNames())
525 Объявляет — const int32 NumSeqs = ReferencingAnimSequences.Num();
526 Объявляет — bool bIsDirty = false;
527 Если (AnimSequences.Num() == NumSeqs)
529   Цикл — for (int32 SeqIdx = 0; SeqIdx < NumSeqs; ++SeqIdx)
531     Если (AnimSequences[SeqIdx] != ReferencingAnimSequences[SeqIdx])
534       Записывает в bIsDirty значение true
535       Выходит из ближайшего цикла или switch — break;
539 Иначе
542   Записывает в bIsDirty значение true
545 Если (bIsDirty)
548   Вызывает Swap(AnimSequences, ReferencingAnimSequences)
550   Вызывает MarkPackageDirty()
553   Если (PreviewDatabaseStreamer)
555     Вызывает UpdatePreviewState(true)
559 Возвращает bIsDirty
```

<a id="sym-30193"></a>

## UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList::FCompareObjectNames::operator ()

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 517 · function

```
bool UAnimationCompressionLibraryDatabase::UpdateReferencingAnimSequenceList::FCompareObjectNames::operator ()(const UAnimSequence & Lhs,const UAnimSequence & Rhs) const
```

AST · строки 517–520

```
519 Возвращает Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0
```

<a id="sym-30194"></a>

## FailAllRequests

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 563 · function

```
void FailAllRequests(const TArray<FFidelityChangeRequest> & Requests)
```

AST · строки 563–572

```
565 Перебор — for (const FFidelityChangeRequest& Request : Requests)
567   Если (Request.Result != nullptr)
569     Записывает в *Request.Result значение ACLVisualFidelityChangeResult::Failed
```

<a id="sym-30195"></a>

## UAnimationCompressionLibraryDatabase::BeginDestroy

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 574 · function

```
void UAnimationCompressionLibraryDatabase::BeginDestroy()
```

AST с фрагментами · строки 574–615

```
576 Вызывает Super::BeginDestroy()
579 Если (FidelityUpdateTickerHandle.IsValid())
581   Вызывает FTSTicker::RemoveTicker(FidelityUpdateTickerHandle)
582   Вызывает FidelityUpdateTickerHandle.Reset()
586 Вызывает FailAllRequests(FidelityChangeRequests)
587 Вызывает FidelityChangeRequests.Empty()
589 Если (DatabaseStreamer)
592   Объявляет — UEDatabaseStreamer* Streamer = (UEDatabaseStreamer*)DatabaseStreamer.Release();
593   Вызывает Streamer->WaitForStreamingToComplete()
596   Вызывает DatabaseContext.reset()
599   Операция — delete Streamer
602 Ветка препроцессора — #if WITH_EDITORONLY_DATA
603   Если (PreviewDatabaseStreamer)
606     Вызывает DatabaseContext.reset()
609     Вызывает PreviewDatabaseStreamer.Reset()
614 Операция — DatabaseContext.~database_context<UEDefaultDatabaseSettings>()
```

<a id="sym-30196"></a>

## UAnimationCompressionLibraryDatabase::PostLoad

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 617 · function

```
void UAnimationCompressionLibraryDatabase::PostLoad()
```

AST · строки 617–638

```
619 Вызывает Super::PostLoad()
621 Если (CookedCompressedBytes.Num() != 0)
623   Объявляет — const acl::compressed_database* CompressedDatabase = acl::make_compressed_database(CookedCompressedBytes.GetData());
624   Вызывает check(CompressedDatabase != nullptr && CompressedDatabase->is_valid(false).empty())
626   Записывает в DatabaseStreamer значение MakeUnique<UEDatabaseStreamer>(*CompressedDatabase, CookedBulkData)
628   Объявляет — const bool ContextInitResult = DatabaseContext.initialize(ACLAllocatorImpl, *CompressedDatabase, *DatabaseStreamer, *DatabaseStreamer);
629   Вызывает checkf(ContextInitResult, TEXT("ACL failed to initialize the database context"))
632 Если (!GIsEditor)
636   Вызывает SetVisualFidelity(DefaultVisualFidelity)
```

<a id="sym-30197"></a>

## UAnimationCompressionLibraryDatabase::Serialize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 640 · function

```
void UAnimationCompressionLibraryDatabase::Serialize(FArchive & Ar)
```

AST · строки 640–685

```
642 Вызывает Super::Serialize(Ar)
644 Объявляет — bool bCooked = Ar.IsCooking();
645 Операция — Ar << bCooked
648 Если (bCooked)
650   Вызывает CookedBulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
651   Вызывает CookedBulkData.Serialize(Ar, this, INDEX_NONE, false)
653 Иначе
653   Если (Ar.IsCountingMemory())
656     Если (DatabaseContext.is_initialized() && DatabaseStreamer)
658       Объявляет — const uint8* MediumTierData = DatabaseStreamer->get_bulk_data(acl::quality_tier::medium_importance);
659       Если (MediumTierData != nullptr)
661         Объявляет — const uint32 MediumTierSize = DatabaseContext.get_compressed_database()->get_bulk_data_size(acl::quality_tier::medium_importance);
664         Объявляет — TArray<uint8> Tmp;
665         Вызывает Tmp.Empty(MediumTierSize)
666         Вызывает Tmp.AddZeroed(MediumTierSize)
668         Операция — Ar << Tmp
671       Объявляет — const uint8* LowestTierData = DatabaseStreamer->get_bulk_data(acl::quality_tier::lowest_importance);
672       Если (LowestTierData != nullptr)
674         Объявляет — const uint32 LowestTierSize = DatabaseContext.get_compressed_database()->get_bulk_data_size(acl::quality_tier::lowest_importance);
677         Объявляет — TArray<uint8> Tmp;
678         Вызывает Tmp.Empty(LowestTierSize)
679         Вызывает Tmp.AddZeroed(LowestTierSize)
681         Операция — Ar << Tmp
```

<a id="sym-30198"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 687 · function

```
void UAnimationCompressionLibraryDatabase::SetVisualFidelity(ACLVisualFidelity VisualFidelity)
```

Передаёт управление SetVisualFidelityImpl с аргументами VisualFidelity, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает SetVisualFidelityImpl(VisualFidelity, nullptr)
```

<a id="sym-30199"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 692 · function

```
uint32 UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl(ACLVisualFidelity VisualFidelity,ACLVisualFidelityChangeResult * OutResult)
```

AST · строки 692–792

```
695 Вызывает check(IsInGameThread())
697 Ветка препроцессора — #if WITH_EDITORONLY_DATA
698   Если (!DatabaseContext.is_initialized())
702     Вызывает UpdatePreviewState(true)
706 Вызывает check(DatabaseContext.is_initialized())
708 Объявляет — const bool bIsFirstRequest = FidelityChangeRequests.Num() == 0;
709 Объявляет — const ACLVisualFidelity FinalEffectiveFidelity = bIsFirstRequest ? CurrentVisualFidelity : FidelityChangeRequests.Last().Fidelity;
712 Если (VisualFidelity == FinalEffectiveFidelity)
714   Если (OutResult != nullptr)
716     Записывает в *OutResult значение ACLVisualFidelityChangeResult::Completed
719   Возвращает ~0U
722 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database is requesting visual fidelity %ls [%ls]", VisualFidelityToString(VisualFidelity), *GetPathName())
724 Объявляет — const uint32 RequestID = NextFidelityChangeRequestID++;
729 Выбор ветви — switch (FinalEffectiveFidelity)
731   Ветка ACLVisualFidelity::Highest
732     Выбор ветви — switch (VisualFidelity)
734       Ветка ACLVisualFidelity::Medium
736         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Medium, false })
737         Выходит из ближайшего цикла или switch — break;
738       Ветка ACLVisualFidelity::Lowest
740         Вызывает FidelityChangeRequests.Add({ nullptr, RequestID, ACLVisualFidelity::Medium, false })
741         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Lowest, false })
742         Выходит из ближайшего цикла или switch — break;
743       Ветка default
744         Вызывает checkf(false, TEXT("Unexpected visual fidelity value"))
745         Выходит из ближайшего цикла или switch — break;
747     Выходит из ближайшего цикла или switch — break;
748   Ветка ACLVisualFidelity::Medium
749     Выбор ветви — switch (VisualFidelity)
751       Ветка ACLVisualFidelity::Highest
753         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Highest, false })
754         Выходит из ближайшего цикла или switch — break;
755       Ветка ACLVisualFidelity::Lowest
757         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Lowest, false })
758         Выходит из ближайшего цикла или switch — break;
759       Ветка default
760         Вызывает checkf(false, TEXT("Unexpected visual fidelity value"))
761         Выходит из ближайшего цикла или switch — break;
763     Выходит из ближайшего цикла или switch — break;
764   Ветка ACLVisualFidelity::Lowest
765     Выбор ветви — switch (VisualFidelity)
767       Ветка ACLVisualFidelity::Highest
769         Вызывает FidelityChangeRequests.Add({ nullptr, RequestID, ACLVisualFidelity::Medium, false })
770         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Highest, false })
771         Выходит из ближайшего цикла или switch — break;
772       Ветка ACLVisualFidelity::Medium
774         Вызывает FidelityChangeRequests.Add({ OutResult, RequestID, ACLVisualFidelity::Medium, false })
775         Выходит из ближайшего цикла или switch — break;
776       Ветка default
777         Вызывает checkf(false, TEXT("Unexpected visual fidelity value"))
778         Выходит из ближайшего цикла или switch — break;
780     Выходит из ближайшего цикла или switch — break;
784 Если (bIsFirstRequest)
786   Вызывает check(!FidelityUpdateTickerHandle.IsValid())
787   Объявляет — auto UpdateVisualFidelity = [this](float DeltaTime) { return UpdateVisualFidelityTicker(DeltaTime); };
788   Записывает в FidelityUpdateTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ACLDBStreamOut"), 0.0F, UpdateVisualFidelity)
791 Возвращает RequestID
```

<a id="sym-30200"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl::__anon23c285380402

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 787 · function

```
UAnimationCompressionLibraryDatabase::SetVisualFidelityImpl::__anon23c285380402(float DeltaTime)
```

Лямбда AST · строки 787–787

```
787 Захват лямбды — [this]
787 Возвращает UpdateVisualFidelityTicker(DeltaTime)
```

<a id="sym-30201"></a>

## UAnimationCompressionLibraryDatabase::CancelVisualFidelityRequestImpl

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 794 · function

```
void UAnimationCompressionLibraryDatabase::CancelVisualFidelityRequestImpl(uint32 RequestID)
```

AST · строки 794–829

```
797 Вызывает check(IsInGameThread())
800 Если (RequestID == ~0U)
802   Завершает вызов без значения
807 Цикл — for (int32 RequestIndex = FidelityChangeRequests.Num() - 1; RequestIndex >= 0; --RequestIndex)
809   Объявляет — FFidelityChangeRequest& Request = FidelityChangeRequests[RequestIndex];
810   Если (Request.RequestID != RequestID)
813     Переходит к следующей итерации — continue;
817   Если (Request.bIsInProgress)
821     Записывает в Request.Result значение nullptr
823   Иначе
826     Вызывает FidelityChangeRequests.RemoveAt(RequestIndex)
```

<a id="sym-30202"></a>

## LogRequestResult

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 831 · function

```
void LogRequestResult(const UAnimationCompressionLibraryDatabase & Database,acl::database_stream_request_result Result)
```

AST · строки 831–856

```
833 Выбор ветви — switch (Result)
835   Ветка default
836     Вызывает UE_LOGF(LogAnimationCompression, Log, "Unknown ACL database stream request result: %u [%ls]", uint32(Result), *Database.GetPathName())
837     Выходит из ближайшего цикла или switch — break;
838   Ветка acl::database_stream_request_result::done
839     Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database streaming is done [%ls]", *Database.GetPathName())
840     Выходит из ближайшего цикла или switch — break;
841   Ветка acl::database_stream_request_result::dispatched
842     Выходит из ближайшего цикла или switch — break;
843   Ветка acl::database_stream_request_result::streaming_in_progress
844     Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database streaming is already in progress [%ls]", *Database.GetPathName())
845     Выходит из ближайшего цикла или switch — break;
846   Ветка acl::database_stream_request_result::context_not_initialized
847     Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database context not initialized [%ls]", *Database.GetPathName())
848     Выходит из ближайшего цикла или switch — break;
849   Ветка acl::database_stream_request_result::invalid_database_tier
850     Вызывает UE_LOGF(LogAnimationCompression, Log, "Specified ACL database tier is invalid [%ls]", *Database.GetPathName())
851     Выходит из ближайшего цикла или switch — break;
852   Ветка acl::database_stream_request_result::no_free_streaming_requests
853     Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to find a free ACL database streaming request [%ls]", *Database.GetPathName())
854     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-30203"></a>

## CalculateNumChunksToStream

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 858 · function

```
uint32 CalculateNumChunksToStream(const acl::compressed_database & Database,uint32 MaxStreamRequestSizeKB)
```

AST · строки 858–868

```
860 Если (MaxStreamRequestSizeKB == 0)
862   Возвращает ~0U
865 Объявляет — const uint32 MaxStreamRequestSize = MaxStreamRequestSizeKB * 1024;
866 Объявляет — const uint32 MaxChunkSize = Database.get_max_chunk_size();
867 Возвращает FMath::Max<uint32>(MaxStreamRequestSize / MaxChunkSize, 1)
```

<a id="sym-30204"></a>

## UAnimationCompressionLibraryDatabase::UpdateVisualFidelityTicker

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 878 · function

```
bool UAnimationCompressionLibraryDatabase::UpdateVisualFidelityTicker(float DeltaTime)
```

AST · строки 878–1062

```
880 Вызывает check(DatabaseContext.is_initialized())
882 Объявляет — const uint32 NumChunksToStream = CalculateNumChunksToStream(*DatabaseContext.get_compressed_database(), MaxStreamRequestSizeKB);
884 Цикл с условием — while (FidelityChangeRequests.Num() != 0)
886   Объявляет — FFidelityChangeRequest& Request = FidelityChangeRequests[0];
887   Вызывает check(Request.Fidelity != CurrentVisualFidelity)
889   Объявляет — bool bIsRequestCompleted = false;
890   Объявляет — acl::database_stream_request_result Result = acl::database_stream_request_result::context_not_initialized;
892   Выбор ветви — switch (CurrentVisualFidelity)
894     Ветка default
895     Ветка ACLVisualFidelity::Highest
899       Если (!ensureMsgf(Request.Fidelity == ACLVisualFidelity::Medium, TEXT("Unexpected visual fidelity value")))
902         Вызывает FailAllRequests(FidelityChangeRequests)
903         Вызывает FidelityChangeRequests.Empty()
905       Иначе
908         Записывает в Result значение DatabaseContext.stream_out(acl::quality_tier::lowest_importance, NumChunksToStream)
909         Вызывает LogRequestResult(*this, Result)
911         Выбор ветви — switch (Result)
913           Ветка acl::database_stream_request_result::done
915             Записывает в bIsRequestCompleted значение true
916             Выходит из ближайшего цикла или switch — break;
917           Ветка acl::database_stream_request_result::dispatched
919             Записывает в Request.bIsInProgress значение true
920             Выходит из ближайшего цикла или switch — break;
921           Ветка acl::database_stream_request_result::streaming_in_progress
923             Вызывает checkf(Request.bIsInProgress, TEXT("Expected request to already be in progress"))
924             Выходит из ближайшего цикла или switch — break;
925           Ветка default
927             Вызывает checkf(false, TEXT("Something unexpected happened while ACL is streaming"))
928             Вызывает FailAllRequests(FidelityChangeRequests)
929             Вызывает FidelityChangeRequests.Empty()
930             Выходит из ближайшего цикла или switch — break;
935       Выходит из ближайшего цикла или switch — break;
936     Ветка ACLVisualFidelity::Medium
940       Вызывает checkf(Request.Fidelity == ACLVisualFidelity::Highest || Request.Fidelity == ACLVisualFidelity::Lowest, TEXT("Unexpected visual fidelity value"))
941       Если (Request.Fidelity != ACLVisualFidelity::Highest && Request.Fidelity != ACLVisualFidelity::Lowest)
944         Вызывает FailAllRequests(FidelityChangeRequests)
945         Вызывает FidelityChangeRequests.Empty()
947       Иначе
949         Если (Request.Fidelity == ACLVisualFidelity::Highest)
952           Записывает в Result значение DatabaseContext.stream_in(acl::quality_tier::lowest_importance, NumChunksToStream)
954         Иначе
957           Записывает в Result значение DatabaseContext.stream_out(acl::quality_tier::medium_importance, NumChunksToStream)
960         Вызывает LogRequestResult(*this, Result)
962         Выбор ветви — switch (Result)
964           Ветка acl::database_stream_request_result::done
966             Записывает в bIsRequestCompleted значение true
967             Выходит из ближайшего цикла или switch — break;
968           Ветка acl::database_stream_request_result::dispatched
970             Записывает в Request.bIsInProgress значение true
971             Выходит из ближайшего цикла или switch — break;
972           Ветка acl::database_stream_request_result::streaming_in_progress
974             Вызывает checkf(Request.bIsInProgress, TEXT("Expected request to already be in progress"))
975             Выходит из ближайшего цикла или switch — break;
976           Ветка default
978             Вызывает checkf(false, TEXT("Something unexpected happened while ACL is streaming"))
979             Вызывает FailAllRequests(FidelityChangeRequests)
980             Вызывает FidelityChangeRequests.Empty()
981             Выходит из ближайшего цикла или switch — break;
986       Выходит из ближайшего цикла или switch — break;
987     Ветка ACLVisualFidelity::Lowest
991       Если (!ensureMsgf(Request.Fidelity == ACLVisualFidelity::Medium, TEXT("Unexpected visual fidelity value")))
994         Вызывает FailAllRequests(FidelityChangeRequests)
995         Вызывает FidelityChangeRequests.Empty()
997       Иначе
1000         Записывает в Result значение DatabaseContext.stream_in(acl::quality_tier::medium_importance, NumChunksToStream)
1001         Вызывает LogRequestResult(*this, Result)
1003         Выбор ветви — switch (Result)
1005           Ветка acl::database_stream_request_result::done
1007             Записывает в bIsRequestCompleted значение true
1008             Выходит из ближайшего цикла или switch — break;
1009           Ветка acl::database_stream_request_result::dispatched
1011             Записывает в Request.bIsInProgress значение true
1012             Выходит из ближайшего цикла или switch — break;
1013           Ветка acl::database_stream_request_result::streaming_in_progress
1015             Вызывает checkf(Request.bIsInProgress, TEXT("Expected request to already be in progress"))
1016             Выходит из ближайшего цикла или switch — break;
1017           Ветка default
1019             Вызывает checkf(false, TEXT("Something unexpected happened while ACL is streaming"))
1020             Вызывает FailAllRequests(FidelityChangeRequests)
1021             Вызывает FidelityChangeRequests.Empty()
1022             Выходит из ближайшего цикла или switch — break;
1027       Выходит из ближайшего цикла или switch — break;
1031   Если (bIsRequestCompleted)
1033     Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database is changing visual fidelity from %ls to %ls [%ls]", VisualFidelityToString(CurrentVisualFidelity), VisualFidelityToString(Request.Fidelity), *GetPathName())
1035     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1037       Записывает в PreviewVisualFidelity значение Request.Fidelity
1040     Записывает в CurrentVisualFidelity значение Request.Fidelity
1041     Если (Request.Result != nullptr)
1043       Записывает в *Request.Result значение ACLVisualFidelityChangeResult::Completed
1046     Вызывает FidelityChangeRequests.RemoveAt(0)
1048   Иначе
1050     Выходит из ближайшего цикла или switch — break;
1054 Объявляет — const bool bHasMoreRequests = FidelityChangeRequests.Num() != 0;
1055 Если (!bHasMoreRequests)
1058   Вызывает FidelityUpdateTickerHandle.Reset()
1061 Возвращает bHasMoreRequests
```

<a id="sym-30205"></a>

## FSetDatabaseVisualFidelityAction::FSetDatabaseVisualFidelityAction

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1067 · function

```
FSetDatabaseVisualFidelityAction::FSetDatabaseVisualFidelityAction(UAnimationCompressionLibraryDatabase * DatabaseAsset_,ACLVisualFidelity VisualFidelity_,ACLVisualFidelityChangeResult & OutResult_,const FLatentActionInfo & LatentInfo_)
```

AST · строки 1067–1075

```
1068 Инициализирует — : DatabaseAsset(DatabaseAsset_) , VisualFidelity(VisualFidelity_) , OutResult(OutResult_) , LatentInfo(LatentInfo_) , bIsDispatched(false) , RequestID(~0U)
1074 Пустое тело функции.
```

<a id="sym-30206"></a>

## FSetDatabaseVisualFidelityAction::UpdateOperation

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1077 · function

```
void FSetDatabaseVisualFidelityAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 1077–1110

```
1080 Вызывает check(IsInGameThread())
1082 Если (DatabaseAsset == nullptr)
1085   Записывает в OutResult значение ACLVisualFidelityChangeResult::Failed
1086   Вызывает Response.FinishAndTriggerIf(true, LatentInfo.ExecutionFunction, LatentInfo.Linkage, LatentInfo.CallbackTarget)
1087   Завершает вызов без значения
1090 Объявляет — bool bDispatchedNow = false;
1091 Если (!bIsDispatched)
1094   Записывает в bIsDispatched значение true
1095   Записывает в bDispatchedNow значение true
1096   Записывает в OutResult значение ACLVisualFidelityChangeResult::Dispatched
1097   Записывает в RequestID значение DatabaseAsset->SetVisualFidelityImpl(VisualFidelity, &OutResult)
1101 Объявляет — const bool bIsDone = OutResult != ACLVisualFidelityChangeResult::Dispatched;
1102 Если (bIsDone)
1104   Вызывает Response.FinishAndTriggerIf(bIsDone, LatentInfo.ExecutionFunction, LatentInfo.Linkage, LatentInfo.CallbackTarget)
1106 Иначе
1106   Если (bDispatchedNow)
1108     Вызывает Response.TriggerLink(LatentInfo.ExecutionFunction, LatentInfo.Linkage, LatentInfo.CallbackTarget)
```

<a id="sym-30207"></a>

## FSetDatabaseVisualFidelityAction::NotifyObjectDestroyed

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1112 · function

```
void FSetDatabaseVisualFidelityAction::NotifyObjectDestroyed()
```

AST · строки 1112–1115

```
1113 Пустое тело функции.
```

<a id="sym-30208"></a>

## FSetDatabaseVisualFidelityAction::NotifyActionAborted

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1117 · function

```
void FSetDatabaseVisualFidelityAction::NotifyActionAborted()
```

AST · строки 1117–1125

```
1120 Если (bIsDispatched && RequestID != ~0U)
1122   Записывает в OutResult значение ACLVisualFidelityChangeResult::Failed
1123   Вызывает DatabaseAsset->CancelVisualFidelityRequestImpl(RequestID)
```

<a id="sym-30209"></a>

## FSetDatabaseVisualFidelityAction::GetDescription

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1128 · function

```
FString FSetDatabaseVisualFidelityAction::GetDescription() const
```

Возвращает результат TEXT с аргументами "Updating ACL database visual fidelity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает TEXT("Updating ACL database visual fidelity")
```

<a id="sym-30210"></a>

## UAnimationCompressionLibraryDatabase::SetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1145 · function

```
void UAnimationCompressionLibraryDatabase::SetVisualFidelity(UObject * WorldContextObject,FLatentActionInfo LatentInfo,UAnimationCompressionLibraryDatabase * DatabaseAsset,ACLVisualFidelityChangeResult & Result,ACLVisualFidelity VisualFidelity)
```

AST · строки 1145–1159

```
1148 Вызывает check(IsInGameThread())
1150 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1152   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
1153   Если (LatentManager.FindExistingAction<FSetDatabaseVisualFidelityAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1155     Объявляет — FSetDatabaseVisualFidelityAction* NewAction = new FSetDatabaseVisualFidelityAction(DatabaseAsset, VisualFidelity, Result, LatentInfo);
1156     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-30211"></a>

## UAnimationCompressionLibraryDatabase::GetVisualFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/AnimationCompressionLibraryDatabase.cpp, строка 1161 · function

```
ACLVisualFidelity UAnimationCompressionLibraryDatabase::GetVisualFidelity(UAnimationCompressionLibraryDatabase * DatabaseAsset)
```

AST · строки 1161–1165

```
1163 Вызывает checkf(DatabaseAsset != nullptr, TEXT("Cannot query null ACL database asset"))
1164 Возвращает DatabaseAsset != nullptr ? DatabaseAsset->CurrentVisualFidelity : ACLVisualFidelity::Lowest
```

<a id="sym-30212"></a>

## EditorDatabaseMonitor::MonitorTicker

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.cpp, строка 19 · function

```
bool EditorDatabaseMonitor::MonitorTicker(float DeltaTime)
```

AST · строки 19–39

```
22 Объявляет — TArray<TWeakObjectPtr<UAnimationCompressionLibraryDatabase>> DirtyDatabasesTmp;
24 Объявляет — FScopeLock Lock(&DirtyDatabasesCS);
25 Вызывает Swap(DirtyDatabases, DirtyDatabasesTmp)
29 Перебор — for (TWeakObjectPtr<UAnimationCompressionLibraryDatabase>& DatabasePtr : DirtyDatabasesTmp)
31   Если (UAnimationCompressionLibraryDatabase* Database = DatabasePtr.Get())
33     Вызывает Database->UpdateReferencingAnimSequenceList()
37 Объявляет — const bool bFireTickerAgainAfterDelay = true;
38 Возвращает bFireTickerAgainAfterDelay
```

<a id="sym-30213"></a>

## EditorDatabaseMonitor::RegisterMonitor

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.cpp, строка 41 · function

```
void EditorDatabaseMonitor::RegisterMonitor()
```

AST · строки 41–52

```
43 Если (MonitorTickerHandle.IsValid())
45   Завершает вызов без значения
49 Объявляет — const float TickerDelay = 0.3F;
51 Записывает в MonitorTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ACLEditorDatabaseMonitor"), TickerDelay, MonitorTicker)
```

<a id="sym-30214"></a>

## EditorDatabaseMonitor::UnregisterMonitor

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.cpp, строка 54 · function

```
void EditorDatabaseMonitor::UnregisterMonitor()
```

AST · строки 54–61

```
56 Если (MonitorTickerHandle.IsValid())
58   Вызывает FTSTicker::RemoveTicker(MonitorTickerHandle)
59   Вызывает MonitorTickerHandle.Reset()
```

<a id="sym-30215"></a>

## EditorDatabaseMonitor::MarkDirty

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.cpp, строка 63 · function

```
void EditorDatabaseMonitor::MarkDirty(UAnimationCompressionLibraryDatabase * Database)
```

AST · строки 63–73

```
65 Если (Database == nullptr)
67   Завершает вызов без значения
71 Объявляет — FScopeLock Lock(&DirtyDatabasesCS);
72 Вызывает DirtyDatabases.AddUnique(Database)
```

<a id="sym-30216"></a>

## EditorDatabaseMonitor::RegisterMonitor

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.h, строка 15 · prototype

```
void EditorDatabaseMonitor::RegisterMonitor()
```

[Разбор связанной реализации](symbols-0031.md#sym-30213)

<a id="sym-30217"></a>

## EditorDatabaseMonitor::UnregisterMonitor

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.h, строка 16 · prototype

```
void EditorDatabaseMonitor::UnregisterMonitor()
```

[Разбор связанной реализации](symbols-0031.md#sym-30214)

<a id="sym-30218"></a>

## EditorDatabaseMonitor::MarkDirty

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/EditorDatabaseMonitor.h, строка 18 · prototype

```
void EditorDatabaseMonitor::MarkDirty(UAnimationCompressionLibraryDatabase * Database)
```

[Разбор связанной реализации](symbols-0031.md#sym-30215)

<a id="sym-30219"></a>

## UEDatabasePreviewStreamer::UEDatabasePreviewStreamer

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 22 · function

```
UEDatabasePreviewStreamer::UEDatabasePreviewStreamer(const acl::compressed_database & CompressedDatabase,const TArray<uint8> & BulkData_)
```

AST · строки 22–30

```
23 Инициализирует — : database_streamer(Requests, acl::k_num_database_tiers)
25 Объявляет — const uint32 BulkDataMediumSize = CompressedDatabase.get_bulk_data_size(acl::quality_tier::medium_importance);
27 Объявляет — const uint8* BulkDataMedium = BulkData_.GetData();
28 Записывает в BulkData[0] значение BulkDataMedium
29 Записывает в BulkData[1] значение BulkDataMedium + BulkDataMediumSize
```

<a id="sym-30220"></a>

## UEDatabasePreviewStreamer::is_initialized

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 32 · function

```
bool UEDatabasePreviewStreamer::is_initialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-30221"></a>

## UEDatabasePreviewStreamer::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 34 · function

```
const uint8_t * UEDatabasePreviewStreamer::get_bulk_data(acl::quality_tier Tier) const
```

AST · строки 34–39

```
36 Вызывает checkf(Tier != acl::quality_tier::highest_importance, TEXT("Unexpected quality tier"))
37 Объявляет — const uint32 TierIndex = uint32(Tier) - 1;
38 Возвращает BulkData[TierIndex]
```

<a id="sym-30222"></a>

## UEDatabasePreviewStreamer::stream_in

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 41 · function

```
void UEDatabasePreviewStreamer::stream_in(uint32_t Offset,uint32_t Size,bool CanAllocateBulkData,acl::quality_tier Tier,acl::streaming_request_id RequestID)
```

AST · строки 41–45

```
43 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database bulk data is streaming in!")
44 Вызывает complete(RequestID)
```

<a id="sym-30223"></a>

## UEDatabasePreviewStreamer::stream_out

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 47 · function

```
void UEDatabasePreviewStreamer::stream_out(uint32_t Offset,uint32_t Size,bool CanDeallocateBulkData,acl::quality_tier Tier,acl::streaming_request_id RequestID)
```

AST · строки 47–51

```
49 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL database bulk data is streaming out!")
50 Вызывает complete(RequestID)
```

<a id="sym-30224"></a>

## UEDatabasePreviewStreamer::UEDatabasePreviewStreamer

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 54 · prototype

```
UEDatabasePreviewStreamer::UEDatabasePreviewStreamer(const UEDatabasePreviewStreamer &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-30225"></a>

## UEDatabasePreviewStreamer::operator =

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabasePreviewStreamer.h, строка 55 · prototype

```
UEDatabasePreviewStreamer & UEDatabasePreviewStreamer::operator =(const UEDatabasePreviewStreamer &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30226"></a>

## UEDatabaseStreamer::UEDatabaseStreamer

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 25 · function

```
UEDatabaseStreamer::UEDatabaseStreamer(const acl::compressed_database & CompressedDatabase,FByteBulkData & StreamableBulkData_)
```

AST · строки 25–46

```
26 Инициализирует — : database_streamer(Requests, acl::k_num_database_tiers) , StreamableBulkData(StreamableBulkData_) , PendingIORequest(nullptr)
30 Записывает в BulkData[0] значение BulkData[1] = nullptr
32 Объявляет — const uint32 BulkDataMediumSize = CompressedDatabase.get_bulk_data_size(acl::quality_tier::medium_importance);
33 Объявляет — const uint32 BulkDataLowSize = CompressedDatabase.get_bulk_data_size(acl::quality_tier::lowest_importance);
35 Записывает в BulkDataSize[0] значение BulkDataMediumSize
36 Записывает в BulkDataSize[1] значение BulkDataLowSize
38 Ветка препроцессора — #if WITH_VMEM_MANAGEMENT
42   Записывает в StreamedBulkDataBlock значение FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(BulkDataTotalSize)
43   Записывает в BulkDataPtr значение static_cast<uint8*>(StreamedBulkDataBlock.GetVirtualPointer())
44   Записывает в bIsBulkDataCommited значение false
```

<a id="sym-30227"></a>

## UEDatabaseStreamer::~UEDatabaseStreamer

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 48 · function

```
UEDatabaseStreamer::~UEDatabaseStreamer()
```

AST · строки 48–59

```
51 Вызывает WaitForStreamingToComplete()
53 Ветка препроцессора — #if WITH_VMEM_MANAGEMENT
54   Вызывает StreamedBulkDataBlock.FreeVirtual()
55   Ветка препроцессора — #else
56     Операция — delete[] BulkData[0]
57     Операция — delete[] BulkData[1]
```

<a id="sym-30228"></a>

## UEDatabaseStreamer::is_initialized

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 61 · function

```
bool UEDatabaseStreamer::is_initialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-30229"></a>

## UEDatabaseStreamer::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 63 · function

```
const uint8_t * UEDatabaseStreamer::get_bulk_data(acl::quality_tier Tier) const
```

AST · строки 63–68

```
65 Вызывает checkf(Tier != acl::quality_tier::highest_importance, TEXT("Unexpected quality tier"))
66 Объявляет — const uint32 TierIndex = uint32(Tier) - 1;
67 Возвращает BulkData[TierIndex]
```

<a id="sym-30230"></a>

## UEDatabaseStreamer::stream_in

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 70 · function

```
void UEDatabaseStreamer::stream_in(uint32_t Offset,uint32_t Size,bool CanAllocateBulkData,acl::quality_tier Tier,acl::streaming_request_id RequestID)
```

AST · строки 70–125

```
72 Объявляет — const uint32 TierIndex = uint32(Tier) - 1;
73 Объявляет — const uint32 TierBulkDataSize = BulkDataSize[TierIndex];
75 Вызывает checkf(Offset < TierBulkDataSize, TEXT("Steam offset is outside of the bulk data range"))
76 Вызывает checkf(Size <= TierBulkDataSize, TEXT("Stream size is larger than the bulk data size"))
77 Вызывает checkf(uint64(Offset) + uint64(Size) <= uint64(TierBulkDataSize), TEXT("Streaming request is outside of the bulk data range"))
78 Вызывает checkf(Tier != acl::quality_tier::highest_importance, TEXT("Unexpected quality tier"))
81 Вызывает WaitForStreamingToComplete()
83 Объявляет — FBulkDataIORequestCallBack AsyncFileCallBack = [this, RequestID](bool bWasCancelled, IBulkDataIORequest* Req) { UE_LOGF(LogAnimationCompression, Log, "ACL completed the stream in request!"); // Tell ACL whether the streaming request was a success or not, this is thread safe if (bWasCancelled) this->cancel(RequestID); else this->complete(RequestID); };
94 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL starting a new stream in request!")
97 Если (CanAllocateBulkData)
99   Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL is allocating the database bulk data!")
101   Ветка препроцессора — #if WITH_VMEM_MANAGEMENT
102     Вызывает check(!bIsBulkDataCommited)
103     Вызывает StreamedBulkDataBlock.Commit()
104     Записывает в bIsBulkDataCommited значение true
105     Ветка препроцессора — #else
106       Вызывает check(BulkData[TierIndex] == nullptr)
107       Записывает в BulkData[TierIndex] значение new uint8[TierBulkDataSize]
112 Объявляет — const uint32 BulkDataTierStartOffset = Tier == acl::quality_tier::medium_importance ? 0 : BulkDataSize[0];
113 Объявляет — const uint64 BulkDataReadOffset = BulkDataTierStartOffset + Offset;
115 Объявляет — uint8* StreamedBulkDataPtr = BulkData[TierIndex];
116 Объявляет — uint8* DestBulkDataPtr = StreamedBulkDataPtr + Offset;
118 Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("ACL")
119 Записывает в PendingIORequest значение StreamableBulkData.CreateStreamingRequest(BulkDataReadOffset, Size, AIOP_Low, &AsyncFileCallBack, DestBulkDataPtr)
120 Если (PendingIORequest == nullptr)
122   Вызывает UE_LOGF(LogAnimationCompression, Warning, "ACL failed to initiate database stream in request!")
123   Вызывает cancel(RequestID)
```

<a id="sym-30231"></a>

## UEDatabaseStreamer::stream_in::__anon65adcfb30102

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 84 · function

```
UEDatabaseStreamer::stream_in::__anon65adcfb30102(bool bWasCancelled, IBulkDataIORequest* Req)
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [this, RequestID]
85 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL completed the stream in request!")
88 Если (bWasCancelled)
89   Вызывает this->cancel(RequestID)
90 Иначе
91   Вызывает this->complete(RequestID)
```

<a id="sym-30232"></a>

## UEDatabaseStreamer::stream_out

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 127 · function

```
void UEDatabaseStreamer::stream_out(uint32_t Offset,uint32_t Size,bool CanDeallocateBulkData,acl::quality_tier Tier,acl::streaming_request_id RequestID)
```

AST · строки 127–161

```
129 Объявляет — const uint32 TierIndex = uint32(Tier) - 1;
130 Объявляет — const uint32 TierBulkDataSize = BulkDataSize[TierIndex];
132 Вызывает checkf(Offset < TierBulkDataSize, TEXT("Steam offset is outside of the bulk data range"))
133 Вызывает checkf(Size <= TierBulkDataSize, TEXT("Stream size is larger than the bulk data size"))
134 Вызывает checkf(uint64(Offset) + uint64(Size) <= uint64(TierBulkDataSize), TEXT("Streaming request is outside of the bulk data range"))
135 Вызывает checkf(Tier != acl::quality_tier::highest_importance, TEXT("Unexpected quality tier"))
138 Вызывает WaitForStreamingToComplete()
140 Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL is streaming out a database!")
143 Если (CanDeallocateBulkData)
146   Вызывает UE_LOGF(LogAnimationCompression, Log, "ACL is deallocating the database bulk data!")
148   Ветка препроцессора — #if WITH_VMEM_MANAGEMENT
149     Вызывает check(bIsBulkDataCommited)
150     Вызывает StreamedBulkDataBlock.Decommit()
151     Записывает в bIsBulkDataCommited значение false
152     Ветка препроцессора — #else
153       Вызывает check(BulkData[TierIndex] != nullptr)
154       Операция — delete[] BulkData[TierIndex]
155       Записывает в BulkData[TierIndex] значение nullptr
160 Вызывает complete(RequestID)
```

<a id="sym-30233"></a>

## UEDatabaseStreamer::WaitForStreamingToComplete

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 163 · function

```
void UEDatabaseStreamer::WaitForStreamingToComplete()
```

AST · строки 163–171

```
165 Если (PendingIORequest != nullptr)
167   Вызывает verify(PendingIORequest->WaitCompletion())
168   Операция — delete PendingIORequest
169   Записывает в PendingIORequest значение nullptr
```

<a id="sym-30234"></a>

## UEDatabaseStreamer::UEDatabaseStreamer

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 174 · prototype

```
UEDatabaseStreamer::UEDatabaseStreamer(const UEDatabaseStreamer &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-30235"></a>

## UEDatabaseStreamer::operator =

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Private/UEDatabaseStreamer.h, строка 175 · prototype

```
UEDatabaseStreamer & UEDatabaseStreamer::operator =(const UEDatabaseStreamer &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30236"></a>

## ACLAllocator::allocate

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 101 · function

```
void * ACLAllocator::allocate(size_t size,size_t alignment=acl::iallocator::k_default_alignment)
```

Возвращает результат FMemory::Malloc с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FMemory::Malloc(size, alignment)
```

<a id="sym-30237"></a>

## ACLAllocator::deallocate

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 106 · function

```
void ACLAllocator::deallocate(void * ptr,size_t size)
```

Передаёт управление FMemory::Free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает FMemory::Free(ptr)
```

<a id="sym-30238"></a>

## UEQuatCast

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 115 · function

```
FQuat RTM_SIMD_CALL UEQuatCast(const FQuat4f & Input)
```

Возвращает результат FQuat с аргументами Input.X, Input.Y, Input.Z, Input.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FQuat(Input.X, Input.Y, Input.Z, Input.W)
```

<a id="sym-30239"></a>

## UEVector3Cast

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 116 · function

```
FVector RTM_SIMD_CALL UEVector3Cast(const FVector3f & Input)
```

Возвращает результат FVector с аргументами Input.X, Input.Y, Input.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает FVector(Input.X, Input.Y, Input.Z)
```

<a id="sym-30240"></a>

## UEVector3Cast

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 117 · function

```
FVector RTM_SIMD_CALL UEVector3Cast(const FVector3d & Input)
```

Возвращает результат FVector с аргументами Input.X, Input.Y, Input.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FVector(Input.X, Input.Y, Input.Z)
```

<a id="sym-30241"></a>

## UEVector3ToACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 119 · function

```
rtm::vector4f RTM_SIMD_CALL UEVector3ToACL(const FVector3f & Input)
```

Возвращает результат rtm::vector_set с аргументами Input.X, Input.Y, Input.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает rtm::vector_set(Input.X, Input.Y, Input.Z)
```

<a id="sym-30242"></a>

## UEVector3ToACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 120 · function

```
rtm::vector4f RTM_SIMD_CALL UEVector3ToACL(const FVector & Input)
```

AST · строки 120–120

```
120 Возвращает rtm::vector_cast(rtm::vector_set(Input.X, Input.Y, Input.Z))
```

<a id="sym-30243"></a>

## ACLVector3ToUE

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 121 · function

```
FVector3f RTM_SIMD_CALL ACLVector3ToUE(rtm::vector4f_arg0 Input)
```

AST · строки 121–121

```
121 Возвращает FVector3f(rtm::vector_get_x(Input), rtm::vector_get_y(Input), rtm::vector_get_z(Input))
```

<a id="sym-30244"></a>

## UEQuatToACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 123 · function

```
rtm::quatf RTM_SIMD_CALL UEQuatToACL(const FQuat4f & Input)
```

Возвращает результат rtm::quat_set с аргументами Input.X, Input.Y, Input.Z, Input.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает rtm::quat_set(Input.X, Input.Y, Input.Z, Input.W)
```

<a id="sym-30245"></a>

## UEQuatToACL

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 124 · function

```
rtm::quatf RTM_SIMD_CALL UEQuatToACL(const FQuat & Input)
```

AST · строки 124–124

```
124 Возвращает rtm::quat_cast(rtm::quat_set(Input.X, Input.Y, Input.Z, Input.W))
```

<a id="sym-30246"></a>

## ACLQuatToUE

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 125 · function

```
FQuat4f RTM_SIMD_CALL ACLQuatToUE(rtm::quatf_arg0 Input)
```

AST · строки 125–125

```
125 Возвращает FQuat4f(rtm::quat_get_x(Input), rtm::quat_get_y(Input), rtm::quat_get_z(Input), rtm::quat_get_w(Input))
```

<a id="sym-30247"></a>

## ACLTransformToUE

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 127 · function

```
FTransform RTM_SIMD_CALL ACLTransformToUE(rtm::qvvf_arg0 Input)
```

AST · строки 127–127

```
127 Возвращает FTransform(UEQuatCast(ACLQuatToUE(Input.rotation)), UEVector3Cast(ACLVector3ToUE(Input.translation)), UEVector3Cast(ACLVector3ToUE(Input.scale)))
```

<a id="sym-30248"></a>

## UEDefaultDecompressionSettings::version_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 136 · function

```
acl::compressed_tracks_version16 UEDefaultDecompressionSettings::version_supported()
```

AST · строки 136–136

```
136 Возвращает acl::compressed_tracks_version16::latest
```

<a id="sym-30249"></a>

## UEDebugDecompressionSettings::version_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 151 · function

```
acl::compressed_tracks_version16 UEDebugDecompressionSettings::version_supported()
```

AST · строки 151–151

```
151 Возвращает acl::compressed_tracks_version16::latest
```

<a id="sym-30250"></a>

## UESafeDecompressionSettings::is_rotation_format_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 159 · function

```
bool UESafeDecompressionSettings::is_rotation_format_supported(acl::rotation_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда acl::rotation_format8::quatf_full.

AST · строки 159–159

```
159 Возвращает format == acl::rotation_format8::quatf_full
```

<a id="sym-30251"></a>

## UESafeDecompressionSettings::get_rotation_format

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 160 · function

```
acl::rotation_format8 UESafeDecompressionSettings::get_rotation_format(acl::rotation_format8)
```

AST · строки 160–160

```
160 Возвращает acl::rotation_format8::quatf_full
```

<a id="sym-30252"></a>

## UEDefaultDatabaseSettings::version_supported

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 166 · function

```
acl::compressed_tracks_version16 UEDefaultDatabaseSettings::version_supported()
```

AST · строки 166–166

```
166 Возвращает acl::compressed_tracks_version16::latest
```

<a id="sym-30253"></a>

## GetRotationFormat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 242 · prototype

```
acl::rotation_format8 GetRotationFormat(ACLRotationFormat Format)
```

[Разбор связанной реализации](symbols-0031.md#sym-30088)

<a id="sym-30254"></a>

## GetVectorFormat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 243 · prototype

```
acl::vector_format8 GetVectorFormat(ACLVectorFormat Format)
```

[Разбор связанной реализации](symbols-0031.md#sym-30089)

<a id="sym-30255"></a>

## GetCompressionLevel

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 244 · prototype

```
acl::compression_level8 GetCompressionLevel(ACLCompressionLevel Level)
```

[Разбор связанной реализации](symbols-0031.md#sym-30090)

<a id="sym-30256"></a>

## BuildACLTransformTrackArray

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 246 · prototype

```
acl::track_array_qvvf BuildACLTransformTrackArray(ACLAllocator & AllocatorImpl,const FCompressibleAnimData & CompressibleAnimData,float DefaultVirtualVertexDistance,float SafeVirtualVertexDistance,bool bBuildAdditiveBase,ACLPhantomTrackMode PhantomTrackMode)
```

[Разбор связанной реализации](symbols-0031.md#sym-30094)

<a id="sym-30257"></a>

## GetNumSamples

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 251 · prototype

```
uint32 GetNumSamples(const FCompressibleAnimData & CompressibleAnimData)
```

[Разбор связанной реализации](symbols-0031.md#sym-30095)

Комментарий исходника

```
Compatibility utilities
```

<a id="sym-30258"></a>

## GetSequenceLength

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 252 · prototype

```
float GetSequenceLength(const UAnimSequence & AnimSeq)
```

[Разбор связанной реализации](symbols-0031.md#sym-30096)

<a id="sym-30259"></a>

## ACL::Private::GetPerPlatformFloat

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/ACLImpl.h, строка 258 · prototype

```
float ACL::Private::GetPerPlatformFloat(const FPerPlatformFloat & PerPlatformFloat,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0031.md#sym-30097)

<a id="sym-30260"></a>

## IACLPlugin::Get

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/IACLPluginModule.h, строка 14 · function

```
IACLPlugin & IACLPlugin::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked<IACLPlugin>("ACLPlugin")
```

<a id="sym-30261"></a>

## IACLPlugin::IsAvailable

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Public/IACLPluginModule.h, строка 19 · function

```
bool IACLPlugin::IsAvailable()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::Get().IsModuleLoaded("ACLPlugin")
```

<a id="sym-30262"></a>

## UACLDatabaseBuildCommandlet::Main

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Classes/ACLDatabaseBuildCommandlet.h, строка 18 · prototype

```
int32 UACLDatabaseBuildCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0031.md#sym-30266)

<a id="sym-30263"></a>

## UACLStatsDumpCommandlet::Main

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Classes/ACLStatsDumpCommandlet.h, строка 20 · prototype

```
int32 UACLStatsDumpCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0031.md#sym-30313)

<a id="sym-30264"></a>

## UAnimationCompressionLibraryDatabaseFactory::FactoryCreateNew

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Classes/AnimationCompressionLibraryDatabaseFactory.h, строка 16 · prototype

```
UObject * UAnimationCompressionLibraryDatabaseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0031.md#sym-30315)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-30265"></a>

## UACLDatabaseBuildCommandlet::UACLDatabaseBuildCommandlet

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLDatabaseBuildCommandlet.cpp, строка 24 · function

```
UACLDatabaseBuildCommandlet::UACLDatabaseBuildCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в IsClient значение false
28 Записывает в IsServer значение false
29 Записывает в IsEditor значение true
30 Записывает в LogToConsole значение true
31 Записывает в ShowErrorCount значение true
```

<a id="sym-30266"></a>

## UACLDatabaseBuildCommandlet::Main

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLDatabaseBuildCommandlet.cpp, строка 34 · function

```
int32 UACLDatabaseBuildCommandlet::Main(const FString & Params)
```

AST · строки 34–171

```
36 Объявляет — TArray<FString> Tokens;
37 Объявляет — TArray<FString> Switches;
38 Объявляет — TMap<FString, FString> ParamsMap;
39 Вызывает UCommandlet::ParseCommandLine(*Params, Tokens, Switches, ParamsMap)
41 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
43 Объявляет — TArray<FAssetData> DatabaseAssets;
45 Вызывает UE_LOGF(LogAnimationCompression, Log, "Retrieving all ACL databases from current project ...")
47 Объявляет — FARFilter DatabaseFilter;
48 Вызывает DatabaseFilter.ClassPaths.Add(UAnimationCompressionLibraryDatabase::StaticClass()->GetClassPathName())
49 Вызывает AssetRegistryModule.Get().GetAssets(DatabaseFilter, DatabaseAssets)
52 Если (DatabaseAssets.Num() == 0)
54   Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to find any ACL databases, done")
55   Возвращает 0
58 Объявляет — TArray<FAssetData> AnimSequenceAssets;
60 Вызывает UE_LOGF(LogAnimationCompression, Log, "Retrieving all animation sequences from current project ...")
62 Объявляет — FARFilter AnimSequenceFilter;
63 Вызывает AnimSequenceFilter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
64 Вызывает AssetRegistryModule.Get().GetAssets(AnimSequenceFilter, AnimSequenceAssets)
67 Если (AnimSequenceAssets.Num() == 0)
69   Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to find any animation sequences, done")
70   Возвращает 0
74 Вызывает UE_LOGF(LogAnimationCompression, Log, "Loading %u animation sequences ...", AnimSequenceAssets.Num())
75 Перебор — for (const FAssetData& Asset : AnimSequenceAssets)
77   Объявляет — UAnimSequence* AnimSeq = Cast<UAnimSequence>(Asset.GetAsset());
78   Если (AnimSeq == nullptr)
80     Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to load animation sequence: %ls", *Asset.PackagePath.ToString())
81     Переходит к следующей итерации — continue;
85   Вызывает FAnimationUtils::EnsureAnimSequenceLoaded(*AnimSeq)
90 Вызывает UE_LOGF(LogAnimationCompression, Log, "Loading %u ACL databases ...", DatabaseAssets.Num())
91 Перебор — for (const FAssetData& Asset : DatabaseAssets)
93   Объявляет — UAnimationCompressionLibraryDatabase* Database = Cast<UAnimationCompressionLibraryDatabase>(Asset.GetAsset());
94   Если (Database == nullptr)
96     Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to load ACL database: %ls", *Asset.PackagePath.ToString())
97     Переходит к следующей итерации — continue;
102 Объявляет — TArray<UPackage*> DirtyDatabasePackages;
104 Перебор — for (const FAssetData& Asset : DatabaseAssets)
106   Вызывает UE_LOGF(LogAnimationCompression, Log, "Building mapping for ACL database: %ls ...", *Asset.PackagePath.ToString())
108   Объявляет — UAnimationCompressionLibraryDatabase* Database = Cast<UAnimationCompressionLibraryDatabase>(Asset.GetAsset());
109   Если (Database == nullptr)
111     Переходит к следующей итерации — continue;
114   Объявляет — const bool bIsDirty = Database->UpdateReferencingAnimSequenceList();
115   Если (bIsDirty)
117     Вызывает UE_LOGF(LogAnimationCompression, Log, "    Mapping updated!")
118     Вызывает DirtyDatabasePackages.Add(Asset.GetPackage())
123 Объявляет — bool bFailedToSave = false;
125 Если (ISourceControlModule::Get().IsEnabled())
127   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
129   Объявляет — TArray<UPackage*> PackagesToSave;
130   Перебор — for (UPackage* Package : DirtyDatabasePackages)
132     Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Package, EStateCacheUsage::Use);
133     Если (SourceControlState->IsCheckedOutOther())
135       Вызывает UE_LOGF(LogAnimationCompression, Warning, "Package %ls is already checked out by someone, will not check out", *SourceControlState->GetFilename())
137     Иначе
137       Если (!SourceControlState->IsCurrent())
139         Вызывает UE_LOGF(LogAnimationCompression, Warning, "Package %ls is not at head, will not check out", *SourceControlState->GetFilename())
141       Иначе
141         Если (SourceControlState->CanCheckout())
143           Объявляет — const ECommandResult::Type StatusResult = SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), Package);
144           Если (StatusResult != ECommandResult::Succeeded)
146             Вызывает UE_LOGF(LogAnimationCompression, Log, "Package %ls failed to check out", *SourceControlState->GetFilename())
147             Записывает в bFailedToSave значение true
149           Иначе
151             Вызывает PackagesToSave.Add(Package)
154         Иначе
154           Если (!SourceControlState->IsSourceControlled() || SourceControlState->CanEdit())
156             Вызывает PackagesToSave.Add(Package)
160   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true)
161   Вызывает ISourceControlModule::Get().QueueStatusUpdate(PackagesToSave)
163 Иначе
166   Вызывает UEditorLoadingAndSavingUtils::SavePackages(DirtyDatabasePackages, true)
170 Возвращает bFailedToSave ? 1 : 0
```

<a id="sym-30267"></a>

## FACLPluginEditor::StartupModule

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 16 · prototype

```
void FACLPluginEditor::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-30268"></a>

## FACLPluginEditor::ShutdownModule

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 17 · prototype

```
void FACLPluginEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-0031.md#sym-30272)

<a id="sym-30269"></a>

## FACLPluginEditor::OnPostEngineInit

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 19 · prototype

```
void FACLPluginEditor::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0031.md#sym-30273)

<a id="sym-30270"></a>

## FACLPluginEditor::RegisterAssetTypeAction

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 20 · prototype

```
void FACLPluginEditor::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

[Разбор связанной реализации](symbols-0031.md#sym-30274)

<a id="sym-30271"></a>

## IMPLEMENT_MODULE

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 25 · function

```
IMPLEMENT_MODULE(FACLPluginEditor,ACLPluginEditor)
```

Границы Ctags · строки 25–32

```
31 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FACLPluginEditor::OnPostEngineInit)
```

<a id="sym-30272"></a>

## FACLPluginEditor::ShutdownModule

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 34 · function

```
void FACLPluginEditor::ShutdownModule()
```

AST · строки 34–48

```
36 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
39 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
41   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
42   Цикл — for (int32 Index = 0; Index < RegisteredAssetTypeActions.Num(); ++Index)
44     Вызывает AssetTools.UnregisterAssetTypeActions(RegisteredAssetTypeActions[Index].ToSharedRef())
47 Вызывает RegisteredAssetTypeActions.Empty()
```

<a id="sym-30273"></a>

## FACLPluginEditor::OnPostEngineInit

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 50 · function

```
void FACLPluginEditor::OnPostEngineInit()
```

AST · строки 50–56

```
53 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
55 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FAssetTypeActions_AnimationCompressionLibraryDatabase))
```

<a id="sym-30274"></a>

## FACLPluginEditor::RegisterAssetTypeAction

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLPluginEditorModule.cpp, строка 58 · function

```
void FACLPluginEditor::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 58–62

```
60 Вызывает AssetTools.RegisterAssetTypeActions(Action)
61 Вызывает RegisteredAssetTypeActions.Add(Action)
```

<a id="sym-30275"></a>

## UESJSONStreamWriter::UESJSONStreamWriter

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 71 · function

```
UESJSONStreamWriter::UESJSONStreamWriter(FArchive * File_)
```

AST · строки 71–73

```
72 Инициализирует — : File(File_)
73 Пустое тело функции.
```

<a id="sym-30276"></a>

## UESJSONStreamWriter::write

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 75 · function

```
void UESJSONStreamWriter::write(const void * Buffer,size_t BufferSize)
```

AST · строки 75–78

```
77 Вызывает File->Serialize(const_cast<void*>(Buffer), BufferSize)
```

<a id="sym-30277"></a>

## ReadACLClip

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 84 · function

```
const TCHAR * ReadACLClip(FFileManagerGeneric & FileManager,const FString & ACLClipPath,acl::iallocator & Allocator,acl::track_array_qvvf & OutTracks)
```

AST · строки 84–134

```
86 Объявляет — FArchive* Reader = FileManager.CreateFileReader(*ACLClipPath);
87 Объявляет — const int64 Size = Reader->TotalSize();
91 Объявляет — char* RawData = static_cast<char*>(FMemory::Malloc(Size));
93 Вызывает Reader->Serialize(RawData, Size)
94 Вызывает Reader->Close()
96 Если (ACLClipPath.EndsWith(TEXT(".acl")))
98   Объявляет — acl::compressed_tracks* CompressedTracks = reinterpret_cast<acl::compressed_tracks*>(RawData);
99   Если (Size != CompressedTracks->get_size() || CompressedTracks->is_valid(true).any())
101     Вызывает FMemory::Free(RawData)
102     Возвращает TEXT("Invalid binary ACL file provided")
105   Объявляет — const acl::error_result Result = acl::convert_track_list(Allocator, *CompressedTracks, OutTracks);
106   Если (Result.any())
108     Вызывает FMemory::Free(RawData)
109     Возвращает TEXT("Failed to convert input binary track list")
112 Иначе
114   Объявляет — acl::clip_reader ClipReader(Allocator, RawData, Size);
116   Если (ClipReader.get_file_type() != acl::sjson_file_type::raw_clip)
118     Вызывает FMemory::Free(RawData)
119     Возвращает TEXT("SJSON file isn't a raw clip")
122   Объявляет — acl::sjson_raw_clip RawClip;
123   Если (!ClipReader.read_raw_clip(RawClip))
125     Вызывает FMemory::Free(RawData)
126     Возвращает TEXT("Failed to read ACL raw clip from file")
129   Записывает в OutTracks значение MoveTemp(RawClip.track_list)
132 Вызывает FMemory::Free(RawData)
133 Возвращает nullptr
```

<a id="sym-30278"></a>

## GetBoneName

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 136 · function

```
FString GetBoneName(const acl::track_qvvf & Track)
```

AST · строки 136–140

```
139 Возвращает FString::Printf(TEXT("ACL_%s"), ANSI_TO_TCHAR(Track.get_name().c_str()))
```

<a id="sym-30279"></a>

## ConvertSkeleton

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 142 · function

```
void ConvertSkeleton(const acl::track_array_qvvf & Tracks,USkeleton * UESkeleton)
```

AST · строки 142–165

```
145 Объявляет — FReferenceSkeleton& RefSkeleton = const_cast<FReferenceSkeleton&>(UESkeleton->GetReferenceSkeleton());
146 Объявляет — FReferenceSkeletonModifier SkeletonModifier(RefSkeleton, UESkeleton);
148 Перебор — for (const acl::track_qvvf& Track : Tracks)
150   Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
152   Объявляет — const FString BoneName = GetBoneName(Track);
154   Объявляет — FMeshBoneInfo UEBone;
155   Записывает в UEBone.Name значение FName(*BoneName)
156   Записывает в UEBone.ParentIndex значение Desc.parent_index == acl::k_invalid_track_index ? INDEX_NONE : Desc.parent_index
157   Записывает в UEBone.ExportName значение BoneName
159   Объявляет — const FTransform BindPose = ACLTransformToUE(Desc.default_value);
161   Вызывает SkeletonModifier.Add(UEBone, BindPose)
```

<a id="sym-30280"></a>

## ConvertClip

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 167 · function

```
void ConvertClip(const acl::track_array_qvvf & Tracks,UAnimSequence * UEClip,USkeleton * UESkeleton)
```

AST · строки 167–232

```
169 Вызывает UEClip->SetSkeleton(UESkeleton)
171 Объявляет — const int32 NumSamples = Tracks.get_num_samples_per_track();
172 Объявляет — const float SequenceLength = FGenericPlatformMath::Max<float>(Tracks.get_finite_duration(), MINIMUM_ANIMATION_LENGTH);
174 Объявляет — const float SampleRate = Tracks.get_sample_rate();
177 Объявляет — const uint32 FrameRate = FGenericPlatformMath::RoundToInt(SampleRate);
179 Объявляет — IAnimationDataController& UEClipController = UEClip->GetController();
180 Вызывает UEClipController.InitializeModel()
181 Вызывает UEClipController.ResetModel(false)
183 Вызывает UEClipController.OpenBracket(FText::FromString("Generating Animation Data"))
185 Вызывает UEClipController.SetFrameRate(FFrameRate(FrameRate, 1))
187 Объявляет — const int32 NumFrames = NumSamples - 1;
188 Вызывает UEClipController.SetNumberOfFrames(FFrameNumber(NumFrames))
191 Вызывает UEClipController.NotifyPopulated()
193 Если (NumSamples != 0)
195   Объявляет — const uint32 NumBones = Tracks.get_num_tracks();
196   Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
198     Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
200     Объявляет — FRawAnimSequenceTrack RawTrack;
201     Вызывает RawTrack.PosKeys.Empty()
202     Вызывает RawTrack.RotKeys.Empty()
203     Вызывает RawTrack.ScaleKeys.Empty()
205     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
207       Объявляет — const FQuat4f Rotation = ACLQuatToUE(rtm::quat_normalize(Track[SampleIndex].rotation));
208       Вызывает RawTrack.RotKeys.Add(Rotation)
211     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
213       Объявляет — const FVector3f Translation = ACLVector3ToUE(Track[SampleIndex].translation);
214       Вызывает RawTrack.PosKeys.Add(Translation)
217     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
219       Объявляет — const FVector3f Scale = ACLVector3ToUE(Track[SampleIndex].scale);
220       Вызывает RawTrack.ScaleKeys.Add(Scale)
223     Объявляет — const FName BoneName(*GetBoneName(Track));
225     Вызывает UEClipController.AddBoneCurve(BoneName)
226     Вызывает UEClipController.SetBoneTrackKeys(BoneName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys)
230 Вызывает UEClipController.NotifyPopulated()
231 Вызывает UEClipController.CloseBracket()
```

<a id="sym-30281"></a>

## GetAnimationTrackIndex

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 234 · function

```
int32 GetAnimationTrackIndex(const int32 BoneIndex,const UAnimSequence * AnimSeq)
```

AST · строки 234–253

```
236 Если (BoneIndex == INDEX_NONE)
238   Возвращает INDEX_NONE
241 Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = AnimSeq->GetCompressedData();
242 Объявляет — const TArray<FTrackToSkeletonMap>& TrackToSkelMap = CompressedAnimSequence.Get().CompressedTrackToSkeletonMapTable;
243 Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackToSkelMap.Num(); ++TrackIndex)
245   Объявляет — const FTrackToSkeletonMap& TrackToSkeleton = TrackToSkelMap[TrackIndex];
246   Если (TrackToSkeleton.BoneTreeIndex == BoneIndex)
248     Возвращает TrackIndex
252 Возвращает INDEX_NONE
```

<a id="sym-30282"></a>

## SampleUEClip

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 255 · function

```
void SampleUEClip(const acl::track_array_qvvf & Tracks,USkeleton * UESkeleton,const UAnimSequence * UEClip,float SampleTime,rtm::qvvf * LossyPoseTransforms)
```

AST · строки 255–284

```
257 Объявляет — const FReferenceSkeleton& RefSkeleton = UESkeleton->GetReferenceSkeleton();
258 Объявляет — const TArray<FTransform>& RefSkeletonPose = UESkeleton->GetRefLocalPoses();
260 Объявляет — const FAnimExtractContext Context(static_cast<double>(SampleTime));
261 Объявляет — const uint32 NumBones = Tracks.get_num_tracks();
262 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
264   Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
265   Объявляет — const FName BoneName(*GetBoneName(Track));
266   Объявляет — const int32 BoneTreeIndex = RefSkeleton.FindBoneIndex(BoneName);
268   Объявляет — FTransform BoneTransform;
269   Если (BoneTreeIndex != INDEX_NONE)
271     Записывает в BoneTransform значение RefSkeletonPose[BoneTreeIndex]
273     Если (UEClip->GetDataModel()->IsValidBoneTrackName(BoneName))
275       Вызывает UEClip->GetBoneTransform(BoneTransform, FSkeletonPoseBoneIndex(BoneTreeIndex), Context, false)
279   Объявляет — const rtm::quatf Rotation = UEQuatToACL(BoneTransform.GetRotation());
280   Объявляет — const rtm::vector4f Translation = UEVector3ToACL(BoneTransform.GetTranslation());
281   Объявляет — const rtm::vector4f Scale = UEVector3ToACL(BoneTransform.GetScale3D());
282   Записывает в LossyPoseTransforms[BoneIndex] значение rtm::qvv_set(Rotation, Translation, Scale)
```

<a id="sym-30283"></a>

## UEClipHasScale

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 286 · function

```
bool UEClipHasScale(const UAnimSequence * UEClip)
```

AST · строки 286–314

```
288 Объявляет — TArray<FName> TrackNames;
289 Вызывает UEClip->GetDataModel()->GetBoneTrackNames(TrackNames)
291 Объявляет — bool bHasScaleKeys = false;
292 Перебор — for (const FName& TrackName : TrackNames)
294   Вызывает UEClip->GetDataModel()->IterateBoneKeys( TrackName, [&bHasScaleKeys](const FVector3f& Position, const FQuat4f& Rotation, const FVector3f& Scale, const FFrameNumber& FrameNumber) { if (!Scale.IsUnit()) { bHasScaleKeys = true; return false; } return true; })
307   Если (bHasScaleKeys)
309     Выходит из ближайшего цикла или switch — break;
313 Возвращает bHasScaleKeys
```

<a id="sym-30284"></a>

## UEClipHasScale::__anonf507195c0102

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 297 · function

```
UEClipHasScale::__anonf507195c0102(const FVector3f& Position, const FQuat4f& Rotation, const FVector3f& Scale, const FFrameNumber& FrameNumber)
```

Лямбда AST · строки 297–305

```
296 Захват лямбды — [&bHasScaleKeys]
298 Если (!Scale.IsUnit())
300   Записывает в bHasScaleKeys значение true
301   Возвращает false
304 Возвращает true
```

<a id="sym-30285"></a>

## SimpleTransformWriter::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 321 · function

```
acl::default_sub_track_mode SimpleTransformWriter::get_default_rotation_mode()
```

AST · строки 321–321

```
321 Возвращает acl::default_sub_track_mode::skipped
```

<a id="sym-30286"></a>

## SimpleTransformWriter::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 322 · function

```
acl::default_sub_track_mode SimpleTransformWriter::get_default_translation_mode()
```

AST · строки 322–322

```
322 Возвращает acl::default_sub_track_mode::skipped
```

<a id="sym-30287"></a>

## SimpleTransformWriter::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 323 · function

```
acl::default_sub_track_mode SimpleTransformWriter::get_default_scale_mode()
```

AST · строки 323–323

```
323 Возвращает acl::default_sub_track_mode::skipped
```

<a id="sym-30288"></a>

## SimpleTransformWriter::SimpleTransformWriter

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 325 · function

```
SimpleTransformWriter::SimpleTransformWriter(TArray<rtm::qvvf> & Transforms_)
```

AST · строки 325–325

```
325 Инициализирует — : Transforms(Transforms_)
325 Пустое тело функции.
```

<a id="sym-30289"></a>

## SimpleTransformWriter::write_rotation

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 331 · function

```
void RTM_SIMD_CALL SimpleTransformWriter::write_rotation(uint32_t TrackIndex,rtm::quatf_arg0 Rotation)
```

AST · строки 331–334

```
333 Записывает в Transforms[TrackIndex].rotation значение Rotation
```

<a id="sym-30290"></a>

## SimpleTransformWriter::write_translation

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 338 · function

```
void RTM_SIMD_CALL SimpleTransformWriter::write_translation(uint32_t TrackIndex,rtm::vector4f_arg0 Translation)
```

AST · строки 338–341

```
340 Записывает в Transforms[TrackIndex].translation значение Translation
```

<a id="sym-30291"></a>

## SimpleTransformWriter::write_scale

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 345 · function

```
void RTM_SIMD_CALL SimpleTransformWriter::write_scale(uint32_t TrackIndex,rtm::vector4f_arg0 Scale)
```

AST · строки 345–348

```
347 Записывает в Transforms[TrackIndex].scale значение Scale
```

<a id="sym-30292"></a>

## CalculateClipError

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 351 · function

```
void CalculateClipError(const acl::track_array_qvvf & Tracks,const UAnimSequence * UEClip,USkeleton * UESkeleton,uint32 & OutWorstBone,float & OutMaxError,float & OutWorstSampleTime)
```

AST · строки 351–470

```
354 Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = UEClip->GetCompressedData();
355 Объявляет — UAnimBoneCompressionCodec_ACLBase* ACLCodec = Cast<UAnimBoneCompressionCodec_ACLBase>(CompressedAnimSequence.Get().BoneCompressionCodec);
356 Если (ACLCodec != nullptr)
358   Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedAnimSequence.Get().CompressedByteStream.GetData());
360   Объявляет — const acl::qvvf_transform_error_metric ErrorMetric;
363   Объявляет — acl::decompression_context<UEDebugDecompressionSettings> Context;
364   Вызывает Context.initialize(*CompressedClipData)
365   Объявляет — const acl::track_error TrackError = acl::calculate_compression_error(ACLAllocatorImpl, Tracks, Context, ErrorMetric);
367   Записывает в OutWorstBone значение TrackError.index
368   Записывает в OutMaxError значение TrackError.error
369   Записывает в OutWorstSampleTime значение TrackError.sample_time
370   Завершает вызов без значения
373 Объявляет — const uint32 NumBones = Tracks.get_num_tracks();
374 Объявляет — const float ClipDuration = Tracks.get_duration();
375 Объявляет — const float SampleRate = Tracks.get_sample_rate();
376 Объявляет — const uint32 NumSamples = Tracks.get_num_samples_per_track();
377 Объявляет — const bool HasScale = UEClipHasScale(UEClip);
379 Объявляет — TArray<rtm::qvvf> RawLocalPoseTransforms;
380 Объявляет — TArray<rtm::qvvf> RawObjectPoseTransforms;
381 Объявляет — TArray<rtm::qvvf> LossyLocalPoseTransforms;
382 Объявляет — TArray<rtm::qvvf> LossyObjectPoseTransforms;
383 Вызывает RawLocalPoseTransforms.AddUninitialized(NumBones)
384 Вызывает RawObjectPoseTransforms.AddUninitialized(NumBones)
385 Вызывает LossyLocalPoseTransforms.AddUninitialized(NumBones)
386 Вызывает LossyObjectPoseTransforms.AddUninitialized(NumBones)
388 Объявляет — uint32 WorstBone = acl::k_invalid_track_index;
389 Объявляет — float MaxError = 0.0f;
390 Объявляет — float WorstSampleTime = 0.0f;
392 Объявляет — const acl::qvvf_transform_error_metric ErrorMetric;
393 Объявляет — SimpleTransformWriter RawWriter(RawLocalPoseTransforms);
395 Объявляет — TArray<uint32> ParentTransformIndices;
396 Объявляет — TArray<uint32> SelfTransformIndices;
397 Вызывает ParentTransformIndices.AddUninitialized(NumBones)
398 Вызывает SelfTransformIndices.AddUninitialized(NumBones)
400 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
402   Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
403   Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
405   Записывает в ParentTransformIndices[BoneIndex] значение Desc.parent_index
406   Записывает в SelfTransformIndices[BoneIndex] значение BoneIndex
409 Объявляет — acl::itransform_error_metric::local_to_object_space_args local_to_object_space_args_raw;
410 Записывает в local_to_object_space_args_raw.dirty_transform_indices значение SelfTransformIndices.GetData()
411 Записывает в local_to_object_space_args_raw.num_dirty_transforms значение NumBones
412 Записывает в local_to_object_space_args_raw.parent_transform_indices значение ParentTransformIndices.GetData()
413 Записывает в local_to_object_space_args_raw.local_transforms значение RawLocalPoseTransforms.GetData()
414 Записывает в local_to_object_space_args_raw.num_transforms значение NumBones
416 Объявляет — acl::itransform_error_metric::local_to_object_space_args local_to_object_space_args_lossy = local_to_object_space_args_raw;
417 Записывает в local_to_object_space_args_lossy.local_transforms значение LossyLocalPoseTransforms.GetData()
419 Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
422   Объявляет — const float SampleTime = rtm::scalar_min(float(SampleIndex) / SampleRate, ClipDuration);
424   Вызывает Tracks.sample_tracks(SampleTime, acl::sample_rounding_policy::none, RawWriter)
425   Вызывает SampleUEClip(Tracks, UESkeleton, UEClip, SampleTime, LossyLocalPoseTransforms.GetData())
427   Если (HasScale)
429     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
430     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
432   Иначе
434     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
435     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
438   Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
440     Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
441     Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
443     Объявляет — acl::itransform_error_metric::calculate_error_args calculate_error_args;
444     Записывает в calculate_error_args.transform0 значение &RawObjectPoseTransforms[BoneIndex]
445     Записывает в calculate_error_args.transform1 значение &LossyObjectPoseTransforms[BoneIndex]
446     Вызывает calculate_error_args.construct_sphere_shell(Desc.shell_distance)
448     Объявляет — float Error;
449     Если (HasScale)
451       Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args))
453     Иначе
455       Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args))
458     Если (Error > MaxError)
460       Записывает в MaxError значение Error
461       Записывает в WorstBone значение BoneIndex
462       Записывает в WorstSampleTime значение SampleTime
467 Записывает в OutWorstBone значение WorstBone
468 Записывает в OutMaxError значение MaxError
469 Записывает в OutWorstSampleTime значение WorstSampleTime
```

<a id="sym-30293"></a>

## DumpClipDetailedError

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 472 · function

```
void DumpClipDetailedError(const acl::track_array_qvvf & Tracks,const UAnimSequence * UEClip,USkeleton * UESkeleton,sjson::ObjectWriter & Writer)
```

AST · строки 472–654

```
474 Объявляет — const uint32 NumBones = Tracks.get_num_tracks();
475 Объявляет — const float ClipDuration = Tracks.get_duration();
476 Объявляет — const float SampleRate = Tracks.get_sample_rate();
477 Объявляет — const uint32 NumSamples = Tracks.get_num_samples_per_track();
478 Объявляет — const bool HasScale = UEClipHasScale(UEClip);
480 Объявляет — TArray<rtm::qvvf> RawLocalPoseTransforms;
481 Объявляет — TArray<rtm::qvvf> RawObjectPoseTransforms;
482 Объявляет — TArray<rtm::qvvf> LossyLocalPoseTransforms;
483 Объявляет — TArray<rtm::qvvf> LossyObjectPoseTransforms;
484 Вызывает RawLocalPoseTransforms.AddUninitialized(NumBones)
485 Вызывает RawObjectPoseTransforms.AddUninitialized(NumBones)
486 Вызывает LossyLocalPoseTransforms.AddUninitialized(NumBones)
487 Вызывает LossyObjectPoseTransforms.AddUninitialized(NumBones)
489 Объявляет — const acl::qvvf_transform_error_metric ErrorMetric;
491 Объявляет — SimpleTransformWriter RawWriter(RawLocalPoseTransforms);
493 Объявляет — TArray<uint32> ParentTransformIndices;
494 Объявляет — TArray<uint32> SelfTransformIndices;
495 Вызывает ParentTransformIndices.AddUninitialized(NumBones)
496 Вызывает SelfTransformIndices.AddUninitialized(NumBones)
498 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
500   Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
501   Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
503   Записывает в ParentTransformIndices[BoneIndex] значение Desc.parent_index
504   Записывает в SelfTransformIndices[BoneIndex] значение BoneIndex
507 Объявляет — acl::itransform_error_metric::local_to_object_space_args local_to_object_space_args_raw;
508 Записывает в local_to_object_space_args_raw.dirty_transform_indices значение SelfTransformIndices.GetData()
509 Записывает в local_to_object_space_args_raw.num_dirty_transforms значение NumBones
510 Записывает в local_to_object_space_args_raw.parent_transform_indices значение ParentTransformIndices.GetData()
511 Записывает в local_to_object_space_args_raw.local_transforms значение RawLocalPoseTransforms.GetData()
512 Записывает в local_to_object_space_args_raw.num_transforms значение NumBones
514 Объявляет — acl::itransform_error_metric::local_to_object_space_args local_to_object_space_args_lossy = local_to_object_space_args_raw;
515 Записывает в local_to_object_space_args_lossy.local_transforms значение LossyLocalPoseTransforms.GetData()
517 Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = UEClip->GetCompressedData();
519 Объявляет — const UAnimBoneCompressionCodec_ACLBase* ACLCodec = Cast<const UAnimBoneCompressionCodec_ACLBase>(CompressedAnimSequence.Get().BoneCompressionCodec);
520 Если (ACLCodec != nullptr)
522   Объявляет — uint32 NumOutputBones = 0;
523   Объявляет — uint32* OutputBoneMapping = acl::acl_impl::create_output_track_mapping(ACLAllocatorImpl, Tracks, NumOutputBones);
525   Объявляет — TArray<rtm::qvvf> LossyRemappedLocalPoseTransforms;
526   Вызывает LossyRemappedLocalPoseTransforms.AddUninitialized(NumBones)
528   Записывает в local_to_object_space_args_lossy.local_transforms значение LossyRemappedLocalPoseTransforms.GetData()
530   Объявляет — const acl::compressed_tracks* CompressedClipData = acl::make_compressed_tracks(CompressedAnimSequence.Get().CompressedByteStream.GetData());
532   Объявляет — acl::decompression_context<acl::debug_transform_decompression_settings> Context;
533   Вызывает Context.initialize(*CompressedClipData)
535   Объявляет — SimpleTransformWriter PoseWriter(LossyLocalPoseTransforms);
539   Перебор — for (const acl::track_qvvf& track : Tracks)
541     Объявляет — const acl::track_desc_transformf& desc = track.get_description();
542     Если (desc.output_index == acl::k_invalid_track_index)
543       Переходит к следующей итерации — continue;
545     Записывает в LossyLocalPoseTransforms[desc.output_index] значение desc.default_value
548   Записывает в Writer["error_per_frame_and_bone"] значение [&](sjson::ArrayWriter& Writer) //-V1047 { for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex) { // Sample our streams and calculate the error const float SampleTime = rtm::scalar_min(float(SampleIndex) / SampleRate, ClipDuration); Tracks.sample_tracks(SampleTime, acl::sample_rounding_policy::none, RawWriter); Context.seek(SampleTime, acl::sample_rounding_policy::none); Context.decompress_tracks(PoseWriter); // Perform remapping by copying the raw pose first and we overwrite with the decompressed pose if // the data is available LossyRemappedLocalPoseTransforms = RawLocalPoseTransforms; for (uint32 OutputIndex = 0; OutputIndex < NumOutputBones; ++OutputIndex) { const uint32 BoneIndex = OutputBoneMapping[OutputIndex]; LossyRemappedLocalPoseTransforms[BoneIndex] = LossyLocalPoseTransforms[OutputIndex]; } if (HasScale) { ErrorMetric.local_to_object_space(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData()); ErrorMetric.local_to_object_space(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData()); } else { ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData()); ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData()); } Writer.push_newline(); Writer.push([&](sjson::ArrayWriter& Writer) { for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex) { const acl::track_qvvf& Track = Tracks[BoneIndex]; const acl::track_desc_transformf& Desc = Track.get_description(); acl::itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = &RawObjectPoseTransforms[BoneIndex]; calculate_error_args.transform1 = &LossyObjectPoseTransforms[BoneIndex]; calculate_error_args.construct_sphere_shell(Desc.shell_distance); float Error; if (HasScale) Error = rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args)); else Error = rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args)); Writer.push(Error); } }); } }
605   Вызывает acl::deallocate_type_array(ACLAllocatorImpl, OutputBoneMapping, NumOutputBones)
606   Завершает вызов без значения
609 Записывает в Writer["error_per_frame_and_bone"] значение [&](sjson::ArrayWriter& Writer) //-V1047 { for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex) { // Sample our streams and calculate the error const float SampleTime = rtm::scalar_min(float(SampleIndex) / SampleRate, ClipDuration); Tracks.sample_tracks(SampleTime, acl::sample_rounding_policy::none, RawWriter); SampleUEClip(Tracks, UESkeleton, UEClip, SampleTime, LossyLocalPoseTransforms.GetData()); if (HasScale) { ErrorMetric.local_to_object_space(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData()); ErrorMetric.local_to_object_space(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData()); } else { ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData()); ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData()); } Writer.push_newline(); Writer.push([&](sjson::ArrayWriter& Writer) { for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex) { const acl::track_qvvf& Track = Tracks[BoneIndex]; const acl::track_desc_transformf& Desc = Track.get_description(); acl::itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = &RawObjectPoseTransforms[BoneIndex]; calculate_error_args.transform1 = &LossyObjectPoseTransforms[BoneIndex]; calculate_error_args.construct_sphere_shell(Desc.shell_distance); float Error; if (HasScale) Error = rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args)); else Error = rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args)); Writer.push(Error); } }); } }
```

<a id="sym-30294"></a>

## DumpClipDetailedError::__anonf507195c0202

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 549 · function

```
DumpClipDetailedError::__anonf507195c0202(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 549–603

```
548 Захват лямбды — [&]
550 Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
553   Объявляет — const float SampleTime = rtm::scalar_min(float(SampleIndex) / SampleRate, ClipDuration);
555   Вызывает Tracks.sample_tracks(SampleTime, acl::sample_rounding_policy::none, RawWriter)
557   Вызывает Context.seek(SampleTime, acl::sample_rounding_policy::none)
558   Вызывает Context.decompress_tracks(PoseWriter)
562   Записывает в LossyRemappedLocalPoseTransforms значение RawLocalPoseTransforms
563   Цикл — for (uint32 OutputIndex = 0; OutputIndex < NumOutputBones; ++OutputIndex)
565     Объявляет — const uint32 BoneIndex = OutputBoneMapping[OutputIndex];
566     Записывает в LossyRemappedLocalPoseTransforms[BoneIndex] значение LossyLocalPoseTransforms[OutputIndex]
569   Если (HasScale)
571     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
572     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
574   Иначе
576     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
577     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
580   Вызывает Writer.push_newline()
581   Вызывает Writer.push([&](sjson::ArrayWriter& Writer) { for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex) { const acl::track_qvvf& Track = Tracks[BoneIndex]; const acl::track_desc_transformf& Desc = Track.get_description(); acl::itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = &RawObjectPoseTransforms[BoneIndex]; calculate_error_args.transform1 = &LossyObjectPoseTransforms[BoneIndex]; calculate_error_args.construct_sphere_shell(Desc.shell_distance); float Error; if (HasScale) Error = rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args)); else Error = rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args)); Writer.push(Error); } })
```

<a id="sym-30295"></a>

## DumpClipDetailedError::__anonf507195c0202::__anonf507195c0302

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 582 · function

```
DumpClipDetailedError::__anonf507195c0202::__anonf507195c0302(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 582–601

```
581 Захват лямбды — [&]
583 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
585   Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
586   Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
588   Объявляет — acl::itransform_error_metric::calculate_error_args calculate_error_args;
589   Записывает в calculate_error_args.transform0 значение &RawObjectPoseTransforms[BoneIndex]
590   Записывает в calculate_error_args.transform1 значение &LossyObjectPoseTransforms[BoneIndex]
591   Вызывает calculate_error_args.construct_sphere_shell(Desc.shell_distance)
593   Объявляет — float Error;
594   Если (HasScale)
595     Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args))
596   Иначе
597     Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args))
599   Вызывает Writer.push(Error)
```

<a id="sym-30296"></a>

## DumpClipDetailedError::__anonf507195c0402

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 610 · function

```
DumpClipDetailedError::__anonf507195c0402(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 610–653

```
609 Захват лямбды — [&]
611 Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
614   Объявляет — const float SampleTime = rtm::scalar_min(float(SampleIndex) / SampleRate, ClipDuration);
616   Вызывает Tracks.sample_tracks(SampleTime, acl::sample_rounding_policy::none, RawWriter)
617   Вызывает SampleUEClip(Tracks, UESkeleton, UEClip, SampleTime, LossyLocalPoseTransforms.GetData())
619   Если (HasScale)
621     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
622     Вызывает ErrorMetric.local_to_object_space(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
624   Иначе
626     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_raw, RawObjectPoseTransforms.GetData())
627     Вызывает ErrorMetric.local_to_object_space_no_scale(local_to_object_space_args_lossy, LossyObjectPoseTransforms.GetData())
630   Вызывает Writer.push_newline()
631   Вызывает Writer.push([&](sjson::ArrayWriter& Writer) { for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex) { const acl::track_qvvf& Track = Tracks[BoneIndex]; const acl::track_desc_transformf& Desc = Track.get_description(); acl::itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = &RawObjectPoseTransforms[BoneIndex]; calculate_error_args.transform1 = &LossyObjectPoseTransforms[BoneIndex]; calculate_error_args.construct_sphere_shell(Desc.shell_distance); float Error; if (HasScale) Error = rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args)); else Error = rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args)); Writer.push(Error); } })
```

<a id="sym-30297"></a>

## DumpClipDetailedError::__anonf507195c0402::__anonf507195c0502

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 632 · function

```
DumpClipDetailedError::__anonf507195c0402::__anonf507195c0502(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 632–651

```
631 Захват лямбды — [&]
633 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
635   Объявляет — const acl::track_qvvf& Track = Tracks[BoneIndex];
636   Объявляет — const acl::track_desc_transformf& Desc = Track.get_description();
638   Объявляет — acl::itransform_error_metric::calculate_error_args calculate_error_args;
639   Записывает в calculate_error_args.transform0 значение &RawObjectPoseTransforms[BoneIndex]
640   Записывает в calculate_error_args.transform1 значение &LossyObjectPoseTransforms[BoneIndex]
641   Вызывает calculate_error_args.construct_sphere_shell(Desc.shell_distance)
643   Объявляет — float Error;
644   Если (HasScale)
645     Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error(calculate_error_args))
646   Иначе
647     Записывает в Error значение rtm::scalar_cast(ErrorMetric.calculate_error_no_scale(calculate_error_args))
649   Вызывает Writer.push(Error)
```

<a id="sym-30298"></a>

## GetCodecName

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 671 · function

```
FString GetCodecName(UAnimBoneCompressionCodec * Codec)
```

AST · строки 671–684

```
673 Если (Codec == nullptr)
675   Возвращает TEXT("<null>")
678 Если (Codec->Description.Len() > 0 && Codec->Description != TEXT("None"))
680   Возвращает Codec->Description
683 Возвращает Codec->GetClass()->GetName()
```

<a id="sym-30299"></a>

## CompressWithUEAuto

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 686 · function

```
void CompressWithUEAuto(FCompressionContext & Context,bool PerformExhaustiveDump,sjson::Writer & Writer)
```

AST · строки 686–760

```
689 Объявляет — TGuardValue<int32> CompressGuard(Context.UEClip->CompressCommandletVersion, INDEX_NONE);
691 Объявляет — const uint64 UEStartTimeCycles = FPlatformTime::Cycles64();
693 Записывает в Context.UEClip->BoneCompressionSettings значение Context.AutoCompressor
695 Вызывает Context.UEClip->CacheDerivedDataForCurrentPlatform()
697 Объявляет — const uint64 UEEndTimeCycles = FPlatformTime::Cycles64();
699 Объявляет — const uint64 UEElapsedCycles = UEEndTimeCycles - UEStartTimeCycles;
700 Объявляет — const double UEElapsedTimeSec = FPlatformTime::ToSeconds64(UEElapsedCycles);
702 Если (Context.UEClip->IsBoneCompressedDataValid())
704   Объявляет — const UAnimSequence* ConstClip = Context.UEClip;
705   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = ConstClip->GetCompressedData();
706   Объявляет — const bool bHasClipData = CompressedAnimSequence.Get().CompressedDataStructure != nullptr;
708   Объявляет — AnimationErrorStats UEErrorStats;
709   Объявляет — uint32 WorstBone = INDEX_NONE;
710   Объявляет — float MaxError = 0.0f;
711   Объявляет — float WorstSampleTime = 0.0f;
713   Если (bHasClipData)
715     Записывает в UEErrorStats значение CompressedAnimSequence.Get().CompressedDataStructure->BoneCompressionErrorStats
717     Вызывает CalculateClipError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, WorstBone, MaxError, WorstSampleTime)
720   Объявляет — const int32 CompressedSize = Context.UEClip->GetApproxCompressedSize();
721   Объявляет — const double UECompressionRatio = double(Context.UERawSize) / double(CompressedSize);
722   Объявляет — const double ACLCompressionRatio = double(Context.ACLRawSize) / double(CompressedSize);
724   Записывает в Writer["ue4_auto"] значение [&](sjson::ObjectWriter& Writer) //-V1047 { Writer["algorithm_name"] = TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName()); Writer["codec_name"] = TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec)); Writer["compressed_size"] = CompressedSize; Writer["ue4_compression_ratio"] = UECompressionRatio; Writer["acl_compression_ratio"] = ACLCompressionRatio; Writer["compression_time"] = UEElapsedTimeSec; Writer["ue4_max_error"] = UEErrorStats.MaxError; Writer["ue4_avg_error"] = UEErrorStats.AverageError; Writer["ue4_worst_bone"] = UEErrorStats.MaxErrorBone; Writer["ue4_worst_time"] = UEErrorStats.MaxErrorTime; Writer["acl_max_error"] = MaxError; Writer["acl_worst_bone"] = WorstBone; Writer["acl_worst_time"] = WorstSampleTime; if (CompressedAnimSequence.Get().BoneCompressionCodec != nullptr && CompressedAnimSequence.Get().BoneCompressionCodec->IsA<UAnimCompress>() && bHasClipData) { const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure); Writer["rotation_format"] = TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.RotationCompressionFormat)); Writer["translation_format"] = TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.TranslationCompressionFormat)); Writer["scale_format"] = TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.ScaleCompressionFormat)); } if (PerformExhaustiveDump && bHasClipData) { DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer); } }
756 Иначе
758   Записывает в Writer["error"] значение "failed to compress UE clip"
```

<a id="sym-30300"></a>

## CompressWithUEAuto::__anonf507195c0602

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 725 · function

```
CompressWithUEAuto::__anonf507195c0602(sjson::ObjectWriter& Writer)
```

Лямбда AST · строки 725–754

```
724 Захват лямбды — [&]
726 Записывает в Writer["algorithm_name"] значение TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName())
727 Записывает в Writer["codec_name"] значение TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec))
728 Записывает в Writer["compressed_size"] значение CompressedSize
729 Записывает в Writer["ue4_compression_ratio"] значение UECompressionRatio
730 Записывает в Writer["acl_compression_ratio"] значение ACLCompressionRatio
731 Записывает в Writer["compression_time"] значение UEElapsedTimeSec
732 Записывает в Writer["ue4_max_error"] значение UEErrorStats.MaxError
733 Записывает в Writer["ue4_avg_error"] значение UEErrorStats.AverageError
734 Записывает в Writer["ue4_worst_bone"] значение UEErrorStats.MaxErrorBone
735 Записывает в Writer["ue4_worst_time"] значение UEErrorStats.MaxErrorTime
736 Записывает в Writer["acl_max_error"] значение MaxError
737 Записывает в Writer["acl_worst_bone"] значение WorstBone
738 Записывает в Writer["acl_worst_time"] значение WorstSampleTime
740 Если (CompressedAnimSequence.Get().BoneCompressionCodec != nullptr && CompressedAnimSequence.Get().BoneCompressionCodec->IsA<UAnimCompress>() && bHasClipData)
744   Объявляет — const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
745   Записывает в Writer["rotation_format"] значение TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.RotationCompressionFormat))
746   Записывает в Writer["translation_format"] значение TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.TranslationCompressionFormat))
747   Записывает в Writer["scale_format"] значение TCHAR_TO_ANSI(*FAnimationUtils::GetAnimationCompressionFormatString(AnimData.ScaleCompressionFormat))
750 Если (PerformExhaustiveDump && bHasClipData)
752   Вызывает DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer)
```

<a id="sym-30301"></a>

## CompressWithACL

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 762 · function

```
void CompressWithACL(FCompressionContext & Context,bool PerformExhaustiveDump,sjson::Writer & Writer)
```

AST · строки 762–826

```
765 Объявляет — TGuardValue<int32> CompressGuard(Context.UEClip->CompressCommandletVersion, INDEX_NONE);
767 Объявляет — const uint64 ACLStartTimeCycles = FPlatformTime::Cycles64();
769 Записывает в Context.UEClip->BoneCompressionSettings значение Context.ACLCompressor
771 Вызывает Context.UEClip->CacheDerivedDataForCurrentPlatform()
773 Объявляет — const uint64 ACLEndTimeCycles = FPlatformTime::Cycles64();
775 Объявляет — const uint64 ACLElapsedCycles = ACLEndTimeCycles - ACLStartTimeCycles;
776 Объявляет — const double ACLElapsedTimeSec = FPlatformTime::ToSeconds64(ACLElapsedCycles);
778 Если (Context.UEClip->IsBoneCompressedDataValid())
780   Объявляет — const UAnimSequence* ConstClip = Context.UEClip;
781   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = ConstClip->GetCompressedData();
782   Объявляет — const bool bHasClipData = CompressedAnimSequence.Get().CompressedDataStructure != nullptr;
784   Объявляет — AnimationErrorStats UEErrorStats;
785   Объявляет — uint32 WorstBone = INDEX_NONE;
786   Объявляет — float MaxError = 0.0f;
787   Объявляет — float WorstSampleTime = 0.0f;
789   Если (bHasClipData)
791     Записывает в UEErrorStats значение CompressedAnimSequence.Get().CompressedDataStructure->BoneCompressionErrorStats
793     Вызывает CalculateClipError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, WorstBone, MaxError, WorstSampleTime)
796   Объявляет — const int32 CompressedSize = Context.UEClip->GetApproxCompressedSize();
797   Объявляет — const double UECompressionRatio = double(Context.UERawSize) / double(CompressedSize);
798   Объявляет — const double ACLCompressionRatio = double(Context.ACLRawSize) / double(CompressedSize);
800   Записывает в Writer["ue4_acl"] значение [&](sjson::ObjectWriter& Writer) //-V1047 { Writer["algorithm_name"] = TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName()); Writer["codec_name"] = TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec)); Writer["compressed_size"] = CompressedSize; Writer["ue4_compression_ratio"] = UECompressionRatio; Writer["acl_compression_ratio"] = ACLCompressionRatio; Writer["compression_time"] = ACLElapsedTimeSec; Writer["ue4_max_error"] = UEErrorStats.MaxError; Writer["ue4_avg_error"] = UEErrorStats.AverageError; Writer["ue4_worst_bone"] = UEErrorStats.MaxErrorBone; Writer["ue4_worst_time"] = UEErrorStats.MaxErrorTime; Writer["acl_max_error"] = MaxError; Writer["acl_worst_bone"] = WorstBone; Writer["acl_worst_time"] = WorstSampleTime; if (PerformExhaustiveDump && bHasClipData) { DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer); } }
822 Иначе
824   Записывает в Writer["error"] значение "failed to compress UE clip"
```

<a id="sym-30302"></a>

## CompressWithACL::__anonf507195c0702

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 801 · function

```
CompressWithACL::__anonf507195c0702(sjson::ObjectWriter& Writer)
```

Лямбда AST · строки 801–820

```
800 Захват лямбды — [&]
802 Записывает в Writer["algorithm_name"] значение TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName())
803 Записывает в Writer["codec_name"] значение TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec))
804 Записывает в Writer["compressed_size"] значение CompressedSize
805 Записывает в Writer["ue4_compression_ratio"] значение UECompressionRatio
806 Записывает в Writer["acl_compression_ratio"] значение ACLCompressionRatio
807 Записывает в Writer["compression_time"] значение ACLElapsedTimeSec
808 Записывает в Writer["ue4_max_error"] значение UEErrorStats.MaxError
809 Записывает в Writer["ue4_avg_error"] значение UEErrorStats.AverageError
810 Записывает в Writer["ue4_worst_bone"] значение UEErrorStats.MaxErrorBone
811 Записывает в Writer["ue4_worst_time"] значение UEErrorStats.MaxErrorTime
812 Записывает в Writer["acl_max_error"] значение MaxError
813 Записывает в Writer["acl_worst_bone"] значение WorstBone
814 Записывает в Writer["acl_worst_time"] значение WorstSampleTime
816 Если (PerformExhaustiveDump && bHasClipData)
818   Вызывает DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer)
```

<a id="sym-30303"></a>

## IsKeyDropped

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 828 · function

```
bool IsKeyDropped(int32 NumFrames,const uint8 * FrameTable,int32 NumKeys,float FrameRate,float SampleTime)
```

AST · строки 828–856

```
830 Если (NumFrames > 0xFF)
832   Объявляет — const uint16* Frames = (const uint16*)FrameTable;
833   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
835     Объявляет — const float FrameTime = Frames[KeyIndex] / FrameRate;
836     Если (FMath::IsNearlyEqual(FrameTime, SampleTime, 0.001f))
838       Возвращает false
841   Возвращает true
843 Иначе
845   Объявляет — const uint8* Frames = (const uint8*)FrameTable;
846   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
848     Объявляет — const float FrameTime = Frames[KeyIndex] / FrameRate;
849     Если (FMath::IsNearlyEqual(FrameTime, SampleTime, 0.001f))
851       Возвращает false
854   Возвращает true
```

<a id="sym-30304"></a>

## GetCompressedNumberOfKeys

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 858 · function

```
int32 GetCompressedNumberOfKeys(const FUECompressedAnimData & AnimData)
```

AST · строки 858–861

```
860 Возвращает AnimData.CompressedNumberOfKeys
```

<a id="sym-30305"></a>

## CompressWithUEKeyReduction

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 863 · function

```
void CompressWithUEKeyReduction(FCompressionContext & Context,bool PerformExhaustiveDump,sjson::Writer & Writer)
```

AST · строки 863–1154

```
865 Операция — using AnimDataModelType = IAnimationDataModel;
868 Объявляет — TGuardValue<int32> CompressGuard(Context.UEClip->CompressCommandletVersion, INDEX_NONE);
870 Объявляет — const uint64 UEStartTimeCycles = FPlatformTime::Cycles64();
872 Записывает в Context.UEClip->BoneCompressionSettings значение Context.KeyReductionCompressor
874 Вызывает Context.UEClip->CacheDerivedDataForCurrentPlatform()
876 Объявляет — const uint64 UEEndTimeCycles = FPlatformTime::Cycles64();
878 Объявляет — const uint64 UEElapsedCycles = UEEndTimeCycles - UEStartTimeCycles;
879 Объявляет — const double UEElapsedTimeSec = FPlatformTime::ToSeconds64(UEElapsedCycles);
881 Если (Context.UEClip->IsBoneCompressedDataValid())
883   Объявляет — const UAnimSequence* ConstClip = Context.UEClip;
884   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = ConstClip->GetCompressedData();
885   Объявляет — const bool bHasClipData = CompressedAnimSequence.Get().CompressedDataStructure != nullptr;
887   Объявляет — AnimationErrorStats UEErrorStats;
888   Объявляет — uint32 WorstBone = INDEX_NONE;
889   Объявляет — float MaxError = 0.0f;
890   Объявляет — float WorstSampleTime = 0.0f;
892   Если (bHasClipData)
894     Записывает в UEErrorStats значение CompressedAnimSequence.Get().CompressedDataStructure->BoneCompressionErrorStats
896     Вызывает CalculateClipError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, WorstBone, MaxError, WorstSampleTime)
899   Объявляет — const int32 CompressedSize = Context.UEClip->GetApproxCompressedSize();
900   Объявляет — const double UECompressionRatio = double(Context.UERawSize) / double(CompressedSize);
901   Объявляет — const double ACLCompressionRatio = double(Context.ACLRawSize) / double(CompressedSize);
903   Записывает в Writer["ue4_keyreduction"] значение [&](sjson::ObjectWriter& Writer) //-V1047 { Writer["algorithm_name"] = TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName()); Writer["codec_name"] = TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec)); Writer["compressed_size"] = CompressedSize; Writer["ue4_compression_ratio"] = UECompressionRatio; Writer["acl_compression_ratio"] = ACLCompressionRatio; Writer["compression_time"] = UEElapsedTimeSec; Writer["ue4_max_error"] = UEErrorStats.MaxError; Writer["ue4_avg_error"] = UEErrorStats.AverageError; Writer["ue4_worst_bone"] = UEErrorStats.MaxErrorBone; Writer["ue4_worst_time"] = UEErrorStats.MaxErrorTime; Writer["acl_max_error"] = MaxError; Writer["acl_worst_bone"] = WorstBone; Writer["acl_worst_time"] = WorstSampleTime; if (PerformExhaustiveDump && bHasClipData) { DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer); } // Number of animated keys before any key reduction for animated tracks (without constant/default tracks) int32 TotalNumAnimatedKeys = 0; // Number of animated keys dropped after key reduction for animated tracks (without constant/default tracks) int32 TotalNumDroppedAnimatedKeys = 0; // Number of animated tracks (not constant/default) int32 NumAnimatedTracks = 0; Writer["dropped_track_keys"] = [&](sjson::ArrayWriter& Writer) //-V1047 { if (!bHasClipData) { return; // No data, nothing to append } const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure); const AnimDataModelType* ClipData = Context.UEClip->GetDataModel(); const int32 NumTracks = ClipData->GetNumBoneTracks(); const int32 NumSamples = ClipData->GetNumberOfFrames(); const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData(); const auto& ScaleOffsets = AnimData.CompressedScaleOffsets; const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat; const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat; const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat; // offset past Min and Range data const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const int32* TrackData = TrackOffsets + (TrackIndex * 4); const int32 NumTransKeys = TrackData[1]; // Skip constant/default tracks if (NumTransKeys > 1) { const int32 DroppedTransCount = NumSamples - NumTransKeys; const float DroppedRatio = float(DroppedTransCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedTransCount; NumAnimatedTracks++; } const int32 NumRotKeys = TrackData[3]; // Skip constant/default tracks if (NumRotKeys > 1) { const int32 DroppedRotCount = NumSamples - NumRotKeys; const float DroppedRatio = float(DroppedRotCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedRotCount; NumAnimatedTracks++; } if (ScaleOffsets.IsValid()) { const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1); // Skip constant/default tracks if (NumScaleKeys > 1) { const int32 DroppedScaleCount = NumSamples - NumScaleKeys; const float DroppedRatio = float(DroppedScaleCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedScaleCount; NumAnimatedTracks++; } } } }; Writer["total_num_animated_keys"] = TotalNumAnimatedKeys; Writer["total_num_dropped_animated_keys"] = TotalNumDroppedAnimatedKeys; Writer["dropped_pose_keys"] = [&](sjson::ArrayWriter& Writer) //-V1047 { if (!bHasClipData) { return; // No data, nothing to append } const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure); const AnimDataModelType* ClipData = Context.UEClip->GetDataModel(); const int32 NumTracks = ClipData->GetNumBoneTracks(); const int32 NumSamples = ClipData->GetNumberOfFrames(); const float SequenceLength = GetSequenceLength(*Context.UEClip); const int32 NumCompressedKeys = GetCompressedNumberOfKeys(AnimData); const float FrameRate = (NumSamples - 1) / SequenceLength; const uint8* ByteStream = AnimData.CompressedByteStream.GetData(); const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData(); const auto& ScaleOffsets = AnimData.CompressedScaleOffsets; const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat; const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat; const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat; // offset past Min and Range data const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex) { const float SampleTime = float(SampleIndex) / FrameRate; int32 DroppedRotCount = 0; int32 DroppedTransCount = 0; int32 DroppedScaleCount = 0; for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const int32* TrackData = TrackOffsets + (TrackIndex * 4); const int32 TransKeysOffset = TrackData[0]; const int32 NumTransKeys = TrackData[1]; const uint8* TransStream = ByteStream + TransKeysOffset; const uint8* TransFrameTable = TransStream + TranslationStreamOffset + (NumTransKeys * CompressedTranslationStrides[TranslationFormat] * CompressedTranslationNum[TranslationFormat]); TransFrameTable = Align(TransFrameTable, 4); // Skip constant/default tracks if (NumTransKeys > 1 && IsKeyDropped(NumCompressedKeys, TransFrameTable, NumTransKeys, FrameRate, SampleTime)) { DroppedTransCount++; } const int32 RotKeysOffset = TrackData[2]; const int32 NumRotKeys = TrackData[3]; const uint8* RotStream = ByteStream + RotKeysOffset; const uint8* RotFrameTable = RotStream + RotationStreamOffset + (NumRotKeys * CompressedRotationStrides[RotationFormat] * CompressedRotationNum[RotationFormat]); RotFrameTable = Align(RotFrameTable, 4); // Skip constant/default tracks if (NumRotKeys > 1 && IsKeyDropped(NumCompressedKeys, RotFrameTable, NumRotKeys, FrameRate, SampleTime)) { DroppedRotCount++; } if (ScaleOffsets.IsValid()) { const int32 ScaleKeysOffset = ScaleOffsets.GetOffsetData(TrackIndex, 0); const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1); const uint8* ScaleStream = ByteStream + ScaleKeysOffset; const uint8* ScaleFrameTable = ScaleStream + ScaleStreamOffset + (NumScaleKeys * CompressedScaleStrides[ScaleFormat] * CompressedScaleNum[ScaleFormat]); ScaleFrameTable = Align(ScaleFrameTable, 4); // Skip constant/default tracks if (NumScaleKeys > 1 && IsKeyDropped(NumCompressedKeys, ScaleFrameTable, NumScaleKeys, FrameRate, SampleTime)) { DroppedScaleCount++; } } } const int32 TotalDroppedCount = DroppedRotCount + DroppedTransCount + DroppedScaleCount; const float DropRatio = NumAnimatedTracks != 0 ? (float(TotalDroppedCount) / float(NumAnimatedTracks)) : 1.0f; Writer.push(DropRatio); } }; #if DO_CHECK && 0 { // Double check our count const int32 NumSamples = Context.UEClip->GetRawNumberOfFrames(); const TArray<FRawAnimSequenceTrack>& RawTracks = Context.UEClip->GetRawAnimationData(); const int32 NumTracks = RawTracks.Num(); const int32* TrackOffsets = Context.UEClip->CompressedTrackOffsets.GetData(); const FCompressedOffsetData& ScaleOffsets = Context.UEClip->CompressedScaleOffsets; int32 DroppedRotCount = 0; int32 DroppedTransCount = 0; int32 DroppedScaleCount = 0; for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const int32* TrackData = TrackOffsets + (TrackIndex * 4); const int32 NumTransKeys = TrackData[1]; // Skip constant/default tracks if (NumTransKeys > 1) { DroppedTransCount += NumSamples - NumTransKeys; } const int32 NumRotKeys = TrackData[3]; // Skip constant/default tracks if (NumRotKeys > 1) { DroppedRotCount += NumSamples - NumRotKeys; } if (ScaleOffsets.IsValid()) { const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1); // Skip constant/default tracks if (NumScaleKeys > 1) { DroppedScaleCount += NumSamples - NumScaleKeys; } } } check(TotalNumDroppedKeys == (DroppedRotCount + DroppedTransCount + DroppedScaleCount)); } #endif }
1150 Иначе
1152   Записывает в Writer["error"] значение "failed to compress UE clip"
```

<a id="sym-30306"></a>

## CompressWithUEKeyReduction::__anonf507195c0802

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 904 · function

```
CompressWithUEKeyReduction::__anonf507195c0802(sjson::ObjectWriter& Writer)
```

Лямбда AST · строки 904–1148

```
903 Захват лямбды — [&]
905 Записывает в Writer["algorithm_name"] значение TCHAR_TO_ANSI(*Context.UEClip->BoneCompressionSettings->GetClass()->GetName())
906 Записывает в Writer["codec_name"] значение TCHAR_TO_ANSI(*GetCodecName(CompressedAnimSequence.Get().BoneCompressionCodec))
907 Записывает в Writer["compressed_size"] значение CompressedSize
908 Записывает в Writer["ue4_compression_ratio"] значение UECompressionRatio
909 Записывает в Writer["acl_compression_ratio"] значение ACLCompressionRatio
910 Записывает в Writer["compression_time"] значение UEElapsedTimeSec
911 Записывает в Writer["ue4_max_error"] значение UEErrorStats.MaxError
912 Записывает в Writer["ue4_avg_error"] значение UEErrorStats.AverageError
913 Записывает в Writer["ue4_worst_bone"] значение UEErrorStats.MaxErrorBone
914 Записывает в Writer["ue4_worst_time"] значение UEErrorStats.MaxErrorTime
915 Записывает в Writer["acl_max_error"] значение MaxError
916 Записывает в Writer["acl_worst_bone"] значение WorstBone
917 Записывает в Writer["acl_worst_time"] значение WorstSampleTime
919 Если (PerformExhaustiveDump && bHasClipData)
921   Вызывает DumpClipDetailedError(Context.ACLTracks, Context.UEClip, Context.UESkeleton, Writer)
925 Объявляет — int32 TotalNumAnimatedKeys = 0;
928 Объявляет — int32 TotalNumDroppedAnimatedKeys = 0;
931 Объявляет — int32 NumAnimatedTracks = 0;
933 Записывает в Writer["dropped_track_keys"] значение [&](sjson::ArrayWriter& Writer) //-V1047 { if (!bHasClipData) { return; // No data, nothing to append } const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure); const AnimDataModelType* ClipData = Context.UEClip->GetDataModel(); const int32 NumTracks = ClipData->GetNumBoneTracks(); const int32 NumSamples = ClipData->GetNumberOfFrames(); const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData(); const auto& ScaleOffsets = AnimData.CompressedScaleOffsets; const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat; const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat; const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat; // offset past Min and Range data const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const int32* TrackData = TrackOffsets + (TrackIndex * 4); const int32 NumTransKeys = TrackData[1]; // Skip constant/default tracks if (NumTransKeys > 1) { const int32 DroppedTransCount = NumSamples - NumTransKeys; const float DroppedRatio = float(DroppedTransCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedTransCount; NumAnimatedTracks++; } const int32 NumRotKeys = TrackData[3]; // Skip constant/default tracks if (NumRotKeys > 1) { const int32 DroppedRotCount = NumSamples - NumRotKeys; const float DroppedRatio = float(DroppedRotCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedRotCount; NumAnimatedTracks++; } if (ScaleOffsets.IsValid()) { const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1); // Skip constant/default tracks if (NumScaleKeys > 1) { const int32 DroppedScaleCount = NumSamples - NumScaleKeys; const float DroppedRatio = float(DroppedScaleCount) / float(NumSamples); Writer.push(DroppedRatio); TotalNumAnimatedKeys += NumSamples; TotalNumDroppedAnimatedKeys += DroppedScaleCount; NumAnimatedTracks++; } } } }
1008 Записывает в Writer["total_num_animated_keys"] значение TotalNumAnimatedKeys
1009 Записывает в Writer["total_num_dropped_animated_keys"] значение TotalNumDroppedAnimatedKeys
1011 Записывает в Writer["dropped_pose_keys"] значение [&](sjson::ArrayWriter& Writer) //-V1047 { if (!bHasClipData) { return; // No data, nothing to append } const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure); const AnimDataModelType* ClipData = Context.UEClip->GetDataModel(); const int32 NumTracks = ClipData->GetNumBoneTracks(); const int32 NumSamples = ClipData->GetNumberOfFrames(); const float SequenceLength = GetSequenceLength(*Context.UEClip); const int32 NumCompressedKeys = GetCompressedNumberOfKeys(AnimData); const float FrameRate = (NumSamples - 1) / SequenceLength; const uint8* ByteStream = AnimData.CompressedByteStream.GetData(); const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData(); const auto& ScaleOffsets = AnimData.CompressedScaleOffsets; const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat; const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat; const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat; // offset past Min and Range data const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0; for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex) { const float SampleTime = float(SampleIndex) / FrameRate; int32 DroppedRotCount = 0; int32 DroppedTransCount = 0; int32 DroppedScaleCount = 0; for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const int32* TrackData = TrackOffsets + (TrackIndex * 4); const int32 TransKeysOffset = TrackData[0]; const int32 NumTransKeys = TrackData[1]; const uint8* TransStream = ByteStream + TransKeysOffset; const uint8* TransFrameTable = TransStream + TranslationStreamOffset + (NumTransKeys * CompressedTranslationStrides[TranslationFormat] * CompressedTranslationNum[TranslationFormat]); TransFrameTable = Align(TransFrameTable, 4); // Skip constant/default tracks if (NumTransKeys > 1 && IsKeyDropped(NumCompressedKeys, TransFrameTable, NumTransKeys, FrameRate, SampleTime)) { DroppedTransCount++; } const int32 RotKeysOffset = TrackData[2]; const int32 NumRotKeys = TrackData[3]; const uint8* RotStream = ByteStream + RotKeysOffset; const uint8* RotFrameTable = RotStream + RotationStreamOffset + (NumRotKeys * CompressedRotationStrides[RotationFormat] * CompressedRotationNum[RotationFormat]); RotFrameTable = Align(RotFrameTable, 4); // Skip constant/default tracks if (NumRotKeys > 1 && IsKeyDropped(NumCompressedKeys, RotFrameTable, NumRotKeys, FrameRate, SampleTime)) { DroppedRotCount++; } if (ScaleOffsets.IsValid()) { const int32 ScaleKeysOffset = ScaleOffsets.GetOffsetData(TrackIndex, 0); const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1); const uint8* ScaleStream = ByteStream + ScaleKeysOffset; const uint8* ScaleFrameTable = ScaleStream + ScaleStreamOffset + (NumScaleKeys * CompressedScaleStrides[ScaleFormat] * CompressedScaleNum[ScaleFormat]); ScaleFrameTable = Align(ScaleFrameTable, 4); // Skip constant/default tracks if (NumScaleKeys > 1 && IsKeyDropped(NumCompressedKeys, ScaleFrameTable, NumScaleKeys, FrameRate, SampleTime)) { DroppedScaleCount++; } } } const int32 TotalDroppedCount = DroppedRotCount + DroppedTransCount + DroppedScaleCount; const float DropRatio = NumAnimatedTracks != 0 ? (float(TotalDroppedCount) / float(NumAnimatedTracks)) : 1.0f; Writer.push(DropRatio); } }
1102 Ветка препроцессора — #if DO_CHECK && 0
1105   Объявляет — const int32 NumSamples = Context.UEClip->GetRawNumberOfFrames();
1106   Объявляет — const TArray<FRawAnimSequenceTrack>& RawTracks = Context.UEClip->GetRawAnimationData();
1107   Объявляет — const int32 NumTracks = RawTracks.Num();
1108   Объявляет — const int32* TrackOffsets = Context.UEClip->CompressedTrackOffsets.GetData();
1109   Объявляет — const FCompressedOffsetData& ScaleOffsets = Context.UEClip->CompressedScaleOffsets;
1111   Объявляет — int32 DroppedRotCount = 0;
1112   Объявляет — int32 DroppedTransCount = 0;
1113   Объявляет — int32 DroppedScaleCount = 0;
1114   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
1116     Объявляет — const int32* TrackData = TrackOffsets + (TrackIndex * 4);
1118     Объявляет — const int32 NumTransKeys = TrackData[1];
1121     Если (NumTransKeys > 1)
1123       Обновляет DroppedTransCount операцией += с NumSamples - NumTransKeys
1126     Объявляет — const int32 NumRotKeys = TrackData[3];
1129     Если (NumRotKeys > 1)
1131       Обновляет DroppedRotCount операцией += с NumSamples - NumRotKeys
1134     Если (ScaleOffsets.IsValid())
1136       Объявляет — const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1);
1139       Если (NumScaleKeys > 1)
1141         Обновляет DroppedScaleCount операцией += с NumSamples - NumScaleKeys
1145   Вызывает check(TotalNumDroppedKeys == (DroppedRotCount + DroppedTransCount + DroppedScaleCount))
```

<a id="sym-30307"></a>

## CompressWithUEKeyReduction::__anonf507195c0802::__anonf507195c0902

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 934 · function

```
CompressWithUEKeyReduction::__anonf507195c0802::__anonf507195c0902(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 934–1006

```
933 Захват лямбды — [&]
935 Если (!bHasClipData)
937   Завершает вызов без значения
940 Объявляет — const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
942 Объявляет — const AnimDataModelType* ClipData = Context.UEClip->GetDataModel();
943 Объявляет — const int32 NumTracks = ClipData->GetNumBoneTracks();
944 Объявляет — const int32 NumSamples = ClipData->GetNumberOfFrames();
946 Объявляет — const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData();
947 Объявляет — const auto& ScaleOffsets = AnimData.CompressedScaleOffsets;
949 Объявляет — const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat;
950 Объявляет — const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat;
951 Объявляет — const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat;
954 Объявляет — const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
955 Объявляет — const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
956 Объявляет — const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
958 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
960   Объявляет — const int32* TrackData = TrackOffsets + (TrackIndex * 4);
961   Объявляет — const int32 NumTransKeys = TrackData[1];
964   Если (NumTransKeys > 1)
966     Объявляет — const int32 DroppedTransCount = NumSamples - NumTransKeys;
967     Объявляет — const float DroppedRatio = float(DroppedTransCount) / float(NumSamples);
968     Вызывает Writer.push(DroppedRatio)
970     Обновляет TotalNumAnimatedKeys операцией += с NumSamples
971     Обновляет TotalNumDroppedAnimatedKeys операцией += с DroppedTransCount
972     Операция — NumAnimatedTracks++
975   Объявляет — const int32 NumRotKeys = TrackData[3];
978   Если (NumRotKeys > 1)
980     Объявляет — const int32 DroppedRotCount = NumSamples - NumRotKeys;
981     Объявляет — const float DroppedRatio = float(DroppedRotCount) / float(NumSamples);
982     Вызывает Writer.push(DroppedRatio)
984     Обновляет TotalNumAnimatedKeys операцией += с NumSamples
985     Обновляет TotalNumDroppedAnimatedKeys операцией += с DroppedRotCount
986     Операция — NumAnimatedTracks++
989   Если (ScaleOffsets.IsValid())
991     Объявляет — const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1);
994     Если (NumScaleKeys > 1)
996       Объявляет — const int32 DroppedScaleCount = NumSamples - NumScaleKeys;
997       Объявляет — const float DroppedRatio = float(DroppedScaleCount) / float(NumSamples);
998       Вызывает Writer.push(DroppedRatio)
1000       Обновляет TotalNumAnimatedKeys операцией += с NumSamples
1001       Обновляет TotalNumDroppedAnimatedKeys операцией += с DroppedScaleCount
1002       Операция — NumAnimatedTracks++
```

<a id="sym-30308"></a>

## CompressWithUEKeyReduction::__anonf507195c0802::__anonf507195c0a02

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1012 · function

```
CompressWithUEKeyReduction::__anonf507195c0802::__anonf507195c0a02(sjson::ArrayWriter& Writer)
```

Лямбда AST · строки 1012–1100

```
1011 Захват лямбды — [&]
1013 Если (!bHasClipData)
1015   Завершает вызов без значения
1018 Объявляет — const FUECompressedAnimData& AnimData = static_cast<FUECompressedAnimData&>(*CompressedAnimSequence.Get().CompressedDataStructure);
1020 Объявляет — const AnimDataModelType* ClipData = Context.UEClip->GetDataModel();
1021 Объявляет — const int32 NumTracks = ClipData->GetNumBoneTracks();
1022 Объявляет — const int32 NumSamples = ClipData->GetNumberOfFrames();
1024 Объявляет — const float SequenceLength = GetSequenceLength(*Context.UEClip);
1025 Объявляет — const int32 NumCompressedKeys = GetCompressedNumberOfKeys(AnimData);
1027 Объявляет — const float FrameRate = (NumSamples - 1) / SequenceLength;
1029 Объявляет — const uint8* ByteStream = AnimData.CompressedByteStream.GetData();
1030 Объявляет — const int32* TrackOffsets = AnimData.CompressedTrackOffsets.GetData();
1031 Объявляет — const auto& ScaleOffsets = AnimData.CompressedScaleOffsets;
1033 Объявляет — const AnimationCompressionFormat RotationFormat = AnimData.RotationCompressionFormat;
1034 Объявляет — const AnimationCompressionFormat TranslationFormat = AnimData.TranslationCompressionFormat;
1035 Объявляет — const AnimationCompressionFormat ScaleFormat = AnimData.ScaleCompressionFormat;
1038 Объявляет — const int32 RotationStreamOffset = (RotationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
1039 Объявляет — const int32 TranslationStreamOffset = (TranslationFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
1040 Объявляет — const int32 ScaleStreamOffset = (ScaleFormat == ACF_IntervalFixed32NoW) ? (sizeof(float) * 6) : 0;
1042 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
1044   Объявляет — const float SampleTime = float(SampleIndex) / FrameRate;
1046   Объявляет — int32 DroppedRotCount = 0;
1047   Объявляет — int32 DroppedTransCount = 0;
1048   Объявляет — int32 DroppedScaleCount = 0;
1049   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
1051     Объявляет — const int32* TrackData = TrackOffsets + (TrackIndex * 4);
1053     Объявляет — const int32 TransKeysOffset = TrackData[0];
1054     Объявляет — const int32 NumTransKeys = TrackData[1];
1055     Объявляет — const uint8* TransStream = ByteStream + TransKeysOffset;
1057     Объявляет — const uint8* TransFrameTable = TransStream + TranslationStreamOffset + (NumTransKeys * CompressedTranslationStrides[TranslationFormat] * CompressedTranslationNum[TranslationFormat]);
1058     Записывает в TransFrameTable значение Align(TransFrameTable, 4)
1061     Если (NumTransKeys > 1 && IsKeyDropped(NumCompressedKeys, TransFrameTable, NumTransKeys, FrameRate, SampleTime))
1063       Операция — DroppedTransCount++
1066     Объявляет — const int32 RotKeysOffset = TrackData[2];
1067     Объявляет — const int32 NumRotKeys = TrackData[3];
1068     Объявляет — const uint8* RotStream = ByteStream + RotKeysOffset;
1070     Объявляет — const uint8* RotFrameTable = RotStream + RotationStreamOffset + (NumRotKeys * CompressedRotationStrides[RotationFormat] * CompressedRotationNum[RotationFormat]);
1071     Записывает в RotFrameTable значение Align(RotFrameTable, 4)
1074     Если (NumRotKeys > 1 && IsKeyDropped(NumCompressedKeys, RotFrameTable, NumRotKeys, FrameRate, SampleTime))
1076       Операция — DroppedRotCount++
1079     Если (ScaleOffsets.IsValid())
1081       Объявляет — const int32 ScaleKeysOffset = ScaleOffsets.GetOffsetData(TrackIndex, 0);
1082       Объявляет — const int32 NumScaleKeys = ScaleOffsets.GetOffsetData(TrackIndex, 1);
1083       Объявляет — const uint8* ScaleStream = ByteStream + ScaleKeysOffset;
1085       Объявляет — const uint8* ScaleFrameTable = ScaleStream + ScaleStreamOffset + (NumScaleKeys * CompressedScaleStrides[ScaleFormat] * CompressedScaleNum[ScaleFormat]);
1086       Записывает в ScaleFrameTable значение Align(ScaleFrameTable, 4)
1089       Если (NumScaleKeys > 1 && IsKeyDropped(NumCompressedKeys, ScaleFrameTable, NumScaleKeys, FrameRate, SampleTime))
1091         Операция — DroppedScaleCount++
1096   Объявляет — const int32 TotalDroppedCount = DroppedRotCount + DroppedTransCount + DroppedScaleCount;
1097   Объявляет — const float DropRatio = NumAnimatedTracks != 0 ? (float(TotalDroppedCount) / float(NumAnimatedTracks)) : 1.0f;
1098   Вызывает Writer.push(DropRatio)
```

<a id="sym-30309"></a>

## ClearClip

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1156 · function

```
void ClearClip(UAnimSequence * UEClip)
```

Передаёт управление UEClip->ResetAnimation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1156–1159

```
1158 Вызывает UEClip->ResetAnimation()
```

<a id="sym-30310"></a>

## CompressAnimationsFunctor::DoIt

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1164 · function

```
void CompressAnimationsFunctor::DoIt(UCommandlet * Commandlet,UPackage * Package,const TArray<FString> & Tokens,const TArray<FString> & Switches)
```

AST · строки 1164–1302

```
1166 Объявляет — TArray<UAnimSequence*> AnimSequences;
1167 Цикл — for (TObjectIterator<UAnimSequence> It; It; ++It)
1169   Объявляет — UAnimSequence* AnimSeq = *It;
1170   Если (AnimSeq->IsIn(Package))
1172     Вызывает AnimSequences.Add(AnimSeq)
1177 Объявляет — const int32 NumAnimSequences = AnimSequences.Num();
1178 Если (NumAnimSequences == 0)
1180   Завершает вызов без значения
1183 Объявляет — UACLStatsDumpCommandlet* StatsCommandlet = Cast<UACLStatsDumpCommandlet>(Commandlet);
1184 Объявляет — FFileManagerGeneric FileManager;
1186 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < NumAnimSequences; ++SequenceIndex)
1188   Объявляет — UAnimSequence* UEClip = AnimSequences[SequenceIndex];
1191   Вызывает FAnimationUtils::EnsureAnimSequenceLoaded(*UEClip)
1193   Объявляет — USkeleton* UESkeleton = UEClip->GetSkeleton();
1194   Если (UESkeleton == nullptr)
1196     Переходит к следующей итерации — continue;
1199   Объявляет — FString Filename = UEClip->GetPathName();
1200   Если (StatsCommandlet->PerformCompression)
1202     Записывает в Filename значение FString::Printf(TEXT("%X_stats.sjson"), GetTypeHash(Filename))
1204   Иначе
1204     Если (StatsCommandlet->PerformClipExtraction)
1206       Записывает в Filename значение FString::Printf(TEXT("%X.acl.sjson"), GetTypeHash(Filename))
1209   Объявляет — FString UEOutputPath = FPaths::Combine(*StatsCommandlet->OutputDir, *Filename).Replace(TEXT("/"), TEXT("\\"));
1211   Если (StatsCommandlet->ResumeTask && FileManager.FileExists(*UEOutputPath))
1213     Переходит к следующей итерации — continue;
1216   Объявляет — const bool bIsAdditive = UEClip->IsValidAdditive();
1217   Если (bIsAdditive && StatsCommandlet->SkipAdditiveClips)
1219     Переходит к следующей итерации — continue;
1222   Объявляет — FCompressionContext Context;
1223   Записывает в Context.AutoCompressor значение StatsCommandlet->AutoCompressionSettings
1224   Записывает в Context.ACLCompressor значение StatsCommandlet->ACLCompressionSettings
1225   Записывает в Context.UEClip значение UEClip
1226   Записывает в Context.UESkeleton значение UESkeleton
1228   Объявляет — FCompressibleAnimData CompressibleData(UEClip, false, GetTargetPlatformManagerRef().GetRunningTargetPlatform());
1230   Объявляет — acl::track_array_qvvf ACLTracks = BuildACLTransformTrackArray(ACLAllocatorImpl, CompressibleData, StatsCommandlet->ACLCodec->DefaultVirtualVertexDistance, StatsCommandlet->ACLCodec->SafeVirtualVertexDistance, false, ACLPhantomTrackMode::Ignore);
1239   Записывает в Context.ACLTracks значение MoveTemp(ACLTracks)
1240   Записывает в Context.ACLRawSize значение Context.ACLTracks.get_raw_size()
1241   Записывает в Context.UERawSize значение UEClip->GetApproxRawSize()
1243   Если (StatsCommandlet->PerformCompression)
1245     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "Compressing: %ls (%d / %d)", *UEClip->GetPathName(), SequenceIndex, NumAnimSequences)
1247     Объявляет — FArchive* OutputWriter = FileManager.CreateFileWriter(*UEOutputPath);
1248     Если (OutputWriter == nullptr)
1252       Вызывает ClearClip(UEClip)
1253       Переходит к следующей итерации — continue;
1257     Вызывает UEClip->WaitOnExistingCompression()
1259     Объявляет — UESJSONStreamWriter StreamWriter(OutputWriter);
1260     Объявляет — sjson::Writer Writer(StreamWriter);
1262     Записывает в Writer["duration"] значение GetSequenceLength(*UEClip)
1263     Записывает в Writer["num_samples"] значение GetNumSamples(CompressibleData)
1264     Записывает в Writer["ue4_raw_size"] значение Context.UERawSize
1265     Записывает в Writer["acl_raw_size"] значение Context.ACLRawSize
1267     Если (StatsCommandlet->TryAutomaticCompression)
1269       Вызывает CompressWithUEAuto(Context, StatsCommandlet->PerformExhaustiveDump, Writer)
1272     Если (StatsCommandlet->TryACLCompression)
1274       Вызывает CompressWithACL(Context, StatsCommandlet->PerformExhaustiveDump, Writer)
1277     Если (StatsCommandlet->TryKeyReduction)
1279       Вызывает CompressWithUEKeyReduction(Context, StatsCommandlet->PerformExhaustiveDump, Writer)
1282     Вызывает OutputWriter->Close()
1284   Иначе
1284     Если (StatsCommandlet->PerformClipExtraction)
1286       Вызывает UE_LOGF(LogAnimationCompression, Verbose, "Extracting: %ls (%d / %d)", *UEClip->GetPathName(), SequenceIndex, NumAnimSequences)
1288       Объявляет — const ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->GetRunningTargetPlatform();
1290       Объявляет — acl::compression_settings Settings;
1291       Вызывает StatsCommandlet->ACLCodec->GetCompressionSettings(TargetPlatform, Settings)
1293       Объявляет — const acl::error_result Error = acl::write_track_list(Context.ACLTracks, Settings, TCHAR_TO_ANSI(*UEOutputPath));
1294       Если (Error.any())
1296         Вызывает UE_LOGF(LogAnimationCompression, Warning, "Failed to write ACL clip file: %ls", ANSI_TO_TCHAR(Error.c_str()))
1300   Вызывает ClearClip(UEClip)
```

<a id="sym-30311"></a>

## UACLStatsDumpCommandlet::UACLStatsDumpCommandlet

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1305 · function

```
UACLStatsDumpCommandlet::UACLStatsDumpCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1305–1313

```
1306 Инициализирует — : Super(ObjectInitializer)
1308 Записывает в IsClient значение false
1309 Записывает в IsServer значение false
1310 Записывает в IsEditor значение true
1311 Записывает в LogToConsole значение true
1312 Записывает в ShowErrorCount значение true
```

<a id="sym-30312"></a>

## ClearCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1315 · function

```
void ClearCompressedData(UAnimSequence * UEClip)
```

Передаёт управление UEClip->ClearAllCachedCookedPlatformData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1318

```
1317 Вызывает UEClip->ClearAllCachedCookedPlatformData()
```

<a id="sym-30313"></a>

## UACLStatsDumpCommandlet::Main

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/ACLStatsDumpCommandlet.cpp, строка 1320 · function

```
int32 UACLStatsDumpCommandlet::Main(const FString & Params)
```

AST · строки 1320–1531

```
1322 Объявляет — TArray<FString> Tokens;
1323 Объявляет — TArray<FString> Switches;
1324 Объявляет — TMap<FString, FString> ParamsMap;
1325 Вызывает UCommandlet::ParseCommandLine(*Params, Tokens, Switches, ParamsMap)
1327 Если (!ParamsMap.Contains(TEXT("output")))
1329   Вызывает UE_LOGF(LogAnimationCompression, Error, "Missing commandlet argument: -output=<path/to/output/directory>")
1330   Возвращает 0
1333 Записывает в OutputDir значение ParamsMap[TEXT("output")]
1335 Записывает в PerformExhaustiveDump значение Switches.Contains(TEXT("error"))
1336 Записывает в PerformCompression значение Switches.Contains(TEXT("compress"))
1337 Записывает в PerformClipExtraction значение Switches.Contains(TEXT("extract"))
1338 Записывает в TryAutomaticCompression значение Switches.Contains(TEXT("auto"))
1339 Записывает в TryACLCompression значение Switches.Contains(TEXT("acl"))
1340 Записывает в TryKeyReductionRetarget значение Switches.Contains(TEXT("keyreductionrt"))
1341 Записывает в TryKeyReduction значение TryKeyReductionRetarget || Switches.Contains(TEXT("keyreduction"))
1342 Записывает в ResumeTask значение Switches.Contains(TEXT("resume"))
1343 Записывает в SkipAdditiveClips значение Switches.Contains(TEXT("noadditive")) || true
1344 Объявляет — const bool HasInput = ParamsMap.Contains(TEXT("input"));
1346 Если (PerformClipExtraction)
1349   Записывает в SkipAdditiveClips значение true
1352 Если (PerformCompression && PerformClipExtraction)
1354   Вызывает UE_LOGF(LogAnimationCompression, Error, "Cannot compress and extract clips at the same time")
1355   Возвращает 0
1358 Если (!PerformCompression && !PerformClipExtraction)
1360   Вызывает UE_LOGF(LogAnimationCompression, Error, "Must compress or extract clips")
1361   Возвращает 0
1364 Если (PerformClipExtraction && ParamsMap.Contains(TEXT("input")))
1366   Вызывает UE_LOGF(LogAnimationCompression, Error, "Cannot use an input directory when extracting clips")
1367   Возвращает 0
1371 Вызывает LogAnimationCompression.SetVerbosity(ELogVerbosity::All)
1373 Если (TryAutomaticCompression)
1375   Записывает в AutoCompressionSettings значение FAnimationUtils::GetDefaultAnimationBoneCompressionSettings()
1376   Записывает в AutoCompressionSettings->bForceBelowThreshold значение true
1378   Если (ParamsMap.Contains(TEXT("ErrorTolerance")))
1380     Записывает в AutoCompressionSettings->ErrorThreshold значение FCString::Atof(*ParamsMap[TEXT("ErrorTolerance")])
1384 Если (TryACLCompression || !HasInput)
1386   Записывает в ACLCompressionSettings значение NewObject<UAnimBoneCompressionSettings>(this, UAnimBoneCompressionSettings::StaticClass())
1387   Записывает в ACLCodec значение NewObject<UAnimBoneCompressionCodec_ACL>(this, UAnimBoneCompressionCodec_ACL::StaticClass())
1389   Вызывает ACLCompressionSettings->Codecs.Add(ACLCodec)
1390   Вызывает ACLCompressionSettings->AddToRoot()
1393 Если (TryKeyReduction)
1395   Записывает в KeyReductionCompressionSettings значение NewObject<UAnimBoneCompressionSettings>(this, UAnimBoneCompressionSettings::StaticClass())
1396   Записывает в KeyReductionCodec значение NewObject<UAnimCompress_RemoveLinearKeys>(this, UAnimCompress_RemoveLinearKeys::StaticClass())
1397   Записывает в KeyReductionCodec->RotationCompressionFormat значение ACF_Float96NoW
1398   Записывает в KeyReductionCodec->TranslationCompressionFormat значение ACF_None
1399   Записывает в KeyReductionCodec->ScaleCompressionFormat значение ACF_None
1400   Записывает в KeyReductionCodec->bActuallyFilterLinearKeys значение true
1401   Записывает в KeyReductionCodec->bRetarget значение TryKeyReductionRetarget
1403   Вызывает KeyReductionCompressionSettings->Codecs.Add(KeyReductionCodec)
1404   Вызывает KeyReductionCompressionSettings->AddToRoot()
1407 Объявляет — FFileManagerGeneric FileManager;
1408 Вызывает FileManager.MakeDirectory(*OutputDir, true)
1410 Если (!HasInput)
1413   Записывает в ACLRawDir значение TEXT("")
1415   Вызывает DoActionToAllPackages<UAnimSequence, CompressAnimationsFunctor>(this, Params.ToUpper())
1416   Возвращает 0
1418 Иначе
1420   Вызывает check(PerformCompression)
1423   Записывает в ACLRawDir значение ParamsMap[TEXT("input")]
1425   Ветка препроцессора — #if (ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION >= 26) || ENGINE_MAJOR_VERSION >= 5
1426     Объявляет — UPackage* TempPackage = CreatePackage(TEXT("/Temp/ACL"));
1427     Ветка препроцессора — #else
1428       Объявляет — UPackage* TempPackage = CreatePackage(nullptr, TEXT("/Temp/ACL"));
1431   Объявляет — TArray<FString> FilesLegacy;
1432   Вызывает FileManager.FindFiles(FilesLegacy, *ACLRawDir, TEXT(".acl.sjson"))
1434   Объявляет — TArray<FString> FilesBinary;
1435   Вызывает FileManager.FindFiles(FilesBinary, *ACLRawDir, TEXT(".acl"))
1437   Объявляет — TArray<FString> Files;
1438   Вызывает Files.Append(FilesLegacy)
1439   Вызывает Files.Append(FilesBinary)
1441   Перебор — for (const FString& Filename : Files)
1443     Объявляет — const FString ACLClipPath = FPaths::Combine(*ACLRawDir, *Filename);
1445     Объявляет — FString UEStatFilename = Filename.Replace(TEXT(".acl.sjson"), TEXT("_stats.sjson"), ESearchCase::CaseSensitive);
1446     Записывает в UEStatFilename значение UEStatFilename.Replace(TEXT(".acl"), TEXT("_stats.sjson"), ESearchCase::CaseSensitive)
1448     Объявляет — const FString UEStatPath = FPaths::Combine(*OutputDir, *UEStatFilename);
1450     Если (ResumeTask && FileManager.FileExists(*UEStatPath))
1452       Переходит к следующей итерации — continue;
1455     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "Compressing: %ls", *Filename)
1457     Объявляет — FArchive* StatWriter = FileManager.CreateFileWriter(*UEStatPath);
1458     Если (StatWriter == nullptr)
1462       Переходит к следующей итерации — continue;
1465     Объявляет — UESJSONStreamWriter StreamWriter(StatWriter);
1466     Объявляет — sjson::Writer Writer(StreamWriter);
1468     Объявляет — acl::track_array_qvvf ACLTracks;
1470     Объявляет — const TCHAR* ErrorMsg = ReadACLClip(FileManager, ACLClipPath, ACLAllocatorImpl, ACLTracks);
1471     Если (ErrorMsg == nullptr)
1473       Объявляет — USkeleton* UESkeleton = NewObject<USkeleton>(TempPackage, USkeleton::StaticClass());
1474       Вызывает ConvertSkeleton(ACLTracks, UESkeleton)
1476       Объявляет — UAnimSequence* UEClip = NewObject<UAnimSequence>(TempPackage, UAnimSequence::StaticClass());
1477       Вызывает ConvertClip(ACLTracks, UEClip, UESkeleton)
1480       Вызывает UEClip->WaitOnExistingCompression()
1482       Объявляет — FCompressionContext Context;
1483       Записывает в Context.AutoCompressor значение AutoCompressionSettings
1484       Записывает в Context.ACLCompressor значение ACLCompressionSettings
1485       Записывает в Context.KeyReductionCompressor значение KeyReductionCompressionSettings
1486       Записывает в Context.UEClip значение UEClip
1487       Записывает в Context.UESkeleton значение UESkeleton
1488       Записывает в Context.ACLTracks значение MoveTemp(ACLTracks)
1490       Записывает в Context.ACLRawSize значение Context.ACLTracks.get_raw_size()
1491       Записывает в Context.UERawSize значение UEClip->GetApproxRawSize()
1493       Записывает в Writer["duration"] значение GetSequenceLength(*UEClip)
1494       Записывает в Writer["num_samples"] значение Context.ACLTracks.get_num_samples_per_track()
1495       Записывает в Writer["ue4_raw_size"] значение Context.UERawSize
1496       Записывает в Writer["acl_raw_size"] значение Context.ACLRawSize
1498       Если (TryAutomaticCompression)
1500         Вызывает CompressWithUEAuto(Context, PerformExhaustiveDump, Writer)
1502         Вызывает ClearCompressedData(UEClip)
1505       Если (TryACLCompression)
1507         Вызывает CompressWithACL(Context, PerformExhaustiveDump, Writer)
1509         Вызывает ClearCompressedData(UEClip)
1512       Если (TryKeyReduction)
1514         Вызывает CompressWithUEKeyReduction(Context, PerformExhaustiveDump, Writer)
1516         Вызывает ClearCompressedData(UEClip)
1519       Вызывает ClearClip(UEClip)
1521     Иначе
1523       Записывает в Writer["error"] значение TCHAR_TO_ANSI(ErrorMsg)
1526     Вызывает StatWriter->Close()
1530 Возвращает 0
```

<a id="sym-30314"></a>

## UAnimationCompressionLibraryDatabaseFactory::UAnimationCompressionLibraryDatabaseFactory

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AnimationCompressionLibraryDatabaseFactory.cpp, строка 9 · function

```
UAnimationCompressionLibraryDatabaseFactory::UAnimationCompressionLibraryDatabaseFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bCreateNew значение true
13 Записывает в SupportedClass значение UAnimationCompressionLibraryDatabase::StaticClass()
```

<a id="sym-30315"></a>

## UAnimationCompressionLibraryDatabaseFactory::FactoryCreateNew

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AnimationCompressionLibraryDatabaseFactory.cpp, строка 16 · function

```
UObject * UAnimationCompressionLibraryDatabaseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–19

```
18 Возвращает NewObject<UAnimationCompressionLibraryDatabase>(InParent, Class, Name, Flags)
```

<a id="sym-30316"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::OpenAssetEditor

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.cpp, строка 10 · function

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 10–24

```
12 Объявляет — TSharedRef<FSimpleAssetEditor> AssetEditor = FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects);
14 Объявляет — auto DatabaseAssets = GetTypedWeakObjectPtrs<UAnimationCompressionLibraryDatabase>(InObjects);
15 Если (DatabaseAssets.Num() == 1)
17   Объявляет — TSharedPtr<class FUICommandList> PluginCommands = MakeShareable(new FUICommandList);
18   Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
19   Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, PluginCommands, FToolBarExtensionDelegate::CreateRaw(this, &FAssetTypeActions_AnimationCompressionLibraryDatabase::AddToolbarExtension, DatabaseAssets[0]))
20   Вызывает AssetEditor->AddToolbarExtender(ToolbarExtender)
22   Вызывает AssetEditor->RegenerateMenusAndToolbars()
```

<a id="sym-30317"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::AddToolbarExtension

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.cpp, строка 26 · function

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimationCompressionLibraryDatabase> DatabasePtr)
```

AST · строки 26–39

```
28 Вызывает Builder.BeginSection("Build")
29 Вызывает Builder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild, DatabasePtr) ), NAME_None, FText::FromString(TEXT("Build")), FText::FromString(TEXT("Builds the database from all the animation sequences that reference this database through their codec.")), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression") )
38 Вызывает Builder.EndSection()
```

<a id="sym-30318"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetActions

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.cpp, строка 41 · function

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

AST · строки 41–58

```
43 Объявляет — auto DatabaseAssets = GetTypedWeakObjectPtrs<UAnimationCompressionLibraryDatabase>(InObjects);
45 Если (DatabaseAssets.Num() != 1)
47   Завершает вызов без значения
50 Вызывает MenuBuilder.AddMenuEntry( FText::FromString(TEXT("Build")), FText::FromString(TEXT("Builds the database from all the animation sequences that reference this database through their codec.")), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression.Small"), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild, DatabaseAssets[0]) ) )
```

<a id="sym-30319"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.cpp, строка 60 · function

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild(TWeakObjectPtr<UAnimationCompressionLibraryDatabase> DatabasePtr)
```

AST · строки 60–69

```
62 Если (!DatabasePtr.IsValid())
64   Завершает вызов без значения
67 Объявляет — UAnimationCompressionLibraryDatabase* Database = DatabasePtr.Get();
68 Вызывает Database->UpdateReferencingAnimSequenceList()
```

<a id="sym-30320"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSubMenus

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.cpp, строка 71 · function

```
const TArray<FText> & FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSubMenus() const
```

Границы Ctags · строки 71–78

```
73 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions_AnimationCompressionLibraryDatabase", "AnimAdvancedSubMenu", "Advanced") };
77 Возвращает SubMenus
```

<a id="sym-30321"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetName

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 14 · function

```
FText FAssetTypeActions_AnimationCompressionLibraryDatabase::GetName() const
```

AST · строки 14–14

```
14 Возвращает FText::FromString(TEXT("ACL Database"))
```

<a id="sym-30322"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetTypeColor

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 15 · function

```
FColor FAssetTypeActions_AnimationCompressionLibraryDatabase::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255, 255, 0)
```

<a id="sym-30323"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSupportedClass

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 16 · function

```
UClass * FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSupportedClass() const
```

Возвращает результат UAnimationCompressionLibraryDatabase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UAnimationCompressionLibraryDatabase::StaticClass()
```

<a id="sym-30324"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::CanFilter

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 17 · function

```
bool FAssetTypeActions_AnimationCompressionLibraryDatabase::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-30325"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetCategories

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 18 · function

```
uint32 FAssetTypeActions_AnimationCompressionLibraryDatabase::GetCategories()
```

AST · строки 18–18

```
18 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-30326"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSubMenus

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 19 · prototype

```
const TArray<FText> & FAssetTypeActions_AnimationCompressionLibraryDatabase::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30320)

<a id="sym-30327"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::OpenAssetEditor

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 21 · prototype

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0031.md#sym-30316)

<a id="sym-30328"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::GetActions

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 23 · prototype

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0031.md#sym-30318)

<a id="sym-30329"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::AddToolbarExtension

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 26 · prototype

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimationCompressionLibraryDatabase> DatabasePtr)
```

[Разбор связанной реализации](symbols-0031.md#sym-30317)

<a id="sym-30330"></a>

## FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Private/AssetTypeActions_AnimationCompressionLibraryDatabase.h, строка 27 · prototype

```
void FAssetTypeActions_AnimationCompressionLibraryDatabase::ExecuteBuild(TWeakObjectPtr<UAnimationCompressionLibraryDatabase> DatabasePtr)
```

[Разбор связанной реализации](symbols-0031.md#sym-30319)

<a id="sym-30331"></a>

## IACLPluginEditor::Get

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Public/IACLPluginEditorModule.h, строка 14 · function

```
IACLPluginEditor & IACLPluginEditor::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked<IACLPluginEditor>("ACLPluginEditor")
```

<a id="sym-30332"></a>

## IACLPluginEditor::IsAvailable

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/Public/IACLPluginEditorModule.h, строка 19 · function

```
bool IACLPluginEditor::IsAvailable()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::Get().IsModuleLoaded("ACLPluginEditor")
```

<a id="sym-30333"></a>

## rtm::rtm_impl::copysign

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/cmath.impl.h, строка 56 · function

```
float rtm::rtm_impl::copysign(float x,float y)
```

AST · строки 56–56

```
56 Возвращает ::copysignf(x, y)
```

<a id="sym-30334"></a>

## rtm::rtm_impl::copysign

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/cmath.impl.h, строка 57 · function

```
double rtm::rtm_impl::copysign(double x,double y)
```

AST · строки 57–57

```
57 Возвращает ::copysign(x, y)
```

<a id="sym-30335"></a>

## rtm::rtm_impl::on_assert_abort

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/error.h, строка 93 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void rtm::rtm_impl::on_assert_abort(const char * expression,int line,const char * file,const char * format,...)
```

AST · строки 93–108

```
95 Операция — (void)expression
96 Операция — (void)line
97 Операция — (void)file
99 Объявляет — va_list args;
100 Вызывает va_start(args, format)
102 Вызывает std::vfprintf(stderr, format, args)
103 Вызывает std::fprintf(stderr, "\n")
105 Вызывает va_end(args)
107 Вызывает std::abort()
```

<a id="sym-30336"></a>

## rtm::rtm_impl::cast_to_u32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/macros.mask4.impl.h, строка 45 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32x4_t RTM_SIMD_CALL rtm::rtm_impl::cast_to_u32(uint32x4_t value)
```

Границы Ctags · строки 45–48

```
47 Возвращает value
```

<a id="sym-30337"></a>

## rtm::rtm_impl::cast_to_u32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/macros.mask4.impl.h, строка 50 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32x2_t RTM_SIMD_CALL rtm::rtm_impl::cast_to_u32(uint32x2_t value)
```

Границы Ctags · строки 50–53

```
52 Возвращает value
```

<a id="sym-30338"></a>

## rtm::rtm_impl::cast_to_u32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/macros.mask4.impl.h, строка 57 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32x4_t RTM_SIMD_CALL rtm::rtm_impl::cast_to_u32(float32x4_t value)
```

Возвращает результат vreinterpretq_u32_f32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–60

```
59 Возвращает vreinterpretq_u32_f32(value)
```

<a id="sym-30339"></a>

## rtm::rtm_impl::cast_to_u32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/macros.mask4.impl.h, строка 62 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32x2_t RTM_SIMD_CALL rtm::rtm_impl::cast_to_u32(float32x2_t value)
```

Возвращает результат vreinterpret_u32_f32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает vreinterpret_u32_f32(value)
```

<a id="sym-30340"></a>

## rtm::rtm_impl::mask4_bool_set::operator mask4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 47 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_bool_set::operator mask4d() const
```

Границы Ctags · строки 47–64

```
49 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
50   Объявляет — const uint64_t x_mask = x ? 0xFFFFFFFFFFFFFFFFULL : 0;
51   Объявляет — const uint64_t y_mask = y ? 0xFFFFFFFFFFFFFFFFULL : 0;
52   Объявляет — const uint64_t z_mask = z ? 0xFFFFFFFFFFFFFFFFULL : 0;
53   Объявляет — const uint64_t w_mask = w ? 0xFFFFFFFFFFFFFFFFULL : 0;
55   Возвращает mask4d{ _mm_castsi128_pd(_mm_set_epi64x(static_cast<int64_t>(y_mask), static_cast<int64_t>(x_mask))), _mm_castsi128_pd(_mm_set_epi64x(static_cast<int64_t>(w_mask), static_cast<int64_t>(z_mask))) }
56   Ветка препроцессора — #else
57     Объявляет — const uint64_t x_mask = x ? 0xFFFFFFFFFFFFFFFFULL : 0;
58     Объявляет — const uint64_t y_mask = y ? 0xFFFFFFFFFFFFFFFFULL : 0;
59     Объявляет — const uint64_t z_mask = z ? 0xFFFFFFFFFFFFFFFFULL : 0;
60     Объявляет — const uint64_t w_mask = w ? 0xFFFFFFFFFFFFFFFFULL : 0;
62     Возвращает mask4d{ x_mask, y_mask, z_mask, w_mask }
```

<a id="sym-30341"></a>

## rtm::rtm_impl::mask4_bool_set::operator mask4q

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 66 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_bool_set::operator mask4q() const
```

Границы Ctags · строки 66–83

```
68 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
69   Объявляет — const uint64_t x_mask = x ? 0xFFFFFFFFFFFFFFFFULL : 0;
70   Объявляет — const uint64_t y_mask = y ? 0xFFFFFFFFFFFFFFFFULL : 0;
71   Объявляет — const uint64_t z_mask = z ? 0xFFFFFFFFFFFFFFFFULL : 0;
72   Объявляет — const uint64_t w_mask = w ? 0xFFFFFFFFFFFFFFFFULL : 0;
74   Возвращает mask4q{ _mm_set_epi64x(static_cast<int64_t>(y_mask), static_cast<int64_t>(x_mask)), _mm_set_epi64x(static_cast<int64_t>(w_mask), static_cast<int64_t>(z_mask)) }
75   Ветка препроцессора — #else
76     Объявляет — const uint64_t x_mask = x ? 0xFFFFFFFFFFFFFFFFULL : 0;
77     Объявляет — const uint64_t y_mask = y ? 0xFFFFFFFFFFFFFFFFULL : 0;
78     Объявляет — const uint64_t z_mask = z ? 0xFFFFFFFFFFFFFFFFULL : 0;
79     Объявляет — const uint64_t w_mask = w ? 0xFFFFFFFFFFFFFFFFULL : 0;
81     Возвращает mask4q{ x_mask, y_mask, z_mask, w_mask }
```

<a id="sym-30342"></a>

## rtm::rtm_impl::mask4_bool_set::operator mask4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 85 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_bool_set::operator mask4f() const
```

Границы Ctags · строки 85–101

```
87 Объявляет — const uint32_t x_mask = x ? 0xFFFFFFFFU : 0;
88 Объявляет — const uint32_t y_mask = y ? 0xFFFFFFFFU : 0;
89 Объявляет — const uint32_t z_mask = z ? 0xFFFFFFFFU : 0;
90 Объявляет — const uint32_t w_mask = w ? 0xFFFFFFFFU : 0;
92 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
93   Возвращает _mm_castsi128_ps(_mm_set_epi32(static_cast<int32_t>(w_mask), static_cast<int32_t>(z_mask), static_cast<int32_t>(y_mask), static_cast<int32_t>(x_mask)))
94   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
95     Объявляет — uint32x2_t V0 = vcreate_u32(((uint64_t)x_mask) | ((uint64_t)(y_mask) << 32));
96     Объявляет — uint32x2_t V1 = vcreate_u32(((uint64_t)z_mask) | ((uint64_t)(w_mask) << 32));
97     Возвращает vcombine_u32(V0, V1)
98     Ветка препроцессора — #else
99       Возвращает mask4f{ x_mask, y_mask, z_mask, w_mask }
```

<a id="sym-30343"></a>

## rtm::rtm_impl::mask4_bool_set::operator mask4i

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 103 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_bool_set::operator mask4i() const
```

Границы Ctags · строки 103–119

```
105 Объявляет — const uint32_t x_mask = x ? 0xFFFFFFFFU : 0;
106 Объявляет — const uint32_t y_mask = y ? 0xFFFFFFFFU : 0;
107 Объявляет — const uint32_t z_mask = z ? 0xFFFFFFFFU : 0;
108 Объявляет — const uint32_t w_mask = w ? 0xFFFFFFFFU : 0;
110 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
111   Возвращает _mm_set_epi32(static_cast<int32_t>(w_mask), static_cast<int32_t>(z_mask), static_cast<int32_t>(y_mask), static_cast<int32_t>(x_mask))
112   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
113     Объявляет — uint32x2_t V0 = vcreate_u32(((uint64_t)x_mask) | ((uint64_t)(y_mask) << 32));
114     Объявляет — uint32x2_t V1 = vcreate_u32(((uint64_t)z_mask) | ((uint64_t)(w_mask) << 32));
115     Возвращает RTM_IMPL_MASK4i_SET(vcombine_u32(V0, V1))
116     Ветка препроцессора — #else
117       Возвращает mask4i{ x_mask, y_mask, z_mask, w_mask }
```

<a id="sym-30344"></a>

## rtm::mask_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 131 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::mask4_bool_set RTM_SIMD_CALL rtm::mask_set(bool x,bool y,bool z,bool w)
```

AST · строки 131–134

```
133 Возвращает rtm_impl::mask4_bool_set{ x, y, z, w }
```

<a id="sym-30345"></a>

## rtm::rtm_impl::mask4_uint32_set::operator mask4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 146 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_uint32_set::operator mask4f() const
```

Границы Ctags · строки 146–157

```
148 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
149   Возвращает _mm_castsi128_ps(_mm_set_epi32(static_cast<int32_t>(w), static_cast<int32_t>(z), static_cast<int32_t>(y), static_cast<int32_t>(x)))
150   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
151     Объявляет — uint32x2_t V0 = vcreate_u32(((uint64_t)x) | ((uint64_t)(y) << 32));
152     Объявляет — uint32x2_t V1 = vcreate_u32(((uint64_t)z) | ((uint64_t)(w) << 32));
153     Возвращает vcombine_u32(V0, V1)
154     Ветка препроцессора — #else
155       Возвращает mask4f{ x, y, z, w }
```

<a id="sym-30346"></a>

## rtm::rtm_impl::mask4_uint32_set::operator mask4i

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 159 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_uint32_set::operator mask4i() const
```

Границы Ctags · строки 159–170

```
161 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
162   Возвращает _mm_set_epi32(static_cast<int32_t>(w), static_cast<int32_t>(z), static_cast<int32_t>(y), static_cast<int32_t>(x))
163   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
164     Объявляет — uint32x2_t V0 = vcreate_u32(((uint64_t)x) | ((uint64_t)(y) << 32));
165     Объявляет — uint32x2_t V1 = vcreate_u32(((uint64_t)z) | ((uint64_t)(w) << 32));
166     Возвращает RTM_IMPL_MASK4i_SET(vcombine_u32(V0, V1))
167     Ветка препроцессора — #else
168       Возвращает mask4i{ x, y, z, w }
```

<a id="sym-30347"></a>

## rtm::mask_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 182 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::mask4_uint32_set RTM_SIMD_CALL rtm::mask_set(uint32_t x,uint32_t y,uint32_t z,uint32_t w)
```

AST · строки 182–185

```
184 Возвращает rtm_impl::mask4_uint32_set{ x, y, z, w }
```

<a id="sym-30348"></a>

## rtm::rtm_impl::mask4_uint64_set::operator mask4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 197 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_uint64_set::operator mask4d() const
```

Границы Ctags · строки 197–220

```
199 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
207   Ветка препроцессора — #if defined(RTM_COMPILER_MSVC) && RTM_COMPILER_MSVC < RTM_COMPILER_MSVC_2019 && defined(RTM_ARCH_X86) && !defined(NDEBUG)
208     Объявляет — const uint32_t x_mask = x ? 0xFFFFFFFFU : 0;
209     Объявляет — const uint32_t y_mask = y ? 0xFFFFFFFFU : 0;
210     Объявляет — const uint32_t z_mask = z ? 0xFFFFFFFFU : 0;
211     Объявляет — const uint32_t w_mask = w ? 0xFFFFFFFFU : 0;
213     Возвращает mask4d{ _mm_castsi128_pd(_mm_set_epi32(static_cast<int32_t>(y_mask), static_cast<int32_t>(y_mask), static_cast<int32_t>(x_mask), static_cast<int32_t>(x_mask))), _mm_castsi128_pd(_mm_set_epi32(static_cast<int32_t>(w_mask), static_cast<int32_t>(w_mask), static_cast<int32_t>(z_mask), static_cast<int32_t>(z_mask))) }
214     Ветка препроцессора — #else
215       Возвращает mask4d{ _mm_castsi128_pd(_mm_set_epi64x(static_cast<int64_t>(y), static_cast<int64_t>(x))), _mm_castsi128_pd(_mm_set_epi64x(static_cast<int64_t>(w), static_cast<int64_t>(z))) }
217   Ветка препроцессора — #else
218     Возвращает mask4d{ x, y, z, w }
```

<a id="sym-30349"></a>

## rtm::rtm_impl::mask4_uint64_set::operator mask4q

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 222 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::mask4_uint64_set::operator mask4q() const
```

Границы Ctags · строки 222–245

```
224 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
232   Ветка препроцессора — #if defined(RTM_COMPILER_MSVC) && RTM_COMPILER_MSVC < RTM_COMPILER_MSVC_2019 && defined(RTM_ARCH_X86) && !defined(NDEBUG)
233     Объявляет — const uint32_t x_mask = x ? 0xFFFFFFFFU : 0;
234     Объявляет — const uint32_t y_mask = y ? 0xFFFFFFFFU : 0;
235     Объявляет — const uint32_t z_mask = z ? 0xFFFFFFFFU : 0;
236     Объявляет — const uint32_t w_mask = w ? 0xFFFFFFFFU : 0;
238     Возвращает mask4q{ _mm_set_epi32(static_cast<int32_t>(y_mask), static_cast<int32_t>(y_mask), static_cast<int32_t>(x_mask), static_cast<int32_t>(x_mask)), _mm_set_epi32(static_cast<int32_t>(w_mask), static_cast<int32_t>(w_mask), static_cast<int32_t>(z_mask), static_cast<int32_t>(z_mask)) }
239     Ветка препроцессора — #else
240       Возвращает mask4q{ _mm_set_epi64x(static_cast<int64_t>(y), static_cast<int64_t>(x)), _mm_set_epi64x(static_cast<int64_t>(w), static_cast<int64_t>(z)) }
242   Ветка препроцессора — #else
243     Возвращает mask4q{ x, y, z, w }
```

<a id="sym-30350"></a>

## rtm::mask_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/mask_common.h, строка 257 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::mask4_uint64_set RTM_SIMD_CALL rtm::mask_set(uint64_t x,uint64_t y,uint64_t z,uint64_t w)
```

AST · строки 257–260

```
259 Возвращает rtm_impl::mask4_uint64_set{ x, y, z, w }
```

<a id="sym-30351"></a>

## rtm::rtm_impl::matrix_from_quat_helper::operator matrix3x3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 57 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_SIMD_CALL rtm::rtm_impl::matrix_from_quat_helper::operator matrix3x3() const
```

Границы Ctags · строки 57–78

```
59 Вызывает RTM_ASSERT(quat_is_normalized(quat_input), "Quaternion is not normalized")
61 Объявляет — const float_type x2 = quat_get_x(quat_input) + quat_get_x(quat_input);
62 Объявляет — const float_type y2 = quat_get_y(quat_input) + quat_get_y(quat_input);
63 Объявляет — const float_type z2 = quat_get_z(quat_input) + quat_get_z(quat_input);
64 Объявляет — const float_type xx = quat_get_x(quat_input) * x2;
65 Объявляет — const float_type xy = quat_get_x(quat_input) * y2;
66 Объявляет — const float_type xz = quat_get_x(quat_input) * z2;
67 Объявляет — const float_type yy = quat_get_y(quat_input) * y2;
68 Объявляет — const float_type yz = quat_get_y(quat_input) * z2;
69 Объявляет — const float_type zz = quat_get_z(quat_input) * z2;
70 Объявляет — const float_type wx = quat_get_w(quat_input) * x2;
71 Объявляет — const float_type wy = quat_get_w(quat_input) * y2;
72 Объявляет — const float_type wz = quat_get_w(quat_input) * z2;
74 Объявляет — const vector4 x_axis = vector_set(float_type(1.0) - (yy + zz), xy + wz, xz - wy, float_type(0.0));
75 Объявляет — const vector4 y_axis = vector_set(xy - wz, float_type(1.0) - (xx + zz), yz + wx, float_type(0.0));
76 Объявляет — const vector4 z_axis = vector_set(xz + wy, yz - wx, float_type(1.0) - (xx + yy), float_type(0.0));
77 Возвращает matrix3x3{ x_axis, y_axis, z_axis }
```

<a id="sym-30352"></a>

## rtm::rtm_impl::matrix_from_quat_helper::operator matrix3x4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 80 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_SIMD_CALL rtm::rtm_impl::matrix_from_quat_helper::operator matrix3x4() const
```

Границы Ctags · строки 80–102

```
82 Вызывает RTM_ASSERT(quat_is_normalized(quat_input), "Quaternion is not normalized")
84 Объявляет — const float_type x2 = quat_get_x(quat_input) + quat_get_x(quat_input);
85 Объявляет — const float_type y2 = quat_get_y(quat_input) + quat_get_y(quat_input);
86 Объявляет — const float_type z2 = quat_get_z(quat_input) + quat_get_z(quat_input);
87 Объявляет — const float_type xx = quat_get_x(quat_input) * x2;
88 Объявляет — const float_type xy = quat_get_x(quat_input) * y2;
89 Объявляет — const float_type xz = quat_get_x(quat_input) * z2;
90 Объявляет — const float_type yy = quat_get_y(quat_input) * y2;
91 Объявляет — const float_type yz = quat_get_y(quat_input) * z2;
92 Объявляет — const float_type zz = quat_get_z(quat_input) * z2;
93 Объявляет — const float_type wx = quat_get_w(quat_input) * x2;
94 Объявляет — const float_type wy = quat_get_w(quat_input) * y2;
95 Объявляет — const float_type wz = quat_get_w(quat_input) * z2;
97 Объявляет — const vector4 x_axis = vector_set(float_type(1.0) - (yy + zz), xy + wz, xz - wy, float_type(0.0));
98 Объявляет — const vector4 y_axis = vector_set(xy - wz, float_type(1.0) - (xx + zz), yz + wx, float_type(0.0));
99 Объявляет — const vector4 z_axis = vector_set(xz + wy, yz - wx, float_type(1.0) - (xx + yy), float_type(0.0));
100 Объявляет — const vector4 w_axis = vector_zero();
101 Возвращает matrix3x4{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30353"></a>

## rtm::rtm_impl::matrix_from_scale_helper::operator matrix3x3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 119 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_from_scale_helper::operator matrix3x3() const
```

Границы Ctags · строки 119–126

```
121 Объявляет — const vector4 zero = vector_zero();
122 Объявляет — const vector4 x_axis = vector_mix<mix4::x, mix4::b, mix4::c, mix4::d>(scale, zero);
123 Объявляет — const vector4 y_axis = vector_mix<mix4::a, mix4::y, mix4::c, mix4::d>(scale, zero);
124 Объявляет — const vector4 z_axis = vector_mix<mix4::a, mix4::b, mix4::z, mix4::d>(scale, zero);
125 Возвращает matrix3x3{ x_axis, y_axis, z_axis }
```

<a id="sym-30354"></a>

## rtm::rtm_impl::matrix_from_scale_helper::operator matrix3x4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 128 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_from_scale_helper::operator matrix3x4() const
```

Границы Ctags · строки 128–135

```
130 Объявляет — const vector4 zero = vector_zero();
131 Объявляет — const vector4 x_axis = vector_mix<mix4::x, mix4::b, mix4::c, mix4::d>(scale, zero);
132 Объявляет — const vector4 y_axis = vector_mix<mix4::a, mix4::y, mix4::c, mix4::d>(scale, zero);
133 Объявляет — const vector4 z_axis = vector_mix<mix4::a, mix4::b, mix4::z, mix4::d>(scale, zero);
134 Возвращает matrix3x4{ x_axis, y_axis, z_axis, zero }
```

<a id="sym-30355"></a>

## rtm::rtm_impl::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 140 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::rtm_impl::matrix_get_axis(vector4f_arg0 x_axis,vector4f_arg1 y_axis,vector4f_arg2 z_axis,axis3 axis)
```

AST · строки 140–143

```
142 Возвращает axis == axis3::x ? x_axis : (axis == axis3::y ? y_axis : z_axis)
```

<a id="sym-30356"></a>

## rtm::rtm_impl::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 145 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE const vector4d & RTM_SIMD_CALL rtm::rtm_impl::matrix_get_axis(const vector4d & x_axis,const vector4d & y_axis,const vector4d & z_axis,axis3 axis)
```

Границы Ctags · строки 145–148

```
147 Возвращает axis == axis3::x ? x_axis : (axis == axis3::y ? y_axis : z_axis)
```

<a id="sym-30357"></a>

## rtm::rtm_impl::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 153 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::rtm_impl::quat_from_matrix(vector4f_arg0 x_axis,vector4f_arg1 y_axis,vector4f_arg2 z_axis)
```

Границы Ctags · строки 153–225

```
161 Объявляет — const vector4f zero = vector_zero();
162 Если (vector_all_near_equal3(x_axis, zero) || vector_all_near_equal3(y_axis, zero) || vector_all_near_equal3(z_axis, zero))
163   Возвращает quat_identity()
165 Объявляет — const float x_axis_x = vector_get_x(x_axis);
166 Объявляет — const float y_axis_y = vector_get_y(y_axis);
167 Объявляет — const float z_axis_z = vector_get_z(z_axis);
169 Объявляет — const float mtx_trace = x_axis_x + y_axis_y + z_axis_z;
170 Если (mtx_trace > 0.0F)
172   Объявляет — const float x_axis_y = vector_get_y(x_axis);
173   Объявляет — const float x_axis_z = vector_get_z(x_axis);
175   Объявляет — const float y_axis_x = vector_get_x(y_axis);
176   Объявляет — const float y_axis_z = vector_get_z(y_axis);
178   Объявляет — const float z_axis_x = vector_get_x(z_axis);
179   Объявляет — const float z_axis_y = vector_get_y(z_axis);
181   Объявляет — const float inv_trace = scalar_sqrt_reciprocal(mtx_trace + 1.0F);
182   Объявляет — const float half_inv_trace = inv_trace * 0.5F;
184   Объявляет — const float x = (y_axis_z - z_axis_y) * half_inv_trace;
185   Объявляет — const float y = (z_axis_x - x_axis_z) * half_inv_trace;
186   Объявляет — const float z = (x_axis_y - y_axis_x) * half_inv_trace;
187   Объявляет — const float w = scalar_reciprocal(inv_trace) * 0.5F;
189   Возвращает quat_normalize(quat_set(x, y, z, w))
191 Иначе
194   Объявляет — int32_t best_axis = (int32_t)axis4::x;
195   Если (y_axis_y > x_axis_x)
196     Записывает в best_axis значение (int32_t)axis4::y
197   Если (z_axis_z > vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(best_axis)))
198     Записывает в best_axis значение (int32_t)axis4::z
200   Объявляет — const int32_t next_best_axis = (best_axis + 1) % 3;
201   Объявляет — const int32_t next_next_best_axis = (next_best_axis + 1) % 3;
203   Объявляет — const float mtx_pseudo_trace = 1.0F + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(next_best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(next_next_best_axis));
208   Объявляет — const float inv_pseudo_trace = scalar_sqrt_reciprocal(mtx_pseudo_trace);
209   Объявляет — const float half_inv_pseudo_trace = inv_pseudo_trace * 0.5F;
211   Объявляет — float quat_values[4];
212   Записывает в quat_values[best_axis] значение scalar_reciprocal(inv_pseudo_trace) * 0.5F
213   Записывает в quat_values[next_best_axis] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(next_best_axis)) + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(best_axis)))
216   Записывает в quat_values[next_next_best_axis] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(next_next_best_axis)) + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(best_axis)))
219   Записывает в quat_values[3] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(next_next_best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(next_best_axis)))
223   Возвращает quat_normalize(quat_load(&quat_values[0]))
```

<a id="sym-30358"></a>

## rtm::rtm_impl::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 230 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd RTM_SIMD_CALL rtm::rtm_impl::quat_from_matrix(const vector4d & x_axis,const vector4d & y_axis,const vector4d & z_axis)
```

Границы Ctags · строки 230–296

```
232 Объявляет — const vector4d zero = vector_zero();
233 Если (vector_all_near_equal3(x_axis, zero) || vector_all_near_equal3(y_axis, zero) || vector_all_near_equal3(z_axis, zero))
234   Возвращает quat_identity()
236 Объявляет — const double x_axis_x = vector_get_x(x_axis);
237 Объявляет — const double y_axis_y = vector_get_y(y_axis);
238 Объявляет — const double z_axis_z = vector_get_z(z_axis);
240 Объявляет — const double mtx_trace = x_axis_x + y_axis_y + z_axis_z;
241 Если (mtx_trace > 0.0)
243   Объявляет — const double x_axis_y = vector_get_y(x_axis);
244   Объявляет — const double x_axis_z = vector_get_z(x_axis);
246   Объявляет — const double y_axis_x = vector_get_x(y_axis);
247   Объявляет — const double y_axis_z = vector_get_z(y_axis);
249   Объявляет — const double z_axis_x = vector_get_x(z_axis);
250   Объявляет — const double z_axis_y = vector_get_y(z_axis);
252   Объявляет — const double inv_trace = scalar_sqrt_reciprocal(mtx_trace + 1.0);
253   Объявляет — const double half_inv_trace = inv_trace * 0.5;
255   Объявляет — const double x = (y_axis_z - z_axis_y) * half_inv_trace;
256   Объявляет — const double y = (z_axis_x - x_axis_z) * half_inv_trace;
257   Объявляет — const double z = (x_axis_y - y_axis_x) * half_inv_trace;
258   Объявляет — const double w = scalar_reciprocal(inv_trace) * 0.5;
260   Возвращает quat_normalize(quat_set(x, y, z, w))
262 Иначе
265   Объявляет — int32_t best_axis = (int32_t)axis3::x;
266   Если (y_axis_y > x_axis_x)
267     Записывает в best_axis значение (int32_t)axis3::y
268   Если (z_axis_z > vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(best_axis)))
269     Записывает в best_axis значение (int32_t)axis3::z
271   Объявляет — const int32_t next_best_axis = (best_axis + 1) % 3;
272   Объявляет — const int32_t next_next_best_axis = (next_best_axis + 1) % 3;
274   Объявляет — const double mtx_pseudo_trace = 1.0 + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(next_best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(next_next_best_axis));
279   Объявляет — const double inv_pseudo_trace = scalar_sqrt_reciprocal(mtx_pseudo_trace);
280   Объявляет — const double half_inv_pseudo_trace = inv_pseudo_trace * 0.5;
282   Объявляет — double quat_values[4];
283   Записывает в quat_values[best_axis] значение scalar_reciprocal(inv_pseudo_trace) * 0.5
284   Записывает в quat_values[next_best_axis] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(next_best_axis)) + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(best_axis)))
287   Записывает в quat_values[next_next_best_axis] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(best_axis)), mix4(next_next_best_axis)) + vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(best_axis)))
290   Записывает в quat_values[3] значение half_inv_pseudo_trace * (vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_best_axis)), mix4(next_next_best_axis)) - vector_get_component(matrix_get_axis(x_axis, y_axis, z_axis, axis3(next_next_best_axis)), mix4(next_best_axis)))
294   Возвращает quat_normalize(quat_load(&quat_values[0]))
```

<a id="sym-30359"></a>

## rtm::matrix_from_quat

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 302 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::matrix_from_quat_helper<float> RTM_SIMD_CALL rtm::matrix_from_quat(quatf_arg0 quat)
```

AST · строки 302–305

```
304 Возвращает rtm_impl::matrix_from_quat_helper<float>{ quat }
```

<a id="sym-30360"></a>

## rtm::matrix_from_quat

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 310 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::matrix_from_quat_helper<double> RTM_SIMD_CALL rtm::matrix_from_quat(const quatd & quat)
```

AST · строки 310–313

```
312 Возвращает rtm_impl::matrix_from_quat_helper<double>{ quat }
```

<a id="sym-30361"></a>

## rtm::matrix_from_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 318 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::matrix_from_quat_helper<float> RTM_SIMD_CALL rtm::matrix_from_rotation(quatf_arg0 quat)
```

AST · строки 318–321

```
320 Возвращает rtm_impl::matrix_from_quat_helper<float>{ quat }
```

<a id="sym-30362"></a>

## rtm::matrix_from_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 326 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::matrix_from_quat_helper<double> RTM_SIMD_CALL rtm::matrix_from_rotation(const quatd & quat)
```

AST · строки 326–329

```
328 Возвращает rtm_impl::matrix_from_quat_helper<double>{ quat }
```

<a id="sym-30363"></a>

## rtm::matrix_from_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 334 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_from_scale_helper<float> RTM_SIMD_CALL rtm::matrix_from_scale(vector4f_arg0 scale)
```

AST · строки 334–337

```
336 Возвращает rtm_impl::matrix_from_scale_helper<float>{ scale }
```

<a id="sym-30364"></a>

## rtm::matrix_from_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_affine_common.h, строка 342 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_from_scale_helper<double> RTM_SIMD_CALL rtm::matrix_from_scale(const vector4d & scale)
```

AST · строки 342–345

```
344 Возвращает rtm_impl::matrix_from_scale_helper<double>{ scale }
```

<a id="sym-30365"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 50 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix3x3f & mtx_)
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-30366"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 51 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix3x3f && mtx_)
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-30367"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 53 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30368"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 54 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30369"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 56–59

```
58 Возвращает mtx
```

<a id="sym-30370"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 61–64

```
63 Возвращает matrix3x3d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30371"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 66 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 66–69

```
68 Возвращает matrix3x4f{ mtx.x_axis, mtx.y_axis, mtx.z_axis, (vector4f)vector_zero() }
```

<a id="sym-30372"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 71 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 71–75

```
73 Объявляет — const vector4d z_axis = vector_cast(mtx.z_axis);
74 Возвращает matrix3x4d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), z_axis, z_axis }
```

<a id="sym-30373"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 77 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 77–80

```
79 Возвращает matrix4x4f{ mtx.x_axis, mtx.y_axis, mtx.z_axis, mtx.z_axis }
```

<a id="sym-30374"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 82 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 82–86

```
84 Объявляет — const vector4d z_axis = vector_cast(mtx.z_axis);
85 Возвращает matrix4x4d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), z_axis, z_axis }
```

<a id="sym-30375"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 94 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix3x3d & mtx_)
```

Границы Ctags · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-30376"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix3x3d && mtx_)
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-30377"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 97 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30378"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 98 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30379"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 100 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 100–103

```
102 Возвращает matrix3x3f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30380"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 105 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 105–108

```
107 Возвращает mtx
```

<a id="sym-30381"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 110 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 110–114

```
112 Объявляет — const vector4f z_axis = vector_cast(mtx.z_axis);
113 Возвращает matrix3x4f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), z_axis, z_axis }
```

<a id="sym-30382"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 116 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 116–119

```
118 Возвращает matrix3x4d{ mtx.x_axis, mtx.y_axis, mtx.z_axis, (vector4d)vector_zero() }
```

<a id="sym-30383"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 121 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 121–125

```
123 Объявляет — const vector4f z_axis = vector_cast(mtx.z_axis);
124 Возвращает matrix4x4f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), z_axis, z_axis }
```

<a id="sym-30384"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 127 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 127–130

```
129 Возвращает matrix4x4d{ mtx.x_axis, mtx.y_axis, mtx.z_axis, mtx.z_axis }
```

<a id="sym-30385"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 138 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix3x4f & mtx_)
```

Границы Ctags · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-30386"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 139 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix3x4f && mtx_)
```

Границы Ctags · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-30387"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 141 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30388"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 142 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30389"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 144 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 144–147

```
146 Возвращает matrix3x3f{ mtx.x_axis, mtx.y_axis, mtx.z_axis }
```

<a id="sym-30390"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 149 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 149–152

```
151 Возвращает matrix3x3d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30391"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 154 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 154–157

```
156 Возвращает mtx
```

<a id="sym-30392"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 159 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 159–162

```
161 Возвращает matrix3x4d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30393"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 164 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 164–169

```
166 Объявляет — const scalarf zero = scalar_set(0.0F);
167 Объявляет — const scalarf one = scalar_set(1.0F);
168 Возвращает matrix4x4f{ vector_set_w(mtx.x_axis, zero), vector_set_w(mtx.y_axis, zero), vector_set_w(mtx.z_axis, zero), vector_set_w(mtx.w_axis, one) }
```

<a id="sym-30394"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 171 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 171–176

```
173 Объявляет — const scalarf zero = scalar_set(0.0F);
174 Объявляет — const scalarf one = scalar_set(1.0F);
175 Возвращает matrix4x4d{ vector_cast(vector_set_w(mtx.x_axis, zero)), vector_cast(vector_set_w(mtx.y_axis, zero)), vector_cast(vector_set_w(mtx.z_axis, zero)), vector_cast(vector_set_w(mtx.w_axis, one)) }
```

<a id="sym-30395"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 184 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix3x4d & mtx_)
```

Границы Ctags · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-30396"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 185 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix3x4d && mtx_)
```

Границы Ctags · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-30397"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 187 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30398"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 188 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 188–188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30399"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 190 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 190–193

```
192 Возвращает matrix3x3f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30400"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 195 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 195–198

```
197 Возвращает matrix3x3d{ mtx.x_axis, mtx.y_axis, mtx.z_axis }
```

<a id="sym-30401"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 200 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 200–203

```
202 Возвращает matrix3x4f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30402"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 205 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 205–208

```
207 Возвращает mtx
```

<a id="sym-30403"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 210 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 210–215

```
212 Объявляет — const scalard zero = scalar_set(0.0);
213 Объявляет — const scalard one = scalar_set(1.0);
214 Возвращает matrix4x4f{ vector_cast(vector_set_w(mtx.x_axis, zero)), vector_cast(vector_set_w(mtx.y_axis, zero)), vector_cast(vector_set_w(mtx.z_axis, zero)), vector_cast(vector_set_w(mtx.w_axis, one)) }
```

<a id="sym-30404"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 217 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 217–222

```
219 Объявляет — const scalard zero = scalar_set(0.0);
220 Объявляет — const scalard one = scalar_set(1.0);
221 Возвращает matrix4x4d{ vector_set_w(mtx.x_axis, zero), vector_set_w(mtx.y_axis, zero), vector_set_w(mtx.z_axis, zero), vector_set_w(mtx.w_axis, one) }
```

<a id="sym-30405"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 230 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix4x4f & mtx_)
```

Границы Ctags · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-30406"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 231 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix4x4f && mtx_)
```

Границы Ctags · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-30407"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 233 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30408"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 234 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30409"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 236 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 236–239

```
238 Возвращает matrix3x3f{ mtx.x_axis, mtx.y_axis, mtx.z_axis }
```

<a id="sym-30410"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 241 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 241–244

```
243 Возвращает matrix3x3d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30411"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 246 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 246–249

```
248 Возвращает matrix3x4f{ mtx.x_axis, mtx.y_axis, mtx.z_axis, mtx.w_axis }
```

<a id="sym-30412"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 251 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 251–254

```
253 Возвращает matrix3x4d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30413"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 256 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 256–259

```
258 Возвращает mtx
```

<a id="sym-30414"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 261 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 261–264

```
263 Возвращает matrix4x4d{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30415"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 272 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(const matrix4x4d & mtx_)
```

Границы Ctags · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-30416"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 273 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::matrix_caster::matrix_caster(matrix4x4d && mtx_)
```

Границы Ctags · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-30417"></a>

## rtm::rtm_impl::matrix_caster::matrix_caster

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 275 · prototype

```
rtm::rtm_impl::matrix_caster::matrix_caster(const matrix_caster &)
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-30418"></a>

## rtm::rtm_impl::matrix_caster::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 276 · prototype

```
matrix_caster & rtm::rtm_impl::matrix_caster::operator =(const matrix_caster &)
```

Явное объявление · строки 276–276

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-30419"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 278 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3f() const
```

Границы Ctags · строки 278–281

```
280 Возвращает matrix3x3f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis) }
```

<a id="sym-30420"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 283 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x3d() const
```

Границы Ctags · строки 283–286

```
285 Возвращает matrix3x3d{ mtx.x_axis, mtx.y_axis, mtx.z_axis }
```

<a id="sym-30421"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 288 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4f() const
```

Границы Ctags · строки 288–291

```
290 Возвращает matrix3x4f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30422"></a>

## rtm::rtm_impl::matrix_caster::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 293 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix3x4d() const
```

Границы Ctags · строки 293–296

```
295 Возвращает matrix3x4d{ mtx.x_axis, mtx.y_axis, mtx.z_axis, mtx.w_axis }
```

<a id="sym-30423"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 298 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4f() const
```

Границы Ctags · строки 298–301

```
300 Возвращает matrix4x4f{ vector_cast(mtx.x_axis), vector_cast(mtx.y_axis), vector_cast(mtx.z_axis), vector_cast(mtx.w_axis) }
```

<a id="sym-30424"></a>

## rtm::rtm_impl::matrix_caster::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 303 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_caster::operator matrix4x4d() const
```

Границы Ctags · строки 303–306

```
305 Возвращает mtx
```

<a id="sym-30425"></a>

## rtm::matrix_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_cast.h, строка 318 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_caster<matrix_type> RTM_SIMD_CALL rtm::matrix_cast(const matrix_type & input)
```

AST · строки 318–321

```
320 Возвращает rtm_impl::matrix_caster<matrix_type>(input)
```

<a id="sym-30426"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix3x3d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 51 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix3x3d() const
```

Границы Ctags · строки 51–54

```
53 Возвращает matrix3x3d{ vector_set(1.0, 0.0, 0.0, 0.0), vector_set(0.0, 1.0, 0.0, 0.0), vector_set(0.0, 0.0, 1.0, 0.0) }
```

<a id="sym-30427"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix3x3f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix3x3f() const
```

Границы Ctags · строки 56–59

```
58 Возвращает matrix3x3f{ vector_set(1.0F, 0.0F, 0.0F, 0.0F), vector_set(0.0F, 1.0F, 0.0F, 0.0F), vector_set(0.0F, 0.0F, 1.0F, 0.0F) }
```

<a id="sym-30428"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix3x4d() const
```

Границы Ctags · строки 61–64

```
63 Возвращает matrix3x4d{ vector_set(1.0, 0.0, 0.0, 0.0), vector_set(0.0, 1.0, 0.0, 0.0), vector_set(0.0, 0.0, 1.0, 0.0), vector_set(0.0, 0.0, 0.0, 1.0) }
```

<a id="sym-30429"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 66 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix3x4f() const
```

Границы Ctags · строки 66–69

```
68 Возвращает matrix3x4f{ vector_set(1.0F, 0.0F, 0.0F, 0.0F), vector_set(0.0F, 1.0F, 0.0F, 0.0F), vector_set(0.0F, 0.0F, 1.0F, 0.0F), vector_set(0.0F, 0.0F, 0.0F, 1.0F) }
```

<a id="sym-30430"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 71 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix4x4d() const
```

Границы Ctags · строки 71–74

```
73 Возвращает matrix4x4d{ vector_set(1.0, 0.0, 0.0, 0.0), vector_set(0.0, 1.0, 0.0, 0.0), vector_set(0.0, 0.0, 1.0, 0.0), vector_set(0.0, 0.0, 0.0, 1.0) }
```

<a id="sym-30431"></a>

## rtm::rtm_impl::matrix_identity_impl::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_identity_impl::operator matrix4x4f() const
```

Границы Ctags · строки 76–79

```
78 Возвращает matrix4x4f{ vector_set(1.0F, 0.0F, 0.0F, 0.0F), vector_set(0.0F, 1.0F, 0.0F, 0.0F), vector_set(0.0F, 0.0F, 1.0F, 0.0F), vector_set(0.0F, 0.0F, 0.0F, 1.0F) }
```

<a id="sym-30432"></a>

## rtm::rtm_impl::matrix_setter4x4::operator matrix3x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_setter4x4::operator matrix3x4d() const
```

Границы Ctags · строки 95–98

```
97 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30433"></a>

## rtm::rtm_impl::matrix_setter4x4::operator matrix3x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 103 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_setter4x4::operator matrix3x4f() const
```

Границы Ctags · строки 103–106

```
105 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30434"></a>

## rtm::rtm_impl::matrix_setter4x4::operator matrix4x4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 111 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_setter4x4::operator matrix4x4d() const
```

Границы Ctags · строки 111–114

```
113 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30435"></a>

## rtm::rtm_impl::matrix_setter4x4::operator matrix4x4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 119 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::matrix_setter4x4::operator matrix4x4f() const
```

Границы Ctags · строки 119–122

```
121 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30436"></a>

## rtm::matrix_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3f RTM_SIMD_CALL rtm::matrix_set(vector4f_arg0 x_axis,vector4f_arg1 y_axis,vector4f_arg2 z_axis)
```

Границы Ctags · строки 134–137

```
136 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30437"></a>

## rtm::matrix_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 142 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3d RTM_SIMD_CALL rtm::matrix_set(const vector4d & x_axis,const vector4d & y_axis,const vector4d & z_axis)
```

Границы Ctags · строки 142–145

```
144 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30438"></a>

## rtm::matrix_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 150 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_setter4x4<float> RTM_SIMD_CALL rtm::matrix_set(vector4f_arg0 x_axis,vector4f_arg1 y_axis,vector4f_arg2 z_axis,vector4f_arg3 w_axis)
```

AST · строки 150–153

```
152 Возвращает rtm_impl::matrix_setter4x4<float>{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30439"></a>

## rtm::matrix_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 158 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_setter4x4<double> RTM_SIMD_CALL rtm::matrix_set(const vector4d & x_axis,const vector4d & y_axis,const vector4d & z_axis,const vector4d & w_axis)
```

AST · строки 158–161

```
160 Возвращает rtm_impl::matrix_setter4x4<double>{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30440"></a>

## rtm::matrix_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/matrix_common.h, строка 166 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::matrix_identity_impl RTM_SIMD_CALL rtm::matrix_identity()
```

Возвращает результат rtm_impl::matrix_identity_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает rtm_impl::matrix_identity_impl()
```

<a id="sym-30441"></a>

## rtm::rtm_impl::static_condition::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 59 · function

```
bool rtm::rtm_impl::static_condition::test()
```

Текст тела в диапазоне Ctags · строки 59–59

```
59 Возвращает — return true; }
```

<a id="sym-30442"></a>

## rtm::rtm_impl::static_condition::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 62 · function

```
bool rtm::rtm_impl::static_condition::test()
```

Текст тела в диапазоне Ctags · строки 62–62

```
62 Возвращает — return false; }
```

<a id="sym-30443"></a>

## rtm::rtm_impl::is_power_of_two

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 67 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_power_of_two(size_t input)
```

Границы Ctags · строки 67–70

```
69 Возвращает input != 0 && (input & (input - 1)) == 0
```

<a id="sym-30444"></a>

## rtm::rtm_impl::is_alignment_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_alignment_valid(size_t alignment)
```

Границы Ctags · строки 76–79

```
78 Возвращает is_power_of_two(alignment) && alignment >= alignof(Type)
```

<a id="sym-30445"></a>

## rtm::rtm_impl::is_aligned_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 85 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_aligned_to(PtrType * value,size_t alignment)
```

Границы Ctags · строки 85–89

```
87 Вызывает RTM_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
88 Возвращает (bit_cast<intptr_t>(value) & (alignment - 1)) == 0
```

<a id="sym-30446"></a>

## rtm::rtm_impl::is_aligned_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_aligned_to(IntegralType value,size_t alignment)
```

Границы Ctags · строки 95–99

```
97 Вызывает RTM_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
98 Возвращает (static_cast<size_t>(value) & (alignment - 1)) == 0
```

<a id="sym-30447"></a>

## rtm::rtm_impl::is_aligned

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 105 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_aligned(PtrType * value)
```

Границы Ctags · строки 105–108

```
107 Возвращает is_aligned_to(value, alignof(PtrType))
```

<a id="sym-30448"></a>

## rtm::rtm_impl::align_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 114 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE PtrType * rtm::rtm_impl::align_to(PtrType * value,size_t alignment)
```

AST · строки 114–118

```
116 Вызывает RTM_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
117 Возвращает bit_cast<PtrType*>((bit_cast<intptr_t>(value) + (alignment - 1)) & ~(alignment - 1))
```

<a id="sym-30449"></a>

## rtm::rtm_impl::align_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 124 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE IntegralType rtm::rtm_impl::align_to(IntegralType value,size_t alignment)
```

Границы Ctags · строки 124–128

```
126 Вызывает RTM_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
127 Возвращает static_cast<IntegralType>((static_cast<size_t>(value) + (alignment - 1)) & ~(alignment - 1))
```

<a id="sym-30450"></a>

## rtm::rtm_impl::get_array_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE size_t rtm::rtm_impl::get_array_size(ElementType const (&)[num_elements])
```

Границы Ctags · строки 134–134

```
134 Возвращает num_elements
```

<a id="sym-30451"></a>

## rtm::rtm_impl::safe_ptr_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 142 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DestPtrType * rtm::rtm_impl::safe_ptr_to_ptr_cast_impl::cast(SrcType * input)
```

AST · строки 142–146

```
144 Вызывает RTM_ASSERT(is_aligned_to(input, alignof(DestPtrType)), "Cast would result in an unaligned pointer")
145 Возвращает bit_cast<DestPtrType*>(input)
```

<a id="sym-30452"></a>

## rtm::rtm_impl::safe_ptr_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 152 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void * rtm::rtm_impl::safe_ptr_to_ptr_cast_impl::cast(SrcType * input)
```

AST · строки 152–152

```
152 Возвращает input
```

<a id="sym-30453"></a>

## rtm::rtm_impl::safe_int_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 158 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DestPtrType * rtm::rtm_impl::safe_int_to_ptr_cast_impl::cast(SrcType input)
```

AST · строки 158–162

```
160 Вызывает RTM_ASSERT(is_aligned_to(input, alignof(DestPtrType)), "Cast would result in an unaligned pointer")
161 Возвращает bit_cast<DestPtrType*>(input)
```

<a id="sym-30454"></a>

## rtm::rtm_impl::safe_int_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 168 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void * rtm::rtm_impl::safe_int_to_ptr_cast_impl::cast(SrcType input)
```

AST · строки 168–168

```
168 Возвращает bit_cast<void*>(input)
```

<a id="sym-30455"></a>

## rtm::rtm_impl::safe_ptr_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 172 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DestPtrType * rtm::rtm_impl::safe_ptr_cast(SrcType * input)
```

AST · строки 172–175

```
174 Возвращает safe_ptr_to_ptr_cast_impl<DestPtrType, SrcType>::cast(input)
```

<a id="sym-30456"></a>

## rtm::rtm_impl::safe_ptr_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 178 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DestPtrType * rtm::rtm_impl::safe_ptr_cast(SrcType input)
```

AST · строки 178–181

```
180 Возвращает safe_int_to_ptr_cast_impl<DestPtrType, SrcType>::cast(input)
```

<a id="sym-30457"></a>

## rtm::rtm_impl::is_static_cast_safe_s::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 199 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_static_cast_safe_s::test(SrcType input)
```

Границы Ctags · строки 199–209

```
201 Операция — using SrcRealType = typename safe_underlying_type<SrcType, std::is_enum<SrcType>::value>::type;
203 Если (static_condition<std::is_signed<DstType>::value == std::is_signed<SrcRealType>::value>::test())
204   Возвращает SrcType(DstType(input)) == input
205 Иначе
205   Если (static_condition<std::is_signed<SrcRealType>::value>::test())
206     Возвращает int64_t(input) >= 0 && SrcType(DstType(input)) == input
207   Иначе
208     Возвращает uint64_t(input) <= uint64_t(std::numeric_limits<DstType>::max())
```

<a id="sym-30458"></a>

## rtm::rtm_impl::is_static_cast_safe_s::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 215 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_static_cast_safe_s::test(SrcType input)
```

Границы Ctags · строки 215–218

```
217 Возвращает SrcType(DstType(input)) == input
```

<a id="sym-30459"></a>

## rtm::rtm_impl::is_static_cast_safe

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 222 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_static_cast_safe(SrcType input)
```

Границы Ctags · строки 222–226

```
225 Возвращает is_static_cast_safe_s<DstType, SrcType, static_condition<std::is_floating_point<SrcType>::value || std::is_floating_point<DstType>::value>::test()>::test(input)
```

<a id="sym-30460"></a>

## rtm::rtm_impl::safe_static_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 229 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DstType rtm::rtm_impl::safe_static_cast(SrcType input)
```

Границы Ctags · строки 229–237

```
231 Ветка препроцессора — #if defined(RTM_HAS_ASSERT_CHECKS)
232   Объявляет — const bool is_safe = is_static_cast_safe<DstType, SrcType>(input);
233   Вызывает RTM_ASSERT(is_safe, "Unsafe static cast resulted in data loss")
236 Возвращает static_cast<DstType>(input)
```

<a id="sym-30461"></a>

## rtm::rtm_impl::unaligned_read

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 247 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DataType rtm::rtm_impl::unaligned_read(const void * input)
```

Границы Ctags · строки 247–252

```
249 Объявляет — DataType result;
250 Вызывает std::memcpy(&result, input, sizeof(DataType))
251 Возвращает result
```

<a id="sym-30462"></a>

## rtm::rtm_impl::aligned_read

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 258 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE DataType rtm::rtm_impl::aligned_read(const void * input)
```

Границы Ctags · строки 258–261

```
260 Возвращает *safe_ptr_cast<const DataType, const void*>(input)
```

<a id="sym-30463"></a>

## rtm::rtm_impl::unaligned_write

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/memory_utils.h, строка 267 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void rtm::rtm_impl::unaligned_write(DataType input,void * output)
```

Границы Ctags · строки 267–270

```
269 Вызывает std::memcpy(output, &input, sizeof(DataType))
```

<a id="sym-30464"></a>

## rtm::quat_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/quat_common.h, строка 40 · function

```
rtm::quat_set(float x,float y,float z,float w)
```

Границы Ctags · строки 40–51

```
42 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
43   Возвращает _mm_set_ps(w, z, y, x)
44   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
45     Объявляет — float32x2_t V0 = vset_lane_f32(y, vmov_n_f32(x), 1);
46     Объявляет — float32x2_t V1 = vset_lane_f32(w, vmov_n_f32(z), 1);
47     Возвращает vcombine_f32(V0, V1)
48     Ветка препроцессора — #else
49       Возвращает quatf{ x, y, z, w }
```

<a id="sym-30465"></a>

## rtm::quat_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/quat_common.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd RTM_SIMD_CALL rtm::quat_set(double x,double y,double z,double w)
```

Границы Ctags · строки 56–63

```
58 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
59   Возвращает quatd{ _mm_set_pd(y, x), _mm_set_pd(w, z) }
60   Ветка препроцессора — #else
61     Возвращает quatd{ x, y, z, w }
```

<a id="sym-30466"></a>

## rtm::rtm_impl::quat_identity_impl::operator quatd

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/quat_common.h, строка 75 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quat_identity_impl::operator quatd() const
```

Возвращает результат quat_set с аргументами 0.0, 0.0, 0.0, 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–78

```
77 Возвращает quat_set(0.0, 0.0, 0.0, 1.0)
```

<a id="sym-30467"></a>

## rtm::rtm_impl::quat_identity_impl::operator quatf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/quat_common.h, строка 80 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quat_identity_impl::operator quatf() const
```

Возвращает результат quat_set с аргументами 0.0F, 0.0F, 0.0F, 1.0F. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает quat_set(0.0F, 0.0F, 0.0F, 1.0F)
```

<a id="sym-30468"></a>

## rtm::quat_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/quat_common.h, строка 90 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quat_identity_impl RTM_SIMD_CALL rtm::quat_identity()
```

Возвращает результат rtm_impl::quat_identity_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает rtm_impl::quat_identity_impl()
```

<a id="sym-30469"></a>

## rtm::qv_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qv_common.h, строка 40 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_set(quatf_arg0 rotation,vector4f_arg1 translation)
```

Границы Ctags · строки 40–43

```
42 Возвращает qvf{ rotation, translation }
```

<a id="sym-30470"></a>

## rtm::qv_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qv_common.h, строка 48 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd RTM_SIMD_CALL rtm::qv_set(const quatd & rotation,const vector4d & translation)
```

Границы Ctags · строки 48–51

```
50 Возвращает qvd{ rotation, translation }
```

<a id="sym-30471"></a>

## rtm::rtm_impl::qv_identity_impl::operator qvd

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qv_common.h, строка 63 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qv_identity_impl::operator qvd() const
```

Границы Ctags · строки 63–68

```
65 Объявляет — const quatd identity = quat_identity();
66 Объявляет — const vector4d zero = vector_zero();
67 Возвращает qv_set(identity, zero)
```

<a id="sym-30472"></a>

## rtm::rtm_impl::qv_identity_impl::operator qvf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qv_common.h, строка 70 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qv_identity_impl::operator qvf() const
```

Границы Ctags · строки 70–75

```
72 Объявляет — const quatf identity = quat_identity();
73 Объявляет — const vector4f zero = vector_zero();
74 Возвращает qv_set(identity, zero)
```

<a id="sym-30473"></a>

## rtm::qv_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qv_common.h, строка 82 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::qv_identity_impl RTM_SIMD_CALL rtm::qv_identity()
```

Возвращает результат rtm_impl::qv_identity_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает rtm_impl::qv_identity_impl()
```

<a id="sym-30474"></a>

## rtm::qvs_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 44 · function

```
rtm::qvs_set(quatf_arg0 rotation,vector4f_arg1 translation,float scale)
```

Границы Ctags · строки 44–48

```
46 Объявляет — const vector4f translation_scale = vector_set_w(translation, scale);
47 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30475"></a>

## rtm::qvs_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 54 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_set(quatf_arg0 rotation,vector4f_arg1 translation,scalarf_arg2 scale)
```

Границы Ctags · строки 54–58

```
56 Объявляет — const vector4f translation_scale = vector_set_w(translation, scale);
57 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30476"></a>

## rtm::qvs_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 64 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd RTM_SIMD_CALL rtm::qvs_set(const quatd & rotation,const vector4d & translation,double scale)
```

Границы Ctags · строки 64–68

```
66 Объявляет — const vector4d translation_scale = vector_set_w(translation, scale);
67 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30477"></a>

## rtm::qvs_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 74 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd RTM_SIMD_CALL rtm::qvs_set(const quatd & rotation,const vector4d & translation,const scalard & scale)
```

Границы Ctags · строки 74–78

```
76 Объявляет — const vector4d translation_scale = vector_set_w(translation, scale);
77 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30478"></a>

## rtm::rtm_impl::qvs_identity_impl::operator qvsd

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 91 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qvs_identity_impl::operator qvsd() const
```

Границы Ctags · строки 91–94

```
93 Возвращает qvsd{ (quatd)quat_identity(), vector_set(0.0, 0.0, 0.0, 1.0) }
```

<a id="sym-30479"></a>

## rtm::rtm_impl::qvs_identity_impl::operator qvsf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 96 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qvs_identity_impl::operator qvsf() const
```

Границы Ctags · строки 96–99

```
98 Возвращает qvsf{ (quatf)quat_identity(), vector_set(0.0F, 0.0F, 0.0F, 1.0F) }
```

<a id="sym-30480"></a>

## rtm::qvs_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvs_common.h, строка 106 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::qvs_identity_impl RTM_SIMD_CALL rtm::qvs_identity()
```

Возвращает результат rtm_impl::qvs_identity_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает rtm_impl::qvs_identity_impl()
```

<a id="sym-30481"></a>

## rtm::qvv_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvv_common.h, строка 40 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_set(quatf_arg0 rotation,vector4f_arg1 translation,vector4f_arg2 scale)
```

Границы Ctags · строки 40–43

```
42 Возвращает qvvf{ rotation, translation, scale }
```

<a id="sym-30482"></a>

## rtm::qvv_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvv_common.h, строка 48 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd RTM_SIMD_CALL rtm::qvv_set(const quatd & rotation,const vector4d & translation,const vector4d & scale)
```

Границы Ctags · строки 48–51

```
50 Возвращает qvvd{ rotation, translation, scale }
```

<a id="sym-30483"></a>

## rtm::rtm_impl::qvv_identity_impl::operator qvvd

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvv_common.h, строка 63 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qvv_identity_impl::operator qvvd() const
```

Границы Ctags · строки 63–66

```
65 Возвращает qvv_set(quat_identity(), vector_zero(), vector_set(1.0))
```

<a id="sym-30484"></a>

## rtm::rtm_impl::qvv_identity_impl::operator qvvf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvv_common.h, строка 68 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::qvv_identity_impl::operator qvvf() const
```

Границы Ctags · строки 68–71

```
70 Возвращает qvv_set(quat_identity(), vector_zero(), vector_set(1.0F))
```

<a id="sym-30485"></a>

## rtm::qvv_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/qvv_common.h, строка 78 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::qvv_identity_impl RTM_SIMD_CALL rtm::qvv_identity()
```

Возвращает результат rtm_impl::qvv_identity_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает rtm_impl::qvv_identity_impl()
```

<a id="sym-30486"></a>

## rtm::rtm_impl::scalar_loaderf::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 47 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::scalar_loaderf::operator float() const
```

Границы Ctags · строки 47–50

```
49 Возвращает *ptr
```

<a id="sym-30487"></a>

## rtm::rtm_impl::scalar_loaderf::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 53 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::scalar_loaderf::operator scalarf() const
```

Границы Ctags · строки 53–56

```
55 Возвращает scalarf{ _mm_load_ss(ptr) }
```

<a id="sym-30488"></a>

## rtm::rtm_impl::scalar_loaderd::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 70 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::scalar_loaderd::operator double() const
```

Границы Ctags · строки 70–73

```
72 Возвращает *ptr
```

<a id="sym-30489"></a>

## rtm::rtm_impl::scalar_loaderd::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::scalar_loaderd::operator scalard() const
```

Границы Ctags · строки 76–79

```
78 Возвращает scalard{ _mm_load_sd(ptr) }
```

<a id="sym-30490"></a>

## rtm::scalar_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 89 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::scalar_loaderf RTM_SIMD_CALL rtm::scalar_load(const float * input)
```

AST · строки 89–92

```
91 Возвращает rtm_impl::scalar_loaderf{ input }
```

<a id="sym-30491"></a>

## rtm::scalar_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/scalar_common.h, строка 97 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::scalar_loaderd RTM_SIMD_CALL rtm::scalar_load(const double * input)
```

AST · строки 97–100

```
99 Возвращает rtm_impl::scalar_loaderd{ input }
```

<a id="sym-30492"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 45 · function

```
rtm::vector_set(float x,float y,float z,float w)
```

Границы Ctags · строки 45–56

```
47 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
48   Возвращает _mm_set_ps(w, z, y, x)
49   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
50     Объявляет — float32x2_t V0 = vset_lane_f32(y, vmov_n_f32(x), 1);
51     Объявляет — float32x2_t V1 = vset_lane_f32(w, vmov_n_f32(z), 1);
52     Возвращает vcombine_f32(V0, V1)
53     Ветка препроцессора — #else
54       Возвращает vector4f{ x, y, z, w }
```

<a id="sym-30493"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::vector_set(float x,float y,float z)
```

Границы Ctags · строки 61–72

```
63 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
64   Возвращает _mm_set_ps(0.0F, z, y, x)
65   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
66     Объявляет — float32x2_t V0 = vset_lane_f32(y, vmov_n_f32(x), 1);
67     Объявляет — float32x2_t V1 = vset_lane_f32(z, vdup_n_f32(0.0F), 0);
68     Возвращает vcombine_f32(V0, V1)
69     Ветка препроцессора — #else
70       Возвращает vector4f{ x, y, z, 0.0f }
```

<a id="sym-30494"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 77 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::vector_set(float xyzw)
```

Границы Ctags · строки 77–86

```
79 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
80   Возвращает _mm_set_ps1(xyzw)
81   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
82     Возвращает vdupq_n_f32(xyzw)
83     Ветка препроцессора — #else
84       Возвращает vector4f{ xyzw, xyzw, xyzw, xyzw }
```

<a id="sym-30495"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 92 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::vector_set(scalarf_arg0 x,scalarf_arg1 y,scalarf_arg2 z,scalarf_arg3 w)
```

Границы Ctags · строки 92–97

```
94 Объявляет — const __m128 xy = _mm_unpacklo_ps(x.value, y.value);
95 Объявляет — const __m128 zw = _mm_unpacklo_ps(z.value, w.value);
96 Возвращает _mm_shuffle_ps(xy, zw, _MM_SHUFFLE(1, 0, 1, 0))
```

<a id="sym-30496"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 102 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::vector_set(scalarf_arg0 x,scalarf_arg1 y,scalarf_arg2 z)
```

Границы Ctags · строки 102–107

```
104 Объявляет — const __m128 xy = _mm_unpacklo_ps(x.value, y.value);
105 Объявляет — const __m128 zw = _mm_unpacklo_ps(z.value, _mm_setzero_ps());
106 Возвращает _mm_shuffle_ps(xy, zw, _MM_SHUFFLE(1, 0, 1, 0))
```

<a id="sym-30497"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 112 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::vector_set(scalarf_arg0 xyzw)
```

Границы Ctags · строки 112–115

```
114 Возвращает _mm_shuffle_ps(xyzw.value, xyzw.value, _MM_SHUFFLE(0, 0, 0, 0))
```

<a id="sym-30498"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 121 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::vector_set(double x,double y,double z,double w)
```

Границы Ctags · строки 121–128

```
123 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
124   Возвращает vector4d{ _mm_set_pd(y, x), _mm_set_pd(w, z) }
125   Ветка препроцессора — #else
126     Возвращает vector4d{ x, y, z, w }
```

<a id="sym-30499"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 133 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::vector_set(double x,double y,double z)
```

Границы Ctags · строки 133–140

```
135 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
136   Возвращает vector4d{ _mm_set_pd(y, x), _mm_set_pd(0.0, z) }
137   Ветка препроцессора — #else
138     Возвращает vector4d{ x, y, z, 0.0 }
```

<a id="sym-30500"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 145 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::vector_set(double xyzw)
```

Границы Ctags · строки 145–153

```
147 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
148   Объявляет — const __m128d xyzw_pd = _mm_set1_pd(xyzw);
149   Возвращает vector4d{ xyzw_pd, xyzw_pd }
150   Ветка препроцессора — #else
151     Возвращает vector4d{ xyzw, xyzw, xyzw, xyzw }
```

<a id="sym-30501"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 159 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d RTM_SIMD_CALL rtm::vector_set(scalard x,scalard y,scalard z,scalard w)
```

Границы Ctags · строки 159–164

```
161 Объявляет — const __m128d xy = _mm_unpacklo_pd(x.value, y.value);
162 Объявляет — const __m128d zw = _mm_unpacklo_pd(z.value, w.value);
163 Возвращает vector4d{ xy, zw }
```

<a id="sym-30502"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 169 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d RTM_SIMD_CALL rtm::vector_set(scalard x,scalard y,scalard z)
```

Границы Ctags · строки 169–174

```
171 Объявляет — const __m128d xy = _mm_unpacklo_pd(x.value, y.value);
172 Объявляет — const __m128d zw = _mm_unpacklo_pd(z.value, _mm_setzero_pd());
173 Возвращает vector4d{ xy, zw }
```

<a id="sym-30503"></a>

## rtm::vector_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 179 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d RTM_SIMD_CALL rtm::vector_set(scalard xyzw)
```

Границы Ctags · строки 179–183

```
181 Объявляет — const __m128d xyzw_pd = _mm_shuffle_pd(xyzw.value, xyzw.value, 0);
182 Возвращает vector4d{ xyzw_pd, xyzw_pd }
```

<a id="sym-30504"></a>

## rtm::rtm_impl::is_mix_xyzw

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 191 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_mix_xyzw(mix4 arg)
```

Границы Ctags · строки 191–191

```
191 Возвращает uint32_t(arg) <= uint32_t(mix4::w)
```

<a id="sym-30505"></a>

## rtm::rtm_impl::is_mix_abcd

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 196 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::rtm_impl::is_mix_abcd(mix4 arg)
```

Границы Ctags · строки 196–196

```
196 Возвращает uint32_t(arg) >= uint32_t(mix4::a)
```

<a id="sym-30506"></a>

## rtm::rtm_impl::mask_converter::mask_converter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 206 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::mask_converter::mask_converter(uint64_t value)
```

Границы Ctags · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-30507"></a>

## rtm::rtm_impl::mask_converter::operator uint32_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 208 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::mask_converter::operator uint32_t() const
```

Возвращает результат индексирования u32 значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа u32.

Границы Ctags · строки 208–208

```
208 Возвращает u32[0]
```

<a id="sym-30508"></a>

## rtm::rtm_impl::mask_converter::operator uint64_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 209 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE  rtm::rtm_impl::mask_converter::operator uint64_t() const
```

Границы Ctags · строки 209–209

```
209 Возвращает u64
```

<a id="sym-30509"></a>

## rtm::rtm_impl::get_mask_value

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 215 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask_converter rtm::rtm_impl::get_mask_value(bool is_true)
```

Границы Ctags · строки 215–218

```
217 Возвращает mask_converter(is_true ? uint64_t(0xFFFFFFFFFFFFFFFFULL) : uint64_t(0))
```

<a id="sym-30510"></a>

## rtm::rtm_impl::select

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 223 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::rtm_impl::select(uint64_t mask,double if_true,double if_false)
```

Границы Ctags · строки 223–226

```
225 Возвращает mask == 0 ? if_false : if_true
```

<a id="sym-30511"></a>

## rtm::rtm_impl::select

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 231 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE float rtm::rtm_impl::select(uint32_t mask,float if_true,float if_false)
```

Границы Ctags · строки 231–234

```
233 Возвращает mask == 0 ? if_false : if_true
```

<a id="sym-30512"></a>

## rtm::rtm_impl::vector_zero_impl::operator vector4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 244 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector_zero_impl::operator vector4d() const
```

Границы Ctags · строки 244–252

```
246 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
247   Объявляет — const __m128d zero_pd = _mm_setzero_pd();
248   Возвращает vector4d{ zero_pd, zero_pd }
249   Ветка препроцессора — #else
250     Возвращает vector_set(0.0)
```

<a id="sym-30513"></a>

## rtm::rtm_impl::vector_zero_impl::operator vector4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 254 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector_zero_impl::operator vector4f() const
```

Границы Ctags · строки 254–261

```
256 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
257   Возвращает _mm_setzero_ps()
258   Ветка препроцессора — #else
259     Возвращает vector_set(0.0F)
```

<a id="sym-30514"></a>

## rtm::rtm_impl::vector_unaligned_loader::operator vector4d

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 284 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector_unaligned_loader::operator vector4d() const
```

Границы Ctags · строки 284–314

```
286 Выбор ветви — switch (width)
288   Ветка vector_unaligned_loader_width::vec1
290     Объявляет — double data[1];
291     Вызывает std::memcpy(&data[0], ptr, sizeof(double) * 1)
292     Возвращает vector_set(data[0], 0.0, 0.0, 0.0)
294   Ветка vector_unaligned_loader_width::vec2
296     Объявляет — double data[2];
297     Вызывает std::memcpy(&data[0], ptr, sizeof(double) * 2)
298     Возвращает vector_set(data[0], data[1], 0.0, 0.0)
300   Ветка vector_unaligned_loader_width::vec3
302     Объявляет — double data[3];
303     Вызывает std::memcpy(&data[0], ptr, sizeof(double) * 3)
304     Возвращает vector_set(data[0], data[1], data[2], 0.0)
306   Ветка vector_unaligned_loader_width::vec4
307   Ветка default
309     Объявляет — vector4d result;
310     Вызывает std::memcpy(&result, ptr, sizeof(vector4d))
311     Возвращает result
```

<a id="sym-30515"></a>

## rtm::rtm_impl::vector_unaligned_loader::operator vector4f

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 316 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector_unaligned_loader::operator vector4f() const
```

Границы Ctags · строки 316–352

```
318 Выбор ветви — switch (width)
320   Ветка vector_unaligned_loader_width::vec1
322     Объявляет — float data[1];
323     Вызывает std::memcpy(&data[0], ptr, sizeof(float) * 1)
324     Возвращает vector_set(data[0], 0.0F, 0.0F, 0.0F)
326   Ветка vector_unaligned_loader_width::vec2
328     Объявляет — float data[2];
329     Вызывает std::memcpy(&data[0], ptr, sizeof(float) * 2)
330     Возвращает vector_set(data[0], data[1], 0.0F, 0.0F)
332   Ветка vector_unaligned_loader_width::vec3
334     Объявляет — float data[3];
335     Вызывает std::memcpy(&data[0], ptr, sizeof(float) * 3)
336     Возвращает vector_set(data[0], data[1], data[2], 0.0F)
338   Ветка vector_unaligned_loader_width::vec4
339   Ветка default
341     Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
342       Возвращает _mm_loadu_ps((const float*)ptr)
343       Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
344         Возвращает vreinterpretq_f32_u8(vld1q_u8(ptr))
345         Ветка препроцессора — #else
346           Объявляет — vector4f result;
347           Вызывает std::memcpy(&result, ptr, sizeof(vector4f))
348           Возвращает result
```

<a id="sym-30516"></a>

## rtm::rtm_impl::vector4f_to_scalarf::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 365 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_to_scalarf::operator float() const
```

Границы Ctags · строки 365–374

```
367 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
368   Возвращает _mm_cvtss_f32(value)
369   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
370     Возвращает vgetq_lane_f32(value, 0)
371     Ветка препроцессора — #else
372       Возвращает value.x
```

<a id="sym-30517"></a>

## rtm::rtm_impl::vector4f_to_scalarf::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 377 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_to_scalarf::operator scalarf() const
```

Границы Ctags · строки 377–380

```
379 Возвращает scalarf{ value }
```

<a id="sym-30518"></a>

## rtm::rtm_impl::vector4d_to_scalard::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 394 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_to_scalard::operator double() const
```

Границы Ctags · строки 394–401

```
396 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
397   Возвращает _mm_cvtsd_f64(value.xy)
398   Ветка препроцессора — #else
399     Возвращает value.x
```

<a id="sym-30519"></a>

## rtm::rtm_impl::vector4d_to_scalard::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 404 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_to_scalard::operator scalard() const
```

Границы Ctags · строки 404–407

```
406 Возвращает scalard{ value.xy }
```

<a id="sym-30520"></a>

## rtm::rtm_impl::vector4f_get_min_component::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 421 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_get_min_component::operator float() const
```

Границы Ctags · строки 421–434

```
423 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
424   Объявляет — __m128 zwzw = _mm_movehl_ps(value, value);
425   Объявляет — __m128 xz_yw_zz_ww = _mm_min_ps(value, zwzw);
426   Объявляет — __m128 yw_yw_yw_yw = _mm_shuffle_ps(xz_yw_zz_ww, xz_yw_zz_ww, _MM_SHUFFLE(1, 1, 1, 1));
427   Возвращает _mm_cvtss_f32(_mm_min_ps(xz_yw_zz_ww, yw_yw_yw_yw))
428   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
429     Объявляет — float32x2_t xy_zw = vpmin_f32(vget_low_f32(value), vget_high_f32(value));
430     Возвращает vget_lane_f32(vpmin_f32(xy_zw, xy_zw), 0)
431     Ветка препроцессора — #else
432       Возвращает scalar_min(scalar_min(value.x, value.y), scalar_min(value.z, value.w))
```

<a id="sym-30521"></a>

## rtm::rtm_impl::vector4f_get_min_component::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 437 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_get_min_component::operator scalarf() const
```

Границы Ctags · строки 437–443

```
439 Объявляет — __m128 zwzw = _mm_movehl_ps(value, value);
440 Объявляет — __m128 xz_yw_zz_ww = _mm_min_ps(value, zwzw);
441 Объявляет — __m128 yw_yw_yw_yw = _mm_shuffle_ps(xz_yw_zz_ww, xz_yw_zz_ww, _MM_SHUFFLE(1, 1, 1, 1));
442 Возвращает scalarf{ _mm_min_ps(xz_yw_zz_ww, yw_yw_yw_yw) }
```

<a id="sym-30522"></a>

## rtm::rtm_impl::vector4f_get_max_component::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 457 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_get_max_component::operator float() const
```

Границы Ctags · строки 457–470

```
459 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
460   Объявляет — __m128 zwzw = _mm_movehl_ps(value, value);
461   Объявляет — __m128 xz_yw_zz_ww = _mm_max_ps(value, zwzw);
462   Объявляет — __m128 yw_yw_yw_yw = _mm_shuffle_ps(xz_yw_zz_ww, xz_yw_zz_ww, _MM_SHUFFLE(1, 1, 1, 1));
463   Возвращает _mm_cvtss_f32(_mm_max_ps(xz_yw_zz_ww, yw_yw_yw_yw))
464   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
465     Объявляет — float32x2_t xy_zw = vpmax_f32(vget_low_f32(value), vget_high_f32(value));
466     Возвращает vget_lane_f32(vpmax_f32(xy_zw, xy_zw), 0)
467     Ветка препроцессора — #else
468       Возвращает scalar_max(scalar_max(value.x, value.y), scalar_max(value.z, value.w))
```

<a id="sym-30523"></a>

## rtm::rtm_impl::vector4f_get_max_component::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 473 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4f_get_max_component::operator scalarf() const
```

Границы Ctags · строки 473–479

```
475 Объявляет — __m128 zwzw = _mm_movehl_ps(value, value);
476 Объявляет — __m128 xz_yw_zz_ww = _mm_max_ps(value, zwzw);
477 Объявляет — __m128 yw_yw_yw_yw = _mm_shuffle_ps(xz_yw_zz_ww, xz_yw_zz_ww, _MM_SHUFFLE(1, 1, 1, 1));
478 Возвращает scalarf{ _mm_max_ps(xz_yw_zz_ww, yw_yw_yw_yw) }
```

<a id="sym-30524"></a>

## rtm::rtm_impl::vector4d_get_min_component::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 493 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_get_min_component::operator double() const
```

Границы Ctags · строки 493–502

```
495 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
496   Объявляет — __m128d xz_yw = _mm_min_pd(value.xy, value.zw);
497   Объявляет — __m128d yw_yw = _mm_shuffle_pd(xz_yw, xz_yw, 1);
498   Возвращает _mm_cvtsd_f64(_mm_min_pd(xz_yw, yw_yw))
499   Ветка препроцессора — #else
500     Возвращает scalar_min(scalar_min(value.x, value.y), scalar_min(value.z, value.w))
```

<a id="sym-30525"></a>

## rtm::rtm_impl::vector4d_get_min_component::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 505 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_get_min_component::operator scalard() const
```

Границы Ctags · строки 505–510

```
507 Объявляет — __m128d xz_yw = _mm_min_pd(value.xy, value.zw);
508 Объявляет — __m128d yw_yw = _mm_shuffle_pd(xz_yw, xz_yw, 1);
509 Возвращает scalard{ _mm_min_pd(xz_yw, yw_yw) }
```

<a id="sym-30526"></a>

## rtm::rtm_impl::vector4d_get_max_component::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 524 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_get_max_component::operator double() const
```

Границы Ctags · строки 524–533

```
526 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
527   Объявляет — __m128d xz_yw = _mm_max_pd(value.xy, value.zw);
528   Объявляет — __m128d yw_yw = _mm_shuffle_pd(xz_yw, xz_yw, 1);
529   Возвращает _mm_cvtsd_f64(_mm_max_pd(xz_yw, yw_yw))
530   Ветка препроцессора — #else
531     Возвращает scalar_max(scalar_max(value.x, value.y), scalar_max(value.z, value.w))
```

<a id="sym-30527"></a>

## rtm::rtm_impl::vector4d_get_max_component::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 536 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::vector4d_get_max_component::operator scalard() const
```

Границы Ctags · строки 536–541

```
538 Объявляет — __m128d xz_yw = _mm_max_pd(value.xy, value.zw);
539 Объявляет — __m128d yw_yw = _mm_shuffle_pd(xz_yw, xz_yw, 1);
540 Возвращает scalard{ _mm_max_pd(xz_yw, yw_yw) }
```

<a id="sym-30528"></a>

## rtm::vector_zero

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 551 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector_zero_impl RTM_SIMD_CALL rtm::vector_zero()
```

Возвращает результат rtm_impl::vector_zero_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает rtm_impl::vector_zero_impl()
```

<a id="sym-30529"></a>

## rtm::vector_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 559 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec4> RTM_SIMD_CALL rtm::vector_load(const uint8_t * input)
```

AST · строки 559–562

```
561 Возвращает rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec4>{ input }
```

<a id="sym-30530"></a>

## rtm::vector_load1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 567 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec1> RTM_SIMD_CALL rtm::vector_load1(const uint8_t * input)
```

AST · строки 567–570

```
569 Возвращает rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec1>{ input }
```

<a id="sym-30531"></a>

## rtm::vector_load2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 575 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec2> RTM_SIMD_CALL rtm::vector_load2(const uint8_t * input)
```

AST · строки 575–578

```
577 Возвращает rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec2>{ input }
```

<a id="sym-30532"></a>

## rtm::vector_load3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 583 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec3> RTM_SIMD_CALL rtm::vector_load3(const uint8_t * input)
```

AST · строки 583–586

```
585 Возвращает rtm_impl::vector_unaligned_loader<rtm_impl::vector_unaligned_loader_width::vec3>{ input }
```

<a id="sym-30533"></a>

## rtm::vector_as_scalar

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 591 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector4f_to_scalarf RTM_SIMD_CALL rtm::vector_as_scalar(vector4f_arg0 input)
```

AST · строки 591–594

```
593 Возвращает rtm_impl::vector4f_to_scalarf{ input }
```

<a id="sym-30534"></a>

## rtm::vector_as_scalar

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/impl/vector_common.h, строка 599 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector4d_to_scalard RTM_SIMD_CALL rtm::vector_as_scalar(const vector4d & input)
```

AST · строки 599–602

```
601 Возвращает rtm_impl::vector4d_to_scalard{ input }
```

<a id="sym-30535"></a>

## rtm::mask_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 46 · function

```
rtm::mask_get_x(const mask4d & input)
```

Границы Ctags · строки 46–58

```
48 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
49   Ветка препроцессора — #if defined(RTM_ARCH_X64)
50     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_castpd_si128(input.xy)))
51     Ветка препроцессора — #else
53       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_castpd_si128(input.xy)))
55   Ветка препроцессора — #else
56     Возвращает input.x
```

<a id="sym-30536"></a>

## rtm::mask_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 63 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_y(const mask4d & input)
```

Границы Ctags · строки 63–75

```
65 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
66   Ветка препроцессора — #if defined(RTM_ARCH_X64)
67     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_castpd_si128(_mm_shuffle_pd(input.xy, input.xy, 1))))
68     Ветка препроцессора — #else
70       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_castpd_si128(_mm_shuffle_pd(input.xy, input.xy, 1))))
72   Ветка препроцессора — #else
73     Возвращает input.y
```

<a id="sym-30537"></a>

## rtm::mask_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 80 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_z(const mask4d & input)
```

Границы Ctags · строки 80–92

```
82 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
83   Ветка препроцессора — #if defined(RTM_ARCH_X64)
84     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_castpd_si128(input.zw)))
85     Ветка препроцессора — #else
87       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_castpd_si128(input.zw)))
89   Ветка препроцессора — #else
90     Возвращает input.z
```

<a id="sym-30538"></a>

## rtm::mask_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 97 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_w(const mask4d & input)
```

Границы Ctags · строки 97–109

```
99 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
100   Ветка препроцессора — #if defined(RTM_ARCH_X64)
101     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_castpd_si128(_mm_shuffle_pd(input.zw, input.zw, 1))))
102     Ветка препроцессора — #else
104       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_castpd_si128(_mm_shuffle_pd(input.zw, input.zw, 1))))
106   Ветка препроцессора — #else
107     Возвращает input.w
```

<a id="sym-30539"></a>

## rtm::mask_all_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 114 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true(const mask4d & input)
```

Границы Ctags · строки 114–121

```
116 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
117   Возвращает (_mm_movemask_pd(input.xy) & _mm_movemask_pd(input.zw)) == 3
118   Ветка препроцессора — #else
119     Возвращает input.x != 0 && input.y != 0 && input.z != 0 && input.w != 0
```

<a id="sym-30540"></a>

## rtm::mask_all_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 126 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true2(const mask4d & input)
```

Границы Ctags · строки 126–133

```
128 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
129   Возвращает _mm_movemask_pd(input.xy) == 3
130   Ветка препроцессора — #else
131     Возвращает input.x != 0 && input.y != 0
```

<a id="sym-30541"></a>

## rtm::mask_all_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 138 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true3(const mask4d & input)
```

Границы Ctags · строки 138–145

```
140 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
141   Возвращает _mm_movemask_pd(input.xy) == 3 && (_mm_movemask_pd(input.zw) & 1) != 0
142   Ветка препроцессора — #else
143     Возвращает input.x != 0 && input.y != 0 && input.z != 0
```

<a id="sym-30542"></a>

## rtm::mask_any_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 150 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true(const mask4d & input)
```

Границы Ctags · строки 150–157

```
152 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
153   Возвращает (_mm_movemask_pd(input.xy) | _mm_movemask_pd(input.zw)) != 0
154   Ветка препроцессора — #else
155     Возвращает input.x != 0 || input.y != 0 || input.z != 0 || input.w != 0
```

<a id="sym-30543"></a>

## rtm::mask_any_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 162 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true2(const mask4d & input)
```

Границы Ctags · строки 162–169

```
164 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
165   Возвращает _mm_movemask_pd(input.xy) != 0
166   Ветка препроцессора — #else
167     Возвращает input.x != 0 || input.y != 0
```

<a id="sym-30544"></a>

## rtm::mask_any_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 174 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true3(const mask4d & input)
```

Границы Ctags · строки 174–181

```
176 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
177   Возвращает _mm_movemask_pd(input.xy) != 0 || (_mm_movemask_pd(input.zw) & 1) != 0
178   Ветка препроцессора — #else
179     Возвращает input.x != 0 || input.y != 0 || input.z != 0
```

<a id="sym-30545"></a>

## rtm::mask_all_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 186 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 186–204

```
189 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
192   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
193   Объявляет — __m128i lhs_zw = _mm_castpd_si128(lhs.zw);
194   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
195   Объявляет — __m128i rhs_zw = _mm_castpd_si128(rhs.zw);
196   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs_xy, rhs_xy);
197   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs_zw, rhs_zw);
198   Возвращает (_mm_movemask_epi8(xy_eq) & _mm_movemask_epi8(zw_eq)) == 0xFFFF
199   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
201     Ветка препроцессора — #else
202       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint64_t) * 4) == 0
```

<a id="sym-30546"></a>

## rtm::mask_all_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 209 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal2(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 209–223

```
212 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
215   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
216   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
217   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs_xy, rhs_xy)) == 0xFFFF
218   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
220     Ветка препроцессора — #else
221       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint64_t) * 2) == 0
```

<a id="sym-30547"></a>

## rtm::mask_all_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 228 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal3(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 228–246

```
231 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
234   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
235   Объявляет — __m128i lhs_zw = _mm_castpd_si128(lhs.zw);
236   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
237   Объявляет — __m128i rhs_zw = _mm_castpd_si128(rhs.zw);
238   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs_xy, rhs_xy);
239   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs_zw, rhs_zw);
240   Возвращает _mm_movemask_epi8(xy_eq) == 0xFFFF && (_mm_movemask_epi8(zw_eq) & 0x00FF) == 0x00FF
241   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
243     Ветка препроцессора — #else
244       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint64_t) * 3) == 0
```

<a id="sym-30548"></a>

## rtm::mask_any_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 251 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 251–272

```
254 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
257   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
258   Объявляет — __m128i lhs_zw = _mm_castpd_si128(lhs.zw);
259   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
260   Объявляет — __m128i rhs_zw = _mm_castpd_si128(rhs.zw);
261   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs_xy, rhs_xy);
262   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs_zw, rhs_zw);
263   Возвращает (_mm_movemask_epi8(xy_eq) | _mm_movemask_epi8(zw_eq)) != 0
264   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
266     Ветка препроцессора — #else
267       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.z, &rhs.z, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.w, &rhs.w, sizeof(uint64_t)) == 0
```

<a id="sym-30549"></a>

## rtm::mask_any_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 277 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal2(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 277–292

```
280 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
283   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
284   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
285   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs_xy, rhs_xy)) != 0
286   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
288     Ветка препроцессора — #else
289       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint64_t)) == 0
```

<a id="sym-30550"></a>

## rtm::mask_any_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 297 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal3(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 297–317

```
300 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
303   Объявляет — __m128i lhs_xy = _mm_castpd_si128(lhs.xy);
304   Объявляет — __m128i lhs_zw = _mm_castpd_si128(lhs.zw);
305   Объявляет — __m128i rhs_xy = _mm_castpd_si128(rhs.xy);
306   Объявляет — __m128i rhs_zw = _mm_castpd_si128(rhs.zw);
307   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs_xy, rhs_xy);
308   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs_zw, rhs_zw);
309   Возвращает _mm_movemask_epi8(xy_eq) != 0 || (_mm_movemask_epi8(zw_eq) & 0x00FF) != 0
310   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
312     Ветка препроцессора — #else
313       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint64_t)) == 0 || std::memcmp(&lhs.z, &rhs.z, sizeof(uint64_t)) == 0
```

<a id="sym-30551"></a>

## rtm::mask_and

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 322 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4d rtm::mask_and(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 322–345

```
324 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
325   Объявляет — __m128d xy = _mm_and_pd(lhs.xy, rhs.xy);
326   Объявляет — __m128d zw = _mm_and_pd(lhs.zw, rhs.zw);
327   Возвращает mask4d{ xy, zw }
328   Ветка препроцессора — #else
329     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
330     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
332     Объявляет — union { mask4d vector; uint64_t scalar[4]; } result;
338     Записывает в result.scalar[0] значение lhs_[0] & rhs_[0]
339     Записывает в result.scalar[1] значение lhs_[1] & rhs_[1]
340     Записывает в result.scalar[2] значение lhs_[2] & rhs_[2]
341     Записывает в result.scalar[3] значение lhs_[3] & rhs_[3]
343     Возвращает result.vector
```

<a id="sym-30552"></a>

## rtm::mask_or

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 350 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4d rtm::mask_or(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 350–373

```
352 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
353   Объявляет — __m128d xy = _mm_or_pd(lhs.xy, rhs.xy);
354   Объявляет — __m128d zw = _mm_or_pd(lhs.zw, rhs.zw);
355   Возвращает mask4d{ xy, zw }
356   Ветка препроцессора — #else
357     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
358     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
360     Объявляет — union { mask4d vector; uint64_t scalar[4]; } result;
366     Записывает в result.scalar[0] значение lhs_[0] | rhs_[0]
367     Записывает в result.scalar[1] значение lhs_[1] | rhs_[1]
368     Записывает в result.scalar[2] значение lhs_[2] | rhs_[2]
369     Записывает в result.scalar[3] значение lhs_[3] | rhs_[3]
371     Возвращает result.vector
```

<a id="sym-30553"></a>

## rtm::mask_xor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4d.h, строка 378 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4d rtm::mask_xor(const mask4d & lhs,const mask4d & rhs)
```

Границы Ctags · строки 378–401

```
380 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
381   Объявляет — __m128d xy = _mm_xor_pd(lhs.xy, rhs.xy);
382   Объявляет — __m128d zw = _mm_xor_pd(lhs.zw, rhs.zw);
383   Возвращает mask4d{ xy, zw }
384   Ветка препроцессора — #else
385     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
386     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
388     Объявляет — union { mask4d vector; uint64_t scalar[4]; } result;
394     Записывает в result.scalar[0] значение lhs_[0] ^ rhs_[0]
395     Записывает в result.scalar[1] значение lhs_[1] ^ rhs_[1]
396     Записывает в result.scalar[2] значение lhs_[2] ^ rhs_[2]
397     Записывает в result.scalar[3] значение lhs_[3] ^ rhs_[3]
399     Возвращает result.vector
```

<a id="sym-30554"></a>

## rtm::mask_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 47 · function

```
rtm::mask_get_x(mask4f_arg0 input)
```

Границы Ctags · строки 47–56

```
49 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
50   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_castps_si128(input)))
51   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
52     Возвращает vgetq_lane_u32(input, 0)
53     Ветка препроцессора — #else
54       Возвращает input.x
```

<a id="sym-30555"></a>

## rtm::mask_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_y(mask4f_arg0 input)
```

Границы Ctags · строки 61–70

```
63 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
64   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_castps_si128(_mm_shuffle_ps(input, input, _MM_SHUFFLE(1, 1, 1, 1)))))
65   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
66     Возвращает vgetq_lane_u32(input, 1)
67     Ветка препроцессора — #else
68       Возвращает input.y
```

<a id="sym-30556"></a>

## rtm::mask_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 75 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_z(mask4f_arg0 input)
```

Границы Ctags · строки 75–84

```
77 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
78   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_castps_si128(_mm_shuffle_ps(input, input, _MM_SHUFFLE(2, 2, 2, 2)))))
79   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
80     Возвращает vgetq_lane_u32(input, 2)
81     Ветка препроцессора — #else
82       Возвращает input.z
```

<a id="sym-30557"></a>

## rtm::mask_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 89 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_w(mask4f_arg0 input)
```

Границы Ctags · строки 89–98

```
91 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
92   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_castps_si128(_mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 3, 3, 3)))))
93   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
94     Возвращает vgetq_lane_u32(input, 3)
95     Ветка препроцессора — #else
96       Возвращает input.w
```

<a id="sym-30558"></a>

## rtm::mask_all_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 103 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true(mask4f_arg0 input)
```

Границы Ctags · строки 103–108

```
105 Объявляет — bool result;
106 Вызывает RTM_MASK4F_ALL_TRUE(input, result)
107 Возвращает result
```

<a id="sym-30559"></a>

## rtm::mask_all_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 113 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true2(mask4f_arg0 input)
```

Границы Ctags · строки 113–118

```
115 Объявляет — bool result;
116 Вызывает RTM_MASK4F_ALL_TRUE2(input, result)
117 Возвращает result
```

<a id="sym-30560"></a>

## rtm::mask_all_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 123 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true3(mask4f_arg0 input)
```

Границы Ctags · строки 123–128

```
125 Объявляет — bool result;
126 Вызывает RTM_MASK4F_ALL_TRUE3(input, result)
127 Возвращает result
```

<a id="sym-30561"></a>

## rtm::mask_any_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 133 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true(mask4f_arg0 input)
```

Границы Ctags · строки 133–138

```
135 Объявляет — bool result;
136 Вызывает RTM_MASK4F_ANY_TRUE(input, result)
137 Возвращает result
```

<a id="sym-30562"></a>

## rtm::mask_any_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 143 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true2(mask4f_arg0 input)
```

Границы Ctags · строки 143–148

```
145 Объявляет — bool result;
146 Вызывает RTM_MASK4F_ANY_TRUE2(input, result)
147 Возвращает result
```

<a id="sym-30563"></a>

## rtm::mask_any_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 153 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true3(mask4f_arg0 input)
```

Границы Ctags · строки 153–158

```
155 Объявляет — bool result;
156 Вызывает RTM_MASK4F_ANY_TRUE3(input, result)
157 Возвращает result
```

<a id="sym-30564"></a>

## rtm::mask_all_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 163 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 163–177

```
168 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
169   Возвращает _mm_movemask_ps(_mm_xor_ps(lhs, rhs)) == 0
170   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
171     Объявляет — uint32x4_t mask = veorq_u32(lhs, rhs);
172     Объявляет — uint16x4_t truncated_mask = vmovn_u32(mask);
173     Возвращает vget_lane_u64(vreinterpret_u64_u16(truncated_mask), 0) == 0
174     Ветка препроцессора — #else
175       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint32_t) * 4) == 0
```

<a id="sym-30565"></a>

## rtm::mask_all_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 182 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal2(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 182–195

```
187 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
188   Возвращает (_mm_movemask_ps(_mm_xor_ps(lhs, rhs)) & 0x03) == 0
189   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
190     Объявляет — uint32x2_t mask = veor_u32(vget_low_u32(lhs), vget_low_u32(rhs));
191     Возвращает vget_lane_u64(vreinterpret_u64_u32(mask), 0) == 0
192     Ветка препроцессора — #else
193       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint32_t) * 2) == 0
```

<a id="sym-30566"></a>

## rtm::mask_all_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 200 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal3(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 200–214

```
205 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
206   Возвращает (_mm_movemask_ps(_mm_xor_ps(lhs, rhs)) & 0x07) == 0
207   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
208     Объявляет — uint32x4_t mask = veorq_u32(lhs, rhs);
209     Объявляет — uint16x4_t truncated_mask = vmovn_u32(mask);
210     Возвращает (vget_lane_u64(vreinterpret_u64_u16(truncated_mask), 0) & 0x0000FFFFFFFFFFFFULL) == 0
211     Ветка препроцессора — #else
212       Возвращает std::memcmp(&lhs, &rhs, sizeof(uint32_t) * 3) == 0
```

<a id="sym-30567"></a>

## rtm::mask_any_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 219 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 219–236

```
224 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
225   Возвращает _mm_movemask_ps(_mm_xor_ps(lhs, rhs)) != 0x0F
226   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
227     Объявляет — uint32x4_t mask = veorq_u32(lhs, rhs);
228     Объявляет — uint16x4_t truncated_mask = vmovn_u32(mask);
229     Возвращает vget_lane_u64(vreinterpret_u64_u16(truncated_mask), 0) != 0xFFFFFFFFFFFFFFFFULL
230     Ветка препроцессора — #else
231       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.z, &rhs.z, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.w, &rhs.w, sizeof(uint32_t)) == 0
```

<a id="sym-30568"></a>

## rtm::mask_any_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 241 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal2(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 241–255

```
246 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
247   Возвращает (_mm_movemask_ps(_mm_xor_ps(lhs, rhs)) & 0x03) != 0x03
248   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
249     Объявляет — uint32x2_t mask = veor_u32(vget_low_u32(lhs), vget_low_u32(rhs));
250     Возвращает vget_lane_u64(vreinterpret_u64_u32(mask), 0) != 0xFFFFFFFFFFFFFFFFULL
251     Ветка препроцессора — #else
252       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint32_t)) == 0
```

<a id="sym-30569"></a>

## rtm::mask_any_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 260 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal3(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 260–276

```
265 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
266   Возвращает (_mm_movemask_ps(_mm_xor_ps(lhs, rhs)) & 0x07) != 0x07
267   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
268     Объявляет — uint32x4_t mask = veorq_u32(lhs, rhs);
269     Объявляет — uint16x4_t truncated_mask = vmovn_u32(mask);
270     Возвращает (vget_lane_u64(vreinterpret_u64_u16(truncated_mask), 0) & 0x0000FFFFFFFFFFFFULL) != 0x0000FFFFFFFFFFFFULL
271     Ветка препроцессора — #else
272       Возвращает std::memcmp(&lhs.x, &rhs.x, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.y, &rhs.y, sizeof(uint32_t)) == 0 || std::memcmp(&lhs.z, &rhs.z, sizeof(uint32_t)) == 0
```

<a id="sym-30570"></a>

## rtm::mask_and

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 281 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4f RTM_SIMD_CALL rtm::mask_and(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 281–304

```
283 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
284   Возвращает _mm_and_ps(lhs, rhs)
285   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
286     Возвращает vandq_u32(lhs, rhs)
287     Ветка препроцессора — #else
288       Объявляет — const uint32_t* lhs_ = rtm_impl::bit_cast<const uint32_t*>(&lhs);
289       Объявляет — const uint32_t* rhs_ = rtm_impl::bit_cast<const uint32_t*>(&rhs);
291       Объявляет — union { mask4f vector; uint32_t scalar[4]; } result;
297       Записывает в result.scalar[0] значение lhs_[0] & rhs_[0]
298       Записывает в result.scalar[1] значение lhs_[1] & rhs_[1]
299       Записывает в result.scalar[2] значение lhs_[2] & rhs_[2]
300       Записывает в result.scalar[3] значение lhs_[3] & rhs_[3]
302       Возвращает result.vector
```

<a id="sym-30571"></a>

## rtm::mask_or

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 309 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4f RTM_SIMD_CALL rtm::mask_or(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 309–332

```
311 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
312   Возвращает _mm_or_ps(lhs, rhs)
313   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
314     Возвращает vorrq_u32(lhs, rhs)
315     Ветка препроцессора — #else
316       Объявляет — const uint32_t* lhs_ = rtm_impl::bit_cast<const uint32_t*>(&lhs);
317       Объявляет — const uint32_t* rhs_ = rtm_impl::bit_cast<const uint32_t*>(&rhs);
319       Объявляет — union { mask4f vector; uint32_t scalar[4]; } result;
325       Записывает в result.scalar[0] значение lhs_[0] | rhs_[0]
326       Записывает в result.scalar[1] значение lhs_[1] | rhs_[1]
327       Записывает в result.scalar[2] значение lhs_[2] | rhs_[2]
328       Записывает в result.scalar[3] значение lhs_[3] | rhs_[3]
330       Возвращает result.vector
```

<a id="sym-30572"></a>

## rtm::mask_xor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4f.h, строка 337 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4f RTM_SIMD_CALL rtm::mask_xor(mask4f_arg0 lhs,mask4f_arg1 rhs)
```

Границы Ctags · строки 337–360

```
339 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
340   Возвращает _mm_xor_ps(lhs, rhs)
341   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
342     Возвращает veorq_u32(lhs, rhs)
343     Ветка препроцессора — #else
344       Объявляет — const uint32_t* lhs_ = rtm_impl::bit_cast<const uint32_t*>(&lhs);
345       Объявляет — const uint32_t* rhs_ = rtm_impl::bit_cast<const uint32_t*>(&rhs);
347       Объявляет — union { mask4f vector; uint32_t scalar[4]; } result;
353       Записывает в result.scalar[0] значение lhs_[0] ^ rhs_[0]
354       Записывает в result.scalar[1] значение lhs_[1] ^ rhs_[1]
355       Записывает в result.scalar[2] значение lhs_[2] ^ rhs_[2]
356       Записывает в result.scalar[3] значение lhs_[3] ^ rhs_[3]
358       Возвращает result.vector
```

<a id="sym-30573"></a>

## rtm::mask_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 41 · function

```
rtm::mask_get_x(mask4i_arg0 input)
```

Границы Ctags · строки 41–50

```
43 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
44   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(input))
45   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
46     Возвращает vgetq_lane_u32(RTM_IMPL_MASK4i_GET(input), 0)
47     Ветка препроцессора — #else
48       Возвращает input.x
```

<a id="sym-30574"></a>

## rtm::mask_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 55 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_y(mask4i_arg0 input)
```

Границы Ctags · строки 55–64

```
57 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
58   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_shuffle_epi32(input, _MM_SHUFFLE(1, 1, 1, 1))))
59   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
60     Возвращает vgetq_lane_u32(RTM_IMPL_MASK4i_GET(input), 1)
61     Ветка препроцессора — #else
62       Возвращает input.y
```

<a id="sym-30575"></a>

## rtm::mask_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 69 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_z(mask4i_arg0 input)
```

Границы Ctags · строки 69–78

```
71 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
72   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_shuffle_epi32(input, _MM_SHUFFLE(2, 2, 2, 2))))
73   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
74     Возвращает vgetq_lane_u32(RTM_IMPL_MASK4i_GET(input), 2)
75     Ветка препроцессора — #else
76       Возвращает input.z
```

<a id="sym-30576"></a>

## rtm::mask_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 83 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint32_t RTM_SIMD_CALL rtm::mask_get_w(mask4i_arg0 input)
```

Границы Ctags · строки 83–92

```
85 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
86   Возвращает static_cast<uint32_t>(_mm_cvtsi128_si32(_mm_shuffle_epi32(input, _MM_SHUFFLE(3, 3, 3, 3))))
87   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
88     Возвращает vgetq_lane_u32(RTM_IMPL_MASK4i_GET(input), 3)
89     Ветка препроцессора — #else
90       Возвращает input.w
```

<a id="sym-30577"></a>

## rtm::mask_all_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 97 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true(mask4i_arg0 input)
```

Границы Ctags · строки 97–109

```
99 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
100   Возвращает _mm_movemask_epi8(input) == 0xFFFF
101   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
102     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(RTM_IMPL_MASK4i_GET(input));
103     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
104     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
105     Возвращает vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) == 0xFFFFFFFFU
106     Ветка препроцессора — #else
107       Возвращает input.x != 0 && input.y != 0 && input.z != 0 && input.w != 0
```

<a id="sym-30578"></a>

## rtm::mask_all_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 114 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true2(mask4i_arg0 input)
```

Границы Ctags · строки 114–123

```
116 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
117   Возвращает (_mm_movemask_epi8(input) & 0x00FF) == 0x00FF
118   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
119     Возвращает vgetq_lane_u64(vreinterpretq_u64_u32(RTM_IMPL_MASK4i_GET(input)), 0) == 0xFFFFFFFFFFFFFFFFULL
120     Ветка препроцессора — #else
121       Возвращает input.x != 0 && input.y != 0
```

<a id="sym-30579"></a>

## rtm::mask_all_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 128 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true3(mask4i_arg0 input)
```

Границы Ctags · строки 128–140

```
130 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
131   Возвращает (_mm_movemask_epi8(input) & 0x0FFF) == 0x0FFF
132   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
133     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(RTM_IMPL_MASK4i_GET(input));
134     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
135     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
136     Возвращает (vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) & 0x00FFFFFFU) == 0x00FFFFFFU
137     Ветка препроцессора — #else
138       Возвращает input.x != 0 && input.y != 0 && input.z != 0
```

<a id="sym-30580"></a>

## rtm::mask_any_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 145 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true(mask4i_arg0 input)
```

Границы Ctags · строки 145–157

```
147 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
148   Возвращает _mm_movemask_epi8(input) != 0
149   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
150     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(RTM_IMPL_MASK4i_GET(input));
151     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
152     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
153     Возвращает vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) != 0
154     Ветка препроцессора — #else
155       Возвращает input.x != 0 || input.y != 0 || input.z != 0 || input.w != 0
```

<a id="sym-30581"></a>

## rtm::mask_any_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 162 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true2(mask4i_arg0 input)
```

Границы Ctags · строки 162–171

```
164 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
165   Возвращает (_mm_movemask_epi8(input) & 0x00FF) != 0
166   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
167     Возвращает vgetq_lane_u64(vreinterpretq_u64_u32(RTM_IMPL_MASK4i_GET(input)), 0) != 0
168     Ветка препроцессора — #else
169       Возвращает input.x != 0 || input.y != 0
```

<a id="sym-30582"></a>

## rtm::mask_any_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 176 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true3(mask4i_arg0 input)
```

Границы Ctags · строки 176–188

```
178 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
179   Возвращает (_mm_movemask_epi8(input) & 0x0FFF) != 0
180   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
181     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(RTM_IMPL_MASK4i_GET(input));
182     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
183     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
184     Возвращает (vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) & 0x00FFFFFFU) != 0
185     Ветка препроцессора — #else
186       Возвращает input.x != 0 || input.y != 0 || input.z != 0
```

<a id="sym-30583"></a>

## rtm::mask_all_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 193 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 193–205

```
195 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
196   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) == 0xFFFF
197   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
198     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(vceqq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)));
199     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
200     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
201     Возвращает vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) == 0xFFFFFFFFU
202     Ветка препроцессора — #else
203       Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z && lhs.w == rhs.w
```

<a id="sym-30584"></a>

## rtm::mask_all_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 210 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal2(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 210–220

```
212 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
213   Возвращает (_mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) & 0x00FF) == 0x00FF
214   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
215     Объявляет — uint32x2_t mask = vceq_u32(vget_low_u32(RTM_IMPL_MASK4i_GET(lhs)), vget_low_u32(RTM_IMPL_MASK4i_GET(rhs)));
216     Возвращает vget_lane_u64(vreinterpret_u64_u32(mask), 0) == 0xFFFFFFFFFFFFFFFFu
217     Ветка препроцессора — #else
218       Возвращает lhs.x == rhs.x && lhs.y == rhs.y
```

<a id="sym-30585"></a>

## rtm::mask_all_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 225 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal3(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 225–237

```
227 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
228   Возвращает (_mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) & 0x0FFF) == 0x0FFF
229   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
230     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(vceqq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)));
231     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
232     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
233     Возвращает (vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) & 0x00FFFFFFU) == 0x00FFFFFFU
234     Ветка препроцессора — #else
235       Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z
```

<a id="sym-30586"></a>

## rtm::mask_any_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 242 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 242–254

```
244 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
245   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) != 0
246   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
247     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(vceqq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)));
248     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
249     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
250     Возвращает vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) != 0
251     Ветка препроцессора — #else
252       Возвращает lhs.x == rhs.x || lhs.y == rhs.y || lhs.z == rhs.z || lhs.w == rhs.w
```

<a id="sym-30587"></a>

## rtm::mask_any_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 259 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal2(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 259–269

```
261 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
262   Возвращает (_mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) & 0x00FF) != 0
263   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
264     Объявляет — uint32x2_t mask = vceq_u32(vget_low_u32(RTM_IMPL_MASK4i_GET(lhs)), vget_low_u32(RTM_IMPL_MASK4i_GET(rhs)));
265     Возвращает vget_lane_u64(vreinterpret_u64_u32(mask), 0) != 0
266     Ветка препроцессора — #else
267       Возвращает lhs.x == rhs.x || lhs.y == rhs.y
```

<a id="sym-30588"></a>

## rtm::mask_any_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 274 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal3(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 274–286

```
276 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
277   Возвращает (_mm_movemask_epi8(_mm_cmpeq_epi32(lhs, rhs)) & 0x0FFF) != 0
278   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
279     Объявляет — uint8x16_t mask = vreinterpretq_u8_u32(vceqq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)));
280     Объявляет — uint8x8x2_t mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15 = vzip_u8(vget_low_u8(mask), vget_high_u8(mask));
281     Объявляет — uint16x4x2_t mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15 = vzip_u16(vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[0]), vreinterpret_u16_u8(mask_0_8_1_9_2_10_3_11_4_12_5_13_6_14_7_15.val[1]));
282     Возвращает (vget_lane_u32(vreinterpret_u32_u16(mask_0_8_4_12_1_9_5_13_2_10_6_14_3_11_7_15.val[0]), 0) & 0x00FFFFFFU) != 0
283     Ветка препроцессора — #else
284       Возвращает lhs.x == rhs.x || lhs.y == rhs.y || lhs.z == rhs.z
```

<a id="sym-30589"></a>

## rtm::mask_and

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 291 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4i RTM_SIMD_CALL rtm::mask_and(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 291–300

```
293 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
294   Возвращает _mm_and_si128(lhs, rhs)
295   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
296     Возвращает RTM_IMPL_MASK4i_SET(vandq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)))
297     Ветка препроцессора — #else
298       Возвращает mask4i{ lhs.x & rhs.x, lhs.y & rhs.y, lhs.z & rhs.z, lhs.w & rhs.w }
```

<a id="sym-30590"></a>

## rtm::mask_or

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 305 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4i RTM_SIMD_CALL rtm::mask_or(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 305–314

```
307 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
308   Возвращает _mm_or_si128(lhs, rhs)
309   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
310     Возвращает RTM_IMPL_MASK4i_SET(vorrq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)))
311     Ветка препроцессора — #else
312       Возвращает mask4i{ lhs.x | rhs.x, lhs.y | rhs.y, lhs.z | rhs.z, lhs.w | rhs.w }
```

<a id="sym-30591"></a>

## rtm::mask_xor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4i.h, строка 319 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4i RTM_SIMD_CALL rtm::mask_xor(mask4i_arg0 lhs,mask4i_arg1 rhs)
```

Границы Ctags · строки 319–328

```
321 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
322   Возвращает _mm_xor_si128(lhs, rhs)
323   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
324     Возвращает RTM_IMPL_MASK4i_SET(veorq_u32(RTM_IMPL_MASK4i_GET(lhs), RTM_IMPL_MASK4i_GET(rhs)))
325     Ветка препроцессора — #else
326       Возвращает mask4i{ lhs.x ^ rhs.x, lhs.y ^ rhs.y, lhs.z ^ rhs.z, lhs.w ^ rhs.w }
```

<a id="sym-30592"></a>

## rtm::mask_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 42 · function

```
rtm::mask_get_x(const mask4q & input)
```

Границы Ctags · строки 42–54

```
44 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
45   Ветка препроцессора — #if defined(RTM_ARCH_X64)
46     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(input.xy))
47     Ветка препроцессора — #else
49       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(input.xy))
51   Ветка препроцессора — #else
52     Возвращает input.x
```

<a id="sym-30593"></a>

## rtm::mask_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 59 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_y(const mask4q & input)
```

Границы Ctags · строки 59–71

```
61 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
62   Ветка препроцессора — #if defined(RTM_ARCH_X64)
63     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_shuffle_epi32(input.xy, _MM_SHUFFLE(3, 2, 3, 2))))
64     Ветка препроцессора — #else
66       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_shuffle_epi32(input.xy, _MM_SHUFFLE(3, 2, 3, 2))))
68   Ветка препроцессора — #else
69     Возвращает input.y
```

<a id="sym-30594"></a>

## rtm::mask_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_z(const mask4q & input)
```

Границы Ctags · строки 76–88

```
78 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
79   Ветка препроцессора — #if defined(RTM_ARCH_X64)
80     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(input.zw))
81     Ветка препроцессора — #else
83       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(input.zw))
85   Ветка препроцессора — #else
86     Возвращает input.z
```

<a id="sym-30595"></a>

## rtm::mask_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 93 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE uint64_t RTM_SIMD_CALL rtm::mask_get_w(const mask4q & input)
```

Границы Ctags · строки 93–105

```
95 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
96   Ветка препроцессора — #if defined(RTM_ARCH_X64)
97     Возвращает static_cast<uint64_t>(_mm_cvtsi128_si64(_mm_shuffle_epi32(input.zw, _MM_SHUFFLE(3, 2, 3, 2))))
98     Ветка препроцессора — #else
100       Возвращает static_cast<uint64_t>(_mm_cvtsi128_si32(_mm_shuffle_epi32(input.zw, _MM_SHUFFLE(3, 2, 3, 2))))
102   Ветка препроцессора — #else
103     Возвращает input.w
```

<a id="sym-30596"></a>

## rtm::mask_all_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 110 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true(const mask4q & input)
```

Границы Ctags · строки 110–117

```
112 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
113   Возвращает (_mm_movemask_epi8(input.xy) & _mm_movemask_epi8(input.zw)) == 0xFFFF
114   Ветка препроцессора — #else
115     Возвращает input.x != 0 && input.y != 0 && input.z != 0 && input.w != 0
```

<a id="sym-30597"></a>

## rtm::mask_all_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 122 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true2(const mask4q & input)
```

Границы Ctags · строки 122–129

```
124 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
125   Возвращает _mm_movemask_epi8(input.xy) == 0xFFFF
126   Ветка препроцессора — #else
127     Возвращает input.x != 0 && input.y != 0
```

<a id="sym-30598"></a>

## rtm::mask_all_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_true3(const mask4q & input)
```

Границы Ctags · строки 134–141

```
136 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
137   Возвращает _mm_movemask_epi8(input.xy) == 0xFFFF && (_mm_movemask_epi8(input.zw) & 0x00FF) == 0x00FF
138   Ветка препроцессора — #else
139     Возвращает input.x != 0 && input.y != 0 && input.z != 0
```

<a id="sym-30599"></a>

## rtm::mask_any_true

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 146 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true(const mask4q & input)
```

Границы Ctags · строки 146–153

```
148 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
149   Возвращает (_mm_movemask_epi8(input.xy) | _mm_movemask_epi8(input.zw)) != 0
150   Ветка препроцессора — #else
151     Возвращает input.x != 0 || input.y != 0 || input.z != 0 || input.w != 0
```

<a id="sym-30600"></a>

## rtm::mask_any_true2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 158 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true2(const mask4q & input)
```

Границы Ctags · строки 158–165

```
160 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
161   Возвращает _mm_movemask_epi8(input.xy) != 0
162   Ветка препроцессора — #else
163     Возвращает input.x != 0 || input.y != 0
```

<a id="sym-30601"></a>

## rtm::mask_any_true3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 170 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_true3(const mask4q & input)
```

Границы Ctags · строки 170–177

```
172 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
173   Возвращает _mm_movemask_epi8(input.xy) != 0 || (_mm_movemask_epi8(input.zw) & 0x00FF) != 0
174   Ветка препроцессора — #else
175     Возвращает input.x != 0 || input.y != 0 || input.z != 0
```

<a id="sym-30602"></a>

## rtm::mask_all_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 182 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 182–195

```
184 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
187   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs.xy, rhs.xy);
188   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs.zw, rhs.zw);
189   Возвращает (_mm_movemask_epi8(xy_eq) & _mm_movemask_epi8(zw_eq)) == 0xFFFF
190   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
192     Ветка препроцессора — #else
193       Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z && lhs.w == rhs.w
```

<a id="sym-30603"></a>

## rtm::mask_all_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 200 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal2(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 200–211

```
202 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
205   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs.xy, rhs.xy)) == 0xFFFF
206   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
208     Ветка препроцессора — #else
209       Возвращает lhs.x == rhs.x && lhs.y == rhs.y
```

<a id="sym-30604"></a>

## rtm::mask_all_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 216 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_all_equal3(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 216–229

```
218 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
221   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs.xy, rhs.xy);
222   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs.zw, rhs.zw);
223   Возвращает _mm_movemask_epi8(xy_eq) == 0xFFFF && (_mm_movemask_epi8(zw_eq) & 0x00FF) == 0x00FF
224   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
226     Ветка препроцессора — #else
227       Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z
```

<a id="sym-30605"></a>

## rtm::mask_any_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 234 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 234–247

```
236 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
239   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs.xy, rhs.xy);
240   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs.zw, rhs.zw);
241   Возвращает (_mm_movemask_epi8(xy_eq) | _mm_movemask_epi8(zw_eq)) != 0
242   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
244     Ветка препроцессора — #else
245       Возвращает lhs.x == rhs.x || lhs.y == rhs.y || lhs.z == rhs.z || lhs.w == rhs.w
```

<a id="sym-30606"></a>

## rtm::mask_any_equal2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 252 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal2(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 252–263

```
254 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
257   Возвращает _mm_movemask_epi8(_mm_cmpeq_epi32(lhs.xy, rhs.xy)) != 0
258   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
260     Ветка препроцессора — #else
261       Возвращает lhs.x == rhs.x || lhs.y == rhs.y
```

<a id="sym-30607"></a>

## rtm::mask_any_equal3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 268 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::mask_any_equal3(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 268–281

```
270 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
273   Объявляет — __m128i xy_eq = _mm_cmpeq_epi32(lhs.xy, rhs.xy);
274   Объявляет — __m128i zw_eq = _mm_cmpeq_epi32(lhs.zw, rhs.zw);
275   Возвращает _mm_movemask_epi8(xy_eq) != 0 || (_mm_movemask_epi8(zw_eq) & 0x00FF) != 0
276   Ветка препроцессора — #elif defined(RTM_SSE4_INTRINSICS) && 0
278     Ветка препроцессора — #else
279       Возвращает lhs.x == rhs.x || lhs.y == rhs.y || lhs.z == rhs.z
```

<a id="sym-30608"></a>

## rtm::mask_and

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 286 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4q rtm::mask_and(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 286–309

```
288 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
289   Объявляет — __m128i xy = _mm_and_si128(lhs.xy, rhs.xy);
290   Объявляет — __m128i zw = _mm_and_si128(lhs.zw, rhs.zw);
291   Возвращает mask4q{ xy, zw }
292   Ветка препроцессора — #else
293     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
294     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
296     Объявляет — union { mask4q vector; uint64_t scalar[4]; } result;
302     Записывает в result.scalar[0] значение lhs_[0] & rhs_[0]
303     Записывает в result.scalar[1] значение lhs_[1] & rhs_[1]
304     Записывает в result.scalar[2] значение lhs_[2] & rhs_[2]
305     Записывает в result.scalar[3] значение lhs_[3] & rhs_[3]
307     Возвращает result.vector
```

<a id="sym-30609"></a>

## rtm::mask_or

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 314 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4q rtm::mask_or(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 314–337

```
316 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
317   Объявляет — __m128i xy = _mm_or_si128(lhs.xy, rhs.xy);
318   Объявляет — __m128i zw = _mm_or_si128(lhs.zw, rhs.zw);
319   Возвращает mask4q{ xy, zw }
320   Ветка препроцессора — #else
321     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
322     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
324     Объявляет — union { mask4q vector; uint64_t scalar[4]; } result;
330     Записывает в result.scalar[0] значение lhs_[0] | rhs_[0]
331     Записывает в result.scalar[1] значение lhs_[1] | rhs_[1]
332     Записывает в result.scalar[2] значение lhs_[2] | rhs_[2]
333     Записывает в result.scalar[3] значение lhs_[3] | rhs_[3]
335     Возвращает result.vector
```

<a id="sym-30610"></a>

## rtm::mask_xor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/mask4q.h, строка 342 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE mask4q rtm::mask_xor(const mask4q & lhs,const mask4q & rhs)
```

Границы Ctags · строки 342–365

```
344 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
345   Объявляет — __m128i xy = _mm_xor_si128(lhs.xy, rhs.xy);
346   Объявляет — __m128i zw = _mm_xor_si128(lhs.zw, rhs.zw);
347   Возвращает mask4q{ xy, zw }
348   Ветка препроцессора — #else
349     Объявляет — const uint64_t* lhs_ = rtm_impl::bit_cast<const uint64_t*>(&lhs);
350     Объявляет — const uint64_t* rhs_ = rtm_impl::bit_cast<const uint64_t*>(&rhs);
352     Объявляет — union { mask4q vector; uint64_t scalar[4]; } result;
358     Записывает в result.scalar[0] значение lhs_[0] ^ rhs_[0]
359     Записывает в result.scalar[1] значение lhs_[1] ^ rhs_[1]
360     Записывает в result.scalar[2] значение lhs_[2] ^ rhs_[2]
361     Записывает в result.scalar[3] значение lhs_[3] ^ rhs_[3]
363     Возвращает result.vector
```

<a id="sym-30611"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 43 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE const vector4d & rtm::matrix_get_axis(const matrix3x3d & input,axis3 axis)
```

Границы Ctags · строки 43–46

```
45 Возвращает axis == axis3::x ? input.x_axis : (axis == axis3::y ? input.y_axis : input.z_axis)
```

<a id="sym-30612"></a>

## rtm::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 51 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_from_matrix(const matrix3x3d & input)
```

Возвращает результат rtm_impl::quat_from_matrix с аргументами input.x_axis, input.y_axis, input.z_axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–54

```
53 Возвращает rtm_impl::quat_from_matrix(input.x_axis, input.y_axis, input.z_axis)
```

<a id="sym-30613"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 60 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d RTM_SIMD_CALL rtm::matrix_mul(const matrix3x3d & lhs,const matrix3x3d & rhs)
```

Границы Ctags · строки 60–78

```
62 Объявляет — vector4d tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
63 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
64 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
65 Объявляет — vector4d x_axis = tmp;
67 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
68 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
69 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
70 Объявляет — vector4d y_axis = tmp;
72 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
73 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
74 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
75 Объявляет — vector4d z_axis = tmp;
77 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30614"></a>

## rtm::matrix_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 87 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d RTM_SIMD_CALL rtm::matrix_mul_vector3(const vector4d & vec3,const matrix3x3d & mtx)
```

Границы Ctags · строки 87–96

```
89 Объявляет — vector4d tmp;
91 Записывает в tmp значение vector_mul(vector_dup_x(vec3), mtx.x_axis)
92 Записывает в tmp значение vector_mul_add(vector_dup_y(vec3), mtx.y_axis, tmp)
93 Записывает в tmp значение vector_mul_add(vector_dup_z(vec3), mtx.z_axis, tmp)
95 Возвращает tmp
```

<a id="sym-30615"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 101 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3d RTM_SIMD_CALL rtm::matrix_transpose(const matrix3x3d & input)
```

Границы Ctags · строки 101–110

```
103 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
104 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
106 Объявляет — const vector4d x_axis = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
107 Объявляет — const vector4d y_axis = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
108 Объявляет — const vector4d z_axis = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
109 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30616"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 117 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d RTM_SIMD_CALL rtm::matrix_inverse(const matrix3x3d & input)
```

Границы Ctags · строки 117–166

```
119 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
120 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
122 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
123 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
124 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
126 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
127 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
128 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
130 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
132 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
133 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
135 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
137 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
138 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
139 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
141 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
142 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
144 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
146 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
147 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
148 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
150 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
151 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
153 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
155 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
156 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
158 Объявляет — const double det = vector_dot3(o00_o10_o20, input.x_axis);
159 Объявляет — const vector4d inv_det = vector_set(scalar_reciprocal(det));
161 Записывает в x_axis значение vector_mul(x_axis, inv_det)
162 Записывает в y_axis значение vector_mul(y_axis, inv_det)
163 Записывает в z_axis значение vector_mul(z_axis, inv_det)
165 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30617"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 173 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d RTM_SIMD_CALL rtm::matrix_inverse(const matrix3x3d & input,const matrix3x3d & fallback,double threshold=1.0E-8)
```

Границы Ctags · строки 173–225

```
175 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
176 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
178 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
179 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
180 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
182 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
183 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
184 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
186 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
188 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
189 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
191 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
193 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
194 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
195 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
197 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
198 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
200 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
202 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
203 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
204 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
206 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
207 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
209 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
211 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
212 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
214 Объявляет — const double det = vector_dot3(o00_o10_o20, input.x_axis);
215 Если (scalar_abs(det) < threshold)
216   Возвращает fallback
218 Объявляет — const vector4d inv_det = vector_set(scalar_reciprocal(det));
220 Записывает в x_axis значение vector_mul(x_axis, inv_det)
221 Записывает в y_axis значение vector_mul(y_axis, inv_det)
222 Записывает в z_axis значение vector_mul(z_axis, inv_det)
224 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30618"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 230 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard rtm::matrix_determinant(const matrix3x3d & input)
```

Границы Ctags · строки 230–272

```
232 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
233 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
235 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
236 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
237 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
239 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
240 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
241 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
243 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
245 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
246 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
248 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
250 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
251 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
252 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
254 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
255 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
257 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
259 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
260 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
261 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
263 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
264 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
266 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
268 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
269 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
271 Возвращает vector_dot3(o00_o10_o20, input.x_axis)
```

<a id="sym-30619"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 280 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard rtm::matrix_minor(const matrix3x3d & input,axis3 row,axis3 column)
```

Границы Ctags · строки 280–327

```
286 Объявляет — vector4d row0;
287 Объявляет — vector4d row1;
288 Если (row == axis3::x)
290   Записывает в row0 значение input.y_axis
291   Записывает в row1 значение input.z_axis
293 Иначе
293   Если (row == axis3::y)
295     Записывает в row0 значение input.x_axis
296     Записывает в row1 значение input.z_axis
298   Иначе
300     Записывает в row0 значение input.x_axis
301     Записывает в row1 значение input.y_axis
313 Объявляет — const vector4d column0 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row0, row0);
314 Объявляет — const vector4d column1 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row0, row0);
315 Объявляет — const vector4d column2 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row1, row1);
316 Объявляет — const vector4d column3 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row1, row1);
318 Объявляет — const vector4d determinants = vector_neg_mul_sub(column1, column2, vector_mul(column0, column3));
321 Если (column == axis3::x)
322   Возвращает vector_get_z(determinants)
323 Иначе
323   Если (column == axis3::y)
324     Возвращает vector_get_y(determinants)
325   Иначе
326     Возвращает vector_get_x(determinants)
```

<a id="sym-30620"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 336 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d rtm::matrix_cofactor(const matrix3x3d & input)
```

Границы Ctags · строки 336–342

```
338 Объявляет — const vector4d x_axis = vector_cross3(input.y_axis, input.z_axis);
339 Объявляет — const vector4d y_axis = vector_cross3(input.z_axis, input.x_axis);
340 Объявляет — const vector4d z_axis = vector_cross3(input.x_axis, input.y_axis);
341 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30621"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 348 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d rtm::matrix_adjugate(const matrix3x3d & input)
```

Границы Ctags · строки 348–351

```
350 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30622"></a>

## rtm::matrix_remove_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3d.h, строка 361 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d rtm::matrix_remove_scale(const matrix3x3d & input)
```

Границы Ctags · строки 361–368

```
363 Объявляет — matrix3x3d result;
364 Записывает в result.x_axis значение vector_normalize3(input.x_axis, input.x_axis)
365 Записывает в result.y_axis значение vector_normalize3(input.y_axis, input.y_axis)
366 Записывает в result.z_axis значение vector_normalize3(input.z_axis, input.z_axis)
367 Возвращает result
```

<a id="sym-30623"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 44 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_get_axis(matrix3x3f_arg0 input,axis3 axis)
```

Границы Ctags · строки 44–47

```
46 Возвращает axis == axis3::x ? input.x_axis : (axis == axis3::y ? input.y_axis : input.z_axis)
```

<a id="sym-30624"></a>

## rtm::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 52 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_from_matrix(matrix3x3f_arg0 input)
```

Возвращает результат rtm_impl::quat_from_matrix с аргументами input.x_axis, input.y_axis, input.z_axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает rtm_impl::quat_from_matrix(input.x_axis, input.y_axis, input.z_axis)
```

<a id="sym-30625"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_mul(matrix3x3f_arg0 lhs,matrix3x3f_arg1 rhs)
```

Границы Ctags · строки 61–79

```
63 Объявляет — vector4f tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
64 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
65 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
66 Объявляет — vector4f x_axis = tmp;
68 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
69 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
70 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
71 Объявляет — vector4f y_axis = tmp;
73 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
74 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
75 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
76 Объявляет — vector4f z_axis = tmp;
78 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30626"></a>

## rtm::matrix_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 88 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_mul_vector3(vector4f_arg0 vec3,matrix3x3f_arg0 mtx)
```

Границы Ctags · строки 88–97

```
90 Объявляет — vector4f tmp;
92 Записывает в tmp значение vector_mul(vector_dup_x(vec3), mtx.x_axis)
93 Записывает в tmp значение vector_mul_add(vector_dup_y(vec3), mtx.y_axis, tmp)
94 Записывает в tmp значение vector_mul_add(vector_dup_z(vec3), mtx.z_axis, tmp)
96 Возвращает tmp
```

<a id="sym-30627"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 102 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3f RTM_SIMD_CALL rtm::matrix_transpose(matrix3x3f_arg0 input)
```

Границы Ctags · строки 102–109

```
104 Объявляет — vector4f x_axis;
105 Объявляет — vector4f y_axis;
106 Объявляет — vector4f z_axis;
107 Вызывает RTM_MATRIXF_TRANSPOSE_3X3(input.x_axis, input.y_axis, input.z_axis, x_axis, y_axis, z_axis)
108 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30628"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 116 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_inverse(matrix3x3f_arg0 input)
```

Границы Ctags · строки 116–165

```
118 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
119 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
121 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
122 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
123 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
125 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
126 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
127 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
129 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
131 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
132 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
134 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
136 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
137 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
138 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
140 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
141 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
143 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
145 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
146 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
147 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
149 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
150 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
152 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
154 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
155 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
157 Объявляет — const scalarf det = vector_dot3(o00_o10_o20, input.x_axis);
158 Объявляет — const vector4f inv_det = vector_set(scalar_reciprocal(det));
160 Записывает в x_axis значение vector_mul(x_axis, inv_det)
161 Записывает в y_axis значение vector_mul(y_axis, inv_det)
162 Записывает в z_axis значение vector_mul(z_axis, inv_det)
164 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30629"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 172 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_inverse(matrix3x3f_arg0 input,matrix3x3f_arg1 fallback,float threshold=1.0E-8F)
```

Границы Ctags · строки 172–224

```
174 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
175 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
177 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
178 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
179 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
181 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
182 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
183 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
185 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
187 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
188 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
190 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
192 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
193 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
194 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
196 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
197 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
199 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
201 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
202 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
203 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
205 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
206 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
208 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
210 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
211 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
213 Объявляет — const scalarf det = vector_dot3(o00_o10_o20, input.x_axis);
214 Если (scalar_cast(scalar_abs(det)) < threshold)
215   Возвращает fallback
217 Объявляет — const vector4f inv_det = vector_set(scalar_reciprocal(det));
219 Записывает в x_axis значение vector_mul(x_axis, inv_det)
220 Записывает в y_axis значение vector_mul(y_axis, inv_det)
221 Записывает в z_axis значение vector_mul(z_axis, inv_det)
223 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30630"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 229 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_determinant(matrix3x3f_arg0 input)
```

Границы Ctags · строки 229–271

```
231 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
232 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
234 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
235 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
236 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
238 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
239 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
240 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
242 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
244 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
245 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
247 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
249 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
250 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
251 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
253 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
254 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
256 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
258 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
259 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
260 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
262 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
263 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
265 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
267 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
268 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
270 Возвращает vector_dot3(o00_o10_o20, input.x_axis)
```

<a id="sym-30631"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 279 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_minor(matrix3x3f_arg0 input,axis3 row,axis3 column)
```

Границы Ctags · строки 279–326

```
285 Объявляет — vector4f row0;
286 Объявляет — vector4f row1;
287 Если (row == axis3::x)
289   Записывает в row0 значение input.y_axis
290   Записывает в row1 значение input.z_axis
292 Иначе
292   Если (row == axis3::y)
294     Записывает в row0 значение input.x_axis
295     Записывает в row1 значение input.z_axis
297   Иначе
299     Записывает в row0 значение input.x_axis
300     Записывает в row1 значение input.y_axis
312 Объявляет — const vector4f column0 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row0, row0);
313 Объявляет — const vector4f column1 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row0, row0);
314 Объявляет — const vector4f column2 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row1, row1);
315 Объявляет — const vector4f column3 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row1, row1);
317 Объявляет — const vector4f determinants = vector_neg_mul_sub(column1, column2, vector_mul(column0, column3));
320 Если (column == axis3::x)
321   Возвращает vector_get_z(determinants)
322 Иначе
322   Если (column == axis3::y)
323     Возвращает vector_get_y(determinants)
324   Иначе
325     Возвращает vector_get_x(determinants)
```

<a id="sym-30632"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 335 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_cofactor(matrix3x3f_arg0 input)
```

Границы Ctags · строки 335–341

```
337 Объявляет — const vector4f x_axis = vector_cross3(input.y_axis, input.z_axis);
338 Объявляет — const vector4f y_axis = vector_cross3(input.z_axis, input.x_axis);
339 Объявляет — const vector4f z_axis = vector_cross3(input.x_axis, input.y_axis);
340 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30633"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 347 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_adjugate(matrix3x3f_arg0 input)
```

Границы Ctags · строки 347–350

```
349 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30634"></a>

## rtm::matrix_remove_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x3f.h, строка 360 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_remove_scale(matrix3x3f_arg0 input)
```

Границы Ctags · строки 360–367

```
362 Объявляет — matrix3x3f result;
363 Записывает в result.x_axis значение vector_normalize3(input.x_axis, input.x_axis)
364 Записывает в result.y_axis значение vector_normalize3(input.y_axis, input.y_axis)
365 Записывает в result.z_axis значение vector_normalize3(input.z_axis, input.z_axis)
366 Возвращает result
```

<a id="sym-30635"></a>

## rtm::matrix_from_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 47 · function

```
rtm::matrix_from_rotation(const matrix3x3d & rotation)
```

Границы Ctags · строки 47–50

```
49 Возвращает matrix3x4d{ rotation.x_axis, rotation.y_axis, rotation.z_axis, (vector4d)vector_zero() }
```

<a id="sym-30636"></a>

## rtm::matrix_from_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 55 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x4d rtm::matrix_from_translation(const vector4d & translation)
```

Границы Ctags · строки 55–58

```
57 Возвращает matrix3x4d{ vector_set(1.0, 0.0, 0.0, 0.0), vector_set(0.0, 1.0, 0.0, 0.0), vector_set(0.0, 0.0, 1.0, 0.0), translation }
```

<a id="sym-30637"></a>

## rtm::matrix_from_qv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 63 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qv(const quatd & quat,const vector4d & translation)
```

Границы Ctags · строки 63–84

```
65 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
67 Объявляет — const double x2 = quat_get_x(quat) + quat_get_x(quat);
68 Объявляет — const double y2 = quat_get_y(quat) + quat_get_y(quat);
69 Объявляет — const double z2 = quat_get_z(quat) + quat_get_z(quat);
70 Объявляет — const double xx = quat_get_x(quat) * x2;
71 Объявляет — const double xy = quat_get_x(quat) * y2;
72 Объявляет — const double xz = quat_get_x(quat) * z2;
73 Объявляет — const double yy = quat_get_y(quat) * y2;
74 Объявляет — const double yz = quat_get_y(quat) * z2;
75 Объявляет — const double zz = quat_get_z(quat) * z2;
76 Объявляет — const double wx = quat_get_w(quat) * x2;
77 Объявляет — const double wy = quat_get_w(quat) * y2;
78 Объявляет — const double wz = quat_get_w(quat) * z2;
80 Объявляет — const vector4d x_axis = vector_set(1.0 - (yy + zz), xy + wz, xz - wy, 0.0);
81 Объявляет — const vector4d y_axis = vector_set(xy - wz, 1.0 - (xx + zz), yz + wx, 0.0);
82 Объявляет — const vector4d z_axis = vector_set(xz + wy, yz - wx, 1.0 - (xx + yy), 0.0);
83 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30638"></a>

## rtm::matrix_from_qv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 89 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qv(const qvd & transform)
```

Возвращает результат matrix_from_qv с аргументами transform.rotation, transform.translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–92

```
91 Возвращает matrix_from_qv(transform.rotation, transform.translation)
```

<a id="sym-30639"></a>

## rtm::matrix_from_qvs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 97 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qvs(const quatd & quat,const vector4d & translation,double scale)
```

Границы Ctags · строки 97–120

```
99 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
101 Объявляет — const double x2 = quat_get_x(quat) + quat_get_x(quat);
102 Объявляет — const double y2 = quat_get_y(quat) + quat_get_y(quat);
103 Объявляет — const double z2 = quat_get_z(quat) + quat_get_z(quat);
104 Объявляет — const double xx = quat_get_x(quat) * x2;
105 Объявляет — const double xy = quat_get_x(quat) * y2;
106 Объявляет — const double xz = quat_get_x(quat) * z2;
107 Объявляет — const double yy = quat_get_y(quat) * y2;
108 Объявляет — const double yz = quat_get_y(quat) * z2;
109 Объявляет — const double zz = quat_get_z(quat) * z2;
110 Объявляет — const double wx = quat_get_w(quat) * x2;
111 Объявляет — const double wy = quat_get_w(quat) * y2;
112 Объявляет — const double wz = quat_get_w(quat) * z2;
114 Объявляет — const scalard scale_s = scalar_set(scale);
116 Объявляет — const vector4d x_axis = vector_mul(vector_set(1.0 - (yy + zz), xy + wz, xz - wy, 0.0), scale_s);
117 Объявляет — const vector4d y_axis = vector_mul(vector_set(xy - wz, 1.0 - (xx + zz), yz + wx, 0.0), scale_s);
118 Объявляет — const vector4d z_axis = vector_mul(vector_set(xz + wy, yz - wx, 1.0 - (xx + yy), 0.0), scale_s);
119 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30640"></a>

## rtm::matrix_from_qvs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 125 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qvs(const qvsd & transform)
```

Границы Ctags · строки 125–128

```
127 Возвращает matrix_from_qvs(transform.rotation, transform.translation_scale, qvs_get_scale(transform))
```

<a id="sym-30641"></a>

## rtm::matrix_from_qvv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 133 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qvv(const quatd & quat,const vector4d & translation,const vector4d & scale)
```

Границы Ctags · строки 133–158

```
135 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
137 Объявляет — const double x2 = quat_get_x(quat) + quat_get_x(quat);
138 Объявляет — const double y2 = quat_get_y(quat) + quat_get_y(quat);
139 Объявляет — const double z2 = quat_get_z(quat) + quat_get_z(quat);
140 Объявляет — const double xx = quat_get_x(quat) * x2;
141 Объявляет — const double xy = quat_get_x(quat) * y2;
142 Объявляет — const double xz = quat_get_x(quat) * z2;
143 Объявляет — const double yy = quat_get_y(quat) * y2;
144 Объявляет — const double yz = quat_get_y(quat) * z2;
145 Объявляет — const double zz = quat_get_z(quat) * z2;
146 Объявляет — const double wx = quat_get_w(quat) * x2;
147 Объявляет — const double wy = quat_get_w(quat) * y2;
148 Объявляет — const double wz = quat_get_w(quat) * z2;
150 Объявляет — const scalard scale_x = vector_get_x(scale);
151 Объявляет — const scalard scale_y = vector_get_y(scale);
152 Объявляет — const scalard scale_z = vector_get_z(scale);
154 Объявляет — const vector4d x_axis = vector_mul(vector_set(1.0 - (yy + zz), xy + wz, xz - wy, 0.0), scale_x);
155 Объявляет — const vector4d y_axis = vector_mul(vector_set(xy - wz, 1.0 - (xx + zz), yz + wx, 0.0), scale_y);
156 Объявляет — const vector4d z_axis = vector_mul(vector_set(xz + wy, yz - wx, 1.0 - (xx + yy), 0.0), scale_z);
157 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30642"></a>

## rtm::matrix_from_qvv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 163 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_from_qvv(const qvvd & transform)
```

Возвращает результат matrix_from_qvv с аргументами transform.rotation, transform.translation, transform.scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–166

```
165 Возвращает matrix_from_qvv(transform.rotation, transform.translation, transform.scale)
```

<a id="sym-30643"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 171 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE const vector4d & rtm::matrix_get_axis(const matrix3x4d & input,axis4 axis)
```

Границы Ctags · строки 171–174

```
173 Возвращает axis == axis4::x ? input.x_axis : (axis == axis4::y ? input.y_axis : (axis == axis4::z ? input.z_axis : input.w_axis))
```

<a id="sym-30644"></a>

## rtm::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 179 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_from_matrix(const matrix3x4d & input)
```

Возвращает результат rtm_impl::quat_from_matrix с аргументами input.x_axis, input.y_axis, input.z_axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–182

```
181 Возвращает rtm_impl::quat_from_matrix(input.x_axis, input.y_axis, input.z_axis)
```

<a id="sym-30645"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 188 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_mul(const matrix3x4d & lhs,const matrix3x4d & rhs)
```

Границы Ctags · строки 188–210

```
190 Объявляет — vector4d tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
191 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
192 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
193 Объявляет — vector4d x_axis = tmp;
195 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
196 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
197 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
198 Объявляет — vector4d y_axis = tmp;
200 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
201 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
202 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
203 Объявляет — vector4d z_axis = tmp;
205 Записывает в tmp значение vector_mul(vector_dup_x(lhs.w_axis), rhs.x_axis)
206 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.w_axis), rhs.y_axis, tmp)
207 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.w_axis), rhs.z_axis, tmp)
208 Объявляет — vector4d w_axis = vector_add(rhs.w_axis, tmp);
209 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30646"></a>

## rtm::matrix_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 216 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::matrix_mul_point3(const vector4d & point,const matrix3x4d & mtx)
```

Границы Ctags · строки 216–226

```
218 Объявляет — vector4d tmp0;
219 Объявляет — vector4d tmp1;
221 Записывает в tmp0 значение vector_mul(vector_dup_x(point), mtx.x_axis)
222 Записывает в tmp0 значение vector_mul_add(vector_dup_y(point), mtx.y_axis, tmp0)
223 Записывает в tmp1 значение vector_mul_add(vector_dup_z(point), mtx.z_axis, mtx.w_axis)
225 Возвращает vector_add(tmp0, tmp1)
```

<a id="sym-30647"></a>

## rtm::matrix_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 235 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::matrix_mul_vector3(const vector4d & vec3,const matrix3x4d & mtx)
```

Границы Ctags · строки 235–244

```
237 Объявляет — vector4d tmp;
239 Записывает в tmp значение vector_mul(vector_dup_x(vec3), mtx.x_axis)
240 Записывает в tmp значение vector_mul_add(vector_dup_y(vec3), mtx.y_axis, tmp)
241 Записывает в tmp значение vector_mul_add(vector_dup_z(vec3), mtx.z_axis, tmp)
243 Возвращает tmp
```

<a id="sym-30648"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 254 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3d rtm::matrix_transpose(const matrix3x4d & input)
```

Границы Ctags · строки 254–263

```
256 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
257 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
259 Объявляет — const vector4d x_axis = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
260 Объявляет — const vector4d y_axis = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
261 Объявляет — const vector4d z_axis = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
262 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30649"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 270 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_inverse(const matrix3x4d & input)
```

Границы Ctags · строки 270–326

```
273 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
274 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
276 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
277 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
278 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
280 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
281 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
282 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
284 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
286 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
287 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
289 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
291 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
292 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
293 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
295 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
296 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
298 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
300 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
301 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
302 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
304 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
305 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
307 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
309 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
310 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
312 Объявляет — const scalard det = vector_dot3(o00_o10_o20, input.x_axis);
313 Объявляет — const scalard inv_det_s = scalar_reciprocal(det);
314 Объявляет — const vector4d inv_det = vector_set(inv_det_s);
316 Записывает в x_axis значение vector_mul(x_axis, inv_det)
317 Записывает в y_axis значение vector_mul(y_axis, inv_det)
318 Записывает в z_axis значение vector_mul(z_axis, inv_det)
321 Объявляет — const vector4d tmp0 = vector_mul(vector_dup_z(input.w_axis), z_axis);
322 Объявляет — const vector4d tmp1 = vector_mul_add(vector_dup_y(input.w_axis), y_axis, tmp0);
323 Объявляет — vector4d w_axis = vector_neg(vector_mul_add(vector_dup_x(input.w_axis), x_axis, tmp1));
325 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30650"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 333 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_inverse(const matrix3x4d & input,const matrix3x4d & fallback,double threshold=1.0E-8)
```

Границы Ctags · строки 333–392

```
336 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
337 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
339 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
340 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
341 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
343 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
344 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
345 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
347 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
349 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
350 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
352 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
354 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
355 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
356 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
358 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
359 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
361 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
363 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
364 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
365 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
367 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
368 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
370 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
372 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
373 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
375 Объявляет — const scalard det = vector_dot3(o00_o10_o20, input.x_axis);
376 Если (scalar_cast(scalar_abs(det)) < threshold)
377   Возвращает fallback
379 Объявляет — const scalard inv_det_s = scalar_reciprocal(det);
380 Объявляет — const vector4d inv_det = vector_set(inv_det_s);
382 Записывает в x_axis значение vector_mul(x_axis, inv_det)
383 Записывает в y_axis значение vector_mul(y_axis, inv_det)
384 Записывает в z_axis значение vector_mul(z_axis, inv_det)
387 Объявляет — const vector4d tmp0 = vector_mul(vector_dup_z(input.w_axis), z_axis);
388 Объявляет — const vector4d tmp1 = vector_mul_add(vector_dup_y(input.w_axis), y_axis, tmp0);
389 Объявляет — vector4d w_axis = vector_neg(vector_mul_add(vector_dup_x(input.w_axis), x_axis, tmp1));
391 Возвращает matrix3x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30651"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 397 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard rtm::matrix_determinant(const matrix3x4d & input)
```

Границы Ctags · строки 397–439

```
399 Объявляет — const vector4d v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
400 Объявляет — const vector4d v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
402 Объявляет — const vector4d v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
403 Объявляет — const vector4d v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
404 Объявляет — const vector4d v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
406 Объявляет — const vector4d v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
407 Объявляет — const vector4d v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
408 Объявляет — const vector4d v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
410 Объявляет — const vector4d v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
412 Объявляет — const vector4d v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
413 Объявляет — const vector4d v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
415 Объявляет — vector4d x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
417 Объявляет — const vector4d v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
418 Объявляет — const vector4d v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
419 Объявляет — const vector4d v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
421 Объявляет — const vector4d v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
422 Объявляет — const vector4d v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
424 Объявляет — vector4d y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
426 Объявляет — const vector4d v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
427 Объявляет — const vector4d v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
428 Объявляет — const vector4d v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
430 Объявляет — const vector4d v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
431 Объявляет — const vector4d v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
433 Объявляет — vector4d z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
435 Объявляет — const vector4d o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
436 Объявляет — const vector4d o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
438 Возвращает vector_dot3(o00_o10_o20, input.x_axis)
```

<a id="sym-30652"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 447 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard rtm::matrix_minor(const matrix3x4d & input,axis3 row,axis3 column)
```

Границы Ctags · строки 447–494

```
453 Объявляет — vector4d row0;
454 Объявляет — vector4d row1;
455 Если (row == axis3::x)
457   Записывает в row0 значение input.y_axis
458   Записывает в row1 значение input.z_axis
460 Иначе
460   Если (row == axis3::y)
462     Записывает в row0 значение input.x_axis
463     Записывает в row1 значение input.z_axis
465   Иначе
467     Записывает в row0 значение input.x_axis
468     Записывает в row1 значение input.y_axis
480 Объявляет — const vector4d column0 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row0, row0);
481 Объявляет — const vector4d column1 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row0, row0);
482 Объявляет — const vector4d column2 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row1, row1);
483 Объявляет — const vector4d column3 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row1, row1);
485 Объявляет — const vector4d determinants = vector_neg_mul_sub(column1, column2, vector_mul(column0, column3));
488 Если (column == axis3::x)
489   Возвращает vector_get_z(determinants)
490 Иначе
490   Если (column == axis3::y)
491     Возвращает vector_get_y(determinants)
492   Иначе
493     Возвращает vector_get_x(determinants)
```

<a id="sym-30653"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 503 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d rtm::matrix_cofactor(const matrix3x4d & input)
```

Границы Ctags · строки 503–509

```
505 Объявляет — const vector4d x_axis = vector_cross3(input.y_axis, input.z_axis);
506 Объявляет — const vector4d y_axis = vector_cross3(input.z_axis, input.x_axis);
507 Объявляет — const vector4d z_axis = vector_cross3(input.x_axis, input.y_axis);
508 Возвращает matrix3x3d{ x_axis, y_axis, z_axis }
```

<a id="sym-30654"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 515 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3d rtm::matrix_adjugate(const matrix3x4d & input)
```

Границы Ctags · строки 515–518

```
517 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30655"></a>

## rtm::matrix_remove_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4d.h, строка 528 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4d rtm::matrix_remove_scale(const matrix3x4d & input)
```

Границы Ctags · строки 528–536

```
530 Объявляет — matrix3x4d result;
531 Записывает в result.x_axis значение vector_normalize3(input.x_axis, input.x_axis)
532 Записывает в result.y_axis значение vector_normalize3(input.y_axis, input.y_axis)
533 Записывает в result.z_axis значение vector_normalize3(input.z_axis, input.z_axis)
534 Записывает в result.w_axis значение input.w_axis
535 Возвращает result
```

<a id="sym-30656"></a>

## rtm::matrix_from_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 48 · function

```
rtm::matrix_from_rotation(matrix3x3f_arg0 rotation)
```

Границы Ctags · строки 48–51

```
50 Возвращает matrix3x4f{ rotation.x_axis, rotation.y_axis, rotation.z_axis, (vector4f)vector_zero() }
```

<a id="sym-30657"></a>

## rtm::matrix_from_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x4f RTM_SIMD_CALL rtm::matrix_from_translation(vector4f_arg0 translation)
```

Границы Ctags · строки 56–59

```
58 Возвращает matrix3x4f{ vector_set(1.0F, 0.0F, 0.0F, 0.0F), vector_set(0.0F, 1.0F, 0.0F, 0.0F), vector_set(0.0F, 0.0F, 1.0F, 0.0F), translation }
```

<a id="sym-30658"></a>

## rtm::matrix_from_qv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 64 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qv(quatf_arg0 quat,vector4f_arg1 translation)
```

Границы Ctags · строки 64–85

```
66 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
68 Объявляет — const float x2 = quat_get_x(quat) + quat_get_x(quat);
69 Объявляет — const float y2 = quat_get_y(quat) + quat_get_y(quat);
70 Объявляет — const float z2 = quat_get_z(quat) + quat_get_z(quat);
71 Объявляет — const float xx = quat_get_x(quat) * x2;
72 Объявляет — const float xy = quat_get_x(quat) * y2;
73 Объявляет — const float xz = quat_get_x(quat) * z2;
74 Объявляет — const float yy = quat_get_y(quat) * y2;
75 Объявляет — const float yz = quat_get_y(quat) * z2;
76 Объявляет — const float zz = quat_get_z(quat) * z2;
77 Объявляет — const float wx = quat_get_w(quat) * x2;
78 Объявляет — const float wy = quat_get_w(quat) * y2;
79 Объявляет — const float wz = quat_get_w(quat) * z2;
81 Объявляет — const vector4f x_axis = vector_set(1.0F - (yy + zz), xy + wz, xz - wy, 0.0F);
82 Объявляет — const vector4f y_axis = vector_set(xy - wz, 1.0F - (xx + zz), yz + wx, 0.0F);
83 Объявляет — const vector4f z_axis = vector_set(xz + wy, yz - wx, 1.0F - (xx + yy), 0.0F);
84 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30659"></a>

## rtm::matrix_from_qv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 90 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qv(qvf_arg0 transform)
```

Возвращает результат matrix_from_qv с аргументами transform.rotation, transform.translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–93

```
92 Возвращает matrix_from_qv(transform.rotation, transform.translation)
```

<a id="sym-30660"></a>

## rtm::matrix_from_qvs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 98 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qvs(quatf_arg0 quat,vector4f_arg1 translation,float scale)
```

Границы Ctags · строки 98–121

```
100 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
102 Объявляет — const float x2 = quat_get_x(quat) + quat_get_x(quat);
103 Объявляет — const float y2 = quat_get_y(quat) + quat_get_y(quat);
104 Объявляет — const float z2 = quat_get_z(quat) + quat_get_z(quat);
105 Объявляет — const float xx = quat_get_x(quat) * x2;
106 Объявляет — const float xy = quat_get_x(quat) * y2;
107 Объявляет — const float xz = quat_get_x(quat) * z2;
108 Объявляет — const float yy = quat_get_y(quat) * y2;
109 Объявляет — const float yz = quat_get_y(quat) * z2;
110 Объявляет — const float zz = quat_get_z(quat) * z2;
111 Объявляет — const float wx = quat_get_w(quat) * x2;
112 Объявляет — const float wy = quat_get_w(quat) * y2;
113 Объявляет — const float wz = quat_get_w(quat) * z2;
115 Объявляет — const scalarf scale_s = scalar_set(scale);
117 Объявляет — const vector4f x_axis = vector_mul(vector_set(1.0F - (yy + zz), xy + wz, xz - wy, 0.0F), scale_s);
118 Объявляет — const vector4f y_axis = vector_mul(vector_set(xy - wz, 1.0F - (xx + zz), yz + wx, 0.0F), scale_s);
119 Объявляет — const vector4f z_axis = vector_mul(vector_set(xz + wy, yz - wx, 1.0F - (xx + yy), 0.0F), scale_s);
120 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30661"></a>

## rtm::matrix_from_qvs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 126 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qvs(qvsf_arg0 transform)
```

Границы Ctags · строки 126–129

```
128 Возвращает matrix_from_qvs(transform.rotation, transform.translation_scale, qvs_get_scale(transform))
```

<a id="sym-30662"></a>

## rtm::matrix_from_qvv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qvv(quatf_arg0 quat,vector4f_arg1 translation,vector4f_arg2 scale)
```

Границы Ctags · строки 134–159

```
136 Вызывает RTM_ASSERT(quat_is_normalized(quat), "Quaternion is not normalized")
138 Объявляет — const float x2 = quat_get_x(quat) + quat_get_x(quat);
139 Объявляет — const float y2 = quat_get_y(quat) + quat_get_y(quat);
140 Объявляет — const float z2 = quat_get_z(quat) + quat_get_z(quat);
141 Объявляет — const float xx = quat_get_x(quat) * x2;
142 Объявляет — const float xy = quat_get_x(quat) * y2;
143 Объявляет — const float xz = quat_get_x(quat) * z2;
144 Объявляет — const float yy = quat_get_y(quat) * y2;
145 Объявляет — const float yz = quat_get_y(quat) * z2;
146 Объявляет — const float zz = quat_get_z(quat) * z2;
147 Объявляет — const float wx = quat_get_w(quat) * x2;
148 Объявляет — const float wy = quat_get_w(quat) * y2;
149 Объявляет — const float wz = quat_get_w(quat) * z2;
151 Объявляет — const scalarf scale_x = vector_get_x(scale);
152 Объявляет — const scalarf scale_y = vector_get_y(scale);
153 Объявляет — const scalarf scale_z = vector_get_z(scale);
155 Объявляет — const vector4f x_axis = vector_mul(vector_set(1.0F - (yy + zz), xy + wz, xz - wy, 0.0F), scale_x);
156 Объявляет — const vector4f y_axis = vector_mul(vector_set(xy - wz, 1.0F - (xx + zz), yz + wx, 0.0F), scale_y);
157 Объявляет — const vector4f z_axis = vector_mul(vector_set(xz + wy, yz - wx, 1.0F - (xx + yy), 0.0F), scale_z);
158 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, translation }
```

<a id="sym-30663"></a>

## rtm::matrix_from_qvv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 164 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_from_qvv(qvvf_arg0 transform)
```

Возвращает результат matrix_from_qvv с аргументами transform.rotation, transform.translation, transform.scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает matrix_from_qvv(transform.rotation, transform.translation, transform.scale)
```

<a id="sym-30664"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 172 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE const vector4f & rtm::matrix_get_axis(const matrix3x4f & input,axis4 axis)
```

Границы Ctags · строки 172–175

```
174 Возвращает axis == axis4::x ? input.x_axis : (axis == axis4::y ? input.y_axis : (axis == axis4::z ? input.z_axis : input.w_axis))
```

<a id="sym-30665"></a>

## rtm::quat_from_matrix

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 180 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_from_matrix(matrix3x4f_arg0 input)
```

Возвращает результат rtm_impl::quat_from_matrix с аргументами input.x_axis, input.y_axis, input.z_axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–183

```
182 Возвращает rtm_impl::quat_from_matrix(input.x_axis, input.y_axis, input.z_axis)
```

<a id="sym-30666"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 189 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_mul(matrix3x4f_arg0 lhs,matrix3x4f_arg1 rhs)
```

Границы Ctags · строки 189–211

```
191 Объявляет — vector4f tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
192 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
193 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
194 Объявляет — vector4f x_axis = tmp;
196 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
197 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
198 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
199 Объявляет — vector4f y_axis = tmp;
201 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
202 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
203 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
204 Объявляет — vector4f z_axis = tmp;
206 Записывает в tmp значение vector_mul(vector_dup_x(lhs.w_axis), rhs.x_axis)
207 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.w_axis), rhs.y_axis, tmp)
208 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.w_axis), rhs.z_axis, tmp)
209 Объявляет — vector4f w_axis = vector_add(rhs.w_axis, tmp);
210 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30667"></a>

## rtm::matrix_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 217 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_mul_point3(vector4f_arg0 point,matrix3x4f_arg0 mtx)
```

Границы Ctags · строки 217–227

```
219 Объявляет — vector4f tmp0;
220 Объявляет — vector4f tmp1;
222 Записывает в tmp0 значение vector_mul(vector_dup_x(point), mtx.x_axis)
223 Записывает в tmp0 значение vector_mul_add(vector_dup_y(point), mtx.y_axis, tmp0)
224 Записывает в tmp1 значение vector_mul_add(vector_dup_z(point), mtx.z_axis, mtx.w_axis)
226 Возвращает vector_add(tmp0, tmp1)
```

<a id="sym-30668"></a>

## rtm::matrix_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 236 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_mul_vector3(vector4f_arg0 vec3,matrix3x4f_arg0 mtx)
```

Границы Ctags · строки 236–245

```
238 Объявляет — vector4f tmp;
240 Записывает в tmp значение vector_mul(vector_dup_x(vec3), mtx.x_axis)
241 Записывает в tmp значение vector_mul_add(vector_dup_y(vec3), mtx.y_axis, tmp)
242 Записывает в tmp значение vector_mul_add(vector_dup_z(vec3), mtx.z_axis, tmp)
244 Возвращает tmp
```

<a id="sym-30669"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 255 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix3x3f RTM_SIMD_CALL rtm::matrix_transpose(matrix3x4f_arg0 input)
```

Границы Ctags · строки 255–262

```
257 Объявляет — vector4f x_axis;
258 Объявляет — vector4f y_axis;
259 Объявляет — vector4f z_axis;
260 Вызывает RTM_MATRIXF_TRANSPOSE_3X3(input.x_axis, input.y_axis, input.z_axis, x_axis, y_axis, z_axis)
261 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30670"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 269 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_inverse(matrix3x4f_arg0 input)
```

Границы Ctags · строки 269–325

```
272 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
273 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
275 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
276 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
277 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
279 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
280 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
281 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
283 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
285 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
286 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
288 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
290 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
291 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
292 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
294 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
295 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
297 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
299 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
300 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
301 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
303 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
304 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
306 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
308 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
309 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
311 Объявляет — const scalarf det = vector_dot3(o00_o10_o20, input.x_axis);
312 Объявляет — const scalarf inv_det_s = scalar_reciprocal(det);
313 Объявляет — const vector4f inv_det = vector_set(inv_det_s);
315 Записывает в x_axis значение vector_mul(x_axis, inv_det)
316 Записывает в y_axis значение vector_mul(y_axis, inv_det)
317 Записывает в z_axis значение vector_mul(z_axis, inv_det)
320 Объявляет — const vector4f tmp0 = vector_mul(vector_dup_z(input.w_axis), z_axis);
321 Объявляет — const vector4f tmp1 = vector_mul_add(vector_dup_y(input.w_axis), y_axis, tmp0);
322 Объявляет — vector4f w_axis = vector_neg(vector_mul_add(vector_dup_x(input.w_axis), x_axis, tmp1));
324 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30671"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 332 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_inverse(matrix3x4f_arg0 input,matrix3x4f_arg1 fallback,float threshold=1.0E-8F)
```

Границы Ctags · строки 332–391

```
335 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
336 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
338 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
339 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
340 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
342 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
343 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
344 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
346 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
348 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
349 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
351 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
353 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
354 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
355 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
357 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
358 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
360 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
362 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
363 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
364 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
366 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
367 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
369 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
371 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
372 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
374 Объявляет — const scalarf det = vector_dot3(o00_o10_o20, input.x_axis);
375 Если (scalar_cast(scalar_abs(det)) < threshold)
376   Возвращает fallback
378 Объявляет — const scalarf inv_det_s = scalar_reciprocal(det);
379 Объявляет — const vector4f inv_det = vector_set(inv_det_s);
381 Записывает в x_axis значение vector_mul(x_axis, inv_det)
382 Записывает в y_axis значение vector_mul(y_axis, inv_det)
383 Записывает в z_axis значение vector_mul(z_axis, inv_det)
386 Объявляет — const vector4f tmp0 = vector_mul(vector_dup_z(input.w_axis), z_axis);
387 Объявляет — const vector4f tmp1 = vector_mul_add(vector_dup_y(input.w_axis), y_axis, tmp0);
388 Объявляет — vector4f w_axis = vector_neg(vector_mul_add(vector_dup_x(input.w_axis), x_axis, tmp1));
390 Возвращает matrix3x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30672"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 396 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_determinant(matrix3x4f_arg0 input)
```

Границы Ctags · строки 396–438

```
398 Объявляет — const vector4f v00_v01_v10_v11 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
399 Объявляет — const vector4f v02_v03_v12_v13 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
401 Объявляет — const vector4f v00_v10_v20_v22 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(v00_v01_v10_v11, input.z_axis);
402 Объявляет — const vector4f v01_v11_v21_v23 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(v00_v01_v10_v11, input.z_axis);
403 Объявляет — const vector4f v02_v12_v22_v22 = vector_mix<mix4::x, mix4::z, mix4::c, mix4::c>(v02_v03_v12_v13, input.z_axis);
405 Объявляет — const vector4f v11_v21_v01 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(v01_v11_v21_v23, input.x_axis);
406 Объявляет — const vector4f v22_v02_v12_v10 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::a>(v02_v12_v22_v22, input.y_axis);
407 Объявляет — const vector4f v11v22_v21v02_v01v12 = vector_mul(v11_v21_v01, v22_v02_v12_v10);
409 Объявляет — const vector4f v01_v02_v11_v12 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.x_axis, input.y_axis);
411 Объявляет — const vector4f v12_v01_v11 = vector_mix<mix4::w, mix4::x, mix4::b, mix4::c>(v01_v02_v11_v12, v01_v11_v21_v23);
412 Объявляет — const vector4f v21_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::b, mix4::c>(input.z_axis, v22_v02_v12_v10);
414 Объявляет — vector4f x_axis = vector_neg_mul_sub(v12_v01_v11, v21_v22_v02, v11v22_v21v02_v01v12);
416 Объявляет — const vector4f v20_v00_v10_v22 = vector_mix<mix4::z, mix4::x, mix4::d, mix4::a>(v00_v10_v20_v22, v22_v02_v12_v10);
417 Объявляет — const vector4f v12_v22_v02 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v02_v12_v22_v22, v21_v22_v02);
418 Объявляет — const vector4f v20v12_v00v22_v10v02 = vector_mul(v20_v00_v10_v22, v12_v22_v02);
420 Объявляет — const vector4f v10_v02_v00 = vector_mix<mix4::w, mix4::y, mix4::b, mix4::c>(v22_v02_v12_v10, v20_v00_v10_v22);
421 Объявляет — const vector4f v22_v20_v12 = vector_mix<mix4::w, mix4::x, mix4::a, mix4::c>(v20_v00_v10_v22, v12_v22_v02);
423 Объявляет — vector4f y_axis = vector_neg_mul_sub(v10_v02_v00, v22_v20_v12, v20v12_v00v22_v10v02);
425 Объявляет — const vector4f v10_v20_v00 = vector_mix<mix4::z, mix4::x, mix4::c, mix4::c>(v20_v00_v10_v22, v10_v02_v00);
426 Объявляет — const vector4f v21_v01_v11 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v11_v21_v01, v12_v01_v11);
427 Объявляет — const vector4f v10v21_v20v01_v00v11 = vector_mul(v10_v20_v00, v21_v01_v11);
429 Объявляет — const vector4f v20_v00_v01 = vector_mix<mix4::y, mix4::z, mix4::c, mix4::c>(v10_v20_v00, v11_v21_v01);
430 Объявляет — const vector4f v11_v21_v10 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::c>(v11_v21_v01, v10_v20_v00);
432 Объявляет — vector4f z_axis = vector_neg_mul_sub(v20_v00_v01, v11_v21_v10, v10v21_v20v01_v00v11);
434 Объявляет — const vector4f o00_o00_o10_o10 = vector_mix<mix4::x, mix4::x, mix4::a, mix4::a>(x_axis, y_axis);
435 Объявляет — const vector4f o00_o10_o20 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::a>(o00_o00_o10_o10, z_axis);
437 Возвращает vector_dot3(o00_o10_o20, input.x_axis)
```

<a id="sym-30673"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 446 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_minor(matrix3x4f_arg0 input,axis3 row,axis3 column)
```

Границы Ctags · строки 446–493

```
452 Объявляет — vector4f row0;
453 Объявляет — vector4f row1;
454 Если (row == axis3::x)
456   Записывает в row0 значение input.y_axis
457   Записывает в row1 значение input.z_axis
459 Иначе
459   Если (row == axis3::y)
461     Записывает в row0 значение input.x_axis
462     Записывает в row1 значение input.z_axis
464   Иначе
466     Записывает в row0 значение input.x_axis
467     Записывает в row1 значение input.y_axis
479 Объявляет — const vector4f column0 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row0, row0);
480 Объявляет — const vector4f column1 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row0, row0);
481 Объявляет — const vector4f column2 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(row1, row1);
482 Объявляет — const vector4f column3 = vector_mix<mix4::y, mix4::z, mix4::z, mix4::z>(row1, row1);
484 Объявляет — const vector4f determinants = vector_neg_mul_sub(column1, column2, vector_mul(column0, column3));
487 Если (column == axis3::x)
488   Возвращает vector_get_z(determinants)
489 Иначе
489   Если (column == axis3::y)
490     Возвращает vector_get_y(determinants)
491   Иначе
492     Возвращает vector_get_x(determinants)
```

<a id="sym-30674"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 502 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_cofactor(matrix3x4f_arg0 input)
```

Границы Ctags · строки 502–508

```
504 Объявляет — const vector4f x_axis = vector_cross3(input.y_axis, input.z_axis);
505 Объявляет — const vector4f y_axis = vector_cross3(input.z_axis, input.x_axis);
506 Объявляет — const vector4f z_axis = vector_cross3(input.x_axis, input.y_axis);
507 Возвращает matrix3x3f{ x_axis, y_axis, z_axis }
```

<a id="sym-30675"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 514 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x3f RTM_SIMD_CALL rtm::matrix_adjugate(matrix3x4f_arg0 input)
```

Границы Ctags · строки 514–517

```
516 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30676"></a>

## rtm::matrix_remove_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix3x4f.h, строка 527 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix3x4f RTM_SIMD_CALL rtm::matrix_remove_scale(matrix3x4f_arg0 input)
```

Границы Ctags · строки 527–535

```
529 Объявляет — matrix3x4f result;
530 Записывает в result.x_axis значение vector_normalize3(input.x_axis, input.x_axis)
531 Записывает в result.y_axis значение vector_normalize3(input.y_axis, input.y_axis)
532 Записывает в result.z_axis значение vector_normalize3(input.z_axis, input.z_axis)
533 Записывает в result.w_axis значение input.w_axis
534 Возвращает result
```

<a id="sym-30677"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 43 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE const vector4d & rtm::matrix_get_axis(const matrix4x4d & input,axis4 axis)
```

Границы Ctags · строки 43–46

```
45 Возвращает axis == axis4::x ? input.x_axis : (axis == axis4::y ? input.y_axis : (axis == axis4::z ? input.z_axis : input.w_axis))
```

<a id="sym-30678"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 52 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4d RTM_SIMD_CALL rtm::matrix_mul(const matrix4x4d & lhs,const matrix4x4d & rhs)
```

Границы Ctags · строки 52–74

```
54 Объявляет — vector4d tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
55 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
56 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
57 Объявляет — vector4d x_axis = tmp;
59 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
60 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
61 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
62 Объявляет — vector4d y_axis = tmp;
64 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
65 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
66 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
67 Объявляет — vector4d z_axis = tmp;
69 Записывает в tmp значение vector_mul(vector_dup_x(lhs.w_axis), rhs.x_axis)
70 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.w_axis), rhs.y_axis, tmp)
71 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.w_axis), rhs.z_axis, tmp)
72 Объявляет — vector4d w_axis = vector_add(rhs.w_axis, tmp);
73 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30679"></a>

## rtm::matrix_mul_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 80 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d RTM_SIMD_CALL rtm::matrix_mul_vector(const vector4d & vec4,const matrix4x4d & mtx)
```

Границы Ctags · строки 80–90

```
82 Объявляет — vector4d tmp;
84 Записывает в tmp значение vector_mul(vector_dup_x(vec4), mtx.x_axis)
85 Записывает в tmp значение vector_mul_add(vector_dup_y(vec4), mtx.y_axis, tmp)
86 Записывает в tmp значение vector_mul_add(vector_dup_z(vec4), mtx.z_axis, tmp)
87 Записывает в tmp значение vector_mul_add(vector_dup_w(vec4), mtx.w_axis, tmp)
89 Возвращает tmp
```

<a id="sym-30680"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix4x4d RTM_SIMD_CALL rtm::matrix_transpose(const matrix4x4d & input)
```

Границы Ctags · строки 95–107

```
97 Объявляет — vector4d tmp0 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.x_axis, input.y_axis);
98 Объявляет — vector4d tmp1 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.x_axis, input.y_axis);
99 Объявляет — vector4d tmp2 = vector_mix<mix4::x, mix4::y, mix4::a, mix4::b>(input.z_axis, input.w_axis);
100 Объявляет — vector4d tmp3 = vector_mix<mix4::z, mix4::w, mix4::c, mix4::d>(input.z_axis, input.w_axis);
102 Объявляет — vector4d x_axis = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(tmp0, tmp2);
103 Объявляет — vector4d y_axis = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(tmp0, tmp2);
104 Объявляет — vector4d z_axis = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(tmp1, tmp3);
105 Объявляет — vector4d w_axis = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(tmp1, tmp3);
106 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30681"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 114 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4d RTM_SIMD_CALL rtm::matrix_inverse(const matrix4x4d & input)
```

Границы Ctags · строки 114–201

```
116 Объявляет — matrix4x4d input_transposed = matrix_transpose(input);
118 Объявляет — vector4d v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
119 Объявляет — vector4d v01 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.x_axis, input_transposed.x_axis);
120 Объявляет — vector4d v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
121 Объявляет — vector4d v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
122 Объявляет — vector4d v11 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.y_axis, input_transposed.y_axis);
123 Объявляет — vector4d v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
125 Объявляет — vector4d d0 = vector_mul(v00, v10);
126 Объявляет — vector4d d1 = vector_mul(v01, v11);
127 Объявляет — vector4d d2 = vector_mul(v02, v12);
129 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
130 Записывает в v01 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.x_axis, input_transposed.x_axis)
131 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
132 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
133 Записывает в v11 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
134 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
136 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
137 Записывает в d1 значение vector_neg_mul_sub(v01, v11, d1)
138 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
140 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
141 Записывает в v01 значение vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.x_axis, input_transposed.x_axis)
142 Записывает в v02 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
143 Объявляет — vector4d v03 = vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.z_axis, input_transposed.z_axis);
144 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
145 Записывает в v11 значение vector_mix<mix4::w, mix4::b, mix4::y, mix4::z>(d0, d2)
146 Записывает в v12 значение vector_mix<mix4::d, mix4::y, mix4::w, mix4::x>(d1, d2)
147 Объявляет — vector4d v13 = vector_mix<mix4::w, mix4::d, mix4::y, mix4::z>(d1, d2);
149 Объявляет — vector4d c0 = vector_mul(v00, v10);
150 Объявляет — vector4d c2 = vector_mul(v01, v11);
151 Объявляет — vector4d c4 = vector_mul(v02, v12);
152 Объявляет — vector4d c6 = vector_mul(v03, v13);
154 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
155 Записывает в v01 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.x_axis, input_transposed.x_axis)
156 Записывает в v02 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.w_axis, input_transposed.w_axis)
157 Записывает в v03 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.z_axis, input_transposed.z_axis)
158 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
159 Записывает в v11 значение vector_mix<mix4::z, mix4::y, mix4::a, mix4::x>(d0, d2)
160 Записывает в v12 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::c>(d1, d2)
161 Записывает в v13 значение vector_mix<mix4::z, mix4::y, mix4::c, mix4::x>(d1, d2)
163 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
164 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
165 Записывает в c4 значение vector_neg_mul_sub(v02, v12, c4)
166 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
168 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
169 Записывает в v01 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.x_axis, input_transposed.x_axis)
170 Записывает в v02 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.w_axis, input_transposed.w_axis)
171 Записывает в v03 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.z_axis, input_transposed.z_axis)
172 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
173 Записывает в v11 значение vector_mix<mix4::b, mix4::x, mix4::w, mix4::a>(d0, d2)
174 Записывает в v12 значение vector_mix<mix4::z, mix4::d, mix4::c, mix4::z>(d1, d2)
175 Записывает в v13 значение vector_mix<mix4::d, mix4::x, mix4::w, mix4::c>(d1, d2)
177 Объявляет — vector4d c1 = vector_neg_mul_sub(v00, v10, c0);
178 Записывает в c0 значение vector_mul_add(v00, v10, c0)
179 Объявляет — vector4d c3 = vector_mul_add(v01, v11, c2);
180 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
181 Объявляет — vector4d c5 = vector_neg_mul_sub(v02, v12, c4);
182 Записывает в c4 значение vector_mul_add(v02, v12, c4)
183 Объявляет — vector4d c7 = vector_mul_add(v03, v13, c6);
184 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
186 Объявляет — vector4d x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
187 Объявляет — vector4d y_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c2, c3);
188 Объявляет — vector4d z_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c4, c5);
189 Объявляет — vector4d w_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c6, c7);
191 Объявляет — const scalard det = vector_dot(x_axis, input_transposed.x_axis);
192 Объявляет — const scalard inv_det_s = scalar_reciprocal(det);
193 Объявляет — vector4d inv_det = vector_set(inv_det_s);
195 Записывает в x_axis значение vector_mul(x_axis, inv_det)
196 Записывает в y_axis значение vector_mul(y_axis, inv_det)
197 Записывает в z_axis значение vector_mul(z_axis, inv_det)
198 Записывает в w_axis значение vector_mul(w_axis, inv_det)
200 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30682"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 208 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4d RTM_SIMD_CALL rtm::matrix_inverse(const matrix4x4d & input,const matrix4x4d & fallback,double threshold=1.0E-8)
```

Границы Ctags · строки 208–298

```
210 Объявляет — matrix4x4d input_transposed = matrix_transpose(input);
212 Объявляет — vector4d v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
213 Объявляет — vector4d v01 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.x_axis, input_transposed.x_axis);
214 Объявляет — vector4d v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
215 Объявляет — vector4d v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
216 Объявляет — vector4d v11 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.y_axis, input_transposed.y_axis);
217 Объявляет — vector4d v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
219 Объявляет — vector4d d0 = vector_mul(v00, v10);
220 Объявляет — vector4d d1 = vector_mul(v01, v11);
221 Объявляет — vector4d d2 = vector_mul(v02, v12);
223 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
224 Записывает в v01 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.x_axis, input_transposed.x_axis)
225 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
226 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
227 Записывает в v11 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
228 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
230 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
231 Записывает в d1 значение vector_neg_mul_sub(v01, v11, d1)
232 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
234 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
235 Записывает в v01 значение vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.x_axis, input_transposed.x_axis)
236 Записывает в v02 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
237 Объявляет — vector4d v03 = vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.z_axis, input_transposed.z_axis);
238 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
239 Записывает в v11 значение vector_mix<mix4::w, mix4::b, mix4::y, mix4::z>(d0, d2)
240 Записывает в v12 значение vector_mix<mix4::d, mix4::y, mix4::w, mix4::x>(d1, d2)
241 Объявляет — vector4d v13 = vector_mix<mix4::w, mix4::d, mix4::y, mix4::z>(d1, d2);
243 Объявляет — vector4d c0 = vector_mul(v00, v10);
244 Объявляет — vector4d c2 = vector_mul(v01, v11);
245 Объявляет — vector4d c4 = vector_mul(v02, v12);
246 Объявляет — vector4d c6 = vector_mul(v03, v13);
248 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
249 Записывает в v01 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.x_axis, input_transposed.x_axis)
250 Записывает в v02 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.w_axis, input_transposed.w_axis)
251 Записывает в v03 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.z_axis, input_transposed.z_axis)
252 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
253 Записывает в v11 значение vector_mix<mix4::z, mix4::y, mix4::a, mix4::x>(d0, d2)
254 Записывает в v12 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::c>(d1, d2)
255 Записывает в v13 значение vector_mix<mix4::z, mix4::y, mix4::c, mix4::x>(d1, d2)
257 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
258 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
259 Записывает в c4 значение vector_neg_mul_sub(v02, v12, c4)
260 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
262 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
263 Записывает в v01 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.x_axis, input_transposed.x_axis)
264 Записывает в v02 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.w_axis, input_transposed.w_axis)
265 Записывает в v03 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.z_axis, input_transposed.z_axis)
266 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
267 Записывает в v11 значение vector_mix<mix4::b, mix4::x, mix4::w, mix4::a>(d0, d2)
268 Записывает в v12 значение vector_mix<mix4::z, mix4::d, mix4::c, mix4::z>(d1, d2)
269 Записывает в v13 значение vector_mix<mix4::d, mix4::x, mix4::w, mix4::c>(d1, d2)
271 Объявляет — vector4d c1 = vector_neg_mul_sub(v00, v10, c0);
272 Записывает в c0 значение vector_mul_add(v00, v10, c0)
273 Объявляет — vector4d c3 = vector_mul_add(v01, v11, c2);
274 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
275 Объявляет — vector4d c5 = vector_neg_mul_sub(v02, v12, c4);
276 Записывает в c4 значение vector_mul_add(v02, v12, c4)
277 Объявляет — vector4d c7 = vector_mul_add(v03, v13, c6);
278 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
280 Объявляет — vector4d x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
281 Объявляет — vector4d y_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c2, c3);
282 Объявляет — vector4d z_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c4, c5);
283 Объявляет — vector4d w_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c6, c7);
285 Объявляет — scalard det = vector_dot(x_axis, input_transposed.x_axis);
286 Если (scalar_cast(scalar_abs(det)) < threshold)
287   Возвращает fallback
289 Объявляет — scalard inv_det_s = scalar_reciprocal(det);
290 Объявляет — vector4d inv_det = vector_set(inv_det_s);
292 Записывает в x_axis значение vector_mul(x_axis, inv_det)
293 Записывает в y_axis значение vector_mul(y_axis, inv_det)
294 Записывает в z_axis значение vector_mul(z_axis, inv_det)
295 Записывает в w_axis значение vector_mul(w_axis, inv_det)
297 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30683"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 303 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::matrix_determinant(const matrix4x4d & input)
```

Границы Ctags · строки 303–375

```
305 Объявляет — matrix4x4d input_transposed = matrix_transpose(input);
307 Объявляет — vector4d v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
308 Объявляет — vector4d v01 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.x_axis, input_transposed.x_axis);
309 Объявляет — vector4d v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
310 Объявляет — vector4d v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
311 Объявляет — vector4d v11 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.y_axis, input_transposed.y_axis);
312 Объявляет — vector4d v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
314 Объявляет — vector4d d0 = vector_mul(v00, v10);
315 Объявляет — vector4d d1 = vector_mul(v01, v11);
316 Объявляет — vector4d d2 = vector_mul(v02, v12);
318 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
319 Записывает в v01 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.x_axis, input_transposed.x_axis)
320 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
321 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
322 Записывает в v11 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
323 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
325 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
326 Записывает в d1 значение vector_neg_mul_sub(v01, v11, d1)
327 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
329 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
330 Записывает в v01 значение vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.x_axis, input_transposed.x_axis)
331 Записывает в v02 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
332 Объявляет — vector4d v03 = vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.z_axis, input_transposed.z_axis);
333 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
334 Записывает в v11 значение vector_mix<mix4::w, mix4::b, mix4::y, mix4::z>(d0, d2)
335 Записывает в v12 значение vector_mix<mix4::d, mix4::y, mix4::w, mix4::x>(d1, d2)
336 Объявляет — vector4d v13 = vector_mix<mix4::w, mix4::d, mix4::y, mix4::z>(d1, d2);
338 Объявляет — vector4d c0 = vector_mul(v00, v10);
339 Объявляет — vector4d c2 = vector_mul(v01, v11);
340 Объявляет — vector4d c4 = vector_mul(v02, v12);
341 Объявляет — vector4d c6 = vector_mul(v03, v13);
343 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
344 Записывает в v01 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.x_axis, input_transposed.x_axis)
345 Записывает в v02 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.w_axis, input_transposed.w_axis)
346 Записывает в v03 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.z_axis, input_transposed.z_axis)
347 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
348 Записывает в v11 значение vector_mix<mix4::z, mix4::y, mix4::a, mix4::x>(d0, d2)
349 Записывает в v12 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::c>(d1, d2)
350 Записывает в v13 значение vector_mix<mix4::z, mix4::y, mix4::c, mix4::x>(d1, d2)
352 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
353 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
354 Записывает в c4 значение vector_neg_mul_sub(v02, v12, c4)
355 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
357 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
358 Записывает в v01 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.x_axis, input_transposed.x_axis)
359 Записывает в v02 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.w_axis, input_transposed.w_axis)
360 Записывает в v03 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.z_axis, input_transposed.z_axis)
361 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
362 Записывает в v11 значение vector_mix<mix4::b, mix4::x, mix4::w, mix4::a>(d0, d2)
363 Записывает в v12 значение vector_mix<mix4::z, mix4::d, mix4::c, mix4::z>(d1, d2)
364 Записывает в v13 значение vector_mix<mix4::d, mix4::x, mix4::w, mix4::c>(d1, d2)
366 Объявляет — vector4d c1 = vector_neg_mul_sub(v00, v10, c0);
367 Записывает в c0 значение vector_mul_add(v00, v10, c0)
368 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
369 Записывает в c4 значение vector_mul_add(v02, v12, c4)
370 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
372 Объявляет — vector4d x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
374 Возвращает vector_dot(x_axis, input_transposed.x_axis)
```

<a id="sym-30684"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 383 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::matrix_minor(const matrix4x4d & input,axis4 row,axis4 column)
```

Границы Ctags · строки 383–441

```
385 Объявляет — vector4d row0;
386 Объявляет — vector4d row1;
387 Объявляет — vector4d row2;
390 Если (row == axis4::x)
392   Записывает в row0 значение input.y_axis
393   Записывает в row1 значение input.z_axis
394   Записывает в row2 значение input.w_axis
396 Иначе
396   Если (row == axis4::y)
398     Записывает в row0 значение input.x_axis
399     Записывает в row1 значение input.z_axis
400     Записывает в row2 значение input.w_axis
402   Иначе
402     Если (row == axis4::z)
404       Записывает в row0 значение input.x_axis
405       Записывает в row1 значение input.y_axis
406       Записывает в row2 значение input.w_axis
408     Иначе
410       Записывает в row0 значение input.x_axis
411       Записывает в row1 значение input.y_axis
412       Записывает в row2 значение input.z_axis
416 Если (column == axis4::x)
418   Записывает в row0 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row0, row0)
419   Записывает в row1 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row1, row1)
420   Записывает в row2 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row2, row2)
422 Иначе
422   Если (column == axis4::y)
424     Записывает в row0 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row0, row0)
425     Записывает в row1 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row1, row1)
426     Записывает в row2 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row2, row2)
428   Иначе
428     Если (column == axis4::z)
430       Записывает в row0 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row0, row0)
431       Записывает в row1 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row1, row1)
432       Записывает в row2 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row2, row2)
434     Иначе
439 Объявляет — const matrix3x3d mtx = matrix_set(row0, row1, row2);
440 Возвращает matrix_determinant(mtx)
```

<a id="sym-30685"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 447 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4d RTM_SIMD_CALL rtm::matrix_cofactor(const matrix4x4d & input)
```

Границы Ctags · строки 447–477

```
449 Объявляет — const scalard minor_xx = matrix_minor(input, axis4::x, axis4::x);
450 Объявляет — const scalard minor_xy = matrix_minor(input, axis4::x, axis4::y);
451 Объявляет — const scalard minor_xz = matrix_minor(input, axis4::x, axis4::z);
452 Объявляет — const scalard minor_xw = matrix_minor(input, axis4::x, axis4::w);
454 Объявляет — const scalard minor_yx = matrix_minor(input, axis4::y, axis4::x);
455 Объявляет — const scalard minor_yy = matrix_minor(input, axis4::y, axis4::y);
456 Объявляет — const scalard minor_yz = matrix_minor(input, axis4::y, axis4::z);
457 Объявляет — const scalard minor_yw = matrix_minor(input, axis4::y, axis4::w);
459 Объявляет — const scalard minor_zx = matrix_minor(input, axis4::z, axis4::x);
460 Объявляет — const scalard minor_zy = matrix_minor(input, axis4::z, axis4::y);
461 Объявляет — const scalard minor_zz = matrix_minor(input, axis4::z, axis4::z);
462 Объявляет — const scalard minor_zw = matrix_minor(input, axis4::z, axis4::w);
464 Объявляет — const scalard minor_wx = matrix_minor(input, axis4::w, axis4::x);
465 Объявляет — const scalard minor_wy = matrix_minor(input, axis4::w, axis4::y);
466 Объявляет — const scalard minor_wz = matrix_minor(input, axis4::w, axis4::z);
467 Объявляет — const scalard minor_ww = matrix_minor(input, axis4::w, axis4::w);
469 Объявляет — const vector4d xz_axis_signs = vector_set(1.0, -1.0, 1.0, -1.0);
470 Объявляет — const vector4d yw_axis_signs = vector_set(-1.0, 1.0, -1.0, 1.0);
472 Объявляет — const vector4d x_axis = vector_mul(vector_set(minor_xx, minor_xy, minor_xz, minor_xw), xz_axis_signs);
473 Объявляет — const vector4d y_axis = vector_mul(vector_set(minor_yx, minor_yy, minor_yz, minor_yw), yw_axis_signs);
474 Объявляет — const vector4d z_axis = vector_mul(vector_set(minor_zx, minor_zy, minor_zz, minor_zw), xz_axis_signs);
475 Объявляет — const vector4d w_axis = vector_mul(vector_set(minor_wx, minor_wy, minor_wz, minor_ww), yw_axis_signs);
476 Возвращает matrix4x4d{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30686"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4d.h, строка 483 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4d RTM_SIMD_CALL rtm::matrix_adjugate(const matrix4x4d & input)
```

Границы Ctags · строки 483–486

```
485 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30687"></a>

## rtm::matrix_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 44 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_get_axis(matrix4x4f_arg0 input,axis4 axis)
```

Границы Ctags · строки 44–47

```
46 Возвращает axis == axis4::x ? input.x_axis : (axis == axis4::y ? input.y_axis : (axis == axis4::z ? input.z_axis : input.w_axis))
```

<a id="sym-30688"></a>

## rtm::matrix_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 53 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4f RTM_SIMD_CALL rtm::matrix_mul(matrix4x4f_arg0 lhs,matrix4x4f_arg1 rhs)
```

Границы Ctags · строки 53–75

```
55 Объявляет — vector4f tmp = vector_mul(vector_dup_x(lhs.x_axis), rhs.x_axis);
56 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.x_axis), rhs.y_axis, tmp)
57 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.x_axis), rhs.z_axis, tmp)
58 Объявляет — vector4f x_axis = tmp;
60 Записывает в tmp значение vector_mul(vector_dup_x(lhs.y_axis), rhs.x_axis)
61 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.y_axis), rhs.y_axis, tmp)
62 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.y_axis), rhs.z_axis, tmp)
63 Объявляет — vector4f y_axis = tmp;
65 Записывает в tmp значение vector_mul(vector_dup_x(lhs.z_axis), rhs.x_axis)
66 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.z_axis), rhs.y_axis, tmp)
67 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.z_axis), rhs.z_axis, tmp)
68 Объявляет — vector4f z_axis = tmp;
70 Записывает в tmp значение vector_mul(vector_dup_x(lhs.w_axis), rhs.x_axis)
71 Записывает в tmp значение vector_mul_add(vector_dup_y(lhs.w_axis), rhs.y_axis, tmp)
72 Записывает в tmp значение vector_mul_add(vector_dup_z(lhs.w_axis), rhs.z_axis, tmp)
73 Объявляет — vector4f w_axis = vector_add(rhs.w_axis, tmp);
74 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30689"></a>

## rtm::matrix_mul_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 81 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::matrix_mul_vector(vector4f_arg0 vec4,matrix4x4f_arg0 mtx)
```

Границы Ctags · строки 81–91

```
83 Объявляет — vector4f tmp;
85 Записывает в tmp значение vector_mul(vector_dup_x(vec4), mtx.x_axis)
86 Записывает в tmp значение vector_mul_add(vector_dup_y(vec4), mtx.y_axis, tmp)
87 Записывает в tmp значение vector_mul_add(vector_dup_z(vec4), mtx.z_axis, tmp)
88 Записывает в tmp значение vector_mul_add(vector_dup_w(vec4), mtx.w_axis, tmp)
90 Возвращает tmp
```

<a id="sym-30690"></a>

## rtm::matrix_transpose

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 96 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE matrix4x4f RTM_SIMD_CALL rtm::matrix_transpose(matrix4x4f_arg0 input)
```

Границы Ctags · строки 96–104

```
98 Объявляет — vector4f x_axis;
99 Объявляет — vector4f y_axis;
100 Объявляет — vector4f z_axis;
101 Объявляет — vector4f w_axis;
102 Вызывает RTM_MATRIXF_TRANSPOSE_4X4(input.x_axis, input.y_axis, input.z_axis, input.w_axis, x_axis, y_axis, z_axis, w_axis)
103 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30691"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 111 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4f RTM_SIMD_CALL rtm::matrix_inverse(matrix4x4f_arg0 input)
```

Границы Ctags · строки 111–198

```
113 Объявляет — matrix4x4f input_transposed = matrix_transpose(input);
115 Объявляет — vector4f v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
116 Объявляет — vector4f v01 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.x_axis, input_transposed.x_axis);
117 Объявляет — vector4f v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
118 Объявляет — vector4f v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
119 Объявляет — vector4f v11 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.y_axis, input_transposed.y_axis);
120 Объявляет — vector4f v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
122 Объявляет — vector4f d0 = vector_mul(v00, v10);
123 Объявляет — vector4f d1 = vector_mul(v01, v11);
124 Объявляет — vector4f d2 = vector_mul(v02, v12);
126 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
127 Записывает в v01 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.x_axis, input_transposed.x_axis)
128 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
129 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
130 Записывает в v11 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
131 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
133 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
134 Записывает в d1 значение vector_neg_mul_sub(v01, v11, d1)
135 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
137 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
138 Записывает в v01 значение vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.x_axis, input_transposed.x_axis)
139 Записывает в v02 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
140 Объявляет — vector4f v03 = vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.z_axis, input_transposed.z_axis);
141 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
142 Записывает в v11 значение vector_mix<mix4::w, mix4::b, mix4::y, mix4::z>(d0, d2)
143 Записывает в v12 значение vector_mix<mix4::d, mix4::y, mix4::w, mix4::x>(d1, d2)
144 Объявляет — vector4f v13 = vector_mix<mix4::w, mix4::d, mix4::y, mix4::z>(d1, d2);
146 Объявляет — vector4f c0 = vector_mul(v00, v10);
147 Объявляет — vector4f c2 = vector_mul(v01, v11);
148 Объявляет — vector4f c4 = vector_mul(v02, v12);
149 Объявляет — vector4f c6 = vector_mul(v03, v13);
151 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
152 Записывает в v01 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.x_axis, input_transposed.x_axis)
153 Записывает в v02 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.w_axis, input_transposed.w_axis)
154 Записывает в v03 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.z_axis, input_transposed.z_axis)
155 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
156 Записывает в v11 значение vector_mix<mix4::z, mix4::y, mix4::a, mix4::x>(d0, d2)
157 Записывает в v12 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::c>(d1, d2)
158 Записывает в v13 значение vector_mix<mix4::z, mix4::y, mix4::c, mix4::x>(d1, d2)
160 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
161 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
162 Записывает в c4 значение vector_neg_mul_sub(v02, v12, c4)
163 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
165 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
166 Записывает в v01 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.x_axis, input_transposed.x_axis)
167 Записывает в v02 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.w_axis, input_transposed.w_axis)
168 Записывает в v03 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.z_axis, input_transposed.z_axis)
169 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
170 Записывает в v11 значение vector_mix<mix4::b, mix4::x, mix4::w, mix4::a>(d0, d2)
171 Записывает в v12 значение vector_mix<mix4::z, mix4::d, mix4::c, mix4::z>(d1, d2)
172 Записывает в v13 значение vector_mix<mix4::d, mix4::x, mix4::w, mix4::c>(d1, d2)
174 Объявляет — vector4f c1 = vector_neg_mul_sub(v00, v10, c0);
175 Записывает в c0 значение vector_mul_add(v00, v10, c0)
176 Объявляет — vector4f c3 = vector_mul_add(v01, v11, c2);
177 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
178 Объявляет — vector4f c5 = vector_neg_mul_sub(v02, v12, c4);
179 Записывает в c4 значение vector_mul_add(v02, v12, c4)
180 Объявляет — vector4f c7 = vector_mul_add(v03, v13, c6);
181 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
183 Объявляет — vector4f x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
184 Объявляет — vector4f y_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c2, c3);
185 Объявляет — vector4f z_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c4, c5);
186 Объявляет — vector4f w_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c6, c7);
188 Объявляет — const scalarf det = vector_dot(x_axis, input_transposed.x_axis);
189 Объявляет — const scalarf inv_det_s = scalar_reciprocal(det);
190 Объявляет — const vector4f inv_det = vector_set(inv_det_s);
192 Записывает в x_axis значение vector_mul(x_axis, inv_det)
193 Записывает в y_axis значение vector_mul(y_axis, inv_det)
194 Записывает в z_axis значение vector_mul(z_axis, inv_det)
195 Записывает в w_axis значение vector_mul(w_axis, inv_det)
197 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30692"></a>

## rtm::matrix_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 205 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4f RTM_SIMD_CALL rtm::matrix_inverse(matrix4x4f_arg0 input,matrix4x4f_arg1 fallback,float threshold=1.0E-8F)
```

Границы Ctags · строки 205–295

```
207 Объявляет — matrix4x4f input_transposed = matrix_transpose(input);
209 Объявляет — vector4f v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
210 Объявляет — vector4f v01 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.x_axis, input_transposed.x_axis);
211 Объявляет — vector4f v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
212 Объявляет — vector4f v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
213 Объявляет — vector4f v11 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.y_axis, input_transposed.y_axis);
214 Объявляет — vector4f v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
216 Объявляет — vector4f d0 = vector_mul(v00, v10);
217 Объявляет — vector4f d1 = vector_mul(v01, v11);
218 Объявляет — vector4f d2 = vector_mul(v02, v12);
220 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
221 Записывает в v01 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.x_axis, input_transposed.x_axis)
222 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
223 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
224 Записывает в v11 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
225 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
227 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
228 Записывает в d1 значение vector_neg_mul_sub(v01, v11, d1)
229 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
231 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
232 Записывает в v01 значение vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.x_axis, input_transposed.x_axis)
233 Записывает в v02 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
234 Объявляет — vector4f v03 = vector_mix<mix4::z, mix4::x, mix4::y, mix4::x>(input_transposed.z_axis, input_transposed.z_axis);
235 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
236 Записывает в v11 значение vector_mix<mix4::w, mix4::b, mix4::y, mix4::z>(d0, d2)
237 Записывает в v12 значение vector_mix<mix4::d, mix4::y, mix4::w, mix4::x>(d1, d2)
238 Объявляет — vector4f v13 = vector_mix<mix4::w, mix4::d, mix4::y, mix4::z>(d1, d2);
240 Объявляет — vector4f c0 = vector_mul(v00, v10);
241 Объявляет — vector4f c2 = vector_mul(v01, v11);
242 Объявляет — vector4f c4 = vector_mul(v02, v12);
243 Объявляет — vector4f c6 = vector_mul(v03, v13);
245 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
246 Записывает в v01 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.x_axis, input_transposed.x_axis)
247 Записывает в v02 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.w_axis, input_transposed.w_axis)
248 Записывает в v03 значение vector_mix<mix4::w, mix4::z, mix4::w, mix4::y>(input_transposed.z_axis, input_transposed.z_axis)
249 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
250 Записывает в v11 значение vector_mix<mix4::z, mix4::y, mix4::a, mix4::x>(d0, d2)
251 Записывает в v12 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::c>(d1, d2)
252 Записывает в v13 значение vector_mix<mix4::z, mix4::y, mix4::c, mix4::x>(d1, d2)
254 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
255 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
256 Записывает в c4 значение vector_neg_mul_sub(v02, v12, c4)
257 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
259 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
260 Записывает в v01 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.x_axis, input_transposed.x_axis)
261 Записывает в v02 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.w_axis, input_transposed.w_axis)
262 Записывает в v03 значение vector_mix<mix4::y, mix4::w, mix4::x, mix4::z>(input_transposed.z_axis, input_transposed.z_axis)
263 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
264 Записывает в v11 значение vector_mix<mix4::b, mix4::x, mix4::w, mix4::a>(d0, d2)
265 Записывает в v12 значение vector_mix<mix4::z, mix4::d, mix4::c, mix4::z>(d1, d2)
266 Записывает в v13 значение vector_mix<mix4::d, mix4::x, mix4::w, mix4::c>(d1, d2)
268 Объявляет — vector4f c1 = vector_neg_mul_sub(v00, v10, c0);
269 Записывает в c0 значение vector_mul_add(v00, v10, c0)
270 Объявляет — vector4f c3 = vector_mul_add(v01, v11, c2);
271 Записывает в c2 значение vector_neg_mul_sub(v01, v11, c2)
272 Объявляет — vector4f c5 = vector_neg_mul_sub(v02, v12, c4);
273 Записывает в c4 значение vector_mul_add(v02, v12, c4)
274 Объявляет — vector4f c7 = vector_mul_add(v03, v13, c6);
275 Записывает в c6 значение vector_neg_mul_sub(v03, v13, c6)
277 Объявляет — vector4f x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
278 Объявляет — vector4f y_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c2, c3);
279 Объявляет — vector4f z_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c4, c5);
280 Объявляет — vector4f w_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c6, c7);
282 Объявляет — const scalarf det = vector_dot(x_axis, input_transposed.x_axis);
283 Если (scalar_cast(scalar_abs(det)) < threshold)
284   Возвращает fallback
286 Объявляет — const scalarf inv_det_s = scalar_reciprocal(det);
287 Объявляет — const vector4f inv_det = vector_set(inv_det_s);
289 Записывает в x_axis значение vector_mul(x_axis, inv_det)
290 Записывает в y_axis значение vector_mul(y_axis, inv_det)
291 Записывает в z_axis значение vector_mul(z_axis, inv_det)
292 Записывает в w_axis значение vector_mul(w_axis, inv_det)
294 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30693"></a>

## rtm::matrix_determinant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 300 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_determinant(matrix4x4f_arg0 input)
```

Границы Ctags · строки 300–339

```
302 Объявляет — matrix4x4f input_transposed = matrix_transpose(input);
304 Объявляет — vector4f v00 = vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.z_axis, input_transposed.z_axis);
305 Объявляет — vector4f v02 = vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.z_axis, input_transposed.x_axis);
306 Объявляет — vector4f v10 = vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.w_axis, input_transposed.w_axis);
307 Объявляет — vector4f v12 = vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.w_axis, input_transposed.y_axis);
309 Объявляет — vector4f d0 = vector_mul(v00, v10);
310 Объявляет — vector4f d2 = vector_mul(v02, v12);
312 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::z, mix4::w>(input_transposed.z_axis, input_transposed.z_axis)
313 Записывает в v02 значение vector_mix<mix4::y, mix4::w, mix4::b, mix4::d>(input_transposed.z_axis, input_transposed.x_axis)
314 Записывает в v10 значение vector_mix<mix4::x, mix4::x, mix4::y, mix4::y>(input_transposed.w_axis, input_transposed.w_axis)
315 Записывает в v12 значение vector_mix<mix4::x, mix4::z, mix4::a, mix4::c>(input_transposed.w_axis, input_transposed.y_axis)
317 Записывает в d0 значение vector_neg_mul_sub(v00, v10, d0)
318 Записывает в d2 значение vector_neg_mul_sub(v02, v12, d2)
320 Записывает в v00 значение vector_mix<mix4::y, mix4::z, mix4::x, mix4::y>(input_transposed.y_axis, input_transposed.y_axis)
321 Записывает в v10 значение vector_mix<mix4::b, mix4::y, mix4::w, mix4::x>(d0, d2)
323 Объявляет — vector4f c0 = vector_mul(v00, v10);
325 Записывает в v00 значение vector_mix<mix4::z, mix4::w, mix4::y, mix4::z>(input_transposed.y_axis, input_transposed.y_axis)
326 Записывает в v10 значение vector_mix<mix4::w, mix4::x, mix4::y, mix4::a>(d0, d2)
328 Записывает в c0 значение vector_neg_mul_sub(v00, v10, c0)
330 Записывает в v00 значение vector_mix<mix4::w, mix4::x, mix4::w, mix4::x>(input_transposed.y_axis, input_transposed.y_axis)
331 Записывает в v10 значение vector_mix<mix4::z, mix4::b, mix4::a, mix4::z>(d0, d2)
333 Объявляет — vector4f c1 = vector_neg_mul_sub(v00, v10, c0);
334 Записывает в c0 значение vector_mul_add(v00, v10, c0)
336 Объявляет — vector4f x_axis = vector_mix<mix4::x, mix4::b, mix4::z, mix4::d>(c0, c1);
338 Возвращает vector_dot(x_axis, input_transposed.x_axis)
```

<a id="sym-30694"></a>

## rtm::matrix_minor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 347 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalarf RTM_SIMD_CALL rtm::matrix_minor(matrix4x4f_arg0 input,axis4 row,axis4 column)
```

Границы Ctags · строки 347–405

```
349 Объявляет — vector4f row0;
350 Объявляет — vector4f row1;
351 Объявляет — vector4f row2;
354 Если (row == axis4::x)
356   Записывает в row0 значение input.y_axis
357   Записывает в row1 значение input.z_axis
358   Записывает в row2 значение input.w_axis
360 Иначе
360   Если (row == axis4::y)
362     Записывает в row0 значение input.x_axis
363     Записывает в row1 значение input.z_axis
364     Записывает в row2 значение input.w_axis
366   Иначе
366     Если (row == axis4::z)
368       Записывает в row0 значение input.x_axis
369       Записывает в row1 значение input.y_axis
370       Записывает в row2 значение input.w_axis
372     Иначе
374       Записывает в row0 значение input.x_axis
375       Записывает в row1 значение input.y_axis
376       Записывает в row2 значение input.z_axis
380 Если (column == axis4::x)
382   Записывает в row0 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row0, row0)
383   Записывает в row1 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row1, row1)
384   Записывает в row2 значение vector_mix<mix4::y, mix4::z, mix4::w, mix4::w>(row2, row2)
386 Иначе
386   Если (column == axis4::y)
388     Записывает в row0 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row0, row0)
389     Записывает в row1 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row1, row1)
390     Записывает в row2 значение vector_mix<mix4::x, mix4::z, mix4::w, mix4::w>(row2, row2)
392   Иначе
392     Если (column == axis4::z)
394       Записывает в row0 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row0, row0)
395       Записывает в row1 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row1, row1)
396       Записывает в row2 значение vector_mix<mix4::x, mix4::y, mix4::w, mix4::w>(row2, row2)
398     Иначе
403 Объявляет — const matrix3x3f mtx = matrix_set(row0, row1, row2);
404 Возвращает matrix_determinant(mtx)
```

<a id="sym-30695"></a>

## rtm::matrix_cofactor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 411 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4f RTM_SIMD_CALL rtm::matrix_cofactor(matrix4x4f_arg0 input)
```

Границы Ctags · строки 411–441

```
413 Объявляет — const scalarf minor_xx = matrix_minor(input, axis4::x, axis4::x);
414 Объявляет — const scalarf minor_xy = matrix_minor(input, axis4::x, axis4::y);
415 Объявляет — const scalarf minor_xz = matrix_minor(input, axis4::x, axis4::z);
416 Объявляет — const scalarf minor_xw = matrix_minor(input, axis4::x, axis4::w);
418 Объявляет — const scalarf minor_yx = matrix_minor(input, axis4::y, axis4::x);
419 Объявляет — const scalarf minor_yy = matrix_minor(input, axis4::y, axis4::y);
420 Объявляет — const scalarf minor_yz = matrix_minor(input, axis4::y, axis4::z);
421 Объявляет — const scalarf minor_yw = matrix_minor(input, axis4::y, axis4::w);
423 Объявляет — const scalarf minor_zx = matrix_minor(input, axis4::z, axis4::x);
424 Объявляет — const scalarf minor_zy = matrix_minor(input, axis4::z, axis4::y);
425 Объявляет — const scalarf minor_zz = matrix_minor(input, axis4::z, axis4::z);
426 Объявляет — const scalarf minor_zw = matrix_minor(input, axis4::z, axis4::w);
428 Объявляет — const scalarf minor_wx = matrix_minor(input, axis4::w, axis4::x);
429 Объявляет — const scalarf minor_wy = matrix_minor(input, axis4::w, axis4::y);
430 Объявляет — const scalarf minor_wz = matrix_minor(input, axis4::w, axis4::z);
431 Объявляет — const scalarf minor_ww = matrix_minor(input, axis4::w, axis4::w);
433 Объявляет — const vector4f xz_axis_signs = vector_set(1.0F, -1.0F, 1.0F, -1.0F);
434 Объявляет — const vector4f yw_axis_signs = vector_set(-1.0F, 1.0F, -1.0F, 1.0F);
436 Объявляет — const vector4f x_axis = vector_mul(vector_set(minor_xx, minor_xy, minor_xz, minor_xw), xz_axis_signs);
437 Объявляет — const vector4f y_axis = vector_mul(vector_set(minor_yx, minor_yy, minor_yz, minor_yw), yw_axis_signs);
438 Объявляет — const vector4f z_axis = vector_mul(vector_set(minor_zx, minor_zy, minor_zz, minor_zw), xz_axis_signs);
439 Объявляет — const vector4f w_axis = vector_mul(vector_set(minor_wx, minor_wy, minor_wz, minor_ww), yw_axis_signs);
440 Возвращает matrix4x4f{ x_axis, y_axis, z_axis, w_axis }
```

<a id="sym-30696"></a>

## rtm::matrix_adjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/matrix4x4f.h, строка 447 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK matrix4x4f RTM_SIMD_CALL rtm::matrix_adjugate(matrix4x4f_arg0 input)
```

Границы Ctags · строки 447–450

```
449 Возвращает matrix_transpose(matrix_cofactor(input))
```

<a id="sym-30697"></a>

## rtm::quat_ensure_positive_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/packing/quatd.h, строка 43 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_ensure_positive_w(const quatd & input)
```

Границы Ctags · строки 43–46

```
45 Возвращает quat_get_w(input) >= 0.0 ? input : quat_neg(input)
```

<a id="sym-30698"></a>

## rtm::quat_from_positive_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/packing/quatd.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_from_positive_w(const vector4d & input)
```

Границы Ctags · строки 56–69

```
58 Объявляет — const double input_x = vector_get_x(input);
59 Объявляет — const double input_y = vector_get_y(input);
60 Объявляет — const double input_z = vector_get_z(input);
63 Объявляет — const double w_squared = ((1.0 - (input_x * input_x)) - (input_y * input_y)) - (input_z * input_z);
67 Объявляет — const double w = scalar_sqrt(scalar_abs(w_squared));
68 Возвращает quat_set_w(vector_to_quat(input), w)
```

<a id="sym-30699"></a>

## rtm::quat_ensure_positive_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/packing/quatf.h, строка 44 · function

```
rtm::quat_ensure_positive_w(quatf_arg0 input)
```

Границы Ctags · строки 44–67

```
46 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
47   Объявляет — constexpr __m128 sign_bit = RTM_VECTOR4F_MAKE(-0.0F, -0.0F, -0.0F, -0.0F);
48   Объявляет — const __m128 input_sign = _mm_and_ps(input, sign_bit);
49   Объявляет — const __m128 bias = _mm_shuffle_ps(input_sign, input_sign, _MM_SHUFFLE(3, 3, 3, 3));
50   Возвращает _mm_xor_ps(input, bias)
51   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
52     Объявляет — alignas(16) constexpr uint32_t sign_bit_i[4] = { 0x80000000U, 0x80000000U, 0x80000000U, 0x80000000U };
53     Объявляет — const uint32x4_t sign_bit = *rtm_impl::bit_cast<const uint32x4_t*>(&sign_bit_i[0]);
54     Объявляет — const uint32x4_t input_u32 = vreinterpretq_u32_f32(input);
55     Объявляет — const uint32x4_t input_sign = vandq_u32(input_u32, sign_bit);
56     Объявляет — const uint32_t input_sign_w = vgetq_lane_u32(input_sign, 3);
57     Ветка препроцессора — #if defined(RTM_COMPILER_MSVC)
59       Объявляет — const uint32x4_t bias = vmovq_n_u32(static_cast<int32_t>(input_sign_w));
60       Ветка препроцессора — #else
61         Объявляет — const uint32x4_t bias = vmovq_n_u32(input_sign_w);
63     Возвращает vreinterpretq_f32_u32(veorq_u32(input_u32, bias))
64     Ветка препроцессора — #else
65       Возвращает quat_get_w(input) >= 0.f ? input : quat_neg(input)
```

<a id="sym-30700"></a>

## rtm::quat_from_positive_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/packing/quatf.h, строка 77 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_from_positive_w(vector4f_arg0 input)
```

Границы Ctags · строки 77–115

```
82 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
83   Объявляет — const __m128i abs_mask = _mm_set_epi32(0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL);
85   Объявляет — __m128 x2y2z2 = _mm_mul_ps(input, input);
86   Объявляет — __m128 one = _mm_set_ss(1.0F);
87   Объявляет — __m128 w_squared = _mm_sub_ss(_mm_sub_ss(_mm_sub_ss(one, x2y2z2), _mm_shuffle_ps(x2y2z2, x2y2z2, _MM_SHUFFLE(1, 1, 1, 1))), _mm_shuffle_ps(x2y2z2, x2y2z2, _MM_SHUFFLE(2, 2, 2, 2)));
88   Записывает в w_squared значение _mm_and_ps(w_squared, _mm_castsi128_ps(abs_mask))
89   Объявляет — __m128 w = _mm_sqrt_ss(w_squared);
91   Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
92     Возвращает _mm_insert_ps(input, w, 0x30)
93     Ветка препроцессора — #else
94       Объявляет — __m128 input_wyzx = _mm_shuffle_ps(input, input, _MM_SHUFFLE(0, 2, 1, 3));
95       Объявляет — __m128 result_wyzx = _mm_move_ss(input_wyzx, w);
96       Возвращает _mm_shuffle_ps(result_wyzx, result_wyzx, _MM_SHUFFLE(0, 2, 1, 3))
98   Ветка препроцессора — #elif defined(RTM_NEON64_INTRINSICS) && defined(RTM_IMPL_VFMSS_SUPPORTED)
100     Объявляет — float result = vfmss_laneq_f32(1.0F, vgetq_lane_f32(input, 0), input, 0);
102     Записывает в result значение vfmss_laneq_f32(result, vgetq_lane_f32(input, 1), input, 1)
104     Объявляет — float w_squared = vfmss_laneq_f32(result, vgetq_lane_f32(input, 2), input, 2);
105     Объявляет — float w = scalar_sqrt(scalar_abs(w_squared));
106     Возвращает vsetq_lane_f32(w, input, 3)
107     Ветка препроцессора — #else
109       Объявляет — float w_squared = ((1.0F - vector_get_x(input) * vector_get_x(input)) - vector_get_y(input) * vector_get_y(input)) - vector_get_z(input) * vector_get_z(input);
112       Объявляет — float w = scalar_sqrt(scalar_abs(w_squared));
113       Возвращает quat_set_w(vector_to_quat(input), w)
```

<a id="sym-30701"></a>

## rtm::quat_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 53 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_load(const double * input)
```

Возвращает результат quat_set с аргументами input[0], input[1], input[2], input[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–56

```
55 Возвращает quat_set(input[0], input[1], input[2], input[3])
```

<a id="sym-30702"></a>

## rtm::quat_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_load(const float4d * input)
```

Возвращает результат quat_set с аргументами input->x, input->y, input->z, input->w. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает quat_set(input->x, input->y, input->z, input->w)
```

<a id="sym-30703"></a>

## rtm::vector_to_quat

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 69 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::vector_to_quat(const vector4d & input)
```

Границы Ctags · строки 69–76

```
71 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
72   Возвращает quatd{ input.xy, input.zw }
73   Ветка препроцессора — #else
74     Возвращает quatd{ input.x, input.y, input.z, input.w }
```

<a id="sym-30704"></a>

## rtm::quat_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 81 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_cast(const quatf & input)
```

Границы Ctags · строки 81–90

```
83 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
84   Возвращает quatd{ _mm_cvtps_pd(input), _mm_cvtps_pd(_mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 2, 3, 2))) }
85   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
86     Возвращает quatd{ double(vgetq_lane_f32(input, 0)), double(vgetq_lane_f32(input, 1)), double(vgetq_lane_f32(input, 2)), double(vgetq_lane_f32(input, 3)) }
87     Ветка препроцессора — #else
88       Возвращает quatd{ double(input.x), double(input.y), double(input.z), double(input.w) }
```

<a id="sym-30705"></a>

## rtm::rtm_impl::quatd_quat_get_x::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 102 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_x::operator double() const
```

Границы Ctags · строки 102–109

```
104 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
105   Возвращает _mm_cvtsd_f64(input.xy)
106   Ветка препроцессора — #else
107     Возвращает input.x
```

<a id="sym-30706"></a>

## rtm::rtm_impl::quatd_quat_get_x::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 112 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_x::operator scalard() const
```

Границы Ctags · строки 112–115

```
114 Возвращает scalard{ input.xy }
```

<a id="sym-30707"></a>

## rtm::quat_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 125 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_get_x rtm::quat_get_x(const quatd & input)
```

Границы Ctags · строки 125–128

```
127 Возвращает rtm_impl::quatd_quat_get_x{ input }
```

<a id="sym-30708"></a>

## rtm::rtm_impl::quatd_quat_get_y::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 140 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_y::operator double() const
```

Границы Ctags · строки 140–147

```
142 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
143   Возвращает _mm_cvtsd_f64(_mm_shuffle_pd(input.xy, input.xy, 1))
144   Ветка препроцессора — #else
145     Возвращает input.y
```

<a id="sym-30709"></a>

## rtm::rtm_impl::quatd_quat_get_y::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 150 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_y::operator scalard() const
```

Границы Ctags · строки 150–153

```
152 Возвращает scalard{ _mm_shuffle_pd(input.xy, input.xy, 1) }
```

<a id="sym-30710"></a>

## rtm::quat_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 163 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_get_y rtm::quat_get_y(const quatd & input)
```

Границы Ctags · строки 163–166

```
165 Возвращает rtm_impl::quatd_quat_get_y{ input }
```

<a id="sym-30711"></a>

## rtm::rtm_impl::quatd_quat_get_z::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 178 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_z::operator double() const
```

Границы Ctags · строки 178–185

```
180 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
181   Возвращает _mm_cvtsd_f64(input.zw)
182   Ветка препроцессора — #else
183     Возвращает input.z
```

<a id="sym-30712"></a>

## rtm::rtm_impl::quatd_quat_get_z::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 188 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_z::operator scalard() const
```

Границы Ctags · строки 188–191

```
190 Возвращает scalard{ input.zw }
```

<a id="sym-30713"></a>

## rtm::quat_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 201 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_get_z rtm::quat_get_z(const quatd & input)
```

Границы Ctags · строки 201–204

```
203 Возвращает rtm_impl::quatd_quat_get_z{ input }
```

<a id="sym-30714"></a>

## rtm::rtm_impl::quatd_quat_get_w::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 216 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_w::operator double() const
```

Границы Ctags · строки 216–223

```
218 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
219   Возвращает _mm_cvtsd_f64(_mm_shuffle_pd(input.zw, input.zw, 1))
220   Ветка препроцессора — #else
221     Возвращает input.w
```

<a id="sym-30715"></a>

## rtm::rtm_impl::quatd_quat_get_w::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 226 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_get_w::operator scalard() const
```

Границы Ctags · строки 226–229

```
228 Возвращает scalard{ _mm_shuffle_pd(input.zw, input.zw, 1) }
```

<a id="sym-30716"></a>

## rtm::quat_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 239 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_get_w rtm::quat_get_w(const quatd & input)
```

Границы Ctags · строки 239–242

```
241 Возвращает rtm_impl::quatd_quat_get_w{ input }
```

<a id="sym-30717"></a>

## rtm::quat_set_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 247 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_x(const quatd & input,double lane_value)
```

Границы Ctags · строки 247–254

```
249 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
250   Возвращает quatd{ _mm_move_sd(input.xy, _mm_set_sd(lane_value)), input.zw }
251   Ветка препроцессора — #else
252     Возвращает quatd{ lane_value, input.y, input.z, input.w }
```

<a id="sym-30718"></a>

## rtm::quat_set_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 260 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_x(const quatd & input,const scalard & lane_value)
```

Границы Ctags · строки 260–263

```
262 Возвращает quatd{ _mm_move_sd(input.xy, lane_value.value), input.zw }
```

<a id="sym-30719"></a>

## rtm::quat_set_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 269 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_y(const quatd & input,double lane_value)
```

Границы Ctags · строки 269–276

```
271 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
272   Возвращает quatd{ _mm_shuffle_pd(input.xy, _mm_set_sd(lane_value), 0), input.zw }
273   Ветка препроцессора — #else
274     Возвращает quatd{ input.x, lane_value, input.z, input.w }
```

<a id="sym-30720"></a>

## rtm::quat_set_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 282 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_y(const quatd & input,const scalard & lane_value)
```

Границы Ctags · строки 282–285

```
284 Возвращает quatd{ _mm_shuffle_pd(input.xy, lane_value.value, 0), input.zw }
```

<a id="sym-30721"></a>

## rtm::quat_set_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 291 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_z(const quatd & input,double lane_value)
```

Границы Ctags · строки 291–298

```
293 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
294   Возвращает quatd{ input.xy, _mm_move_sd(input.zw, _mm_set_sd(lane_value)) }
295   Ветка препроцессора — #else
296     Возвращает quatd{ input.x, input.y, lane_value, input.w }
```

<a id="sym-30722"></a>

## rtm::quat_set_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 304 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_z(const quatd & input,const scalard & lane_value)
```

Границы Ctags · строки 304–307

```
306 Возвращает quatd{ input.xy, _mm_move_sd(input.zw, lane_value.value) }
```

<a id="sym-30723"></a>

## rtm::quat_set_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 313 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_w(const quatd & input,double lane_value)
```

Границы Ctags · строки 313–320

```
315 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
316   Возвращает quatd{ input.xy, _mm_shuffle_pd(input.zw, _mm_set_sd(lane_value), 0) }
317   Ветка препроцессора — #else
318     Возвращает quatd{ input.x, input.y, input.z, lane_value }
```

<a id="sym-30724"></a>

## rtm::quat_set_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 326 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_set_w(const quatd & input,const scalard & lane_value)
```

Границы Ctags · строки 326–329

```
328 Возвращает quatd{ input.xy, _mm_shuffle_pd(input.zw, lane_value.value, 0) }
```

<a id="sym-30725"></a>

## rtm::quat_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 335 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void rtm::quat_store(const quatd & input,double * output)
```

Границы Ctags · строки 335–341

```
337 Записывает в output[0] значение quat_get_x(input)
338 Записывает в output[1] значение quat_get_y(input)
339 Записывает в output[2] значение quat_get_z(input)
340 Записывает в output[3] значение quat_get_w(input)
```

<a id="sym-30726"></a>

## rtm::quat_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 346 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void rtm::quat_store(const quatd & input,float4d * output)
```

Границы Ctags · строки 346–352

```
348 Записывает в output->x значение quat_get_x(input)
349 Записывает в output->y значение quat_get_y(input)
350 Записывает в output->z значение quat_get_z(input)
351 Записывает в output->w значение quat_get_w(input)
```

<a id="sym-30727"></a>

## rtm::quat_conjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 365 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_conjugate(const quatd & input)
```

Границы Ctags · строки 365–368

```
367 Возвращает quat_set(-quat_get_x(input), -quat_get_y(input), -quat_get_z(input), quat_get_w(input))
```

<a id="sym-30728"></a>

## rtm::quat_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 375 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_mul(const quatd & lhs,const quatd & rhs)
```

Границы Ctags · строки 375–393

```
377 Объявляет — double lhs_x = quat_get_x(lhs);
378 Объявляет — double lhs_y = quat_get_y(lhs);
379 Объявляет — double lhs_z = quat_get_z(lhs);
380 Объявляет — double lhs_w = quat_get_w(lhs);
382 Объявляет — double rhs_x = quat_get_x(rhs);
383 Объявляет — double rhs_y = quat_get_y(rhs);
384 Объявляет — double rhs_z = quat_get_z(rhs);
385 Объявляет — double rhs_w = quat_get_w(rhs);
387 Объявляет — double x = (rhs_w * lhs_x) + (rhs_x * lhs_w) + (rhs_y * lhs_z) - (rhs_z * lhs_y);
388 Объявляет — double y = (rhs_w * lhs_y) - (rhs_x * lhs_z) + (rhs_y * lhs_w) + (rhs_z * lhs_x);
389 Объявляет — double z = (rhs_w * lhs_z) + (rhs_x * lhs_y) - (rhs_y * lhs_x) + (rhs_z * lhs_w);
390 Объявляет — double w = (rhs_w * lhs_w) - (rhs_x * lhs_x) - (rhs_y * lhs_y) - (rhs_z * lhs_z);
392 Возвращает quat_set(x, y, z, w)
```

<a id="sym-30729"></a>

## rtm::quat_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 399 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::quat_mul_vector3(const vector4d & vector,const quatd & rotation)
```

Границы Ctags · строки 399–404

```
401 Объявляет — quatd vector_quat = quat_set_w(vector_to_quat(vector), 0.0);
402 Объявляет — quatd inv_rotation = quat_conjugate(rotation);
403 Возвращает quat_to_vector(quat_mul(quat_mul(inv_rotation, vector_quat), rotation))
```

<a id="sym-30730"></a>

## rtm::rtm_impl::quatd_quat_dot::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 416 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_dot::operator double() const
```

Границы Ctags · строки 416–431

```
418 Объявляет — const scalard lhs_x = quat_get_x(lhs);
419 Объявляет — const scalard lhs_y = quat_get_y(lhs);
420 Объявляет — const scalard lhs_z = quat_get_z(lhs);
421 Объявляет — const scalard lhs_w = quat_get_w(lhs);
422 Объявляет — const scalard rhs_x = quat_get_x(rhs);
423 Объявляет — const scalard rhs_y = quat_get_y(rhs);
424 Объявляет — const scalard rhs_z = quat_get_z(rhs);
425 Объявляет — const scalard rhs_w = quat_get_w(rhs);
426 Объявляет — const scalard xx = scalar_mul(lhs_x, rhs_x);
427 Объявляет — const scalard yy = scalar_mul(lhs_y, rhs_y);
428 Объявляет — const scalard zz = scalar_mul(lhs_z, rhs_z);
429 Объявляет — const scalard ww = scalar_mul(lhs_w, rhs_w);
430 Возвращает scalar_cast(scalar_add(scalar_add(xx, yy), scalar_add(zz, ww)))
```

<a id="sym-30731"></a>

## rtm::rtm_impl::quatd_quat_dot::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 434 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_dot::operator scalard() const
```

Границы Ctags · строки 434–449

```
436 Объявляет — const scalard lhs_x = quat_get_x(lhs);
437 Объявляет — const scalard lhs_y = quat_get_y(lhs);
438 Объявляет — const scalard lhs_z = quat_get_z(lhs);
439 Объявляет — const scalard lhs_w = quat_get_w(lhs);
440 Объявляет — const scalard rhs_x = quat_get_x(rhs);
441 Объявляет — const scalard rhs_y = quat_get_y(rhs);
442 Объявляет — const scalard rhs_z = quat_get_z(rhs);
443 Объявляет — const scalard rhs_w = quat_get_w(rhs);
444 Объявляет — const scalard xx = scalar_mul(lhs_x, rhs_x);
445 Объявляет — const scalard yy = scalar_mul(lhs_y, rhs_y);
446 Объявляет — const scalard zz = scalar_mul(lhs_z, rhs_z);
447 Объявляет — const scalard ww = scalar_mul(lhs_w, rhs_w);
448 Возвращает scalar_add(scalar_add(xx, yy), scalar_add(zz, ww))
```

<a id="sym-30732"></a>

## rtm::quat_dot

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 460 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::quatd_quat_dot rtm::quat_dot(const quatd & lhs,const quatd & rhs)
```

Границы Ctags · строки 460–463

```
462 Возвращает rtm_impl::quatd_quat_dot{ lhs, rhs }
```

<a id="sym-30733"></a>

## rtm::quat_length_squared

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 468 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm_impl::quatd_quat_dot rtm::quat_length_squared(const quatd & input)
```

Границы Ctags · строки 468–471

```
470 Возвращает rtm_impl::quatd_quat_dot{ input, input }
```

<a id="sym-30734"></a>

## rtm::rtm_impl::quatd_quat_length::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 483 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_length::operator double() const
```

Границы Ctags · строки 483–487

```
485 Объявляет — const scalard len_sq = quat_length_squared(input);
486 Возвращает scalar_cast(scalar_sqrt(len_sq))
```

<a id="sym-30735"></a>

## rtm::rtm_impl::quatd_quat_length::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 490 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_length::operator scalard() const
```

Границы Ctags · строки 490–494

```
492 Объявляет — const scalard len_sq = quat_length_squared(input);
493 Возвращает scalar_sqrt(len_sq)
```

<a id="sym-30736"></a>

## rtm::quat_length

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 504 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_length rtm::quat_length(const quatd & input)
```

Границы Ctags · строки 504–507

```
506 Возвращает rtm_impl::quatd_quat_length{ input }
```

<a id="sym-30737"></a>

## rtm::rtm_impl::quatd_quat_length_reciprocal::operator double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 519 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_length_reciprocal::operator double() const
```

Границы Ctags · строки 519–523

```
521 Объявляет — const scalard len_sq = quat_length_squared(input);
522 Возвращает scalar_cast(scalar_sqrt_reciprocal(len_sq))
```

<a id="sym-30738"></a>

## rtm::rtm_impl::quatd_quat_length_reciprocal::operator scalard

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 526 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatd_quat_length_reciprocal::operator scalard() const
```

Границы Ctags · строки 526–530

```
528 Объявляет — const scalard len_sq = quat_length_squared(input);
529 Возвращает scalar_sqrt_reciprocal(len_sq)
```

<a id="sym-30739"></a>

## rtm::quat_length_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 540 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatd_quat_length_reciprocal rtm::quat_length_reciprocal(const quatd & input)
```

Границы Ctags · строки 540–543

```
542 Возвращает rtm_impl::quatd_quat_length_reciprocal{ input }
```

<a id="sym-30740"></a>

## rtm::quat_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 550 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_normalize(const quatd & input)
```

Границы Ctags · строки 550–558

```
553 Объявляет — double length = quat_length(input);
555 Объявляет — vector4d input_vector = quat_to_vector(input);
557 Возвращает vector_to_quat(vector_div(input_vector, vector_set(length)))
```

<a id="sym-30741"></a>

## rtm::quat_normalize_deterministic

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 567 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_normalize_deterministic(const quatd & input)
```

Границы Ctags · строки 567–586

```
569 Объявляет — vector4d inputv = quat_to_vector(input);
574 Объявляет — vector4d input_sq = vector_mul(inputv, inputv);
575 Объявляет — volatile double x_sq = vector_get_x(input_sq);
576 Объявляет — volatile double y_sq = vector_get_y(input_sq);
577 Объявляет — volatile double z_sq = vector_get_z(input_sq);
578 Объявляет — volatile double w_sq = vector_get_w(input_sq);
579 Объявляет — volatile double sum_xy_sq = x_sq + y_sq;
580 Объявляет — volatile double sum_zw_sq = z_sq + w_sq;
581 Объявляет — double len_sq = sum_xy_sq + sum_zw_sq;
584 Объявляет — volatile double len = scalar_sqrt(len_sq);
585 Возвращает vector_to_quat(vector_div(inputv, vector_set(len)))
```

<a id="sym-30742"></a>

## rtm::quat_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 599 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_lerp(const quatd & start,const quatd & end,double alpha)
```

Границы Ctags · строки 599–609

```
602 Объявляет — vector4d start_vector = quat_to_vector(start);
603 Объявляет — vector4d end_vector = quat_to_vector(end);
604 Объявляет — double dot = vector_dot(start_vector, end_vector);
605 Объявляет — double bias = dot >= 0.0 ? 1.0 : -1.0;
607 Объявляет — vector4d value = vector_mul_add(vector_mul(end_vector, bias), alpha, vector_neg_mul_sub(start_vector, alpha, start_vector));
608 Возвращает quat_normalize(vector_to_quat(value))
```

<a id="sym-30743"></a>

## rtm::quat_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 623 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_lerp(const quatd & start,const quatd & end,const scalard & alpha)
```

Границы Ctags · строки 623–634

```
626 Объявляет — vector4d start_vector = quat_to_vector(start);
627 Объявляет — vector4d end_vector = quat_to_vector(end);
628 Объявляет — double dot = vector_dot(start_vector, end_vector);
629 Объявляет — double bias = dot >= 0.0 ? 1.0 : -1.0;
631 Объявляет — vector4d alpha_v = vector_set(alpha);
632 Объявляет — vector4d value = vector_mul_add(vector_mul(end_vector, bias), alpha_v, vector_neg_mul_sub(start_vector, alpha_v, start_vector));
633 Возвращает quat_normalize(vector_to_quat(value))
```

<a id="sym-30744"></a>

## rtm::quat_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 643 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd RTM_SIMD_CALL rtm::quat_slerp(const quatd & start,const quatd & end,const scalard & alpha)
```

Границы Ctags · строки 643–672

```
645 Объявляет — vector4d start_v = quat_to_vector(start);
646 Объявляет — vector4d end_v = quat_to_vector(end);
648 Объявляет — vector4d cos_half_angle_v = vector_dot(start_v, end_v);
649 Объявляет — mask4d is_angle_negative = vector_less_than(cos_half_angle_v, vector_zero());
652 Записывает в end_v значение vector_select(is_angle_negative, vector_neg(end_v), end_v)
653 Записывает в cos_half_angle_v значение vector_select(is_angle_negative, vector_neg(cos_half_angle_v), cos_half_angle_v)
656 Записывает в cos_half_angle_v значение vector_clamp(cos_half_angle_v, vector_set(-1.0), vector_set(1.0))
658 Объявляет — scalard cos_half_angle = vector_get_x(cos_half_angle_v);
659 Объявляет — scalard half_angle = scalar_acos(cos_half_angle);
660 Объявляет — scalard sin_half_angle = scalar_sqrt(scalar_sub(scalar_set(1.0), scalar_mul(cos_half_angle, cos_half_angle)));
661 Объявляет — scalard inv_sin_half_angle = scalar_reciprocal(sin_half_angle);
663 Объявляет — scalard start_contribution_angle = scalar_mul(scalar_sub(scalar_set(1.0), alpha), half_angle);
664 Объявляет — scalard end_contribution_angle = scalar_mul(alpha, half_angle);
665 Объявляет — vector4d contribution_angles = vector_set(start_contribution_angle, end_contribution_angle, start_contribution_angle, end_contribution_angle);
666 Объявляет — vector4d contributions = vector_mul(vector_sin(contribution_angles), inv_sin_half_angle);
667 Объявляет — vector4d start_contribution = vector_dup_x(contributions);
668 Объявляет — vector4d end_contribution = vector_dup_y(contributions);
670 Объявляет — vector4d result = vector_add(vector_mul(start_v, start_contribution), vector_mul(end_v, end_contribution));
671 Возвращает vector_to_quat(result)
```

<a id="sym-30745"></a>

## rtm::quat_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 680 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd RTM_SIMD_CALL rtm::quat_slerp(const quatd & start,const quatd & end,double alpha)
```

Границы Ctags · строки 680–710

```
682 Объявляет — vector4d start_v = quat_to_vector(start);
683 Объявляет — vector4d end_v = quat_to_vector(end);
684 Объявляет — scalard alpha_s = scalar_set(alpha);
686 Объявляет — vector4d cos_half_angle_v = vector_dot(start_v, end_v);
687 Объявляет — mask4d is_angle_negative = vector_less_than(cos_half_angle_v, vector_zero());
690 Записывает в end_v значение vector_select(is_angle_negative, vector_neg(end_v), end_v)
691 Записывает в cos_half_angle_v значение vector_select(is_angle_negative, vector_neg(cos_half_angle_v), cos_half_angle_v)
694 Записывает в cos_half_angle_v значение vector_clamp(cos_half_angle_v, vector_set(-1.0), vector_set(1.0))
696 Объявляет — scalard cos_half_angle = vector_get_x(cos_half_angle_v);
697 Объявляет — scalard half_angle = scalar_acos(cos_half_angle);
698 Объявляет — scalard sin_half_angle = scalar_sqrt(scalar_sub(scalar_set(1.0), scalar_mul(cos_half_angle, cos_half_angle)));
699 Объявляет — scalard inv_sin_half_angle = scalar_reciprocal(sin_half_angle);
701 Объявляет — scalard start_contribution_angle = scalar_mul(scalar_sub(scalar_set(1.0), alpha_s), half_angle);
702 Объявляет — scalard end_contribution_angle = scalar_mul(alpha_s, half_angle);
703 Объявляет — vector4d contribution_angles = vector_set(start_contribution_angle, end_contribution_angle, start_contribution_angle, end_contribution_angle);
704 Объявляет — vector4d contributions = vector_mul(vector_sin(contribution_angles), inv_sin_half_angle);
705 Объявляет — vector4d start_contribution = vector_dup_x(contributions);
706 Объявляет — vector4d end_contribution = vector_dup_y(contributions);
708 Объявляет — vector4d result = vector_add(vector_mul(start_v, start_contribution), vector_mul(end_v, end_contribution));
709 Возвращает vector_to_quat(result)
```

<a id="sym-30746"></a>

## rtm::quat_neg

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 715 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_neg(const quatd & input)
```

Границы Ctags · строки 715–718

```
717 Возвращает vector_to_quat(vector_mul(quat_to_vector(input), -1.0))
```

<a id="sym-30747"></a>

## rtm::quat_rotation_log

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 723 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_rotation_log(const quatd & input)
```

Границы Ctags · строки 723–752

```
740 Объявляет — const vector4d input_v = quat_to_vector(input);
741 Объявляет — const scalard input_w = scalar_clamp((scalard)quat_get_w(input), scalar_set(-1.0), scalar_set(1.0));
742 Объявляет — const scalard half_angle = scalar_acos(input_w);
743 Объявляет — const scalard xyz_inv_len = vector_length_reciprocal3(input_v);
744 Объявляет — vector4d result_xyz = vector_mul(input_v, scalar_mul(xyz_inv_len, half_angle));
748 Объявляет — const mask4d is_input_near_identity = vector_greater_than(vector_set(input_w), vector_set(1.0 - 1.0E-8));
749 Записывает в result_xyz значение vector_select(is_input_near_identity, input_v, result_xyz)
751 Возвращает vector_to_quat(vector_set_w(result_xyz, 0.0))
```

<a id="sym-30748"></a>

## rtm::quat_rotation_exp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 758 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::quat_rotation_exp(const quatd & input)
```

Границы Ctags · строки 758–792

```
776 Объявляет — const vector4d input_v = quat_to_vector(input);
777 Объявляет — const scalard input_len = vector_length3(input_v);
778 Объявляет — const vector4d input_len_v = vector_set(input_len);
779 Объявляет — const vector4d input_normalized = vector_div(input_v, input_len_v);
780 Объявляет — const vector4d sincos = scalar_sincos(input_len);
782 Объявляет — vector4d result_xyz = vector_mul(input_normalized, vector_dup_x(sincos));
786 Объявляет — const mask4d is_input_near_zero = vector_less_than(input_len_v, vector_set(1.0E-8));
787 Записывает в result_xyz значение vector_select(is_input_near_zero, input_v, result_xyz)
789 Объявляет — const vector4d result_w = vector_dup_y(sincos);
790 Объявляет — const vector4d result = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(result_xyz, result_w);
791 Возвращает vector_to_quat(result)
```

<a id="sym-30749"></a>

## rtm::quat_to_axis_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 805 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void rtm::quat_to_axis_angle(const quatd & input,vector4d & out_axis,double & out_angle)
```

Границы Ctags · строки 805–815

```
807 Объявляет — constexpr double epsilon = 1.0E-8;
808 Объявляет — constexpr double epsilon_squared = epsilon * epsilon;
810 Объявляет — const scalard input_w = scalar_clamp((scalard)quat_get_w(input), scalar_set(-1.0), scalar_set(1.0));
811 Записывает в out_angle значение scalar_cast(scalar_acos(input_w)) * 2.0
813 Объявляет — const double scale_sq = scalar_max(1.0 - quat_get_w(input) * quat_get_w(input), 0.0);
814 Записывает в out_axis значение scale_sq >= epsilon_squared ? vector_mul(quat_to_vector(input), vector_set(scalar_sqrt_reciprocal(scale_sq))) : vector_set(1.0, 0.0, 0.0)
```

<a id="sym-30750"></a>

## rtm::quat_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 820 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::quat_get_axis(const quatd & input)
```

Границы Ctags · строки 820–827

```
822 Объявляет — constexpr double epsilon = 1.0E-8;
823 Объявляет — constexpr double epsilon_squared = epsilon * epsilon;
825 Объявляет — const double scale_sq = scalar_max(1.0 - quat_get_w(input) * quat_get_w(input), 0.0);
826 Возвращает scale_sq >= epsilon_squared ? vector_mul(quat_to_vector(input), vector_set(scalar_sqrt_reciprocal(scale_sq))) : vector_set(1.0, 0.0, 0.0)
```

<a id="sym-30751"></a>

## rtm::quat_get_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 832 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::quat_get_angle(const quatd & input)
```

Границы Ctags · строки 832–836

```
834 Объявляет — const scalard input_w = scalar_clamp((scalard)quat_get_w(input), scalar_set(-1.0), scalar_set(1.0));
835 Возвращает scalar_cast(scalar_acos(input_w)) * 2.0
```

<a id="sym-30752"></a>

## rtm::quat_from_axis_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 841 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_from_axis_angle(const vector4d & axis,double angle)
```

Границы Ctags · строки 841–848

```
843 Объявляет — vector4d sincos_ = scalar_sincos(0.5 * angle);
844 Объявляет — vector4d sin_ = vector_dup_x(sincos_);
845 Объявляет — scalard cos_ = vector_get_y(sincos_);
847 Возвращает vector_to_quat(vector_set_w(vector_mul(sin_, axis), cos_))
```

<a id="sym-30753"></a>

## rtm::quat_from_euler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 856 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatd rtm::quat_from_euler(double pitch,double yaw,double roll)
```

Границы Ctags · строки 856–873

```
858 Объявляет — double sp;
859 Объявляет — double sy;
860 Объявляет — double sr;
861 Объявляет — double cp;
862 Объявляет — double cy;
863 Объявляет — double cr;
865 Вызывает scalar_sincos(pitch * 0.5, sp, cp)
866 Вызывает scalar_sincos(yaw * 0.5, sy, cy)
867 Вызывает scalar_sincos(roll * 0.5, sr, cr)
869 Возвращает quat_set(cr * sp * sy - sr * cp * cy, -cr * sp * cy - sr * cp * sy, cr * cp * sy - sr * sp * cy, cr * cp * cy + sr * sp * sy)
```

<a id="sym-30754"></a>

## rtm::quat_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 886 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK bool rtm::quat_is_finite(const quatd & input)
```

Границы Ctags · строки 886–907

```
888 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
889   Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
890   Объявляет — __m128d abs_input_xy = _mm_and_pd(input.xy, _mm_castsi128_pd(abs_mask));
891   Объявляет — __m128d abs_input_zw = _mm_and_pd(input.zw, _mm_castsi128_pd(abs_mask));
893   Объявляет — const __m128d infinity = _mm_set1_pd(std::numeric_limits<double>::infinity());
894   Объявляет — __m128d is_infinity_xy = _mm_cmpeq_pd(abs_input_xy, infinity);
895   Объявляет — __m128d is_infinity_zw = _mm_cmpeq_pd(abs_input_zw, infinity);
897   Объявляет — __m128d is_nan_xy = _mm_cmpneq_pd(input.xy, input.xy);
898   Объявляет — __m128d is_nan_zw = _mm_cmpneq_pd(input.zw, input.zw);
900   Объявляет — __m128d is_not_finite_xy = _mm_or_pd(is_infinity_xy, is_nan_xy);
901   Объявляет — __m128d is_not_finite_zw = _mm_or_pd(is_infinity_zw, is_nan_zw);
902   Объявляет — __m128d is_not_finite = _mm_or_pd(is_not_finite_xy, is_not_finite_zw);
903   Возвращает _mm_movemask_pd(is_not_finite) == 0
904   Ветка препроцессора — #else
905     Возвращает scalar_is_finite(quat_get_x(input)) && scalar_is_finite(quat_get_y(input)) && scalar_is_finite(quat_get_z(input)) && scalar_is_finite(quat_get_w(input))
```

<a id="sym-30755"></a>

## rtm::quat_is_normalized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 912 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::quat_is_normalized(const quatd & input,double threshold=0.00001)
```

Границы Ctags · строки 912–916

```
914 Объявляет — double length_squared = quat_length_squared(input);
915 Возвращает scalar_abs(length_squared - 1.0) <= threshold
```

<a id="sym-30756"></a>

## rtm::quat_are_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 921 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::quat_are_equal(const quatd & lhs,const quatd & rhs)
```

Границы Ctags · строки 921–930

```
923 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
924   Объявляет — __m128d xy_eq_pd = _mm_cmpeq_pd(lhs.xy, rhs.xy);
925   Объявляет — __m128d zw_eq_pd = _mm_cmpeq_pd(lhs.zw, rhs.zw);
926   Возвращает (_mm_movemask_pd(xy_eq_pd) & _mm_movemask_pd(zw_eq_pd)) == 3
927   Ветка препроцессора — #else
928     Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z && lhs.w == rhs.w
```

<a id="sym-30757"></a>

## rtm::quat_near_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 935 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::quat_near_equal(const quatd & lhs,const quatd & rhs,double threshold=0.00001)
```

Границы Ctags · строки 935–938

```
937 Возвращает vector_all_near_equal(quat_to_vector(lhs), quat_to_vector(rhs), threshold)
```

<a id="sym-30758"></a>

## rtm::quat_near_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatd.h, строка 944 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK bool rtm::quat_near_identity(const quatd & input,double threshold_angle=0.00284714461)
```

Границы Ctags · строки 944–951

```
947 Объявляет — const scalard input_w = quat_get_w(input);
948 Объявляет — const scalard input_abs_w = scalar_min(scalar_abs(input_w), scalar_set(1.0));
949 Объявляет — const double positive_w_angle = scalar_acos(scalar_cast(input_abs_w)) * 2.0;
950 Возвращает positive_w_angle <= threshold_angle
```

<a id="sym-30759"></a>

## rtm::quat_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 54 · function

```
rtm::quat_load(const float * input)
```

Границы Ctags · строки 54–63

```
56 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
57   Возвращает _mm_loadu_ps(input)
58   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
59     Возвращает vld1q_f32(input)
60     Ветка препроцессора — #else
61       Возвращает quat_set(input[0], input[1], input[2], input[3])
```

<a id="sym-30760"></a>

## rtm::quat_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 68 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_load(const float4f * input)
```

Границы Ctags · строки 68–77

```
70 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
71   Возвращает _mm_loadu_ps(&input->x)
72   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
73     Возвращает vld1q_f32(&input->x)
74     Ветка препроцессора — #else
75       Возвращает quat_set(input->x, input->y, input->z, input->w)
```

<a id="sym-30761"></a>

## rtm::vector_to_quat

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 82 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::vector_to_quat(vector4f_arg0 input)
```

Границы Ctags · строки 82–89

```
84 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS) || defined(RTM_NEON_INTRINSICS)
85   Возвращает input
86   Ветка препроцессора — #else
87     Возвращает quatf{ input.x, input.y, input.z, input.w }
```

<a id="sym-30762"></a>

## rtm::quat_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 94 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_cast(const quatd & input)
```

Границы Ctags · строки 94–101

```
96 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
97   Возвращает _mm_shuffle_ps(_mm_cvtpd_ps(input.xy), _mm_cvtpd_ps(input.zw), _MM_SHUFFLE(1, 0, 1, 0))
98   Ветка препроцессора — #else
99     Возвращает quat_set(float(input.x), float(input.y), float(input.z), float(input.w))
```

<a id="sym-30763"></a>

## rtm::rtm_impl::quatf_quat_get_x::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 113 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_x::operator float() const
```

Границы Ctags · строки 113–122

```
115 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
116   Возвращает _mm_cvtss_f32(input)
117   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
118     Возвращает vgetq_lane_f32(input, 0)
119     Ветка препроцессора — #else
120       Возвращает input.x
```

<a id="sym-30764"></a>

## rtm::rtm_impl::quatf_quat_get_x::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 125 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_x::operator scalarf() const
```

Границы Ctags · строки 125–128

```
127 Возвращает scalarf{ input }
```

<a id="sym-30765"></a>

## rtm::quat_get_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 138 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_get_x RTM_SIMD_CALL rtm::quat_get_x(quatf_arg0 input)
```

AST · строки 138–141

```
140 Возвращает rtm_impl::quatf_quat_get_x{ input }
```

<a id="sym-30766"></a>

## rtm::rtm_impl::quatf_quat_get_y::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 153 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_y::operator float() const
```

Границы Ctags · строки 153–162

```
155 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
156   Возвращает _mm_cvtss_f32(_mm_shuffle_ps(input, input, _MM_SHUFFLE(1, 1, 1, 1)))
157   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
158     Возвращает vgetq_lane_f32(input, 1)
159     Ветка препроцессора — #else
160       Возвращает input.y
```

<a id="sym-30767"></a>

## rtm::rtm_impl::quatf_quat_get_y::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 165 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_y::operator scalarf() const
```

Границы Ctags · строки 165–168

```
167 Возвращает scalarf{ _mm_shuffle_ps(input, input, _MM_SHUFFLE(1, 1, 1, 1)) }
```

<a id="sym-30768"></a>

## rtm::quat_get_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 178 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_get_y RTM_SIMD_CALL rtm::quat_get_y(quatf_arg0 input)
```

AST · строки 178–181

```
180 Возвращает rtm_impl::quatf_quat_get_y{ input }
```

<a id="sym-30769"></a>

## rtm::rtm_impl::quatf_quat_get_z::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 193 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_z::operator float() const
```

Границы Ctags · строки 193–202

```
195 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
196   Возвращает _mm_cvtss_f32(_mm_shuffle_ps(input, input, _MM_SHUFFLE(2, 2, 2, 2)))
197   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
198     Возвращает vgetq_lane_f32(input, 2)
199     Ветка препроцессора — #else
200       Возвращает input.z
```

<a id="sym-30770"></a>

## rtm::rtm_impl::quatf_quat_get_z::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 205 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_z::operator scalarf() const
```

Границы Ctags · строки 205–208

```
207 Возвращает scalarf{ _mm_shuffle_ps(input, input, _MM_SHUFFLE(2, 2, 2, 2)) }
```

<a id="sym-30771"></a>

## rtm::quat_get_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 218 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_get_z RTM_SIMD_CALL rtm::quat_get_z(quatf_arg0 input)
```

AST · строки 218–221

```
220 Возвращает rtm_impl::quatf_quat_get_z{ input }
```

<a id="sym-30772"></a>

## rtm::rtm_impl::quatf_quat_get_w::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 233 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_w::operator float() const
```

Границы Ctags · строки 233–242

```
235 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
236   Возвращает _mm_cvtss_f32(_mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 3, 3, 3)))
237   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
238     Возвращает vgetq_lane_f32(input, 3)
239     Ветка препроцессора — #else
240       Возвращает input.w
```

<a id="sym-30773"></a>

## rtm::rtm_impl::quatf_quat_get_w::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 245 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_get_w::operator scalarf() const
```

Границы Ctags · строки 245–248

```
247 Возвращает scalarf{ _mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 3, 3, 3)) }
```

<a id="sym-30774"></a>

## rtm::quat_get_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 258 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_get_w RTM_SIMD_CALL rtm::quat_get_w(quatf_arg0 input)
```

AST · строки 258–261

```
260 Возвращает rtm_impl::quatf_quat_get_w{ input }
```

<a id="sym-30775"></a>

## rtm::quat_set_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 266 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_x(quatf_arg0 input,float lane_value)
```

Границы Ctags · строки 266–275

```
268 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
269   Возвращает _mm_move_ss(input, _mm_set_ss(lane_value))
270   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
271     Возвращает vsetq_lane_f32(lane_value, input, 0)
272     Ветка препроцессора — #else
273       Возвращает quatf{ lane_value, input.y, input.z, input.w }
```

<a id="sym-30776"></a>

## rtm::quat_set_x

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 281 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_x(quatf_arg0 input,scalarf_arg1 lane_value)
```

Возвращает результат _mm_move_ss с аргументами input, lane_value.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 281–284

```
283 Возвращает _mm_move_ss(input, lane_value.value)
```

<a id="sym-30777"></a>

## rtm::quat_set_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 290 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_y(quatf_arg0 input,float lane_value)
```

Границы Ctags · строки 290–303

```
292 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
293   Возвращает _mm_insert_ps(input, _mm_set_ss(lane_value), 0x10)
294   Ветка препроцессора — #elif defined(RTM_SSE2_INTRINSICS)
295     Объявляет — const __m128 yxzw = _mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 2, 0, 1));
296     Объявляет — const __m128 vxzw = _mm_move_ss(yxzw, _mm_set_ss(lane_value));
297     Возвращает _mm_shuffle_ps(vxzw, vxzw, _MM_SHUFFLE(3, 2, 0, 1))
298     Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
299       Возвращает vsetq_lane_f32(lane_value, input, 1)
300       Ветка препроцессора — #else
301         Возвращает quatf{ input.x, lane_value, input.z, input.w }
```

<a id="sym-30778"></a>

## rtm::quat_set_y

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 309 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_y(quatf_arg0 input,scalarf_arg1 lane_value)
```

Границы Ctags · строки 309–318

```
311 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
312   Возвращает _mm_insert_ps(input, lane_value.value, 0x10)
313   Ветка препроцессора — #else
314     Объявляет — const __m128 yxzw = _mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 2, 0, 1));
315     Объявляет — const __m128 vxzw = _mm_move_ss(yxzw, lane_value.value);
316     Возвращает _mm_shuffle_ps(vxzw, vxzw, _MM_SHUFFLE(3, 2, 0, 1))
```

<a id="sym-30779"></a>

## rtm::quat_set_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 324 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_z(quatf_arg0 input,float lane_value)
```

Границы Ctags · строки 324–337

```
326 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
327   Возвращает _mm_insert_ps(input, _mm_set_ss(lane_value), 0x20)
328   Ветка препроцессора — #elif defined(RTM_SSE2_INTRINSICS)
329     Объявляет — const __m128 zyxw = _mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 0, 1, 2));
330     Объявляет — const __m128 vyxw = _mm_move_ss(zyxw, _mm_set_ss(lane_value));
331     Возвращает _mm_shuffle_ps(vyxw, vyxw, _MM_SHUFFLE(3, 0, 1, 2))
332     Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
333       Возвращает vsetq_lane_f32(lane_value, input, 2)
334       Ветка препроцессора — #else
335         Возвращает quatf{ input.x, input.y, lane_value, input.w }
```

<a id="sym-30780"></a>

## rtm::quat_set_z

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 343 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_z(quatf_arg0 input,scalarf_arg1 lane_value)
```

Границы Ctags · строки 343–352

```
345 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
346   Возвращает _mm_insert_ps(input, lane_value.value, 0x20)
347   Ветка препроцессора — #else
348     Объявляет — const __m128 zyxw = _mm_shuffle_ps(input, input, _MM_SHUFFLE(3, 0, 1, 2));
349     Объявляет — const __m128 vyxw = _mm_move_ss(zyxw, lane_value.value);
350     Возвращает _mm_shuffle_ps(vyxw, vyxw, _MM_SHUFFLE(3, 0, 1, 2))
```

<a id="sym-30781"></a>

## rtm::quat_set_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 358 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_w(quatf_arg0 input,float lane_value)
```

Границы Ctags · строки 358–371

```
360 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
361   Возвращает _mm_insert_ps(input, _mm_set_ss(lane_value), 0x30)
362   Ветка препроцессора — #elif defined(RTM_SSE2_INTRINSICS)
363     Объявляет — const __m128 wyzx = _mm_shuffle_ps(input, input, _MM_SHUFFLE(0, 2, 1, 3));
364     Объявляет — const __m128 vyzx = _mm_move_ss(wyzx, _mm_set_ss(lane_value));
365     Возвращает _mm_shuffle_ps(vyzx, vyzx, _MM_SHUFFLE(0, 2, 1, 3))
366     Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
367       Возвращает vsetq_lane_f32(lane_value, input, 3)
368       Ветка препроцессора — #else
369         Возвращает quatf{ input.x, input.y, input.z, lane_value }
```

<a id="sym-30782"></a>

## rtm::quat_set_w

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 377 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_set_w(quatf_arg0 input,scalarf_arg1 lane_value)
```

Границы Ctags · строки 377–386

```
379 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
380   Возвращает _mm_insert_ps(input, lane_value.value, 0x30)
381   Ветка препроцессора — #else
382     Объявляет — const __m128 wyzx = _mm_shuffle_ps(input, input, _MM_SHUFFLE(0, 2, 1, 3));
383     Объявляет — const __m128 vyzx = _mm_move_ss(wyzx, lane_value.value);
384     Возвращает _mm_shuffle_ps(vyzx, vyzx, _MM_SHUFFLE(0, 2, 1, 3))
```

<a id="sym-30783"></a>

## rtm::quat_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 392 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void RTM_SIMD_CALL rtm::quat_store(quatf_arg0 input,float * output)
```

Границы Ctags · строки 392–402

```
394 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
395   Вызывает _mm_storeu_ps(output, input)
396   Ветка препроцессора — #else
397     Записывает в output[0] значение quat_get_x(input)
398     Записывает в output[1] значение quat_get_y(input)
399     Записывает в output[2] значение quat_get_z(input)
400     Записывает в output[3] значение quat_get_w(input)
```

<a id="sym-30784"></a>

## rtm::quat_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 407 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void RTM_SIMD_CALL rtm::quat_store(quatf_arg0 input,float4f * output)
```

Границы Ctags · строки 407–417

```
409 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
410   Вызывает _mm_storeu_ps(&output->x, input)
411   Ветка препроцессора — #else
412     Записывает в output->x значение quat_get_x(input)
413     Записывает в output->y значение quat_get_y(input)
414     Записывает в output->z значение quat_get_z(input)
415     Записывает в output->w значение quat_get_w(input)
```

<a id="sym-30785"></a>

## rtm::quat_conjugate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 430 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_conjugate(quatf_arg0 input)
```

Границы Ctags · строки 430–439

```
432 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
433   Объявляет — constexpr __m128 signs = RTM_VECTOR4F_MAKE(-0.0F, -0.0F, -0.0F, 0.0F);
434   Возвращает _mm_xor_ps(input, signs)
435   Ветка препроцессора — #else
437     Возвращает quat_set(-quat_get_x(input), -quat_get_y(input), -quat_get_z(input), quat_get_w(input))
```

<a id="sym-30786"></a>

## rtm::quat_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 446 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_mul(quatf_arg0 lhs,quatf_arg1 rhs)
```

Границы Ctags · строки 446–558

```
448 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS) && 0
450   Объявляет — constexpr __m128 signs_x = RTM_VECTOR4F_MAKE(1.0F, 1.0F, 1.0F, -1.0F);
451   Объявляет — constexpr __m128 signs_y = RTM_VECTOR4F_MAKE(1.0F, -1.0F, 1.0F, 1.0F);
452   Объявляет — constexpr __m128 signs_z = RTM_VECTOR4F_MAKE(1.0F, 1.0F, -1.0F, 1.0F);
453   Объявляет — constexpr __m128 signs_w = RTM_VECTOR4F_MAKE(1.0F, -1.0F, -1.0F, -1.0F);
458   Объявляет — __m128 rhs_wxyz = _mm_shuffle_ps(rhs, rhs, _MM_SHUFFLE(2, 1, 0, 3));
459   Объявляет — __m128 lhs_xwzy = _mm_shuffle_ps(lhs, lhs, _MM_SHUFFLE(1, 2, 3, 0));
460   Объявляет — __m128 lhs_yzwx = _mm_shuffle_ps(lhs, lhs, _MM_SHUFFLE(0, 3, 2, 1));
461   Объявляет — __m128 lhs_zyxw = _mm_shuffle_ps(lhs, lhs, _MM_SHUFFLE(3, 0, 1, 2));
462   Объявляет — __m128 lhs_wxyz = _mm_shuffle_ps(lhs, lhs, _MM_SHUFFLE(2, 1, 0, 3));
463   Объявляет — __m128 x = _mm_dp_ps(rhs_wxyz, _mm_mul_ps(lhs_xwzy, signs_x), 0xFF);
464   Объявляет — __m128 y = _mm_dp_ps(rhs_wxyz, _mm_mul_ps(lhs_yzwx, signs_y), 0xFF);
465   Объявляет — __m128 z = _mm_dp_ps(rhs_wxyz, _mm_mul_ps(lhs_zyxw, signs_z), 0xFF);
466   Объявляет — __m128 w = _mm_dp_ps(rhs_wxyz, _mm_mul_ps(lhs_wxyz, signs_w), 0xFF);
467   Объявляет — __m128 xxyy = _mm_shuffle_ps(x, y, _MM_SHUFFLE(0, 0, 0, 0));
468   Объявляет — __m128 zzww = _mm_shuffle_ps(z, w, _MM_SHUFFLE(0, 0, 0, 0));
469   Возвращает _mm_shuffle_ps(xxyy, zzww, _MM_SHUFFLE(2, 0, 2, 0))
470   Ветка препроцессора — #elif defined(RTM_SSE2_INTRINSICS)
471     Объявляет — constexpr __m128 control_wzyx = RTM_VECTOR4F_MAKE(0.0F, -0.0F, 0.0F, -0.0F);
472     Объявляет — constexpr __m128 control_zwxy = RTM_VECTOR4F_MAKE(0.0F, 0.0F, -0.0F, -0.0F);
473     Объявляет — constexpr __m128 control_yxwz = RTM_VECTOR4F_MAKE(-0.0F, 0.0F, 0.0F, -0.0F);
475     Объявляет — const __m128 r_xxxx = _mm_shuffle_ps(rhs, rhs, _MM_SHUFFLE(0, 0, 0, 0));
476     Объявляет — const __m128 r_yyyy = _mm_shuffle_ps(rhs, rhs, _MM_SHUFFLE(1, 1, 1, 1));
477     Объявляет — const __m128 r_zzzz = _mm_shuffle_ps(rhs, rhs, _MM_SHUFFLE(2, 2, 2, 2));
478     Объявляет — const __m128 r_wwww = _mm_shuffle_ps(rhs, rhs, _MM_SHUFFLE(3, 3, 3, 3));
480     Объявляет — const __m128 lxrw_lyrw_lzrw_lwrw = _mm_mul_ps(r_wwww, lhs);
481     Объявляет — const __m128 l_wzyx = _mm_shuffle_ps(lhs, lhs,_MM_SHUFFLE(0, 1, 2, 3));
483     Объявляет — const __m128 lwrx_lzrx_lyrx_lxrx = _mm_mul_ps(r_xxxx, l_wzyx);
484     Объявляет — const __m128 l_zwxy = _mm_shuffle_ps(l_wzyx, l_wzyx,_MM_SHUFFLE(2, 3, 0, 1));
486     Объявляет — const __m128 lwrx_nlzrx_lyrx_nlxrx = _mm_xor_ps(lwrx_lzrx_lyrx_lxrx, control_wzyx);
488     Объявляет — const __m128 lzry_lwry_lxry_lyry = _mm_mul_ps(r_yyyy, l_zwxy);
489     Объявляет — const __m128 l_yxwz = _mm_shuffle_ps(l_zwxy, l_zwxy,_MM_SHUFFLE(0, 1, 2, 3));
491     Объявляет — const __m128 lzry_lwry_nlxry_nlyry = _mm_xor_ps(lzry_lwry_lxry_lyry, control_zwxy);
493     Объявляет — const __m128 lyrz_lxrz_lwrz_lzrz = _mm_mul_ps(r_zzzz, l_yxwz);
494     Объявляет — const __m128 result0 = _mm_add_ps(lxrw_lyrw_lzrw_lwrw, lwrx_nlzrx_lyrx_nlxrx);
496     Объявляет — const __m128 nlyrz_lxrz_lwrz_wlzrz = _mm_xor_ps(lyrz_lxrz_lwrz_lzrz, control_yxwz);
497     Объявляет — const __m128 result1 = _mm_add_ps(lzry_lwry_nlxry_nlyry, nlyrz_lxrz_lwrz_wlzrz);
498     Возвращает _mm_add_ps(result0, result1)
499     Ветка препроцессора — #elif defined(RTM_NEON64_INTRINSICS)
505       Объявляет — const float32x4_t y_x_w_z = vrev64q_f32(lhs);
508       Объявляет — const float32x4_t neg_lhs = vnegq_f32(lhs);
511       Объявляет — float32x4x2_t y_nx_w_nz__x_ny_z_nw = vtrnq_f32(y_x_w_z, neg_lhs);
514       Объявляет — float32x4_t l_wzyx = vcombine_f32(vget_high_f32(y_nx_w_nz__x_ny_z_nw.val[0]), vget_low_f32(y_nx_w_nz__x_ny_z_nw.val[0]));
517       Объявляет — float32x4_t l_zwxy = vcombine_f32(vget_high_f32(lhs), vget_low_f32(neg_lhs));
520       Объявляет — float32x4_t nw_z_ny_x = vnegq_f32(l_wzyx);
523       Объявляет — float32x4_t l_yxwz = vcombine_f32(vget_high_f32(nw_z_ny_x), vget_low_f32(l_wzyx));
525       Объявляет — const float32x2_t r_xy = vget_low_f32(rhs);
526       Объявляет — const float32x2_t r_zw = vget_high_f32(rhs);
528       Объявляет — const float32x4_t lxrw_lyrw_lzrw_lwrw = vmulq_lane_f32(lhs, r_zw, 1);
530       Ветка препроцессора — #if defined(RTM_NEON64_INTRINSICS)
531         Объявляет — const float32x4_t result0 = vfmaq_lane_f32(lxrw_lyrw_lzrw_lwrw, l_wzyx, r_xy, 0);
532         Объявляет — const float32x4_t result1 = vfmaq_lane_f32(result0, l_zwxy, r_xy, 1);
533         Возвращает vfmaq_lane_f32(result1, l_yxwz, r_zw, 0)
534         Ветка препроцессора — #else
535           Объявляет — const float32x4_t result0 = vmlaq_lane_f32(lxrw_lyrw_lzrw_lwrw, l_wzyx, r_xy, 0);
536           Объявляет — const float32x4_t result1 = vmlaq_lane_f32(result0, l_zwxy, r_xy, 1);
537           Возвращает vmlaq_lane_f32(result1, l_yxwz, r_zw, 0)
539       Ветка препроцессора — #else
541         Объявляет — const float lhs_x = quat_get_x(lhs);
542         Объявляет — const float lhs_y = quat_get_y(lhs);
543         Объявляет — const float lhs_z = quat_get_z(lhs);
544         Объявляет — const float lhs_w = quat_get_w(lhs);
546         Объявляет — const float rhs_x = quat_get_x(rhs);
547         Объявляет — const float rhs_y = quat_get_y(rhs);
548         Объявляет — const float rhs_z = quat_get_z(rhs);
549         Объявляет — const float rhs_w = quat_get_w(rhs);
551         Объявляет — const float x = (rhs_w * lhs_x) + (rhs_x * lhs_w) + (rhs_y * lhs_z) - (rhs_z * lhs_y);
552         Объявляет — const float y = (rhs_w * lhs_y) - (rhs_x * lhs_z) + (rhs_y * lhs_w) + (rhs_z * lhs_x);
553         Объявляет — const float z = (rhs_w * lhs_z) + (rhs_x * lhs_y) - (rhs_y * lhs_x) + (rhs_z * lhs_w);
554         Объявляет — const float w = (rhs_w * lhs_w) - (rhs_x * lhs_x) - (rhs_y * lhs_y) - (rhs_z * lhs_z);
556         Возвращает quat_set(x, y, z, w)
```

<a id="sym-30787"></a>

## rtm::quat_mul_vector3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 564 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::quat_mul_vector3(vector4f_arg0 vector,quatf_arg1 rotation)
```

Границы Ctags · строки 564–670

```
566 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
567   Объявляет — const __m128 inv_rotation = quat_conjugate(rotation);
577   Объявляет — __m128 temp;
579   Объявляет — const __m128 rotation_tmp0 = _mm_shuffle_ps(rotation, inv_rotation, _MM_SHUFFLE(3, 0, 2, 1));
580   Объявляет — const __m128 rotation_tmp1 = _mm_shuffle_ps(rotation, inv_rotation, _MM_SHUFFLE(3, 1, 2, 0));
582   Объявляет — const __m128 v_xxxx = _mm_shuffle_ps(vector, vector, _MM_SHUFFLE(0, 0, 0, 0));
583   Объявляет — const __m128 v_yyyy = _mm_shuffle_ps(vector, vector, _MM_SHUFFLE(1, 1, 1, 1));
584   Объявляет — const __m128 v_zzzz = _mm_shuffle_ps(vector, vector, _MM_SHUFFLE(2, 2, 2, 2));
586   Объявляет — const __m128 rotation_tmp2 = _mm_shuffle_ps(rotation_tmp0, rotation_tmp1, _MM_SHUFFLE(0, 2, 1, 3));
587   Объявляет — const __m128 lwrx_lzrx_lyrx_lxrx = _mm_mul_ps(v_xxxx, rotation_tmp2);
589   Объявляет — const __m128 rotation_tmp3 = _mm_shuffle_ps(inv_rotation, rotation, _MM_SHUFFLE(1, 0, 3, 2));
590   Объявляет — const __m128 lzry_lwry_lxry_lyry = _mm_mul_ps(v_yyyy, rotation_tmp3);
592   Объявляет — const __m128 rotation_tmp4 = _mm_shuffle_ps(rotation_tmp0, rotation_tmp1, _MM_SHUFFLE(1, 3, 2, 0));
593   Объявляет — const __m128 lyrz_lxrz_lwrz_lzrz = _mm_mul_ps(v_zzzz, rotation_tmp4);
595   Записывает в temp значение _mm_add_ps(_mm_add_ps(lwrx_lzrx_lyrx_lxrx, lzry_lwry_lxry_lyry), lyrz_lxrz_lwrz_lzrz)
600   Объявляет — const __m128 rotation_tmp0 = _mm_shuffle_ps(rotation, inv_rotation, _MM_SHUFFLE(2, 0, 2, 0));
602   Объявляет — __m128 r_xxxx = _mm_shuffle_ps(rotation_tmp0, rotation_tmp0, _MM_SHUFFLE(2, 0, 2, 0));
603   Объявляет — __m128 r_yyyy = _mm_shuffle_ps(rotation, inv_rotation, _MM_SHUFFLE(1, 1, 1, 1));
604   Объявляет — __m128 r_zzzz = _mm_shuffle_ps(rotation_tmp0, rotation_tmp0, _MM_SHUFFLE(3, 1, 1, 3));
605   Объявляет — __m128 r_wwww = _mm_shuffle_ps(rotation, rotation, _MM_SHUFFLE(3, 3, 3, 3));
607   Объявляет — __m128 lxrw_lyrw_lzrw_lwrw = _mm_mul_ps(r_wwww, temp);
609   Объявляет — __m128 t_wzyx = _mm_shuffle_ps(temp, temp, _MM_SHUFFLE(0, 1, 2, 3));
610   Объявляет — __m128 lwrx_lzrx_lyrx_lxrx = _mm_mul_ps(r_xxxx, t_wzyx);
612   Объявляет — __m128 t_zwxy = _mm_shuffle_ps(t_wzyx, t_wzyx, _MM_SHUFFLE(2, 3, 0, 1));
613   Объявляет — __m128 lzry_lwry_lxry_lyry = _mm_mul_ps(r_yyyy, t_zwxy);
615   Объявляет — __m128 t_yxwz = _mm_shuffle_ps(t_zwxy, t_zwxy, _MM_SHUFFLE(0, 1, 2, 3));
616   Объявляет — __m128 lyrz_lxrz_lwrz_lzrz = _mm_mul_ps(r_zzzz, t_yxwz);
618   Объявляет — __m128 result0 = _mm_add_ps(lxrw_lyrw_lzrw_lwrw, lwrx_lzrx_lyrx_lxrx);
619   Объявляет — __m128 result1 = _mm_add_ps(lzry_lwry_lxry_lyry, lyrz_lxrz_lwrz_lzrz);
620   Возвращает _mm_add_ps(result0, result1)
622   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
624     Объявляет — const float32x4_t n_rotation = vnegq_f32(rotation);
627     Объявляет — float temp_x;
628     Объявляет — float temp_y;
629     Объявляет — float temp_z;
630     Объявляет — float temp_w;
632     Объявляет — const float lhs_x = quat_get_x(n_rotation);
633     Объявляет — const float lhs_y = quat_get_y(n_rotation);
634     Объявляет — const float lhs_z = quat_get_z(n_rotation);
635     Объявляет — const float lhs_w = quat_get_w(rotation);
637     Объявляет — const float rhs_x = quat_get_x(vector);
638     Объявляет — const float rhs_y = quat_get_y(vector);
639     Объявляет — const float rhs_z = quat_get_z(vector);
641     Записывает в temp_x значение (rhs_x * lhs_w) + (rhs_y * lhs_z) - (rhs_z * lhs_y)
642     Записывает в temp_y значение -(rhs_x * lhs_z) + (rhs_y * lhs_w) + (rhs_z * lhs_x)
643     Записывает в temp_z значение (rhs_x * lhs_y) - (rhs_y * lhs_x) + (rhs_z * lhs_w)
644     Записывает в temp_w значение -(rhs_x * lhs_x) - (rhs_y * lhs_y) - (rhs_z * lhs_z)
649     Объявляет — const float lhs_x = temp_x;
650     Объявляет — const float lhs_y = temp_y;
651     Объявляет — const float lhs_z = temp_z;
652     Объявляет — const float lhs_w = temp_w;
654     Объявляет — const float rhs_x = quat_get_x(rotation);
655     Объявляет — const float rhs_y = quat_get_y(rotation);
656     Объявляет — const float rhs_z = quat_get_z(rotation);
657     Объявляет — const float rhs_w = quat_get_w(rotation);
659     Объявляет — const float x = (rhs_w * lhs_x) + (rhs_x * lhs_w) + (rhs_y * lhs_z) - (rhs_z * lhs_y);
660     Объявляет — const float y = (rhs_w * lhs_y) - (rhs_x * lhs_z) + (rhs_y * lhs_w) + (rhs_z * lhs_x);
661     Объявляет — const float z = (rhs_w * lhs_z) + (rhs_x * lhs_y) - (rhs_y * lhs_x) + (rhs_z * lhs_w);
663     Возвращает vector_set(x, y, z, z)
665     Ветка препроцессора — #else
666       Объявляет — quatf vector_quat = quat_set_w(vector_to_quat(vector), 0.0f);
667       Объявляет — quatf inv_rotation = quat_conjugate(rotation);
668       Возвращает quat_to_vector(quat_mul(quat_mul(inv_rotation, vector_quat), rotation))
```

<a id="sym-30788"></a>

## rtm::rtm_impl::quatf_quat_dot::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 682 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_dot::operator float() const
```

Границы Ctags · строки 682–697

```
684 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS) && 0
686   Возвращает _mm_cvtss_f32(_mm_dp_ps(lhs, rhs, 0xFF))
687   Ветка препроцессора — #elif defined(RTM_SSE2_INTRINSICS)
688     Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(lhs, rhs);
689     Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
690     Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
691     Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
692     Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
693     Возвращает _mm_cvtss_f32(x2y2z2w2_0_0_0)
694     Ветка препроцессора — #else
695       Возвращает (quat_get_x(lhs) * quat_get_x(rhs)) + (quat_get_y(lhs) * quat_get_y(rhs)) + (quat_get_z(lhs) * quat_get_z(rhs)) + (quat_get_w(lhs) * quat_get_w(rhs))
```

<a id="sym-30789"></a>

## rtm::rtm_impl::quatf_quat_dot::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 700 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_dot::operator scalarf() const
```

Границы Ctags · строки 700–713

```
702 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS) && 0
704   Возвращает scalarf{ _mm_cvtss_f32(_mm_dp_ps(lhs, rhs, 0xFF)) }
705   Ветка препроцессора — #else
706     Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(lhs, rhs);
707     Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
708     Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
709     Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
710     Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
711     Возвращает scalarf{ x2y2z2w2_0_0_0 }
```

<a id="sym-30790"></a>

## rtm::quat_dot

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 724 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_dot RTM_SIMD_CALL rtm::quat_dot(quatf_arg0 lhs,quatf_arg1 rhs)
```

AST · строки 724–727

```
726 Возвращает rtm_impl::quatf_quat_dot{ lhs, rhs }
```

<a id="sym-30791"></a>

## rtm::quat_length_squared

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 732 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_dot RTM_SIMD_CALL rtm::quat_length_squared(quatf_arg0 input)
```

AST · строки 732–735

```
734 Возвращает rtm_impl::quatf_quat_dot{ input, input }
```

<a id="sym-30792"></a>

## rtm::rtm_impl::quatf_quat_length::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 747 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_length::operator float() const
```

Границы Ctags · строки 747–751

```
749 Объявляет — const scalarf len_sq = quat_length_squared(input);
750 Возвращает scalar_cast(scalar_sqrt(len_sq))
```

<a id="sym-30793"></a>

## rtm::rtm_impl::quatf_quat_length::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 754 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_length::operator scalarf() const
```

Границы Ctags · строки 754–758

```
756 Объявляет — const scalarf len_sq = quat_length_squared(input);
757 Возвращает scalar_sqrt(len_sq)
```

<a id="sym-30794"></a>

## rtm::quat_length

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 768 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_length RTM_SIMD_CALL rtm::quat_length(quatf_arg0 input)
```

AST · строки 768–771

```
770 Возвращает rtm_impl::quatf_quat_length{ input }
```

<a id="sym-30795"></a>

## rtm::rtm_impl::quatf_quat_length_reciprocal::operator float

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 783 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_length_reciprocal::operator float() const
```

Границы Ctags · строки 783–787

```
785 Объявляет — const scalarf len_sq = quat_length_squared(input);
786 Возвращает scalar_cast(scalar_sqrt_reciprocal(len_sq))
```

<a id="sym-30796"></a>

## rtm::rtm_impl::quatf_quat_length_reciprocal::operator scalarf

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 790 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE RTM_SIMD_CALL rtm::rtm_impl::quatf_quat_length_reciprocal::operator scalarf() const
```

Границы Ctags · строки 790–794

```
792 Объявляет — const scalarf len_sq = quat_length_squared(input);
793 Возвращает scalar_sqrt_reciprocal(len_sq)
```

<a id="sym-30797"></a>

## rtm::quat_length_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 804 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::quatf_quat_length_reciprocal RTM_SIMD_CALL rtm::quat_length_reciprocal(quatf_arg0 input)
```

AST · строки 804–807

```
806 Возвращает rtm_impl::quatf_quat_length_reciprocal{ input }
```

<a id="sym-30798"></a>

## rtm::quat_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 814 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_normalize(quatf_arg0 input)
```

Границы Ctags · строки 814–858

```
816 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
818   Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(input, input);
819   Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
820   Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
821   Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
822   Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
826   Объявляет — __m128 dot = x2y2z2w2_0_0_0;
830   Объявляет — __m128 half = _mm_set_ss(0.5F);
831   Объявляет — __m128 input_half_v = _mm_mul_ss(dot, half);
832   Объявляет — __m128 x0 = _mm_rsqrt_ss(dot);
835   Объявляет — __m128 x1 = _mm_mul_ss(x0, x0);
836   Записывает в x1 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x1))
837   Записывает в x1 значение _mm_add_ss(_mm_mul_ss(x0, x1), x0)
840   Объявляет — __m128 x2 = _mm_mul_ss(x1, x1);
841   Записывает в x2 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x2))
842   Записывает в x2 значение _mm_add_ss(_mm_mul_ss(x1, x2), x1)
845   Объявляет — __m128 inv_len = _mm_shuffle_ps(x2, x2, _MM_SHUFFLE(0, 0, 0, 0));
848   Возвращает _mm_mul_ps(input, inv_len)
849   Ветка препроцессора — #elif defined (RTM_NEON_INTRINSICS)
851     Объявляет — float inv_len = 1.0F / scalar_sqrt(vector_length_squared(input));
852     Возвращает vector_mul(input, inv_len)
853     Ветка препроцессора — #else
855       Объявляет — float inv_len = quat_length_reciprocal(input);
856       Возвращает vector_to_quat(vector_mul(quat_to_vector(input), inv_len))
```

<a id="sym-30799"></a>

## rtm::quat_normalize_deterministic

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 868 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_normalize_deterministic(quatf_arg0 input)
```

Границы Ctags · строки 868–890

```
870 Объявляет — vector4f inputv = quat_to_vector(input);
875 Объявляет — vector4f input_sq = vector_mul(inputv, inputv);
876 Объявляет — volatile float x_sq = vector_get_x(input_sq);
877 Объявляет — volatile float y_sq = vector_get_y(input_sq);
878 Объявляет — volatile float z_sq = vector_get_z(input_sq);
879 Объявляет — volatile float w_sq = vector_get_w(input_sq);
880 Объявляет — volatile float sum_xy_sq = x_sq + y_sq;
881 Объявляет — volatile float sum_zw_sq = z_sq + w_sq;
882 Объявляет — float len_sq = sum_xy_sq + sum_zw_sq;
888 Объявляет — volatile double len = scalar_sqrt(double(len_sq));
889 Возвращает vector_to_quat(vector_div(inputv, vector_set(float(len))))
```

<a id="sym-30800"></a>

## rtm::quat_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 903 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_lerp(quatf_arg0 start,quatf_arg1 end,float alpha)
```

Границы Ctags · строки 903–1024

```
905 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
907   Объявляет — __m128 dot;
908   Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
916     Записывает в dot значение _mm_dp_ps(start, end, 0xFF)
917     Ветка препроцессора — #else
919       Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(start, end);
920       Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
921       Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
922       Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
923       Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
927       Записывает в dot значение _mm_shuffle_ps(x2y2z2w2_0_0_0, x2y2z2w2_0_0_0, _MM_SHUFFLE(0, 0, 0, 0))
933   Объявляет — __m128 bias = _mm_and_ps(dot, _mm_set_ps1(-0.0F));
937   Объявляет — __m128 alpha_ = _mm_set_ps1(alpha);
938   Объявляет — __m128 interpolated_rotation = _mm_add_ps(_mm_sub_ps(start, _mm_mul_ps(alpha_, start)), _mm_mul_ps(alpha_, _mm_xor_ps(end, bias)));
942   Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(interpolated_rotation, interpolated_rotation);
943   Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
944   Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
945   Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
946   Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
950   Записывает в dot значение x2y2z2w2_0_0_0
954   Объявляет — __m128 half = _mm_set_ss(0.5F);
955   Объявляет — __m128 input_half_v = _mm_mul_ss(dot, half);
956   Объявляет — __m128 x0 = _mm_rsqrt_ss(dot);
959   Объявляет — __m128 x1 = _mm_mul_ss(x0, x0);
960   Записывает в x1 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x1))
961   Записывает в x1 значение _mm_add_ss(_mm_mul_ss(x0, x1), x0)
964   Объявляет — __m128 x2 = _mm_mul_ss(x1, x1);
965   Записывает в x2 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x2))
966   Записывает в x2 значение _mm_add_ss(_mm_mul_ss(x1, x2), x1)
969   Объявляет — __m128 inv_len = _mm_shuffle_ps(x2, x2, _MM_SHUFFLE(0, 0, 0, 0));
972   Возвращает _mm_mul_ps(interpolated_rotation, inv_len)
973   Ветка препроцессора — #elif defined (RTM_NEON64_INTRINSICS)
976     Объявляет — float dot = vector_dot(start, end);
977     Объявляет — float bias = dot >= 0.0F ? 1.0F : -1.0F;
979     Объявляет — vector4f interpolated_rotation = vector_mul_add(vector_mul(end, bias), alpha, vector_neg_mul_sub(start, alpha, start));
981     Объявляет — float inv_len = 1.0F / scalar_sqrt(vector_length_squared(interpolated_rotation));
982     Возвращает vector_mul(interpolated_rotation, inv_len)
983     Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
985       Объявляет — float32x4_t x2_y2_z2_w2 = vmulq_f32(start, end);
986       Объявляет — float32x2_t x2_y2 = vget_low_f32(x2_y2_z2_w2);
987       Объявляет — float32x2_t z2_w2 = vget_high_f32(x2_y2_z2_w2);
988       Объявляет — float32x2_t x2z2_y2w2 = vadd_f32(x2_y2, z2_w2);
989       Объявляет — float32x2_t x2y2z2w2 = vpadd_f32(x2z2_y2w2, x2z2_y2w2);
994       Объявляет — uint32x2_t bias = vand_u32(vreinterpret_u32_f32(x2y2z2w2), vdup_n_u32(0x80000000));
998       Объявляет — float32x4_t end_biased = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(end), vcombine_u32(bias, bias)));
999       Объявляет — float32x4_t interpolated_rotation = vmlaq_n_f32(vmlsq_n_f32(start, start, alpha), end_biased, alpha);
1003       Записывает в x2_y2_z2_w2 значение vmulq_f32(interpolated_rotation, interpolated_rotation)
1004       Записывает в x2_y2 значение vget_low_f32(x2_y2_z2_w2)
1005       Записывает в z2_w2 значение vget_high_f32(x2_y2_z2_w2)
1006       Записывает в x2z2_y2w2 значение vadd_f32(x2_y2, z2_w2)
1007       Записывает в x2y2z2w2 значение vpadd_f32(x2z2_y2w2, x2z2_y2w2)
1009       Объявляет — float dot = vget_lane_f32(x2y2z2w2, 0);
1012       Объявляет — float inv_len = 1.0F / scalar_sqrt(dot);
1013       Возвращает vector_mul(interpolated_rotation, inv_len)
1014       Ветка препроцессора — #else
1016         Объявляет — vector4f start_vector = quat_to_vector(start);
1017         Объявляет — vector4f end_vector = quat_to_vector(end);
1018         Объявляет — float dot = vector_dot(start_vector, end_vector);
1019         Объявляет — float bias = dot >= 0.0F ? 1.0F : -1.0F;
1021         Объявляет — vector4f interpolated_rotation = vector_mul_add(vector_mul(end_vector, bias), alpha, vector_neg_mul_sub(start_vector, alpha, start_vector));
1022         Возвращает quat_normalize(vector_to_quat(interpolated_rotation))
```

<a id="sym-30801"></a>

## rtm::quat_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1038 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_lerp(quatf_arg0 start,quatf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 1038–1107

```
1041 Объявляет — __m128 dot;
1042 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
1050   Записывает в dot значение _mm_dp_ps(start, end, 0xFF)
1051   Ветка препроцессора — #else
1053     Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(start, end);
1054     Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
1055     Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
1056     Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
1057     Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
1061     Записывает в dot значение _mm_shuffle_ps(x2y2z2w2_0_0_0, x2y2z2w2_0_0_0, _MM_SHUFFLE(0, 0, 0, 0))
1067 Объявляет — __m128 bias = _mm_and_ps(dot, _mm_set_ps1(-0.0F));
1071 Объявляет — __m128 alpha_ = _mm_shuffle_ps(alpha.value, alpha.value, _MM_SHUFFLE(0, 0, 0, 0));
1072 Объявляет — __m128 interpolated_rotation = _mm_add_ps(_mm_sub_ps(start, _mm_mul_ps(alpha_, start)), _mm_mul_ps(alpha_, _mm_xor_ps(end, bias)));
1076 Объявляет — __m128 x2_y2_z2_w2 = _mm_mul_ps(interpolated_rotation, interpolated_rotation);
1077 Объявляет — __m128 z2_w2_0_0 = _mm_shuffle_ps(x2_y2_z2_w2, x2_y2_z2_w2, _MM_SHUFFLE(0, 0, 3, 2));
1078 Объявляет — __m128 x2z2_y2w2_0_0 = _mm_add_ps(x2_y2_z2_w2, z2_w2_0_0);
1079 Объявляет — __m128 y2w2_0_0_0 = _mm_shuffle_ps(x2z2_y2w2_0_0, x2z2_y2w2_0_0, _MM_SHUFFLE(0, 0, 0, 1));
1080 Объявляет — __m128 x2y2z2w2_0_0_0 = _mm_add_ps(x2z2_y2w2_0_0, y2w2_0_0_0);
1084 Записывает в dot значение x2y2z2w2_0_0_0
1088 Объявляет — __m128 half = _mm_set_ss(0.5F);
1089 Объявляет — __m128 input_half_v = _mm_mul_ss(dot, half);
1090 Объявляет — __m128 x0 = _mm_rsqrt_ss(dot);
1093 Объявляет — __m128 x1 = _mm_mul_ss(x0, x0);
1094 Записывает в x1 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x1))
1095 Записывает в x1 значение _mm_add_ss(_mm_mul_ss(x0, x1), x0)
1098 Объявляет — __m128 x2 = _mm_mul_ss(x1, x1);
1099 Записывает в x2 значение _mm_sub_ss(half, _mm_mul_ss(input_half_v, x2))
1100 Записывает в x2 значение _mm_add_ss(_mm_mul_ss(x1, x2), x1)
1103 Объявляет — __m128 inv_len = _mm_shuffle_ps(x2, x2, _MM_SHUFFLE(0, 0, 0, 0));
1106 Возвращает _mm_mul_ps(interpolated_rotation, inv_len)
```

<a id="sym-30802"></a>

## rtm::quat_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1116 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_slerp(quatf_arg0 start,quatf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 1116–1145

```
1118 Объявляет — vector4f start_v = quat_to_vector(start);
1119 Объявляет — vector4f end_v = quat_to_vector(end);
1121 Объявляет — vector4f cos_half_angle_v = vector_dot(start_v, end_v);
1122 Объявляет — mask4f is_angle_negative = vector_less_than(cos_half_angle_v, vector_zero());
1125 Записывает в end_v значение vector_select(is_angle_negative, vector_neg(end_v), end_v)
1126 Записывает в cos_half_angle_v значение vector_select(is_angle_negative, vector_neg(cos_half_angle_v), cos_half_angle_v)
1129 Записывает в cos_half_angle_v значение vector_clamp(cos_half_angle_v, vector_set(-1.0F), vector_set(1.0F))
1131 Объявляет — scalarf cos_half_angle = vector_get_x(cos_half_angle_v);
1132 Объявляет — scalarf half_angle = scalar_acos(cos_half_angle);
1133 Объявляет — scalarf sin_half_angle = scalar_sqrt(scalar_sub(scalar_set(1.0F), scalar_mul(cos_half_angle, cos_half_angle)));
1134 Объявляет — scalarf inv_sin_half_angle = scalar_reciprocal(sin_half_angle);
1136 Объявляет — scalarf start_contribution_angle = scalar_mul(scalar_sub(scalar_set(1.0F), alpha), half_angle);
1137 Объявляет — scalarf end_contribution_angle = scalar_mul(alpha, half_angle);
1138 Объявляет — vector4f contribution_angles = vector_set(start_contribution_angle, end_contribution_angle, start_contribution_angle, end_contribution_angle);
1139 Объявляет — vector4f contributions = vector_mul(vector_sin(contribution_angles), inv_sin_half_angle);
1140 Объявляет — vector4f start_contribution = vector_dup_x(contributions);
1141 Объявляет — vector4f end_contribution = vector_dup_y(contributions);
1143 Объявляет — vector4f result = vector_add(vector_mul(start_v, start_contribution), vector_mul(end_v, end_contribution));
1144 Возвращает vector_to_quat(result)
```

<a id="sym-30803"></a>

## rtm::quat_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1153 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_slerp(quatf_arg0 start,quatf_arg1 end,float alpha)
```

Границы Ctags · строки 1153–1183

```
1155 Объявляет — vector4f start_v = quat_to_vector(start);
1156 Объявляет — vector4f end_v = quat_to_vector(end);
1157 Объявляет — scalarf alpha_s = scalar_set(alpha);
1159 Объявляет — vector4f cos_half_angle_v = vector_dot(start_v, end_v);
1160 Объявляет — mask4f is_angle_negative = vector_less_than(cos_half_angle_v, vector_zero());
1163 Записывает в end_v значение vector_select(is_angle_negative, vector_neg(end_v), end_v)
1164 Записывает в cos_half_angle_v значение vector_select(is_angle_negative, vector_neg(cos_half_angle_v), cos_half_angle_v)
1167 Записывает в cos_half_angle_v значение vector_clamp(cos_half_angle_v, vector_set(-1.0F), vector_set(1.0F))
1169 Объявляет — scalarf cos_half_angle = vector_get_x(cos_half_angle_v);
1170 Объявляет — scalarf half_angle = scalar_acos(cos_half_angle);
1171 Объявляет — scalarf sin_half_angle = scalar_sqrt(scalar_sub(scalar_set(1.0F), scalar_mul(cos_half_angle, cos_half_angle)));
1172 Объявляет — scalarf inv_sin_half_angle = scalar_reciprocal(sin_half_angle);
1174 Объявляет — scalarf start_contribution_angle = scalar_mul(scalar_sub(scalar_set(1.0F), alpha_s), half_angle);
1175 Объявляет — scalarf end_contribution_angle = scalar_mul(alpha_s, half_angle);
1176 Объявляет — vector4f contribution_angles = vector_set(start_contribution_angle, end_contribution_angle, start_contribution_angle, end_contribution_angle);
1177 Объявляет — vector4f contributions = vector_mul(vector_sin(contribution_angles), inv_sin_half_angle);
1178 Объявляет — vector4f start_contribution = vector_dup_x(contributions);
1179 Объявляет — vector4f end_contribution = vector_dup_y(contributions);
1181 Объявляет — vector4f result = vector_add(vector_mul(start_v, start_contribution), vector_mul(end_v, end_contribution));
1182 Возвращает vector_to_quat(result)
```

<a id="sym-30804"></a>

## rtm::quat_neg

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1188 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_neg(quatf_arg0 input)
```

Границы Ctags · строки 1188–1198

```
1190 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
1191   Объявляет — constexpr __m128 signs = RTM_VECTOR4F_MAKE(-0.0F, -0.0F, -0.0F, -0.0F);
1192   Возвращает _mm_xor_ps(input, signs)
1193   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
1194     Возвращает vnegq_f32(input)
1195     Ветка препроцессора — #else
1196       Возвращает vector_to_quat(vector_mul(quat_to_vector(input), -1.0F))
```

<a id="sym-30805"></a>

## rtm::quat_rotation_log

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1203 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_rotation_log(quatf_arg0 input)
```

Границы Ctags · строки 1203–1232

```
1220 Объявляет — const vector4f input_v = quat_to_vector(input);
1221 Объявляет — const scalarf input_w = scalar_clamp((scalarf)quat_get_w(input), scalar_set(-1.0F), scalar_set(1.0F));
1222 Объявляет — const scalarf half_angle = scalar_acos(input_w);
1223 Объявляет — const scalarf xyz_inv_len = vector_length_reciprocal3(input_v);
1224 Объявляет — vector4f result_xyz = vector_mul(input_v, scalar_mul(xyz_inv_len, half_angle));
1228 Объявляет — const mask4f is_input_near_identity = vector_greater_than(vector_set(input_w), vector_set(1.0F - 1.0E-6F));
1229 Записывает в result_xyz значение vector_select(is_input_near_identity, input_v, result_xyz)
1231 Возвращает vector_to_quat(vector_set_w(result_xyz, 0.0F))
```

<a id="sym-30806"></a>

## rtm::quat_rotation_exp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1238 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::quat_rotation_exp(quatf_arg0 input)
```

Границы Ctags · строки 1238–1272

```
1256 Объявляет — const vector4f input_v = quat_to_vector(input);
1257 Объявляет — const scalarf input_len = vector_length3(input_v);
1258 Объявляет — const vector4f input_len_v = vector_set(input_len);
1259 Объявляет — const vector4f input_normalized = vector_div(input_v, input_len_v);
1260 Объявляет — const vector4f sincos = scalar_sincos(input_len);
1262 Объявляет — vector4f result_xyz = vector_mul(input_normalized, vector_dup_x(sincos));
1266 Объявляет — const mask4f is_input_near_zero = vector_less_than(input_len_v, vector_set(1.0E-6F));
1267 Записывает в result_xyz значение vector_select(is_input_near_zero, input_v, result_xyz)
1269 Объявляет — const vector4f result_w = vector_dup_y(sincos);
1270 Объявляет — const vector4f result = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(result_xyz, result_w);
1271 Возвращает vector_to_quat(result)
```

<a id="sym-30807"></a>

## rtm::quat_to_axis_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1285 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void RTM_SIMD_CALL rtm::quat_to_axis_angle(quatf_arg0 input,vector4f & out_axis,float & out_angle)
```

Границы Ctags · строки 1285–1295

```
1287 Объявляет — constexpr float epsilon = 1.0E-8F;
1288 Объявляет — constexpr float epsilon_squared = epsilon * epsilon;
1290 Объявляет — const scalarf input_w = scalar_clamp((scalarf)quat_get_w(input), scalar_set(-1.0F), scalar_set(1.0F));
1291 Записывает в out_angle значение scalar_cast(scalar_acos(input_w)) * 2.0F
1293 Объявляет — const float scale_sq = scalar_max(1.0F - quat_get_w(input) * quat_get_w(input), 0.0F);
1294 Записывает в out_axis значение scale_sq >= epsilon_squared ? vector_mul(quat_to_vector(input), vector_set(scalar_sqrt_reciprocal(scale_sq))) : vector_set(1.0F, 0.0F, 0.0F)
```

<a id="sym-30808"></a>

## rtm::quat_get_axis

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1300 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::quat_get_axis(quatf_arg0 input)
```

Границы Ctags · строки 1300–1307

```
1302 Объявляет — constexpr float epsilon = 1.0E-8F;
1303 Объявляет — constexpr float epsilon_squared = epsilon * epsilon;
1305 Объявляет — const float scale_sq = scalar_max(1.0F - quat_get_w(input) * quat_get_w(input), 0.0F);
1306 Возвращает scale_sq >= epsilon_squared ? vector_mul(quat_to_vector(input), vector_set(scalar_sqrt_reciprocal(scale_sq))) : vector_set(1.0F, 0.0F, 0.0F)
```

<a id="sym-30809"></a>

## rtm::quat_get_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1312 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK float RTM_SIMD_CALL rtm::quat_get_angle(quatf_arg0 input)
```

Границы Ctags · строки 1312–1316

```
1314 Объявляет — const scalarf input_w = scalar_clamp((scalarf)quat_get_w(input), scalar_set(-1.0F), scalar_set(1.0F));
1315 Возвращает scalar_cast(scalar_acos(input_w)) * 2.0F
```

<a id="sym-30810"></a>

## rtm::quat_from_axis_angle

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1321 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_from_axis_angle(vector4f_arg0 axis,float angle)
```

Границы Ctags · строки 1321–1328

```
1323 Объявляет — vector4f sincos_ = scalar_sincos(0.5F * angle);
1324 Объявляет — vector4f sin_ = vector_dup_x(sincos_);
1325 Объявляет — scalarf cos_ = vector_get_y(sincos_);
1327 Возвращает vector_to_quat(vector_set_w(vector_mul(sin_, axis), cos_))
```

<a id="sym-30811"></a>

## rtm::quat_from_euler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1336 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK quatf RTM_SIMD_CALL rtm::quat_from_euler(float pitch,float yaw,float roll)
```

Границы Ctags · строки 1336–1353

```
1338 Объявляет — float sp;
1339 Объявляет — float sy;
1340 Объявляет — float sr;
1341 Объявляет — float cp;
1342 Объявляет — float cy;
1343 Объявляет — float cr;
1345 Вызывает scalar_sincos(pitch * 0.5F, sp, cp)
1346 Вызывает scalar_sincos(yaw * 0.5F, sy, cy)
1347 Вызывает scalar_sincos(roll * 0.5F, sr, cr)
1349 Возвращает quat_set(cr * sp * sy - sr * cp * cy, -cr * sp * cy - sr * cp * sy, cr * cp * sy - sr * sp * cy, cr * cp * cy + sr * sp * sy)
```

<a id="sym-30812"></a>

## rtm::quat_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1366 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::quat_is_finite(quatf_arg0 input)
```

Границы Ctags · строки 1366–1382

```
1368 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
1369   Объявляет — const __m128i abs_mask = _mm_set_epi32(0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL);
1370   Объявляет — __m128 abs_input = _mm_and_ps(input, _mm_castsi128_ps(abs_mask));
1372   Объявляет — const __m128 infinity = _mm_set_ps1(std::numeric_limits<float>::infinity());
1373   Объявляет — __m128 is_infinity = _mm_cmpeq_ps(abs_input, infinity);
1375   Объявляет — __m128 is_nan = _mm_cmpneq_ps(input, input);
1377   Объявляет — __m128 is_not_finite = _mm_or_ps(is_infinity, is_nan);
1378   Возвращает _mm_movemask_ps(is_not_finite) == 0
1379   Ветка препроцессора — #else
1380     Возвращает scalar_is_finite(quat_get_x(input)) && scalar_is_finite(quat_get_y(input)) && scalar_is_finite(quat_get_z(input)) && scalar_is_finite(quat_get_w(input))
```

<a id="sym-30813"></a>

## rtm::quat_is_normalized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1387 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::quat_is_normalized(quatf_arg0 input,float threshold=0.00001F)
```

Границы Ctags · строки 1387–1391

```
1389 Объявляет — float length_squared = quat_length_squared(input);
1390 Возвращает scalar_abs(length_squared - 1.0F) <= threshold
```

<a id="sym-30814"></a>

## rtm::quat_are_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1396 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::quat_are_equal(quatf_arg0 lhs,quatf_arg1 rhs)
```

Границы Ctags · строки 1396–1413

```
1398 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
1399   Объявляет — const __m128 mask = _mm_cmpeq_ps(lhs, rhs);
1401   Объявляет — bool result;
1402   Вызывает RTM_MASK4F_ALL_TRUE(mask, result)
1403   Возвращает result
1404   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
1405     Объявляет — const uint32x4_t mask = vceqq_f32(lhs, rhs);
1407     Объявляет — bool result;
1408     Вызывает RTM_MASK4F_ALL_TRUE(mask, result)
1409     Возвращает result
1410     Ветка препроцессора — #else
1411       Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z && lhs.w == rhs.w
```

<a id="sym-30815"></a>

## rtm::quat_near_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1418 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::quat_near_equal(quatf_arg0 lhs,quatf_arg1 rhs,float threshold=0.00001F)
```

Границы Ctags · строки 1418–1421

```
1420 Возвращает vector_all_near_equal(quat_to_vector(lhs), quat_to_vector(rhs), threshold)
```

<a id="sym-30816"></a>

## rtm::quat_near_identity

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/quatf.h, строка 1427 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK bool RTM_SIMD_CALL rtm::quat_near_identity(quatf_arg0 input,float threshold_angle=0.00284714461F)
```

Границы Ctags · строки 1427–1446

```
1442 Объявляет — const scalarf input_w = quat_get_w(input);
1443 Объявляет — const scalarf input_abs_w = scalar_min(scalar_abs(input_w), scalar_set(1.0F));
1444 Объявляет — const float positive_w_angle = scalar_acos(scalar_cast(input_abs_w)) * 2.0F;
1445 Возвращает positive_w_angle <= threshold_angle
```

<a id="sym-30817"></a>

## rtm::qv_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 44 · function

```
RTM_IMPL_VERSION_NAMESPACE_BEGIN RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_cast(const qvf & input)
```

Границы Ctags · строки 44–47

```
46 Возвращает qvd{ quat_cast(input.rotation), vector_cast(input.translation) }
```

<a id="sym-30818"></a>

## rtm::qv_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 53 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvd rtm::qv_mul(const qvd & lhs,const qvd & rhs)
```

Границы Ctags · строки 53–58

```
55 Объявляет — const quatd rotation = quat_mul(lhs.rotation, rhs.rotation);
56 Объявляет — const vector4d translation = vector_add(quat_mul_vector3(lhs.translation, rhs.rotation), rhs.translation);
57 Возвращает qv_set(rotation, translation)
```

<a id="sym-30819"></a>

## rtm::qv_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 64 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::qv_mul_point3(const vector4d & point,const qvd & qv)
```

Границы Ctags · строки 64–67

```
66 Возвращает vector_add(quat_mul_vector3(point, qv.rotation), qv.translation)
```

<a id="sym-30820"></a>

## rtm::qv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 72 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvd rtm::qv_inverse(const qvd & input)
```

Границы Ctags · строки 72–77

```
74 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
75 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(input.translation, inv_rotation));
76 Возвращает qv_set(inv_rotation, inv_translation)
```

<a id="sym-30821"></a>

## rtm::qv_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 82 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_normalize(const qvd & input)
```

Границы Ctags · строки 82–86

```
84 Объявляет — const quatd rotation = quat_normalize(input.rotation);
85 Возвращает qv_set(rotation, input.translation)
```

<a id="sym-30822"></a>

## rtm::qv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_lerp(const qvd & start,const qvd & end,double alpha)
```

Границы Ctags · строки 95–100

```
97 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
98 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
99 Возвращает qv_set(rotation, translation)
```

<a id="sym-30823"></a>

## rtm::qv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 110 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_lerp(const qvd & start,const qvd & end,const scalard & alpha)
```

Границы Ctags · строки 110–115

```
112 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
113 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
114 Возвращает qv_set(rotation, translation)
```

<a id="sym-30824"></a>

## rtm::qv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 122 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_slerp(const qvd & start,const qvd & end,double alpha)
```

Границы Ctags · строки 122–127

```
124 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
125 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
126 Возвращает qv_set(rotation, translation)
```

<a id="sym-30825"></a>

## rtm::qv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvd rtm::qv_slerp(const qvd & start,const qvd & end,const scalard & alpha)
```

Границы Ctags · строки 134–139

```
136 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
137 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
138 Возвращает qv_set(rotation, translation)
```

<a id="sym-30826"></a>

## rtm::qv_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvd.h, строка 145 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::qv_is_finite(const qvd & input)
```

Границы Ctags · строки 145–148

```
147 Возвращает quat_is_finite(input.rotation) && vector_is_finite3(input.translation)
```

<a id="sym-30827"></a>

## rtm::qv_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 44 · function

```
rtm::qv_cast(const qvd & input)
```

Границы Ctags · строки 44–47

```
46 Возвращает qvf{ quat_cast(input.rotation), vector_cast(input.translation) }
```

<a id="sym-30828"></a>

## rtm::qv_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 53 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvf RTM_SIMD_CALL rtm::qv_mul(qvf_arg0 lhs,qvf_arg1 rhs)
```

Границы Ctags · строки 53–58

```
55 Объявляет — const quatf rotation = quat_mul(lhs.rotation, rhs.rotation);
56 Объявляет — const vector4f translation = vector_add(quat_mul_vector3(lhs.translation, rhs.rotation), rhs.translation);
57 Возвращает qv_set(rotation, translation)
```

<a id="sym-30829"></a>

## rtm::qv_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 64 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::qv_mul_point3(vector4f_arg0 point,qvf_arg1 qv)
```

Границы Ctags · строки 64–67

```
66 Возвращает vector_add(quat_mul_vector3(point, qv.rotation), qv.translation)
```

<a id="sym-30830"></a>

## rtm::qv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 72 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvf RTM_SIMD_CALL rtm::qv_inverse(qvf_arg0 input)
```

Границы Ctags · строки 72–77

```
74 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
75 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(input.translation, inv_rotation));
76 Возвращает qv_set(inv_rotation, inv_translation)
```

<a id="sym-30831"></a>

## rtm::qv_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 82 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_normalize(qvf_arg0 input)
```

Границы Ctags · строки 82–86

```
84 Объявляет — const quatf rotation = quat_normalize(input.rotation);
85 Возвращает qv_set(rotation, input.translation)
```

<a id="sym-30832"></a>

## rtm::qv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 95 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_lerp(qvf_arg0 start,qvf_arg1 end,float alpha)
```

Границы Ctags · строки 95–100

```
97 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
98 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
99 Возвращает qv_set(rotation, translation)
```

<a id="sym-30833"></a>

## rtm::qv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 110 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_lerp(qvf_arg0 start,qvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 110–115

```
112 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
113 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
114 Возвращает qv_set(rotation, translation)
```

<a id="sym-30834"></a>

## rtm::qv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 122 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_slerp(qvf_arg0 start,qvf_arg1 end,float alpha)
```

Границы Ctags · строки 122–127

```
124 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
125 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
126 Возвращает qv_set(rotation, translation)
```

<a id="sym-30835"></a>

## rtm::qv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvf RTM_SIMD_CALL rtm::qv_slerp(qvf_arg0 start,qvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 134–139

```
136 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
137 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
138 Возвращает qv_set(rotation, translation)
```

<a id="sym-30836"></a>

## rtm::qv_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvf.h, строка 145 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::qv_is_finite(qvf_arg0 input)
```

Границы Ctags · строки 145–148

```
147 Возвращает quat_is_finite(input.rotation) && vector_is_finite3(input.translation)
```

<a id="sym-30837"></a>

## rtm::qvs_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 43 · function

```
rtm::qvs_cast(qvsf_arg0 input)
```

Границы Ctags · строки 43–46

```
45 Возвращает qvsd{ quat_cast(input.rotation), vector_cast(input.translation_scale) }
```

<a id="sym-30838"></a>

## rtm::qvs_get_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 51 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatd rtm::qvs_get_rotation(const qvsd & input)
```

Границы Ctags · строки 51–54

```
53 Возвращает input.rotation
```

<a id="sym-30839"></a>

## rtm::qvs_get_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 59 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4d rtm::qvs_get_translation(const qvsd & input)
```

Границы Ctags · строки 59–62

```
61 Возвращает input.translation_scale
```

<a id="sym-30840"></a>

## rtm::qvs_get_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 67 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector4d_vector_get_w rtm::qvs_get_scale(const qvsd & input)
```

Границы Ctags · строки 67–70

```
69 Возвращает rtm_impl::vector4d_vector_get_w{ input.translation_scale }
```

<a id="sym-30841"></a>

## rtm::qvs_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsd rtm::qvs_mul(const qvsd & lhs,const qvsd & rhs)
```

Границы Ctags · строки 76–86

```
78 Объявляет — const vector4d rhs_scale = vector_dup_w(rhs.translation_scale);
80 Объявляет — const quatd rotation = quat_mul(lhs.rotation, rhs.rotation);
81 Объявляет — const vector4d translation = vector_add(quat_mul_vector3(vector_mul(lhs.translation_scale, rhs_scale), rhs.rotation), rhs.translation_scale);
82 Объявляет — const vector4d scale_w = vector_mul(lhs.translation_scale, rhs.translation_scale);
83 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation, scale_w);
85 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30842"></a>

## rtm::qvs_mul_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 93 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsd rtm::qvs_mul_no_scale(const qvsd & lhs,const qvsd & rhs)
```

Границы Ctags · строки 93–100

```
95 Объявляет — const quatd rotation = quat_mul(lhs.rotation, rhs.rotation);
96 Объявляет — const vector4d translation = vector_add(quat_mul_vector3(lhs.translation_scale, rhs.rotation), rhs.translation_scale);
97 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation, lhs.translation_scale);
99 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30843"></a>

## rtm::qvs_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 106 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::qvs_mul_point3(const vector4d & point,const qvsd & qvs)
```

Границы Ctags · строки 106–110

```
108 Объявляет — const vector4d scale = vector_dup_w(qvs.translation_scale);
109 Возвращает vector_add(quat_mul_vector3(vector_mul(scale, point), qvs.rotation), qvs.translation_scale)
```

<a id="sym-30844"></a>

## rtm::qvs_mul_point3_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 116 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::qvs_mul_point3_no_scale(const vector4d & point,const qvsd & qvs)
```

Границы Ctags · строки 116–119

```
118 Возвращает vector_add(quat_mul_vector3(point, qvs.rotation), qvs.translation_scale)
```

<a id="sym-30845"></a>

## rtm::qvs_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 126 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsd rtm::qvs_inverse(const qvsd & input)
```

Границы Ctags · строки 126–135

```
128 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
129 Объявляет — const vector4d inv_scale_w = vector_reciprocal(input.translation_scale);
130 Объявляет — const vector4d inv_scale = vector_dup_w(inv_scale_w);
131 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation_scale, inv_scale), inv_rotation));
132 Объявляет — const vector4d inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, inv_scale_w);
134 Возвращает qvsd{ inv_rotation, inv_translation_scale }
```

<a id="sym-30846"></a>

## rtm::qvs_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 142 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsd rtm::qvs_inverse(const qvsd & input,double fallback_scale,double threshold=1.0E-8)
```

Границы Ctags · строки 142–153

```
144 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
145 Объявляет — const mask4d is_scale_w_zero = vector_less_equal(vector_abs(input.translation_scale), vector_set(threshold));
146 Объявляет — const vector4d scale_w = vector_select(is_scale_w_zero, vector_set(fallback_scale), input.translation_scale);
147 Объявляет — const vector4d inv_scale_w = vector_reciprocal(scale_w);
148 Объявляет — const vector4d inv_scale = vector_dup_w(inv_scale_w);
149 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation_scale, inv_scale), inv_rotation));
150 Объявляет — const vector4d inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, inv_scale_w);
152 Возвращает qvsd{ inv_rotation, inv_translation_scale }
```

<a id="sym-30847"></a>

## rtm::qvs_inverse_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 159 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsd rtm::qvs_inverse_no_scale(const qvsd & input)
```

Границы Ctags · строки 159–166

```
161 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
162 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(input.translation_scale, inv_rotation));
163 Объявляет — const vector4d inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, input.translation_scale);
165 Возвращает qvsd{ inv_rotation, inv_translation_scale }
```

<a id="sym-30848"></a>

## rtm::qvs_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 171 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_normalize(const qvsd & input)
```

Границы Ctags · строки 171–175

```
173 Объявляет — const quatd rotation = quat_normalize(input.rotation);
174 Возвращает qvsd{ rotation, input.translation_scale }
```

<a id="sym-30849"></a>

## rtm::qvs_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 184 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_lerp(const qvsd & start,const qvsd & end,double alpha)
```

Границы Ctags · строки 184–189

```
186 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
187 Объявляет — const vector4d translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
188 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30850"></a>

## rtm::qvs_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 199 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_lerp(const qvsd & start,const qvsd & end,const scalard & alpha)
```

Границы Ctags · строки 199–204

```
201 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
202 Объявляет — const vector4d translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
203 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30851"></a>

## rtm::qvs_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 215 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_lerp_no_scale(const qvsd & start,const qvsd & end,double alpha)
```

Границы Ctags · строки 215–221

```
217 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
218 Объявляет — const vector4d translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
219 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
220 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30852"></a>

## rtm::qvs_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 232 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_lerp_no_scale(const qvsd & start,const qvsd & end,const scalard & alpha)
```

Границы Ctags · строки 232–238

```
234 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
235 Объявляет — const vector4d translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
236 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
237 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30853"></a>

## rtm::qvs_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 245 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_slerp(const qvsd & start,const qvsd & end,double alpha)
```

Границы Ctags · строки 245–250

```
247 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
248 Объявляет — const vector4d translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
249 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30854"></a>

## rtm::qvs_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 257 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_slerp(const qvsd & start,const qvsd & end,const scalard & alpha)
```

Границы Ctags · строки 257–262

```
259 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
260 Объявляет — const vector4d translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
261 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30855"></a>

## rtm::qvs_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 269 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_slerp_no_scale(const qvsd & start,const qvsd & end,double alpha)
```

Границы Ctags · строки 269–275

```
271 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
272 Объявляет — const vector4d translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
273 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
274 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30856"></a>

## rtm::qvs_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 282 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsd rtm::qvs_slerp_no_scale(const qvsd & start,const qvsd & end,const scalard & alpha)
```

Границы Ctags · строки 282–288

```
284 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
285 Объявляет — const vector4d translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
286 Объявляет — const vector4d translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
287 Возвращает qvsd{ rotation, translation_scale }
```

<a id="sym-30857"></a>

## rtm::qvs_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsd.h, строка 294 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::qvs_is_finite(const qvsd & input)
```

Границы Ctags · строки 294–297

```
296 Возвращает quat_is_finite(input.rotation) && vector_is_finite(input.translation_scale)
```

<a id="sym-30858"></a>

## rtm::qvs_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 43 · function

```
rtm::qvs_cast(const qvsd & input)
```

Границы Ctags · строки 43–46

```
45 Возвращает qvsf{ quat_cast(input.rotation), vector_cast(input.translation_scale) }
```

<a id="sym-30859"></a>

## rtm::qvs_get_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 51 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE quatf RTM_SIMD_CALL rtm::qvs_get_rotation(qvsf_arg0 input)
```

Границы Ctags · строки 51–54

```
53 Возвращает input.rotation
```

<a id="sym-30860"></a>

## rtm::qvs_get_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 59 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE vector4f RTM_SIMD_CALL rtm::qvs_get_translation(qvsf_arg0 input)
```

Границы Ctags · строки 59–62

```
61 Возвращает input.translation_scale
```

<a id="sym-30861"></a>

## rtm::qvs_get_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 67 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE rtm_impl::vector4f_vector_get_w RTM_SIMD_CALL rtm::qvs_get_scale(qvsf_arg0 input)
```

AST · строки 67–70

```
69 Возвращает rtm_impl::vector4f_vector_get_w{ input.translation_scale }
```

<a id="sym-30862"></a>

## rtm::qvs_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 76 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsf RTM_SIMD_CALL rtm::qvs_mul(qvsf_arg0 lhs,qvsf_arg1 rhs)
```

Границы Ctags · строки 76–86

```
78 Объявляет — const vector4f rhs_scale = vector_dup_w(rhs.translation_scale);
80 Объявляет — const quatf rotation = quat_mul(lhs.rotation, rhs.rotation);
81 Объявляет — const vector4f translation = vector_add(quat_mul_vector3(vector_mul(lhs.translation_scale, rhs_scale), rhs.rotation), rhs.translation_scale);
82 Объявляет — const vector4f scale_w = vector_mul(lhs.translation_scale, rhs.translation_scale);
83 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation, scale_w);
85 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30863"></a>

## rtm::qvs_mul_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 93 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsf RTM_SIMD_CALL rtm::qvs_mul_no_scale(qvsf_arg0 lhs,qvsf_arg1 rhs)
```

Границы Ctags · строки 93–100

```
95 Объявляет — const quatf rotation = quat_mul(lhs.rotation, rhs.rotation);
96 Объявляет — const vector4f translation = vector_add(quat_mul_vector3(lhs.translation_scale, rhs.rotation), rhs.translation_scale);
97 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation, lhs.translation_scale);
99 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30864"></a>

## rtm::qvs_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 106 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::qvs_mul_point3(vector4f_arg0 point,qvsf_arg1 qvs)
```

Границы Ctags · строки 106–110

```
108 Объявляет — const vector4f scale = vector_dup_w(qvs.translation_scale);
109 Возвращает vector_add(quat_mul_vector3(vector_mul(scale, point), qvs.rotation), qvs.translation_scale)
```

<a id="sym-30865"></a>

## rtm::qvs_mul_point3_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 116 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::qvs_mul_point3_no_scale(vector4f_arg0 point,qvsf_arg1 qvs)
```

Границы Ctags · строки 116–119

```
118 Возвращает vector_add(quat_mul_vector3(point, qvs.rotation), qvs.translation_scale)
```

<a id="sym-30866"></a>

## rtm::qvs_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 126 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsf RTM_SIMD_CALL rtm::qvs_inverse(qvsf_arg0 input)
```

Границы Ctags · строки 126–135

```
128 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
129 Объявляет — const vector4f inv_scale_w = vector_reciprocal(input.translation_scale);
130 Объявляет — const vector4f inv_scale = vector_dup_w(inv_scale_w);
131 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation_scale, inv_scale), inv_rotation));
132 Объявляет — const vector4f inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, inv_scale_w);
134 Возвращает qvsf{ inv_rotation, inv_translation_scale }
```

<a id="sym-30867"></a>

## rtm::qvs_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 142 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsf RTM_SIMD_CALL rtm::qvs_inverse(qvsf_arg0 input,float fallback_scale,float threshold=1.0E-8F)
```

Границы Ctags · строки 142–153

```
144 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
145 Объявляет — const mask4f is_scale_w_zero = vector_less_equal(vector_abs(input.translation_scale), vector_set(threshold));
146 Объявляет — const vector4f scale_w = vector_select(is_scale_w_zero, vector_set(fallback_scale), input.translation_scale);
147 Объявляет — const vector4f inv_scale_w = vector_reciprocal(scale_w);
148 Объявляет — const vector4f inv_scale = vector_dup_w(inv_scale_w);
149 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation_scale, inv_scale), inv_rotation));
150 Объявляет — const vector4f inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, inv_scale_w);
152 Возвращает qvsf{ inv_rotation, inv_translation_scale }
```

<a id="sym-30868"></a>

## rtm::qvs_inverse_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 159 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvsf RTM_SIMD_CALL rtm::qvs_inverse_no_scale(qvsf_arg0 input)
```

Границы Ctags · строки 159–166

```
161 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
162 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(input.translation_scale, inv_rotation));
163 Объявляет — const vector4f inv_translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(inv_translation, input.translation_scale);
165 Возвращает qvsf{ inv_rotation, inv_translation_scale }
```

<a id="sym-30869"></a>

## rtm::qvs_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 171 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_normalize(qvsf_arg0 input)
```

Границы Ctags · строки 171–175

```
173 Объявляет — const quatf rotation = quat_normalize(input.rotation);
174 Возвращает qvsf{ rotation, input.translation_scale }
```

<a id="sym-30870"></a>

## rtm::qvs_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 184 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_lerp(qvsf_arg0 start,qvsf_arg1 end,float alpha)
```

Границы Ctags · строки 184–189

```
186 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
187 Объявляет — const vector4f translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
188 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30871"></a>

## rtm::qvs_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 199 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_lerp(qvsf_arg0 start,qvsf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 199–204

```
201 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
202 Объявляет — const vector4f translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
203 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30872"></a>

## rtm::qvs_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 215 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_lerp_no_scale(qvsf_arg0 start,qvsf_arg1 end,float alpha)
```

Границы Ctags · строки 215–221

```
217 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
218 Объявляет — const vector4f translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
219 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
220 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30873"></a>

## rtm::qvs_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 232 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_lerp_no_scale(qvsf_arg0 start,qvsf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 232–238

```
234 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
235 Объявляет — const vector4f translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
236 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
237 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30874"></a>

## rtm::qvs_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 245 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_slerp(qvsf_arg0 start,qvsf_arg1 end,float alpha)
```

Границы Ctags · строки 245–250

```
247 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
248 Объявляет — const vector4f translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
249 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30875"></a>

## rtm::qvs_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 257 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_slerp(qvsf_arg0 start,qvsf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 257–262

```
259 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
260 Объявляет — const vector4f translation_scale = vector_lerp(start.translation_scale, end.translation_scale, alpha);
261 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30876"></a>

## rtm::qvs_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 269 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_slerp_no_scale(qvsf_arg0 start,qvsf_arg1 end,float alpha)
```

Границы Ctags · строки 269–275

```
271 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
272 Объявляет — const vector4f translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
273 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
274 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30877"></a>

## rtm::qvs_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 282 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvsf RTM_SIMD_CALL rtm::qvs_slerp_no_scale(qvsf_arg0 start,qvsf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 282–288

```
284 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
285 Объявляет — const vector4f translation_scale_lerp = vector_lerp(start.translation_scale, end.translation_scale, alpha);
286 Объявляет — const vector4f translation_scale = vector_mix<mix4::x, mix4::y, mix4::z, mix4::d>(translation_scale_lerp, start.translation_scale);
287 Возвращает qvsf{ rotation, translation_scale }
```

<a id="sym-30878"></a>

## rtm::qvs_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvsf.h, строка 294 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::qvs_is_finite(qvsf_arg0 input)
```

Границы Ctags · строки 294–297

```
296 Возвращает quat_is_finite(input.rotation) && vector_is_finite(input.translation_scale)
```

<a id="sym-30879"></a>

## rtm::qvv_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 45 · function

```
rtm::qvv_cast(qvvf_arg0 input)
```

Границы Ctags · строки 45–48

```
47 Возвращает qvvd{ quat_cast(input.rotation), vector_cast(input.translation), vector_cast(input.scale) }
```

<a id="sym-30880"></a>

## rtm::qvv_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvd rtm::qvv_mul(const qvvd & lhs,const qvvd & rhs)
```

Границы Ctags · строки 56–84

```
58 Объявляет — const vector4d min_scale = vector_min(lhs.scale, rhs.scale);
59 Объявляет — const vector4d scale = vector_mul(lhs.scale, rhs.scale);
61 Если (vector_any_less_than3(min_scale, vector_zero()))
64   Объявляет — const matrix3x4d lhs_mtx = matrix_from_qvv(lhs);
65   Объявляет — const matrix3x4d rhs_mtx = matrix_from_qvv(rhs);
66   Объявляет — matrix3x4d result_mtx = matrix_mul(lhs_mtx, rhs_mtx);
67   Записывает в result_mtx значение matrix_remove_scale(result_mtx)
69   Объявляет — const vector4d sign = vector_sign(scale);
70   Записывает в result_mtx.x_axis значение vector_mul(result_mtx.x_axis, vector_dup_x(sign))
71   Записывает в result_mtx.y_axis значение vector_mul(result_mtx.y_axis, vector_dup_y(sign))
72   Записывает в result_mtx.z_axis значение vector_mul(result_mtx.z_axis, vector_dup_z(sign))
74   Объявляет — const quatd rotation = quat_from_matrix(result_mtx);
75   Объявляет — const vector4d translation = result_mtx.w_axis;
76   Возвращает qvv_set(rotation, translation, scale)
78 Иначе
80   Объявляет — const quatd rotation = quat_mul(lhs.rotation, rhs.rotation);
81   Объявляет — const vector4d translation = vector_add(quat_mul_vector3(vector_mul(lhs.translation, rhs.scale), rhs.rotation), rhs.translation);
82   Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30881"></a>

## rtm::qvv_mul_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 91 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvd rtm::qvv_mul_no_scale(const qvvd & lhs,const qvvd & rhs)
```

Границы Ctags · строки 91–96

```
93 Объявляет — const quatd rotation = quat_mul(lhs.rotation, rhs.rotation);
94 Объявляет — const vector4d translation = vector_add(quat_mul_vector3(lhs.translation, rhs.rotation), rhs.translation);
95 Возвращает qvv_set(rotation, translation, lhs.scale)
```

<a id="sym-30882"></a>

## rtm::qvv_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 102 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::qvv_mul_point3(const vector4d & point,const qvvd & qvv)
```

Границы Ctags · строки 102–105

```
104 Возвращает vector_add(quat_mul_vector3(vector_mul(point, qvv.scale), qvv.rotation), qvv.translation)
```

<a id="sym-30883"></a>

## rtm::qvv_mul_point3_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 111 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d rtm::qvv_mul_point3_no_scale(const vector4d & point,const qvvd & qvv)
```

Границы Ctags · строки 111–114

```
113 Возвращает vector_add(quat_mul_vector3(point, qvv.rotation), qvv.translation)
```

<a id="sym-30884"></a>

## rtm::qvv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 121 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvd rtm::qvv_inverse(const qvvd & input)
```

Границы Ctags · строки 121–127

```
123 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
124 Объявляет — const vector4d inv_scale = vector_reciprocal(input.scale);
125 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation, inv_scale), inv_rotation));
126 Возвращает qvv_set(inv_rotation, inv_translation, inv_scale)
```

<a id="sym-30885"></a>

## rtm::qvv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 134 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvd rtm::qvv_inverse(const qvvd & input,const vector4d & fallback_scale,double threshold=1.0E-8)
```

Границы Ctags · строки 134–142

```
136 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
137 Объявляет — const mask4d is_scale_zero = vector_less_equal(vector_abs(input.scale), vector_set(threshold));
138 Объявляет — const vector4d scale = vector_select(is_scale_zero, fallback_scale, input.scale);
139 Объявляет — const vector4d inv_scale = vector_reciprocal(scale);
140 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation, inv_scale), inv_rotation));
141 Возвращает qvv_set(inv_rotation, inv_translation, inv_scale)
```

<a id="sym-30886"></a>

## rtm::qvv_inverse_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 148 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvd rtm::qvv_inverse_no_scale(const qvvd & input)
```

Границы Ctags · строки 148–153

```
150 Объявляет — const quatd inv_rotation = quat_conjugate(input.rotation);
151 Объявляет — const vector4d inv_translation = vector_neg(quat_mul_vector3(input.translation, inv_rotation));
152 Возвращает qvv_set(inv_rotation, inv_translation, input.scale)
```

<a id="sym-30887"></a>

## rtm::qvv_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 158 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_normalize(const qvvd & input)
```

Границы Ctags · строки 158–162

```
160 Объявляет — const quatd rotation = quat_normalize(input.rotation);
161 Возвращает qvv_set(rotation, input.translation, input.scale)
```

<a id="sym-30888"></a>

## rtm::qvv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 171 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_lerp(const qvvd & start,const qvvd & end,double alpha)
```

Границы Ctags · строки 171–177

```
173 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
174 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
175 Объявляет — const vector4d scale = vector_lerp(start.scale, end.scale, alpha);
176 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30889"></a>

## rtm::qvv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 187 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_lerp(const qvvd & start,const qvvd & end,const scalard & alpha)
```

Границы Ctags · строки 187–193

```
189 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
190 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
191 Объявляет — const vector4d scale = vector_lerp(start.scale, end.scale, alpha);
192 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30890"></a>

## rtm::qvv_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 204 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_lerp_no_scale(const qvvd & start,const qvvd & end,double alpha)
```

Границы Ctags · строки 204–209

```
206 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
207 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
208 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30891"></a>

## rtm::qvv_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 220 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_lerp_no_scale(const qvvd & start,const qvvd & end,const scalard & alpha)
```

Границы Ctags · строки 220–225

```
222 Объявляет — const quatd rotation = quat_lerp(start.rotation, end.rotation, alpha);
223 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
224 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30892"></a>

## rtm::qvv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 232 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_slerp(const qvvd & start,const qvvd & end,double alpha)
```

Границы Ctags · строки 232–238

```
234 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
235 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
236 Объявляет — const vector4d scale = vector_lerp(start.scale, end.scale, alpha);
237 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30893"></a>

## rtm::qvv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 245 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_slerp(const qvvd & start,const qvvd & end,const scalard & alpha)
```

Границы Ctags · строки 245–251

```
247 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
248 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
249 Объявляет — const vector4d scale = vector_lerp(start.scale, end.scale, alpha);
250 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30894"></a>

## rtm::qvv_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 258 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_slerp_no_scale(const qvvd & start,const qvvd & end,double alpha)
```

Границы Ctags · строки 258–263

```
260 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
261 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
262 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30895"></a>

## rtm::qvv_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 270 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvd rtm::qvv_slerp_no_scale(const qvvd & start,const qvvd & end,const scalard & alpha)
```

Границы Ctags · строки 270–275

```
272 Объявляет — const quatd rotation = quat_slerp(start.rotation, end.rotation, alpha);
273 Объявляет — const vector4d translation = vector_lerp(start.translation, end.translation, alpha);
274 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30896"></a>

## rtm::qvv_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvd.h, строка 281 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::qvv_is_finite(const qvvd & input)
```

Границы Ctags · строки 281–284

```
283 Возвращает quat_is_finite(input.rotation) && vector_is_finite3(input.translation) && vector_is_finite3(input.scale)
```

<a id="sym-30897"></a>

## rtm::qvv_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 45 · function

```
rtm::qvv_cast(const qvvd & input)
```

Границы Ctags · строки 45–48

```
47 Возвращает qvvf{ quat_cast(input.rotation), vector_cast(input.translation), vector_cast(input.scale) }
```

<a id="sym-30898"></a>

## rtm::qvv_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 56 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvf RTM_SIMD_CALL rtm::qvv_mul(qvvf_arg0 lhs,qvvf_arg1 rhs)
```

Границы Ctags · строки 56–93

```
58 Объявляет — const vector4f min_scale = vector_min(lhs.scale, rhs.scale);
59 Объявляет — const vector4f scale = vector_mul(lhs.scale, rhs.scale);
61 Если (vector_any_less_than3(min_scale, vector_zero()))
64   Объявляет — const matrix3x4f lhs_mtx = matrix_from_qvv(lhs);
65   Объявляет — const matrix3x4f rhs_mtx = matrix_from_qvv(rhs);
66   Объявляет — matrix3x4f result_mtx = matrix_mul(lhs_mtx, rhs_mtx);
67   Записывает в result_mtx значение matrix_remove_scale(result_mtx)
69   Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
70     Объявляет — constexpr __m128 signs = RTM_VECTOR4F_MAKE(-0.0F, -0.0F, -0.0F, -0.0F);
71     Объявляет — const __m128 sign_bits = _mm_and_ps(scale, signs);
73     Записывает в result_mtx.x_axis значение _mm_xor_ps(result_mtx.x_axis, _mm_shuffle_ps(sign_bits, sign_bits, _MM_SHUFFLE(0, 0, 0, 0)))
74     Записывает в result_mtx.y_axis значение _mm_xor_ps(result_mtx.y_axis, _mm_shuffle_ps(sign_bits, sign_bits, _MM_SHUFFLE(1, 1, 1, 1)))
75     Записывает в result_mtx.z_axis значение _mm_xor_ps(result_mtx.z_axis, _mm_shuffle_ps(sign_bits, sign_bits, _MM_SHUFFLE(2, 2, 2, 2)))
76     Ветка препроцессора — #else
77       Объявляет — const vector4f sign = vector_sign(scale);
78       Записывает в result_mtx.x_axis значение vector_mul(result_mtx.x_axis, vector_dup_x(sign))
79       Записывает в result_mtx.y_axis значение vector_mul(result_mtx.y_axis, vector_dup_y(sign))
80       Записывает в result_mtx.z_axis значение vector_mul(result_mtx.z_axis, vector_dup_z(sign))
83   Объявляет — const quatf rotation = quat_from_matrix(result_mtx);
84   Объявляет — const vector4f translation = result_mtx.w_axis;
85   Возвращает qvv_set(rotation, translation, scale)
87 Иначе
89   Объявляет — const quatf rotation = quat_mul(lhs.rotation, rhs.rotation);
90   Объявляет — const vector4f translation = vector_add(quat_mul_vector3(vector_mul(lhs.translation, rhs.scale), rhs.rotation), rhs.translation);
91   Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30899"></a>

## rtm::qvv_mul_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 100 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvf RTM_SIMD_CALL rtm::qvv_mul_no_scale(qvvf_arg0 lhs,qvvf_arg1 rhs)
```

Границы Ctags · строки 100–105

```
102 Объявляет — const quatf rotation = quat_mul(lhs.rotation, rhs.rotation);
103 Объявляет — const vector4f translation = vector_add(quat_mul_vector3(lhs.translation, rhs.rotation), rhs.translation);
104 Возвращает qvv_set(rotation, translation, lhs.scale)
```

<a id="sym-30900"></a>

## rtm::qvv_mul_point3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 111 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::qvv_mul_point3(vector4f_arg0 point,qvvf_arg1 qvv)
```

Границы Ctags · строки 111–114

```
113 Возвращает vector_add(quat_mul_vector3(vector_mul(qvv.scale, point), qvv.rotation), qvv.translation)
```

<a id="sym-30901"></a>

## rtm::qvv_mul_point3_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 120 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4f RTM_SIMD_CALL rtm::qvv_mul_point3_no_scale(vector4f_arg0 point,qvvf_arg1 qvv)
```

Границы Ctags · строки 120–123

```
122 Возвращает vector_add(quat_mul_vector3(point, qvv.rotation), qvv.translation)
```

<a id="sym-30902"></a>

## rtm::qvv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 130 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvf RTM_SIMD_CALL rtm::qvv_inverse(qvvf_arg0 input)
```

Границы Ctags · строки 130–136

```
132 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
133 Объявляет — const vector4f inv_scale = vector_reciprocal(input.scale);
134 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation, inv_scale), inv_rotation));
135 Возвращает qvv_set(inv_rotation, inv_translation, inv_scale)
```

<a id="sym-30903"></a>

## rtm::qvv_inverse

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 143 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvf RTM_SIMD_CALL rtm::qvv_inverse(qvvf_arg0 input,vector4f_arg3 fallback_scale,float threshold=1.0E-8F)
```

Границы Ctags · строки 143–151

```
145 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
146 Объявляет — const mask4f is_scale_zero = vector_less_equal(vector_abs(input.scale), vector_set(threshold));
147 Объявляет — const vector4f scale = vector_select(is_scale_zero, fallback_scale, input.scale);
148 Объявляет — const vector4f inv_scale = vector_reciprocal(scale);
149 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(vector_mul(input.translation, inv_scale), inv_rotation));
150 Возвращает qvv_set(inv_rotation, inv_translation, inv_scale)
```

<a id="sym-30904"></a>

## rtm::qvv_inverse_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 157 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK qvvf RTM_SIMD_CALL rtm::qvv_inverse_no_scale(qvvf_arg0 input)
```

Границы Ctags · строки 157–162

```
159 Объявляет — const quatf inv_rotation = quat_conjugate(input.rotation);
160 Объявляет — const vector4f inv_translation = vector_neg(quat_mul_vector3(input.translation, inv_rotation));
161 Возвращает qvv_set(inv_rotation, inv_translation, input.scale)
```

<a id="sym-30905"></a>

## rtm::qvv_normalize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 167 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_normalize(qvvf_arg0 input)
```

Границы Ctags · строки 167–171

```
169 Объявляет — const quatf rotation = quat_normalize(input.rotation);
170 Возвращает qvv_set(rotation, input.translation, input.scale)
```

<a id="sym-30906"></a>

## rtm::qvv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 180 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_lerp(qvvf_arg0 start,qvvf_arg1 end,float alpha)
```

Границы Ctags · строки 180–186

```
182 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
183 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
184 Объявляет — const vector4f scale = vector_lerp(start.scale, end.scale, alpha);
185 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30907"></a>

## rtm::qvv_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 196 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_lerp(qvvf_arg0 start,qvvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 196–202

```
198 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
199 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
200 Объявляет — const vector4f scale = vector_lerp(start.scale, end.scale, alpha);
201 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30908"></a>

## rtm::qvv_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 213 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_lerp_no_scale(qvvf_arg0 start,qvvf_arg1 end,float alpha)
```

Границы Ctags · строки 213–218

```
215 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
216 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
217 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30909"></a>

## rtm::qvv_lerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 229 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_lerp_no_scale(qvvf_arg0 start,qvvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 229–234

```
231 Объявляет — const quatf rotation = quat_lerp(start.rotation, end.rotation, alpha);
232 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
233 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30910"></a>

## rtm::qvv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 241 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_slerp(qvvf_arg0 start,qvvf_arg1 end,float alpha)
```

Границы Ctags · строки 241–247

```
243 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
244 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
245 Объявляет — const vector4f scale = vector_lerp(start.scale, end.scale, alpha);
246 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30911"></a>

## rtm::qvv_slerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 254 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_slerp(qvvf_arg0 start,qvvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 254–260

```
256 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
257 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
258 Объявляет — const vector4f scale = vector_lerp(start.scale, end.scale, alpha);
259 Возвращает qvv_set(rotation, translation, scale)
```

<a id="sym-30912"></a>

## rtm::qvv_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 267 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_slerp_no_scale(qvvf_arg0 start,qvvf_arg1 end,float alpha)
```

Границы Ctags · строки 267–272

```
269 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
270 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
271 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30913"></a>

## rtm::qvv_slerp_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 279 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE qvvf RTM_SIMD_CALL rtm::qvv_slerp_no_scale(qvvf_arg0 start,qvvf_arg1 end,scalarf_arg2 alpha)
```

Границы Ctags · строки 279–284

```
281 Объявляет — const quatf rotation = quat_slerp(start.rotation, end.rotation, alpha);
282 Объявляет — const vector4f translation = vector_lerp(start.translation, end.translation, alpha);
283 Возвращает qvv_set(rotation, translation, start.scale)
```

<a id="sym-30914"></a>

## rtm::qvv_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/qvvf.h, строка 290 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::qvv_is_finite(qvvf_arg0 input)
```

Границы Ctags · строки 290–293

```
292 Возвращает quat_is_finite(input.rotation) && vector_is_finite3(input.translation) && vector_is_finite3(input.scale)
```

<a id="sym-30915"></a>

## rtm::scalar_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 47 · function

```
rtm::scalar_set(double xyzw)
```

Границы Ctags · строки 47–54

```
49 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
50   Возвращает scalard{ _mm_set1_pd(xyzw) }
51   Ветка препроцессора — #else
52     Возвращает xyzw
```

<a id="sym-30916"></a>

## rtm::scalar_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 60 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void RTM_SIMD_CALL rtm::scalar_store(scalard input,double * output)
```

Передаёт управление _mm_store_sd с аргументами output, input.value. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 60–63

```
62 Вызывает _mm_store_sd(output, input.value)
```

<a id="sym-30917"></a>

## rtm::scalar_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 69 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void rtm::scalar_store(double input,double * output)
```

Границы Ctags · строки 69–72

```
71 Записывает в *output значение input
```

<a id="sym-30918"></a>

## rtm::scalar_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 77 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double RTM_SIMD_CALL rtm::scalar_cast(scalard input)
```

Границы Ctags · строки 77–84

```
79 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
80   Возвращает _mm_cvtsd_f64(input.value)
81   Ветка препроцессора — #else
82     Возвращает input
```

<a id="sym-30919"></a>

## rtm::scalar_floor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 92 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_floor(scalard input)
```

Границы Ctags · строки 92–131

```
94 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
95   Возвращает scalard{ _mm_round_sd(input.value, input.value, 0x9) }
96   Ветка препроцессора — #else
100     Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
101     Объявляет — const __m128d fractional_limit = _mm_set1_pd(4503599627370496.0);
105     Объявляет — __m128d abs_input = _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask));
106     Объявляет — __m128d is_input_large = _mm_cmpge_sd(abs_input, fractional_limit);
109     Объявляет — __m128d is_nan = _mm_cmpneq_sd(input.value, input.value);
112     Объявляет — __m128d use_original_input = _mm_or_pd(is_input_large, is_nan);
115     Объявляет — __m128d integer_part = _mm_cvtepi32_pd(_mm_cvtpd_epi32(input.value));
119     Объявляет — __m128d is_negative = _mm_cmpgt_sd(integer_part, input.value);
123     Объявляет — __m128d bias = _mm_cvtepi32_pd(_mm_castpd_si128(is_negative));
126     Записывает в integer_part значение _mm_add_sd(integer_part, bias)
128     Объявляет — __m128d result = _mm_or_pd(_mm_and_pd(use_original_input, input.value), _mm_andnot_pd(use_original_input, integer_part));
129     Возвращает scalard{ result }
```

<a id="sym-30920"></a>

## rtm::scalar_floor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 139 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_floor(double input)
```

Границы Ctags · строки 139–146

```
141 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
142   Возвращает scalar_cast(scalar_floor(scalar_set(input)))
143   Ветка препроцессора — #else
144     Возвращает std::floor(input)
```

<a id="sym-30921"></a>

## rtm::scalar_ceil

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 154 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_ceil(scalard input)
```

Границы Ctags · строки 154–193

```
156 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
157   Возвращает scalard{ _mm_round_sd(input.value, input.value, 0xA) }
158   Ветка препроцессора — #else
162     Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
163     Объявляет — const __m128d fractional_limit = _mm_set1_pd(4503599627370496.0);
167     Объявляет — __m128d abs_input = _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask));
168     Объявляет — __m128d is_input_large = _mm_cmpge_sd(abs_input, fractional_limit);
171     Объявляет — __m128d is_nan = _mm_cmpneq_sd(input.value, input.value);
174     Объявляет — __m128d use_original_input = _mm_or_pd(is_input_large, is_nan);
177     Объявляет — __m128d integer_part = _mm_cvtepi32_pd(_mm_cvtpd_epi32(input.value));
181     Объявляет — __m128d is_positive = _mm_cmplt_sd(integer_part, input.value);
185     Объявляет — __m128d bias = _mm_cvtepi32_pd(_mm_castpd_si128(is_positive));
188     Записывает в integer_part значение _mm_sub_sd(integer_part, bias)
190     Объявляет — __m128d result = _mm_or_pd(_mm_and_pd(use_original_input, input.value), _mm_andnot_pd(use_original_input, integer_part));
191     Возвращает scalard{ result }
```

<a id="sym-30922"></a>

## rtm::scalar_ceil

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 201 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_ceil(double input)
```

Границы Ctags · строки 201–208

```
203 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
204   Возвращает scalar_cast(scalar_ceil(scalar_set(input)))
205   Ветка препроцессора — #else
206     Возвращает std::ceil(input)
```

<a id="sym-30923"></a>

## rtm::scalar_clamp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 215 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_clamp(scalard input,scalard min,scalard max)
```

Границы Ctags · строки 215–218

```
217 Возвращает scalard{ _mm_min_sd(_mm_max_sd(input.value, min.value), max.value) }
```

<a id="sym-30924"></a>

## rtm::scalar_clamp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 225 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_clamp(double input,double min,double max)
```

Границы Ctags · строки 225–232

```
227 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
228   Возвращает _mm_cvtsd_f64(_mm_min_sd(_mm_max_sd(_mm_set1_pd(input), _mm_set1_pd(min)), _mm_set1_pd(max)))
229   Ветка препроцессора — #else
230     Возвращает std::min(std::max(input, min), max)
```

<a id="sym-30925"></a>

## rtm::scalar_abs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 238 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_abs(scalard input)
```

Границы Ctags · строки 238–242

```
240 Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
241 Возвращает scalard{ _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask)) }
```

<a id="sym-30926"></a>

## rtm::scalar_abs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 248 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_abs(double input)
```

Возвращает результат std::fabs с аргументами input. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–251

```
250 Возвращает std::fabs(input)
```

<a id="sym-30927"></a>

## rtm::scalar_sqrt

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 257 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_sqrt(scalard input)
```

Границы Ctags · строки 257–260

```
259 Возвращает scalard{ _mm_sqrt_sd(input.value, input.value) }
```

<a id="sym-30928"></a>

## rtm::scalar_sqrt

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 266 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_sqrt(double input)
```

Возвращает результат std::sqrt с аргументами input. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–269

```
268 Возвращает std::sqrt(input)
```

<a id="sym-30929"></a>

## rtm::scalar_sqrt_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 275 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_sqrt_reciprocal(scalard input)
```

Границы Ctags · строки 275–280

```
277 Объявляет — const __m128d input_sqrt = _mm_sqrt_sd(input.value, input.value);
278 Объявляет — const __m128d result = _mm_div_sd(_mm_set_sd(1.0), input_sqrt);
279 Возвращает scalard{ result }
```

<a id="sym-30930"></a>

## rtm::scalar_sqrt_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 286 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_sqrt_reciprocal(double input)
```

Границы Ctags · строки 286–289

```
288 Возвращает 1.0 / scalar_sqrt(input)
```

<a id="sym-30931"></a>

## rtm::scalar_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 295 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_reciprocal(scalard input)
```

Границы Ctags · строки 295–298

```
297 Возвращает scalard{ _mm_div_sd(_mm_set1_pd(1.0), input.value) }
```

<a id="sym-30932"></a>

## rtm::scalar_reciprocal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 304 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_reciprocal(double input)
```

Границы Ctags · строки 304–307

```
306 Возвращает 1.0 / input
```

<a id="sym-30933"></a>

## rtm::scalar_add

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 313 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_add(scalard lhs,scalard rhs)
```

Границы Ctags · строки 313–316

```
315 Возвращает scalard{ _mm_add_sd(lhs.value, rhs.value) }
```

<a id="sym-30934"></a>

## rtm::scalar_add

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 322 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_add(double lhs,double rhs)
```

Границы Ctags · строки 322–325

```
324 Возвращает lhs + rhs
```

<a id="sym-30935"></a>

## rtm::scalar_sub

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 331 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_sub(scalard lhs,scalard rhs)
```

Границы Ctags · строки 331–334

```
333 Возвращает scalard{ _mm_sub_sd(lhs.value, rhs.value) }
```

<a id="sym-30936"></a>

## rtm::scalar_sub

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 340 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_sub(double lhs,double rhs)
```

Границы Ctags · строки 340–343

```
342 Возвращает lhs - rhs
```

<a id="sym-30937"></a>

## rtm::scalar_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 349 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_mul(scalard lhs,scalard rhs)
```

Границы Ctags · строки 349–352

```
351 Возвращает scalard{ _mm_mul_sd(lhs.value, rhs.value) }
```

<a id="sym-30938"></a>

## rtm::scalar_mul

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 358 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_mul(double lhs,double rhs)
```

Границы Ctags · строки 358–361

```
360 Возвращает lhs * rhs
```

<a id="sym-30939"></a>

## rtm::scalar_div

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 367 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_div(scalard lhs,scalard rhs)
```

Границы Ctags · строки 367–370

```
369 Возвращает scalard{ _mm_div_sd(lhs.value, rhs.value) }
```

<a id="sym-30940"></a>

## rtm::scalar_div

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 376 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_div(double lhs,double rhs)
```

Границы Ctags · строки 376–379

```
378 Возвращает lhs / rhs
```

<a id="sym-30941"></a>

## rtm::scalar_mul_add

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 385 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_mul_add(scalard s0,scalard s1,scalard s2)
```

Границы Ctags · строки 385–388

```
387 Возвращает scalard{ _mm_add_sd(_mm_mul_sd(s0.value, s1.value), s2.value) }
```

<a id="sym-30942"></a>

## rtm::scalar_mul_add

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 394 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_mul_add(double s0,double s1,double s2)
```

Границы Ctags · строки 394–401

```
396 Ветка препроцессора — #if defined(RTM_NEON_INTRINSICS)
397   Возвращает std::fma(s0, s1, s2)
398   Ветка препроцессора — #else
399     Возвращает (s0 * s1) + s2
```

<a id="sym-30943"></a>

## rtm::scalar_neg_mul_sub

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 408 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_neg_mul_sub(scalard s0,scalard s1,scalard s2)
```

Границы Ctags · строки 408–411

```
410 Возвращает scalard{ _mm_sub_sd(s2.value, _mm_mul_sd(s0.value, s1.value)) }
```

<a id="sym-30944"></a>

## rtm::scalar_neg_mul_sub

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 418 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_neg_mul_sub(double s0,double s1,double s2)
```

Границы Ctags · строки 418–421

```
420 Возвращает s2 - (s0 * s1)
```

<a id="sym-30945"></a>

## rtm::scalar_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 431 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_lerp(scalard start,scalard end,scalard alpha)
```

Границы Ctags · строки 431–435

```
434 Возвращает scalar_mul_add(end, alpha, scalar_neg_mul_sub(start, alpha, start))
```

<a id="sym-30946"></a>

## rtm::scalar_lerp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 445 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_lerp(double start,double end,double alpha)
```

Границы Ctags · строки 445–449

```
448 Возвращает scalar_mul_add(end, alpha, scalar_neg_mul_sub(start, alpha, start))
```

<a id="sym-30947"></a>

## rtm::scalar_min

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 455 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_min(scalard lhs,scalard rhs)
```

Границы Ctags · строки 455–458

```
457 Возвращает scalard{ _mm_min_sd(lhs.value, rhs.value) }
```

<a id="sym-30948"></a>

## rtm::scalar_min

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 464 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_min(double left,double right)
```

Границы Ctags · строки 464–471

```
466 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
467   Возвращает _mm_cvtsd_f64(_mm_min_sd(_mm_set1_pd(left), _mm_set1_pd(right)))
468   Ветка препроцессора — #else
469     Возвращает std::min(left, right)
```

<a id="sym-30949"></a>

## rtm::scalar_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 477 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_max(scalard lhs,scalard rhs)
```

Границы Ctags · строки 477–480

```
479 Возвращает scalard{ _mm_max_sd(lhs.value, rhs.value) }
```

<a id="sym-30950"></a>

## rtm::scalar_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 486 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_max(double left,double right)
```

Границы Ctags · строки 486–493

```
488 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
489   Возвращает _mm_cvtsd_f64(_mm_max_sd(_mm_set1_pd(left), _mm_set1_pd(right)))
490   Ветка препроцессора — #else
491     Возвращает std::max(left, right)
```

<a id="sym-30951"></a>

## rtm::scalar_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 499 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_equal(scalard lhs,scalard rhs)
```

Границы Ctags · строки 499–502

```
501 Возвращает _mm_comieq_sd(lhs.value, rhs.value) != 0
```

<a id="sym-30952"></a>

## rtm::scalar_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 508 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_equal(double lhs,double rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

Границы Ctags · строки 508–511

```
510 Возвращает lhs == rhs
```

<a id="sym-30953"></a>

## rtm::scalar_lower_than

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 517 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_lower_than(scalard lhs,scalard rhs)
```

Границы Ctags · строки 517–520

```
519 Возвращает _mm_comilt_sd(lhs.value, rhs.value) != 0
```

<a id="sym-30954"></a>

## rtm::scalar_lower_than

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 526 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_lower_than(double lhs,double rhs)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

Границы Ctags · строки 526–529

```
528 Возвращает lhs < rhs
```

<a id="sym-30955"></a>

## rtm::scalar_lower_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 535 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_lower_equal(scalard lhs,scalard rhs)
```

Границы Ctags · строки 535–538

```
537 Возвращает _mm_comile_sd(lhs.value, rhs.value) != 0
```

<a id="sym-30956"></a>

## rtm::scalar_lower_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 544 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_lower_equal(double lhs,double rhs)
```

Результат определяет оператор <= для левого операнда lhs и правого операнда rhs.

Границы Ctags · строки 544–547

```
546 Возвращает lhs <= rhs
```

<a id="sym-30957"></a>

## rtm::scalar_greater_than

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 553 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_greater_than(scalard lhs,scalard rhs)
```

Границы Ctags · строки 553–556

```
555 Возвращает _mm_comigt_sd(lhs.value, rhs.value) != 0
```

<a id="sym-30958"></a>

## rtm::scalar_greater_than

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 562 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_greater_than(double lhs,double rhs)
```

Результат определяет оператор > для левого операнда lhs и правого операнда rhs.

Границы Ctags · строки 562–565

```
564 Возвращает lhs > rhs
```

<a id="sym-30959"></a>

## rtm::scalar_greater_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 571 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_greater_equal(scalard lhs,scalard rhs)
```

Границы Ctags · строки 571–574

```
573 Возвращает _mm_comige_sd(lhs.value, rhs.value) != 0
```

<a id="sym-30960"></a>

## rtm::scalar_greater_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 580 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_greater_equal(double lhs,double rhs)
```

Результат определяет оператор >= для левого операнда lhs и правого операнда rhs.

Границы Ctags · строки 580–583

```
582 Возвращает lhs >= rhs
```

<a id="sym-30961"></a>

## rtm::scalar_near_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 589 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_near_equal(scalard lhs,scalard rhs,scalard threshold)
```

Границы Ctags · строки 589–592

```
591 Возвращает scalar_lower_equal(scalar_abs(scalar_sub(lhs, rhs)), threshold)
```

<a id="sym-30962"></a>

## rtm::scalar_near_equal

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 598 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_near_equal(double lhs,double rhs,double threshold)
```

Границы Ctags · строки 598–601

```
600 Возвращает scalar_abs(lhs - rhs) <= threshold
```

<a id="sym-30963"></a>

## rtm::scalar_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 607 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool RTM_SIMD_CALL rtm::scalar_is_finite(scalard input)
```

Границы Ctags · строки 607–619

```
609 Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
610 Объявляет — __m128d abs_input = _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask));
612 Объявляет — const __m128d infinity = _mm_set1_pd(std::numeric_limits<double>::infinity());
613 Объявляет — __m128d is_infinity = _mm_cmpeq_sd(abs_input, infinity);
615 Объявляет — __m128d is_nan = _mm_cmpneq_sd(input.value, input.value);
617 Объявляет — __m128d is_not_finite = _mm_or_pd(is_infinity, is_nan);
618 Возвращает (_mm_movemask_pd(is_not_finite) & 0x1) == 0
```

<a id="sym-30964"></a>

## rtm::scalar_is_finite

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 625 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE bool rtm::scalar_is_finite(double input)
```

Возвращает результат std::isfinite с аргументами input. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 625–628

```
627 Возвращает std::isfinite(input)
```

<a id="sym-30965"></a>

## rtm::scalar_round_symmetric

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 639 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_round_symmetric(scalard input)
```

Границы Ctags · строки 639–690

```
644 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
645   Объявляет — __m128d is_positive = _mm_cmpge_sd(input.value, _mm_setzero_pd());
647   Объявляет — const __m128d sign_mask = _mm_set_pd(-0.0, -0.0);
648   Объявляет — __m128d sign = _mm_andnot_pd(is_positive, sign_mask);
652   Объявляет — __m128d bias = _mm_or_pd(sign, _mm_set1_pd(0.5));
653   Объявляет — __m128d biased_input = _mm_add_sd(input.value, bias);
655   Объявляет — __m128d floored = _mm_floor_sd(biased_input, biased_input);
656   Объявляет — __m128d ceiled = _mm_ceil_sd(biased_input, biased_input);
658   Объявляет — __m128d result = RTM_VECTOR2D_SELECT(is_positive, floored, ceiled);
659   Возвращает scalard{ result }
660   Ветка препроцессора — #else
661     Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
662     Объявляет — const __m128d fractional_limit = _mm_set1_pd(4503599627370496.0);
666     Объявляет — __m128d abs_input = _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask));
667     Объявляет — __m128d is_input_large = _mm_cmpge_sd(abs_input, fractional_limit);
670     Объявляет — __m128d is_nan = _mm_cmpneq_sd(input.value, input.value);
673     Объявляет — __m128d use_original_input = _mm_or_pd(is_input_large, is_nan);
675     Объявляет — const __m128d sign_mask = _mm_set_pd(-0.0, -0.0);
676     Объявляет — __m128d sign = _mm_and_pd(input.value, sign_mask);
680     Объявляет — __m128d bias = _mm_or_pd(sign, _mm_set1_pd(0.5));
681     Объявляет — __m128d biased_input = _mm_add_sd(input.value, bias);
684     Объявляет — __m128d integer_part = _mm_cvtepi32_pd(_mm_cvttpd_epi32(biased_input));
686     Объявляет — __m128d result = _mm_or_pd(_mm_and_pd(use_original_input, input.value), _mm_andnot_pd(use_original_input, integer_part));
688     Возвращает scalard{ result }
```

<a id="sym-30966"></a>

## rtm::scalar_round_symmetric

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 700 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_round_symmetric(double input)
```

Границы Ctags · строки 700–707

```
702 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
703   Возвращает scalar_cast(scalar_round_symmetric(scalar_set(input)))
704   Ветка препроцессора — #else
705     Возвращает input >= 0.0 ? scalar_floor(input + 0.5) : scalar_ceil(input - 0.5)
```

<a id="sym-30967"></a>

## rtm::scalar_round_bankers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 720 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalard RTM_SIMD_CALL rtm::scalar_round_bankers(scalard input)
```

Границы Ctags · строки 720–745

```
722 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
723   Возвращает scalard{ _mm_round_sd(input.value, input.value, _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC) }
724   Ветка препроцессора — #else
725     Объявляет — const __m128i abs_mask = _mm_set_epi64x(0x7FFFFFFFFFFFFFFFULL, 0x7FFFFFFFFFFFFFFFULL);
727     Объявляет — const __m128d sign_mask = _mm_set_pd(-0.0, -0.0);
728     Объявляет — __m128d sign = _mm_and_pd(input.value, sign_mask);
735     Объявляет — const __m128d fractional_limit = _mm_set1_pd(4503599627370496.0);
736     Объявляет — __m128d truncating_offset = _mm_or_pd(sign, fractional_limit);
737     Объявляет — __m128d integer_part = _mm_sub_sd(_mm_add_sd(input.value, truncating_offset), truncating_offset);
739     Объявляет — __m128d abs_input = _mm_and_pd(input.value, _mm_castsi128_pd(abs_mask));
740     Объявляет — __m128d is_input_large = _mm_cmpge_sd(abs_input, fractional_limit);
741     Объявляет — __m128d result = _mm_or_pd(_mm_and_pd(is_input_large, input.value), _mm_andnot_pd(is_input_large, integer_part));
743     Возвращает scalard{ result }
```

<a id="sym-30968"></a>

## rtm::scalar_round_bankers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 757 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_round_bankers(double input)
```

Границы Ctags · строки 757–778

```
759 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
760   Возвращает scalar_cast(scalar_round_bankers(scalar_set(input)))
761   Ветка препроцессора — #else
762     Если (!scalar_is_finite(input))
763       Возвращает input
765     Объявляет — int64_t whole = static_cast<int64_t>(input);
766     Объявляет — double whole_f = static_cast<double>(whole);
767     Объявляет — double remainder = scalar_abs(input - whole_f);
768     Если (remainder < 0.5)
769       Возвращает whole_f
770     Если (remainder > 0.5)
771       Возвращает input >= 0.0 ? (whole_f + 1.0) : (whole_f - 1.0)
773     Если ((whole % 2) == 0)
774       Возвращает whole_f
775     Иначе
776       Возвращает input >= 0.0 ? (whole_f + 1.0) : (whole_f - 1.0)
```

<a id="sym-30969"></a>

## rtm::scalar_fraction

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 783 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_fraction(double value)
```

Границы Ctags · строки 783–786

```
785 Возвращает value - scalar_floor(value)
```

<a id="sym-30970"></a>

## rtm::scalar_safe_to_double

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 792 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_safe_to_double(SrcIntegralType input)
```

Границы Ctags · строки 792–797

```
794 Объявляет — double input_f = double(input);
795 Вызывает RTM_ASSERT(SrcIntegralType(input_f) == input, "Conversion to double would result in truncation")
796 Возвращает input_f
```

<a id="sym-30971"></a>

## rtm::scalar_sin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 807 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_sin(scalard angle)
```

Границы Ctags · строки 807–810

```
809 Возвращает scalar_set(std::sin(scalar_cast(angle)))
```

<a id="sym-30972"></a>

## rtm::scalar_sin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 816 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_sin(double angle)
```

Возвращает результат std::sin с аргументами angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 816–819

```
818 Возвращает std::sin(angle)
```

<a id="sym-30973"></a>

## rtm::scalar_cos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 825 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_cos(scalard angle)
```

Границы Ctags · строки 825–828

```
827 Возвращает scalar_set(std::cos(scalar_cast(angle)))
```

<a id="sym-30974"></a>

## rtm::scalar_cos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 834 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_cos(double angle)
```

Возвращает результат std::cos с аргументами angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 834–837

```
836 Возвращает std::cos(angle)
```

<a id="sym-30975"></a>

## rtm::scalar_sincos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 843 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d RTM_SIMD_CALL rtm::scalar_sincos(scalard angle)
```

Границы Ctags · строки 843–850

```
845 Объявляет — scalard sin_ = scalar_sin(angle);
846 Объявляет — scalard cos_ = scalar_cos(angle);
848 Объявляет — __m128d xy = _mm_unpacklo_pd(sin_.value, cos_.value);
849 Возвращает vector4d{ xy, xy }
```

<a id="sym-30976"></a>

## rtm::scalar_sincos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 859 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK vector4d RTM_SIMD_CALL rtm::scalar_sincos(double angle)
```

Границы Ctags · строки 859–871

```
861 Объявляет — scalard angle_ = scalar_set(angle);
862 Объявляет — scalard sin_ = scalar_sin(angle_);
863 Объявляет — scalard cos_ = scalar_cos(angle_);
865 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
866   Объявляет — __m128d xy = _mm_unpacklo_pd(sin_.value, cos_.value);
867   Возвращает vector4d{ xy, xy }
868   Ветка препроцессора — #else
869     Возвращает vector4d{ sin_, cos_, sin_, cos_ }
```

<a id="sym-30977"></a>

## rtm::scalar_sincos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 876 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void rtm::scalar_sincos(double angle,double & out_sin,double & out_cos)
```

Границы Ctags · строки 876–880

```
878 Записывает в out_sin значение scalar_sin(angle)
879 Записывает в out_cos значение scalar_cos(angle)
```

<a id="sym-30978"></a>

## rtm::scalar_asin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 887 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_asin(scalard value)
```

Границы Ctags · строки 887–890

```
889 Возвращает scalar_set(std::asin(scalar_cast(value)))
```

<a id="sym-30979"></a>

## rtm::scalar_asin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 897 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_asin(double value)
```

Возвращает результат std::asin с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 897–900

```
899 Возвращает std::asin(value)
```

<a id="sym-30980"></a>

## rtm::scalar_acos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 907 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_acos(scalard value)
```

Границы Ctags · строки 907–910

```
909 Возвращает scalar_set(std::acos(scalar_cast(value)))
```

<a id="sym-30981"></a>

## rtm::scalar_acos

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 917 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_acos(double value)
```

Возвращает результат std::acos с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 917–920

```
919 Возвращает std::acos(value)
```

<a id="sym-30982"></a>

## rtm::scalar_tan

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 926 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_tan(scalard angle)
```

Границы Ctags · строки 926–929

```
928 Возвращает scalar_set(std::tan(scalar_cast(angle)))
```

<a id="sym-30983"></a>

## rtm::scalar_tan

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 935 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_tan(double angle)
```

Возвращает результат std::tan с аргументами angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 935–938

```
937 Возвращает std::tan(angle)
```

<a id="sym-30984"></a>

## rtm::scalar_atan

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 946 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_atan(scalard value)
```

Границы Ctags · строки 946–949

```
948 Возвращает scalar_set(std::atan(scalar_cast(value)))
```

<a id="sym-30985"></a>

## rtm::scalar_atan

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 957 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_atan(double value)
```

Возвращает результат std::atan с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 957–960

```
959 Возвращает std::atan(value)
```

<a id="sym-30986"></a>

## rtm::scalar_atan2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 969 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK scalard RTM_SIMD_CALL rtm::scalar_atan2(scalard y,scalard x)
```

Границы Ctags · строки 969–1010

```
977 Объявляет — const __m128d zero = _mm_setzero_pd();
978 Объявляет — __m128d is_x_zero = _mm_cmpeq_sd(x.value, zero);
979 Объявляет — __m128d is_y_zero = _mm_cmpeq_sd(y.value, zero);
980 Объявляет — __m128d inputs_are_zero = _mm_and_pd(is_x_zero, is_y_zero);
982 Объявляет — __m128d is_x_positive = _mm_cmpgt_sd(x.value, zero);
984 Объявляет — const __m128d sign_mask = _mm_set_pd(-0.0, -0.0);
985 Объявляет — __m128d y_sign = _mm_and_pd(y.value, sign_mask);
988 Объявляет — __m128d half_pi = _mm_set1_pd(constants::half_pi());
989 Объявляет — __m128d pi = _mm_set1_pd(constants::pi());
990 Объявляет — __m128d offset = _mm_or_pd(_mm_and_pd(is_x_zero, half_pi), _mm_andnot_pd(is_x_zero, pi));
991 Записывает в offset значение _mm_or_pd(offset, y_sign)
994 Записывает в offset значение _mm_andnot_pd(is_x_positive, offset)
997 Записывает в offset значение _mm_andnot_pd(inputs_are_zero, offset)
999 Объявляет — __m128d angle = _mm_div_sd(y.value, x.value);
1000 Объявляет — __m128d value = scalar_atan(scalard{ angle }).value;
1003 Записывает в value значение _mm_or_pd(_mm_and_pd(is_x_zero, zero), _mm_andnot_pd(is_x_zero, value))
1006 Записывает в value значение _mm_andnot_pd(inputs_are_zero, value)
1008 Объявляет — __m128d result = _mm_add_sd(value, offset);
1009 Возвращает scalard{ result }
```

<a id="sym-30987"></a>

## rtm::scalar_atan2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 1019 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK double rtm::scalar_atan2(double y,double x)
```

Границы Ctags · строки 1019–1041

```
1027 Если (x == 0.0)
1029   Если (y == 0.0)
1030     Возвращает 0.0
1032   Возвращает rtm_impl::copysign(constants::half_pi(), y)
1035 Объявляет — double value = scalar_atan(y / x);
1036 Если (x > 0.0)
1037   Возвращает value
1039 Объявляет — double offset = rtm_impl::copysign(constants::pi(), y);
1040 Возвращает value + offset
```

<a id="sym-30988"></a>

## rtm::scalar_deg_to_rad

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 1046 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_deg_to_rad(double deg)
```

Границы Ctags · строки 1046–1049

```
1048 Возвращает deg * constants::pi_div_one_eighty()
```

<a id="sym-30989"></a>

## rtm::scalar_rad_to_deg

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalard.h, строка 1054 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE double rtm::scalar_rad_to_deg(double rad)
```

Границы Ctags · строки 1054–1057

```
1056 Возвращает rad * constants::one_eighty_div_pi()
```

<a id="sym-30990"></a>

## rtm::scalar_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 48 · function

```
rtm::scalar_set(float xyzw)
```

Границы Ctags · строки 48–55

```
50 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
51   Возвращает scalarf{ _mm_set_ps1(xyzw) }
52   Ветка препроцессора — #else
53     Возвращает xyzw
```

<a id="sym-30991"></a>

## rtm::scalar_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 61 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void RTM_SIMD_CALL rtm::scalar_store(scalarf_arg0 input,float * output)
```

Передаёт управление _mm_store_ss с аргументами output, input.value. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 61–64

```
63 Вызывает _mm_store_ss(output, input.value)
```

<a id="sym-30992"></a>

## rtm::scalar_store

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 70 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE void rtm::scalar_store(float input,float * output)
```

Границы Ctags · строки 70–73

```
72 Записывает в *output значение input
```

<a id="sym-30993"></a>

## rtm::scalar_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 78 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE float RTM_SIMD_CALL rtm::scalar_cast(scalarf_arg0 input)
```

Границы Ctags · строки 78–85

```
80 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
81   Возвращает _mm_cvtss_f32(input.value)
82   Ветка препроцессора — #else
83     Возвращает input
```

<a id="sym-30994"></a>

## rtm::scalar_floor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 93 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalarf RTM_SIMD_CALL rtm::scalar_floor(scalarf_arg0 input)
```

Границы Ctags · строки 93–132

```
95 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
96   Возвращает scalarf{ _mm_round_ss(input.value, input.value, 0x9) }
97   Ветка препроцессора — #else
101     Объявляет — const __m128i abs_mask = _mm_set_epi32(0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL);
102     Объявляет — const __m128 fractional_limit = _mm_set_ps1(8388608.0F);
106     Объявляет — __m128 abs_input = _mm_and_ps(input.value, _mm_castsi128_ps(abs_mask));
107     Объявляет — __m128 is_input_large = _mm_cmpge_ss(abs_input, fractional_limit);
110     Объявляет — __m128 is_nan = _mm_cmpneq_ss(input.value, input.value);
113     Объявляет — __m128 use_original_input = _mm_or_ps(is_input_large, is_nan);
116     Объявляет — __m128 integer_part = _mm_cvtepi32_ps(_mm_cvtps_epi32(input.value));
120     Объявляет — __m128 is_negative = _mm_cmpgt_ss(integer_part, input.value);
124     Объявляет — __m128 bias = _mm_cvtepi32_ps(_mm_castps_si128(is_negative));
127     Записывает в integer_part значение _mm_add_ss(integer_part, bias)
129     Объявляет — __m128 result = _mm_or_ps(_mm_and_ps(use_original_input, input.value), _mm_andnot_ps(use_original_input, integer_part));
130     Возвращает scalarf{ result }
```

<a id="sym-30995"></a>

## rtm::scalar_floor

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 140 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE float rtm::scalar_floor(float input)
```

Границы Ctags · строки 140–147

```
142 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
143   Возвращает scalar_cast(scalar_floor(scalar_set(input)))
144   Ветка препроцессора — #else
145     Возвращает std::floor(input)
```

<a id="sym-30996"></a>

## rtm::scalar_ceil

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 155 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalarf RTM_SIMD_CALL rtm::scalar_ceil(scalarf_arg0 input)
```

Границы Ctags · строки 155–194

```
157 Ветка препроцессора — #if defined(RTM_SSE4_INTRINSICS)
158   Возвращает scalarf{ _mm_round_ss(input.value, input.value, 0xA) }
159   Ветка препроцессора — #else
163     Объявляет — const __m128i abs_mask = _mm_set_epi32(0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL);
164     Объявляет — const __m128 fractional_limit = _mm_set_ps1(8388608.0F);
168     Объявляет — __m128 abs_input = _mm_and_ps(input.value, _mm_castsi128_ps(abs_mask));
169     Объявляет — __m128 is_input_large = _mm_cmpge_ss(abs_input, fractional_limit);
172     Объявляет — __m128 is_nan = _mm_cmpneq_ss(input.value, input.value);
175     Объявляет — __m128 use_original_input = _mm_or_ps(is_input_large, is_nan);
178     Объявляет — __m128 integer_part = _mm_cvtepi32_ps(_mm_cvtps_epi32(input.value));
182     Объявляет — __m128 is_positive = _mm_cmplt_ss(integer_part, input.value);
186     Объявляет — __m128 bias = _mm_cvtepi32_ps(_mm_castps_si128(is_positive));
189     Записывает в integer_part значение _mm_sub_ss(integer_part, bias)
191     Объявляет — __m128 result = _mm_or_ps(_mm_and_ps(use_original_input, input.value), _mm_andnot_ps(use_original_input, integer_part));
192     Возвращает scalarf{ result }
```

<a id="sym-30997"></a>

## rtm::scalar_ceil

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 202 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE float rtm::scalar_ceil(float input)
```

Границы Ctags · строки 202–209

```
204 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
205   Возвращает scalar_cast(scalar_ceil(scalar_set(input)))
206   Ветка препроцессора — #else
207     Возвращает std::ceil(input)
```

<a id="sym-30998"></a>

## rtm::scalar_clamp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 216 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalarf RTM_SIMD_CALL rtm::scalar_clamp(scalarf_arg0 input,scalarf_arg1 min,scalarf_arg2 max)
```

Границы Ctags · строки 216–219

```
218 Возвращает scalarf{ _mm_min_ss(_mm_max_ss(input.value, min.value), max.value) }
```

<a id="sym-30999"></a>

## rtm::scalar_clamp

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 226 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE float rtm::scalar_clamp(float input,float min,float max)
```

Границы Ctags · строки 226–233

```
228 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
229   Возвращает _mm_cvtss_f32(_mm_min_ss(_mm_max_ss(_mm_set_ps1(input), _mm_set_ps1(min)), _mm_set_ps1(max)))
230   Ветка препроцессора — #else
231     Возвращает std::min(std::max(input, min), max)
```

<a id="sym-31000"></a>

## rtm::scalar_abs

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/external/rtm/includes/rtm/scalarf.h, строка 239 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK RTM_FORCE_INLINE scalarf RTM_SIMD_CALL rtm::scalar_abs(scalarf_arg0 input)
```

Границы Ctags · строки 239–243

```
241 Объявляет — const __m128i abs_mask = _mm_set_epi32(0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL, 0x7FFFFFFFULL);
242 Возвращает scalarf{ _mm_and_ps(input.value, _mm_castsi128_ps(abs_mask)) }
```

