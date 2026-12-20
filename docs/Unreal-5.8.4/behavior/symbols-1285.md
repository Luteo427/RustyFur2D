# Записи 1284001–1285000

[По модулям](README.md) · [Предыдущий том](symbols-1284.md) · [Следующий том](symbols-1286.md)

<a id="sym-1284001"></a>

## FRootMotionMovementParams::ScaleRootMotionTranslation

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 813 · function

```
void FRootMotionMovementParams::ScaleRootMotionTranslation(float TranslationScale)
```

Передаёт управление RootMotionTransform.ScaleTranslation с аргументами TranslationScale. Сам вызов записан как отдельная инструкция.

AST · строки 813–813

```
813 Вызывает RootMotionTransform.ScaleTranslation(TranslationScale)
```

<a id="sym-1284002"></a>

## FAnimAssetTickContext::FAnimAssetTickContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 820 · function

```
FAnimAssetTickContext::FAnimAssetTickContext(float InDeltaTime,ERootMotionMode::Type InRootMotionMode,bool bInOnlyOneAnimationInGroup,const TArray<FName> & ValidMarkerNames)
```

AST · строки 820–832

```
821 Инициализирует — : RootMotionMode(InRootMotionMode) , MarkerTickContext(ValidMarkerNames) , DeltaTime(InDeltaTime) , LeaderDelta(0.f) , PreviousAnimLengthRatio(0.0f) , AnimLengthRatio(0.0f) , bIsMarkerPositionValid(ValidMarkerNames.Num() > 0) , bIsLeader(true) , bOnlyOneAnimationInGroup(bInOnlyOneAnimationInGroup) , bResyncToSyncGroup(false)
831 Пустое тело функции.
```

<a id="sym-1284003"></a>

## FAnimAssetTickContext::FAnimAssetTickContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 834 · function

```
FAnimAssetTickContext::FAnimAssetTickContext(float InDeltaTime,ERootMotionMode::Type InRootMotionMode,bool bInOnlyOneAnimationInGroup)
```

AST · строки 834–845

```
835 Инициализирует — : RootMotionMode(InRootMotionMode) , DeltaTime(InDeltaTime) , LeaderDelta(0.f) , PreviousAnimLengthRatio(0.0f) , AnimLengthRatio(0.0f) , bIsMarkerPositionValid(false) , bIsLeader(true) , bOnlyOneAnimationInGroup(bInOnlyOneAnimationInGroup) , bResyncToSyncGroup(false)
844 Пустое тело функции.
```

<a id="sym-1284004"></a>

## FAnimAssetTickContext::IsLeader

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 848 · function

```
bool FAnimAssetTickContext::IsLeader() const
```

AST · строки 848–851

```
850 Возвращает bIsLeader
```

<a id="sym-1284005"></a>

## FAnimAssetTickContext::IsFollower

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 853 · function

```
bool FAnimAssetTickContext::IsFollower() const
```

Возвращает результат применения оператора ! к bIsLeader.

AST · строки 853–856

```
855 Возвращает !bIsLeader
```

<a id="sym-1284006"></a>

## FAnimAssetTickContext::GetDeltaTime

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 859 · function

```
float FAnimAssetTickContext::GetDeltaTime() const
```

AST · строки 859–862

```
861 Возвращает DeltaTime
```

<a id="sym-1284007"></a>

## FAnimAssetTickContext::SetLeaderDelta

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 864 · function

```
void FAnimAssetTickContext::SetLeaderDelta(float InLeaderDelta)
```

Выполняет присваивание LeaderDelta из InLeaderDelta. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–867

```
866 Записывает в LeaderDelta значение InLeaderDelta
```

<a id="sym-1284008"></a>

## FAnimAssetTickContext::GetLeaderDelta

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 869 · function

```
float FAnimAssetTickContext::GetLeaderDelta() const
```

AST · строки 869–872

```
871 Возвращает LeaderDelta
```

<a id="sym-1284009"></a>

## FAnimAssetTickContext::SetPreviousAnimationPositionRatio

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 874 · function

```
void FAnimAssetTickContext::SetPreviousAnimationPositionRatio(float NormalizedTime)
```

Выполняет присваивание PreviousAnimLengthRatio из NormalizedTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 874–877

```
876 Записывает в PreviousAnimLengthRatio значение NormalizedTime
```

<a id="sym-1284010"></a>

## FAnimAssetTickContext::SetAnimationPositionRatio

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 879 · function

```
void FAnimAssetTickContext::SetAnimationPositionRatio(float NormalizedTime)
```

Выполняет присваивание AnimLengthRatio из NormalizedTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 879–882

```
881 Записывает в AnimLengthRatio значение NormalizedTime
```

<a id="sym-1284011"></a>

## FAnimAssetTickContext::GetPreviousAnimationPositionRatio

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 885 · function

```
float FAnimAssetTickContext::GetPreviousAnimationPositionRatio() const
```

AST · строки 885–888

```
887 Возвращает PreviousAnimLengthRatio
```

<a id="sym-1284012"></a>

## FAnimAssetTickContext::GetAnimationPositionRatio

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 891 · function

```
float FAnimAssetTickContext::GetAnimationPositionRatio() const
```

AST · строки 891–894

```
893 Возвращает AnimLengthRatio
```

<a id="sym-1284013"></a>

## FAnimAssetTickContext::InvalidateMarkerSync

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 896 · function

```
void FAnimAssetTickContext::InvalidateMarkerSync()
```

Выполняет присваивание bIsMarkerPositionValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 896–899

```
898 Записывает в bIsMarkerPositionValid значение false
```

<a id="sym-1284014"></a>

## FAnimAssetTickContext::CanUseMarkerPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 901 · function

```
bool FAnimAssetTickContext::CanUseMarkerPosition() const
```

AST · строки 901–904

```
903 Возвращает bIsMarkerPositionValid
```

<a id="sym-1284015"></a>

## FAnimAssetTickContext::ConvertToFollower

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 906 · function

```
void FAnimAssetTickContext::ConvertToFollower()
```

Выполняет присваивание bIsLeader из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–909

```
908 Записывает в bIsLeader значение false
```

<a id="sym-1284016"></a>

## FAnimAssetTickContext::ShouldGenerateNotifies

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 911 · function

```
bool FAnimAssetTickContext::ShouldGenerateNotifies() const
```

Возвращает результат IsLeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–914

```
913 Возвращает IsLeader()
```

<a id="sym-1284017"></a>

## FAnimAssetTickContext::IsSingleAnimationContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 916 · function

```
bool FAnimAssetTickContext::IsSingleAnimationContext() const
```

AST · строки 916–919

```
918 Возвращает bOnlyOneAnimationInGroup
```

<a id="sym-1284018"></a>

## FAnimAssetTickContext::SetResyncToSyncGroup

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 921 · function

```
void FAnimAssetTickContext::SetResyncToSyncGroup(bool bInResyncToSyncGroup)
```

Выполняет присваивание bResyncToSyncGroup из bInResyncToSyncGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 921–924

```
923 Записывает в bResyncToSyncGroup значение bInResyncToSyncGroup
```

<a id="sym-1284019"></a>

## FAnimAssetTickContext::ShouldResyncToSyncGroup

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 927 · function

```
bool FAnimAssetTickContext::ShouldResyncToSyncGroup() const
```

AST · строки 927–930

```
929 Возвращает bResyncToSyncGroup
```

<a id="sym-1284020"></a>

## FAnimationGroupReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 964 · prototype

```
FAnimationGroupReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284021"></a>

## FAnimationGroupReference::FAnimationGroupReference

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 978 · function

```
FAnimationGroupReference::FAnimationGroupReference()
```

AST · строки 978–983

```
979 Инициализирует — : Method(EAnimSyncMethod::DoNotSync) , GroupName(NAME_None) , GroupRole(EAnimGroupRole::CanBeLeader)
982 Пустое тело функции.
```

<a id="sym-1284022"></a>

## UAnimationAsset::ValidateParentAsset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1028 · prototype

```
void UAnimationAsset::ValidateParentAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316590)

Комментарий исходника

```
@todo : comment
```

<a id="sym-1284023"></a>

## UAnimationAsset::GetAssetMappingTable

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1036 · function

```
const UAssetMappingTable * UAnimationAsset::GetAssetMappingTable() const
```

AST · строки 1036–1039

```
1038 Возвращает AssetMappingTable
```

<a id="sym-1284024"></a>

## UAnimationAsset::TickAssetPlayer

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1058 · function

```
void UAnimationAsset::TickAssetPlayer(FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue,FAnimAssetTickContext & Context) const
```

AST · строки 1058–1058

```
1058 Пустое тело функции.
```

<a id="sym-1284025"></a>

## UAnimationAsset::GetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1061 · function

```
float UAnimationAsset::GetPlayLength() const
```

AST · строки 1061–1061

```
1061 Возвращает 0.f
```

<a id="sym-1284026"></a>

## UAnimationAsset::SetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1063 · prototype

```
void UAnimationAsset::SetSkeleton(USkeleton * NewSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316580)

<a id="sym-1284027"></a>

## UAnimationAsset::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1064 · prototype

```
void UAnimationAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316573)

<a id="sym-1284028"></a>

## UAnimationAsset::ValidateSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1067 · prototype

```
void UAnimationAsset::ValidateSkeleton()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316594)

Комментарий исходника

```
Validate our stored data against our skeleton and update accordingly
```

<a id="sym-1284029"></a>

## UAnimationAsset::Serialize

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1069 · prototype

```
void UAnimationAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316574)

<a id="sym-1284030"></a>

## UAnimationAsset::GetMetaData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1073 · function

```
const TArray<UAnimMetaData * > & UAnimationAsset::GetMetaData() const
```

Границы Ctags · строки 1073–1073

```
1073 Возвращает MetaData
```

<a id="sym-1284031"></a>

## UAnimationAsset::FindMetaDataByClass

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1077 · prototype

```
UAnimMetaData * UAnimationAsset::FindMetaDataByClass(const TSubclassOf<UAnimMetaData> MetaDataClass) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316575)

Комментарий исходника

```
Returns the first metadata of the specified class
```

<a id="sym-1284032"></a>

## UAnimationAsset::FindMetaDataByClass

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1081 · function

```
T * UAnimationAsset::FindMetaDataByClass() const
```

AST · строки 1081–1086

```
1083 Операция — static_assert(TPointerIsConvertibleFromTo<T, const UAnimMetaData>::Value, "'T' template parameter to FindMetaDataByClass must be derived from UAnimMetaData");
1085 Возвращает (T*)FindMetaDataByClass(T::StaticClass())
```

<a id="sym-1284033"></a>

## UAnimationAsset::AddMetaData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1088 · prototype

```
void UAnimationAsset::AddMetaData(UAnimMetaData * MetaDataInstance)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316576)

<a id="sym-1284034"></a>

## UAnimationAsset::EmptyMetaData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1089 · function

```
void UAnimationAsset::EmptyMetaData()
```

Передаёт управление MetaData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1089–1089

```
1089 Вызывает MetaData.Empty()
```

<a id="sym-1284035"></a>

## UAnimationAsset::RemoveMetaData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1090 · prototype

```
void UAnimationAsset::RemoveMetaData(UAnimMetaData * MetaDataInstance)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316577)

<a id="sym-1284036"></a>

## UAnimationAsset::RemoveMetaData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1091 · prototype

```
void UAnimationAsset::RemoveMetaData(TArrayView<UAnimMetaData * > MetaDataInstances)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316578)

<a id="sym-1284037"></a>

## UAnimationAsset::SetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1094 · prototype

```
void UAnimationAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316583)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-1284038"></a>

## UAnimationAsset::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1095 · prototype

```
USkeletalMesh * UAnimationAsset::GetPreviewMesh(bool bFindIfNotSet=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316581)

<a id="sym-1284039"></a>

## UAnimationAsset::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1096 · prototype

```
USkeletalMesh * UAnimationAsset::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316582)

<a id="sym-1284040"></a>

## UAnimationAsset::SetPreviewSkeletalMesh

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1101 · function

```
void UAnimationAsset::SetPreviewSkeletalMesh(USkeletalMesh * PreviewMesh)
```

Передаёт управление SetPreviewMesh с аргументами PreviewMesh. Сам вызов записан как отдельная инструкция.

AST · строки 1101–1101

```
1101 Вызывает SetPreviewMesh(PreviewMesh)
```

<a id="sym-1284041"></a>

## UAnimationAsset::ReplaceSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1107 · prototype

```
bool UAnimationAsset::ReplaceSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316585)

Комментарий исходника

```
Replace Skeleton 

@param NewSkeleton	NewSkeleton to change to
```

<a id="sym-1284042"></a>

## UAnimationAsset::OnSetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1109 · function

```
void UAnimationAsset::OnSetSkeleton(USkeleton * NewSkeleton)
```

AST · строки 1109–1109

```
1109 Пустое тело функции.
```

<a id="sym-1284043"></a>

## UAnimationAsset::HandleAnimReferenceCollection

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1112 · prototype

```
void UAnimationAsset::HandleAnimReferenceCollection(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316587)

Комментарий исходника

```
Helper function for GetAllAnimationSequencesReferred, it adds itself first and call GetAllAnimationSEquencesReferred
```

<a id="sym-1284044"></a>

## UAnimationAsset::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1118 · prototype

```
bool UAnimationAsset::GetAllAnimationSequencesReferred(TArray<class UAnimationAsset * > & AnimationSequences,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316586)

Комментарий исходника

```
Retrieve all animations that are used by this asset 

@param (out)		AnimationSequences
```

<a id="sym-1284045"></a>

## UAnimationAsset::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1125 · prototype

```
void UAnimationAsset::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316588)

Комментарий исходника

```
Replace this assets references to other animations based on ReplacementMap 

@param ReplacementMap	Mapping of original asset to new asset
```

<a id="sym-1284046"></a>

## UAnimationAsset::GetMarkerUpdateCounter

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1127 · function

```
int32 UAnimationAsset::GetMarkerUpdateCounter() const
```

AST · строки 1127–1127

```
1127 Возвращает 0
```

<a id="sym-1284047"></a>

## UAnimationAsset::SetParentAsset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1132 · prototype

```
void UAnimationAsset::SetParentAsset(UAnimationAsset * InParentAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316592)

Комментарий исходника

```
Parent Asset related function. Used by editor
```

<a id="sym-1284048"></a>

## UAnimationAsset::HasParentAsset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1133 · function

```
bool UAnimationAsset::HasParentAsset() const
```

Результат определяет оператор != для левого операнда ParentAsset и правого операнда nullptr.

AST · строки 1133–1133

```
1133 Возвращает ParentAsset != nullptr
```

<a id="sym-1284049"></a>

## UAnimationAsset::RemapAsset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1134 · prototype

```
bool UAnimationAsset::RemapAsset(UAnimationAsset * SourceAsset,UAnimationAsset * TargetAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316593)

<a id="sym-1284050"></a>

## UAnimationAsset::UpdateParentAsset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1136 · prototype

```
void UAnimationAsset::UpdateParentAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316589)

Комментарий исходника

```
we have to update whenever we have anything loaded
```

<a id="sym-1284051"></a>

## UAnimationAsset::RefreshParentAssetData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1138 · prototype

```
void UAnimationAsset::RefreshParentAssetData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316591)

<a id="sym-1284052"></a>

## UAnimationAsset::GetUniqueMarkerNames

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1143 · function

```
TArray<FName> * UAnimationAsset::GetUniqueMarkerNames()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1143–1143

```
1143 Возвращает nullptr
```

<a id="sym-1284053"></a>

## UAnimationAsset::AddAssetUserData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1146 · prototype

```
void UAnimationAsset::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316595)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1284054"></a>

## UAnimationAsset::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1147 · prototype

```
void UAnimationAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316597)

<a id="sym-1284055"></a>

## UAnimationAsset::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1148 · prototype

```
UAssetUserData * UAnimationAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316596)

<a id="sym-1284056"></a>

## UAnimationAsset::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1149 · prototype

```
const TArray<UAssetUserData * > * UAnimationAsset::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316598)

<a id="sym-1284057"></a>

## UAnimationAsset::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1154 · prototype

```
void UAnimationAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316599)

<a id="sym-1284058"></a>

## UAnimationAsset::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1155 · prototype

```
void UAnimationAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316600)

<a id="sym-1284059"></a>

## UAnimationAsset::IsDataValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1156 · prototype

```
EDataValidationResult UAnimationAsset::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316601)

<a id="sym-1284060"></a>

## UAnimationAsset::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1163 · function

```
bool UAnimationAsset::IsValidAdditive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1163–1163

```
1163 Возвращает false
```

<a id="sym-1284061"></a>

## UAnimationAsset::RemapTracksToNewSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1183 · prototype

```
void UAnimationAsset::RemapTracksToNewSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316584)

<a id="sym-1284062"></a>

## UAnimationAsset::GetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1187 · function

```
class:USkeleton * UAnimationAsset::GetSkeleton() const
```

AST · строки 1187–1187

```
1187 Возвращает Skeleton
```

<a id="sym-1284063"></a>

## UAnimationAsset::GetSkeletonVirtualBoneGuid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1189 · function

```
FGuid UAnimationAsset::GetSkeletonVirtualBoneGuid() const
```

AST · строки 1189–1189

```
1189 Возвращает SkeletonVirtualBoneGuid
```

<a id="sym-1284064"></a>

## UAnimationAsset::SetSkeletonVirtualBoneGuid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1190 · function

```
void UAnimationAsset::SetSkeletonVirtualBoneGuid(FGuid Guid)
```

Выполняет присваивание SkeletonVirtualBoneGuid из Guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1190–1190

```
1190 Записывает в SkeletonVirtualBoneGuid значение Guid
```

<a id="sym-1284065"></a>

## UAnimationAsset::GetSkeletonGuid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 1191 · function

```
FGuid UAnimationAsset::GetSkeletonGuid() const
```

AST · строки 1191–1191

```
1191 Возвращает SkeletonGuid
```

<a id="sym-1284066"></a>

## UAnimationAssetExtensions::GetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimationAssetExtensions.h, строка 26 · function

```
USkeleton * UAnimationAssetExtensions::GetSkeleton(UAnimationAsset * InAsset)
```

AST · строки 26–34

```
28 Если (InAsset)
30   Возвращает InAsset->GetSkeleton()
33 Возвращает nullptr
```

<a id="sym-1284067"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 17 · prototype

```
FAnimationPoseData::FAnimationPoseData(FPoseContext & InPoseContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315441)

<a id="sym-1284068"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 18 · prototype

```
FAnimationPoseData::FAnimationPoseData(FSlotEvaluationPose & InSlotPoseContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315442)

<a id="sym-1284069"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 19 · prototype

```
FAnimationPoseData::FAnimationPoseData(FCompactPose & InPose,FBlendedCurve & InCurve,UE::Anim::FStackAttributeContainer & InAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315443)

<a id="sym-1284070"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 22 · prototype

```
FAnimationPoseData::FAnimationPoseData()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1284071"></a>

## FAnimationPoseData::operator =

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 23 · prototype

```
FAnimationPoseData & FAnimationPoseData::operator =(FAnimationPoseData && Other)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1284072"></a>

## FAnimationPoseData::GetPose

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 26 · prototype

```
const FCompactPose & FAnimationPoseData::GetPose() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315445)

Комментарий исходника

```
Getters for the wrapped structures
```

<a id="sym-1284073"></a>

## FAnimationPoseData::GetPose

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 27 · prototype

```
FCompactPose & FAnimationPoseData::GetPose()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315444)

<a id="sym-1284074"></a>

## FAnimationPoseData::GetCurve

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 28 · prototype

```
const FBlendedCurve & FAnimationPoseData::GetCurve() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315447)

<a id="sym-1284075"></a>

## FAnimationPoseData::GetCurve

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 29 · prototype

```
FBlendedCurve & FAnimationPoseData::GetCurve()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315446)

<a id="sym-1284076"></a>

## FAnimationPoseData::GetAttributes

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 30 · prototype

```
const UE::Anim::FStackAttributeContainer & FAnimationPoseData::GetAttributes() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315449)

<a id="sym-1284077"></a>

## FAnimationPoseData::GetAttributes

Source/Runtime/Engine/Classes/Animation/AnimationPoseData.h, строка 31 · prototype

```
UE::Anim::FStackAttributeContainer & FAnimationPoseData::GetAttributes()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315448)

<a id="sym-1284078"></a>

## FAnimationRecordingSettings::FAnimationRecordingSettings

Source/Runtime/Engine/Classes/Animation/AnimationRecordingSettings.h, строка 27 · function

```
FAnimationRecordingSettings::FAnimationRecordingSettings()
```

AST · строки 27–45

```
28 Инициализирует — : bRecordInWorldSpace(true) , bRemoveRootAnimation(true) , bAutoSaveAsset(false) , SampleFrameRate(DefaultSampleFrameRate) , Length((float)DefaultMaximumLength) , Interpolation(EAnimInterpolationType::Linear) , InterpMode(ERichCurveInterpMode::RCIM_Linear) , TangentMode(ERichCurveTangentMode::RCTM_Auto) , bCheckDeltaTimeAtBeginning(true) , bSetRetargetSourceAsset(false) , bRecordTransforms(true) , bRecordMorphTargets(true) , bRecordAttributeCurves(true) , bRecordMaterialCurves(true) , bSkipCurvesWithZeroValue(true) , bRemoveExcludedCurves(false) , bTransactRecording(true)
45 Пустое тело функции.
```

<a id="sym-1284079"></a>

## UAnimationSettings::GetBoneCustomAttributeNamesToImport

Source/Runtime/Engine/Classes/Animation/AnimationSettings.h, строка 76 · prototype

```
TArray<FString> UAnimationSettings::GetBoneCustomAttributeNamesToImport() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315611)

Комментарий исходника

```
Gets the complete list of bone animation attribute names to consider for import.
This includes the designated timecode animation attributes as well as other bone animation attributes identified in the settings.
```

<a id="sym-1284080"></a>

## UAnimationSettings::Get

Source/Runtime/Engine/Classes/Animation/AnimationSettings.h, строка 118 · function

```
UAnimationSettings * UAnimationSettings::Get()
```

AST · строки 118–118

```
118 Возвращает CastChecked<UAnimationSettings>(UAnimationSettings::StaticClass()->GetDefaultObject())
```

<a id="sym-1284081"></a>

## UAnimationSettings::GetDefaultFrameRate

Source/Runtime/Engine/Classes/Animation/AnimationSettings.h, строка 121 · prototype

```
const FFrameRate & UAnimationSettings::GetDefaultFrameRate() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315612)

Комментарий исходника

```
Returns the project specific default frame-rate
```

<a id="sym-1284082"></a>

## UAnimationSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimationSettings.h, строка 124 · prototype

```
void UAnimationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315613)

<a id="sym-1284083"></a>

## FAssetMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 23 · prototype

```
FAssetMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284084"></a>

## FAssetMapping::FAssetMapping

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 33 · function

```
FAssetMapping::FAssetMapping()
```

AST · строки 33–37

```
34 Инициализирует — : SourceAsset(nullptr) , TargetAsset(nullptr)
36 Пустое тело функции.
```

<a id="sym-1284085"></a>

## FAssetMapping::FAssetMapping

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 39 · function

```
FAssetMapping::FAssetMapping(UAnimationAsset * InSourceAsset)
```

AST · строки 39–44

```
40 Инициализирует — : SourceAsset(InSourceAsset) , TargetAsset(nullptr)
43 Вызывает checkSlow(SourceAsset)
```

<a id="sym-1284086"></a>

## FAssetMapping::SetTargetAsset

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 47 · prototype

```
bool FAssetMapping::SetTargetAsset(UAnimationAsset * InTargetAsset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315682)

<a id="sym-1284087"></a>

## FAssetMapping::IsValidMapping

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 48 · prototype

```
bool FAssetMapping::IsValidMapping(UAnimationAsset * InSourceAsset,UAnimationAsset * InTargetAsset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315681)

<a id="sym-1284088"></a>

## FAssetMapping::IsValidMapping

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 49 · prototype

```
bool FAssetMapping::IsValidMapping() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315680)

<a id="sym-1284089"></a>

## UAssetMappingTable::FindMappedAsset

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 71 · prototype

```
int32 UAssetMappingTable::FindMappedAsset(const UAnimationAsset * NewAsset) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315685)

Комментарий исходника

```
Find Mapped Asset
```

<a id="sym-1284090"></a>

## UAssetMappingTable::Clear

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 72 · prototype

```
void UAssetMappingTable::Clear()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315684)

<a id="sym-1284091"></a>

## UAssetMappingTable::RefreshAssetList

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 73 · prototype

```
void UAssetMappingTable::RefreshAssetList(const TArray<UAnimationAsset * > & AnimAssets)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315686)

<a id="sym-1284092"></a>

## UAssetMappingTable::RemapAsset

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 75 · prototype

```
bool UAssetMappingTable::RemapAsset(UAnimationAsset * SourceAsset,UAnimationAsset * TargetAsset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315689)

<a id="sym-1284093"></a>

## UAssetMappingTable::GetMappedAsset

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 76 · prototype

```
UAnimationAsset * UAssetMappingTable::GetMappedAsset(UAnimationAsset * SourceAsset) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315687)

<a id="sym-1284094"></a>

## UAssetMappingTable::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 78 · prototype

```
bool UAssetMappingTable::GetAllAnimationSequencesReferred(TArray<class UAnimationAsset * > & AnimationSequences,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315690)

<a id="sym-1284095"></a>

## UAssetMappingTable::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 79 · prototype

```
void UAssetMappingTable::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315691)

<a id="sym-1284096"></a>

## UAssetMappingTable::RemovedUnusedSources

Source/Runtime/Engine/Classes/Animation/AssetMappingTable.h, строка 82 · prototype

```
void UAssetMappingTable::RemovedUnusedSources()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315688)

<a id="sym-1284097"></a>

## UE::Anim::FAttributeBlendData::PerContainerWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 17 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerContainerWeighted(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, SourceWeights, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FAttributeBlendData(SourceAttributes, SourceWeights, AttributeScriptStruct)
```

<a id="sym-1284098"></a>

## UE::Anim::FAttributeBlendData::PerContainerPtrWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 22 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerContainerPtrWeighted(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, SourceWeights, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FAttributeBlendData(SourceAttributes, SourceWeights, AttributeScriptStruct)
```

<a id="sym-1284099"></a>

## UE::Anim::FAttributeBlendData::PerContainerRemappedWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 27 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerContainerRemappedWeighted(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, SourceWeights, SourceWeightsIndices, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FAttributeBlendData(SourceAttributes, SourceWeights, SourceWeightsIndices, AttributeScriptStruct)
```

<a id="sym-1284100"></a>

## UE::Anim::FAttributeBlendData::SingleContainerUniformWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 32 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::SingleContainerUniformWeighted(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 32–36

```
34 Вызывает ensure(SourceAttributes.Num() == 1)
35 Возвращает FAttributeBlendData(SourceAttributes, InUniformWeight, AttributeScriptStruct)
```

<a id="sym-1284101"></a>

## UE::Anim::FAttributeBlendData::SingleAdditiveContainerUniformWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 38 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::SingleAdditiveContainerUniformWeighted(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,EAdditiveAnimationType AdditiveType,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 38–42

```
40 Вызывает ensure(SourceAttributes.Num() == 1)
41 Возвращает FAttributeBlendData(SourceAttributes, InUniformWeight, AdditiveType, AttributeScriptStruct)
```

<a id="sym-1284102"></a>

## UE::Anim::FAttributeBlendData::SingleAdditiveContainerWithOverrideWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 44 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::SingleAdditiveContainerWithOverrideWeights(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TMap<UE::Anim::FAttributeId,float> & InAttributeWeightOverrides,const float InUniformWeight,EAdditiveAnimationType AdditiveType,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 44–48

```
46 Вызывает ensure(SourceAttributes.Num() == 1)
47 Возвращает FAttributeBlendData(SourceAttributes, InAttributeWeightOverrides, InUniformWeight, AdditiveType, AttributeScriptStruct)
```

<a id="sym-1284103"></a>

## UE::Anim::FAttributeBlendData::PerBoneWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 50 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerBoneWeighted(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, InPerBoneBlendWeights, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FAttributeBlendData(SourceAttributes, InPerBoneBlendWeights, AttributeScriptStruct)
```

<a id="sym-1284104"></a>

## UE::Anim::FAttributeBlendData::PerBoneBlendSamples

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 55 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerBoneBlendSamples(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, InPerBoneInterpolationIndices, InBlendSampleDataCache, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FAttributeBlendData(SourceAttributes, InPerBoneInterpolationIndices, InBlendSampleDataCache, AttributeScriptStruct)
```

<a id="sym-1284105"></a>

## UE::Anim::FAttributeBlendData::PerBoneRemappedBlendSamples

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 60 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerBoneRemappedBlendSamples(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,TArrayView<const int32> InBlendSampleDataCacheIndices,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes, InPerBoneInterpolationIndices, InBlendSampleDataCache, InBlendSampleDataCacheIndices, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FAttributeBlendData(SourceAttributes, InPerBoneInterpolationIndices, InBlendSampleDataCache, InBlendSampleDataCacheIndices, AttributeScriptStruct)
```

<a id="sym-1284106"></a>

## UE::Anim::FAttributeBlendData::PerBoneFilteredWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 65 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerBoneFilteredWeighted(const FStackAttributeContainer & BaseAttributes,const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами BaseAttributes, SourceAttributes, InPerBoneBlendWeights, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FAttributeBlendData(BaseAttributes, SourceAttributes, InPerBoneBlendWeights, AttributeScriptStruct)
```

<a id="sym-1284107"></a>

## UE::Anim::FAttributeBlendData::PerBoneSingleContainerWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 70 · function

```
FAttributeBlendData UE::Anim::FAttributeBlendData::PerBoneSingleContainerWeighted(const FStackAttributeContainer & SourceAttributes1,const FStackAttributeContainer & SourceAttributes2,const TArrayView<const float> WeightsOfSource2,const UScriptStruct * AttributeScriptStruct)
```

Возвращает результат FAttributeBlendData с аргументами SourceAttributes1, SourceAttributes2, WeightsOfSource2, AttributeScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FAttributeBlendData(SourceAttributes1, SourceAttributes2, WeightsOfSource2, AttributeScriptStruct)
```

<a id="sym-1284108"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 76 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315693)

Комментарий исходника

```
Blend constructor
```

<a id="sym-1284109"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 79 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315694)

Комментарий исходника

```
Blend-by-ptr constructor
```

<a id="sym-1284110"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 82 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315703)

Комментарий исходника

```
Blend remapped weights constructor
```

<a id="sym-1284111"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 85 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315695)

Комментарий исходника

```
Accumulate using a single weight
```

<a id="sym-1284112"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 88 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,EAdditiveAnimationType InAdditiveType,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315696)

Комментарий исходника

```
Additive accumulate using a single weight
```

<a id="sym-1284113"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 91 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TMap<UE::Anim::FAttributeId,float> & InAttributeWeightOverrides,const float InUniformWeight,EAdditiveAnimationType InAdditiveType,const UScriptStruct * AttributeScriptStruct)
```

Комментарий исходника

```
Additive accumulate using a single weight plus optional per attribute override weights
```

<a id="sym-1284114"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 94 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315698)

Комментарий исходника

```
Blend using per-bone blend weights
```

<a id="sym-1284115"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 97 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315699)

Комментарий исходника

```
Blend using BlendSample (per-bone) weight data
```

<a id="sym-1284116"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 100 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,TArrayView<const int32> InBlendSampleDataCacheIndices,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315700)

Комментарий исходника

```
Blend using BlendSample (per-bone) remapped weight data
```

<a id="sym-1284117"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 103 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const FStackAttributeContainer & BaseAttributes,const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315701)

Комментарий исходника

```
Blend (per-bone filtered) using (per-bone) weight data
```

<a id="sym-1284118"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 106 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const FStackAttributeContainer & SourceAttributes1,const FStackAttributeContainer & SourceAttributes2,const TArrayView<const float> WeightsOfSource2,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315702)

Комментарий исходника

```
Blend using (per-bone) weight data for one of the two inputs
```

<a id="sym-1284119"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 108 · prototype

```
UE::Anim::FAttributeBlendData::FAttributeBlendData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315692)

<a id="sym-1284120"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 110 · prototype

```
void UE::Anim::FAttributeBlendData::ProcessAttributes(const FStackAttributeContainer & AttributeContainers,int32 SourceAttributesIndex,const UScriptStruct * AttributeScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315704)

<a id="sym-1284121"></a>

## UE::Anim::FAttributeBlendData::GetContainerWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 113 · prototype

```
float UE::Anim::FAttributeBlendData::GetContainerWeight(int32 ContainerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315710)

Комментарий исходника

```
Retrieves the weight on a top-level container basis
```

<a id="sym-1284122"></a>

## UE::Anim::FAttributeBlendData::GetBoneWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 116 · prototype

```
float UE::Anim::FAttributeBlendData::GetBoneWeight(int32 AttributeIndex,int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315711)

Комментарий исходника

```
Retrieves the weight on a per-bone level basis according to the attribute and bone indices
```

<a id="sym-1284123"></a>

## UE::Anim::FAttributeBlendData::HasBoneWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 119 · prototype

```
bool UE::Anim::FAttributeBlendData::HasBoneWeights() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315712)

Комментарий исходника

```
Tests for different weight basis
```

<a id="sym-1284124"></a>

## UE::Anim::FAttributeBlendData::HasContainerWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 120 · prototype

```
bool UE::Anim::FAttributeBlendData::HasContainerWeights() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315713)

<a id="sym-1284125"></a>

## UE::Anim::FAttributeBlendData::GetBoneWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 168 · function

```
const TArrayView<const float> & UE::Anim::FAttributeBlendData::GetBoneWeights() const
```

Границы Ctags · строки 168–168

```
168 Возвращает Weights
```

<a id="sym-1284126"></a>

## UE::Anim::FAttributeBlendData::GetBlendSampleDataCacheIndices

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 174 · function

```
const TArrayView<const int32> & UE::Anim::FAttributeBlendData::GetBlendSampleDataCacheIndices() const
```

Границы Ctags · строки 174–174

```
174 Возвращает WeightIndices
```

<a id="sym-1284127"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::TAttributeSetIterator

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 185 · function

```
UE::Anim::FAttributeBlendData::TAttributeSetIterator::TAttributeSetIterator(const FAttributeBlendData & InData,const FAttributeSet & InCollection)
```

AST · строки 185–185

```
185 Инициализирует — : Data(InData), Collection(InCollection), CurrentIndex(-1)
185 Пустое тело функции.
```

<a id="sym-1284128"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 188 · function

```
const AttributeType & UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetValue() const
```

Границы Ctags · строки 188–192

```
190 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.DataPtrs.IsValidIndex(CurrentIndex))
191 Возвращает *(const AttributeType*)Collection.DataPtrs[CurrentIndex]
```

<a id="sym-1284129"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 195 · function

```
const float UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetWeight() const
```

AST · строки 195–200

```
197 Вызывает check(Data.HasContainerWeights())
198 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.WeightIndices.IsValidIndex(CurrentIndex))
199 Возвращает Data.GetContainerWeight(Collection.WeightIndices[CurrentIndex])
```

<a id="sym-1284130"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetBoneWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 203 · function

```
const float UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetBoneWeight() const
```

AST · строки 203–208

```
205 Вызывает check(Data.HasBoneWeights())
206 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.WeightIndices.IsValidIndex(CurrentIndex))
207 Возвращает Data.GetBoneWeight(Collection.WeightIndices[CurrentIndex], Collection.Identifier->GetIndex())
```

<a id="sym-1284131"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestWeightedValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 211 · function

```
const AttributeType & UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestWeightedValue() const
```

Границы Ctags · строки 211–216

```
213 Вызывает check(Data.HasContainerWeights())
214 Вызывает check(Collection.HighestWeightedIndex < Collection.DataPtrs.Num() && Collection.DataPtrs.IsValidIndex(Collection.HighestWeightedIndex))
215 Возвращает *(const AttributeType*)Collection.DataPtrs[Collection.HighestWeightedIndex]
```

<a id="sym-1284132"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestBoneWeightedValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 219 · function

```
const AttributeType & UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestBoneWeightedValue() const
```

Границы Ctags · строки 219–236

```
221 Вызывает check(Data.HasBoneWeights())
223 Объявляет — int32 HighestIndex = INDEX_NONE;
224 Объявляет — float Weight = -1.f;
225 Перебор — for (const int32 Index : Collection.WeightIndices)
227   Объявляет — const float BoneWeight = Data.GetBoneWeight(Index, Collection.Identifier->GetIndex());
228   Если (BoneWeight > Weight)
230     Записывает в Weight значение BoneWeight
231     Записывает в HighestIndex значение Index
234 Вызывает ensure(HighestIndex != INDEX_NONE)
235 Возвращает *(const AttributeType*)Collection.DataPtrs[Collection.WeightIndices.IndexOfByKey(HighestIndex)]
```

<a id="sym-1284133"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestBoneWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 239 · function

```
void UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetHighestBoneWeighted(const AttributeType * & OutAttributePtr,float & OutWeight) const
```

AST · строки 239–257

```
241 Вызывает check(Data.HasBoneWeights())
243 Объявляет — int32 HighestIndex = INDEX_NONE;
244 Объявляет — float Weight = -1.f;
245 Перебор — for (const int32 Index : Collection.WeightIndices)
247   Объявляет — const float BoneWeight = Data.GetBoneWeight(Index, Collection.Identifier->GetIndex());
248   Если (BoneWeight > Weight)
250     Записывает в Weight значение BoneWeight
251     Записывает в HighestIndex значение Index
254 Вызывает ensure(HighestIndex != INDEX_NONE)
255 Записывает в OutAttributePtr значение (const AttributeType*)Collection.DataPtrs[Collection.WeightIndices.IndexOfByKey(HighestIndex)]
256 Записывает в OutWeight значение Weight
```

<a id="sym-1284134"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetIdentifier

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 260 · function

```
const FAttributeId & UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetIdentifier() const
```

Границы Ctags · строки 260–263

```
262 Возвращает *Collection.Identifier
```

<a id="sym-1284135"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetAdditiveType

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 265 · function

```
EAdditiveAnimationType UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetAdditiveType() const
```

AST · строки 265–268

```
267 Возвращает Data.AdditiveType
```

<a id="sym-1284136"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::IsFilteredBlend

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 270 · function

```
bool UE::Anim::FAttributeBlendData::TAttributeSetIterator::IsFilteredBlend() const
```

AST · строки 270–273

```
272 Возвращает Data.bPerBoneFilter
```

<a id="sym-1284137"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::Next

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 276 · function

```
bool UE::Anim::FAttributeBlendData::TAttributeSetIterator::Next()
```

AST · строки 276–280

```
278 Операция — ++CurrentIndex
279 Возвращает CurrentIndex < Collection.DataPtrs.Num()
```

<a id="sym-1284138"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetIndex

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 282 · function

```
int32 UE::Anim::FAttributeBlendData::TAttributeSetIterator::GetIndex() const
```

AST · строки 282–285

```
284 Возвращает CurrentIndex
```

<a id="sym-1284139"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::TAttributeSetRawIterator

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 298 · function

```
UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::TAttributeSetRawIterator(const FAttributeBlendData & InData,const FAttributeSet & InCollection)
```

AST · строки 298–298

```
298 Инициализирует — : Data(InData), Collection(InCollection), CurrentIndex(-1)
298 Пустое тело функции.
```

<a id="sym-1284140"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetValuePtr

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 301 · function

```
const uint8 * UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetValuePtr() const
```

AST · строки 301–305

```
303 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.DataPtrs.IsValidIndex(CurrentIndex))
304 Возвращает Collection.DataPtrs[CurrentIndex]
```

<a id="sym-1284141"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 308 · function

```
const float UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetWeight() const
```

AST · строки 308–313

```
310 Вызывает check(Data.HasContainerWeights())
311 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.WeightIndices.IsValidIndex(CurrentIndex))
312 Возвращает Data.GetContainerWeight(Collection.WeightIndices[CurrentIndex])
```

<a id="sym-1284142"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetBoneWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 316 · function

```
const float UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetBoneWeight() const
```

AST · строки 316–321

```
318 Вызывает check(Data.HasBoneWeights())
319 Вызывает check(CurrentIndex < Collection.DataPtrs.Num() && Collection.WeightIndices.IsValidIndex(CurrentIndex))
320 Возвращает Data.GetBoneWeight(Collection.WeightIndices[CurrentIndex], Collection.Identifier->GetIndex())
```

<a id="sym-1284143"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestWeightedValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 324 · function

```
const uint8 * UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestWeightedValue() const
```

AST · строки 324–329

```
326 Вызывает check(Data.HasContainerWeights())
327 Вызывает check(Collection.HighestWeightedIndex < Collection.DataPtrs.Num() && Collection.DataPtrs.IsValidIndex(Collection.HighestWeightedIndex))
328 Возвращает Collection.DataPtrs[Collection.HighestWeightedIndex]
```

<a id="sym-1284144"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestBoneWeightedValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 332 · function

```
const uint8 * UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestBoneWeightedValue() const
```

AST · строки 332–349

```
334 Вызывает check(Data.HasBoneWeights())
336 Объявляет — int32 HighestIndex = INDEX_NONE;
337 Объявляет — float Weight = -1.f;
338 Перебор — for (const int32 Index : Collection.WeightIndices)
340   Объявляет — const float BoneWeight = Data.GetBoneWeight(Index, Collection.Identifier->GetIndex());
341   Если (BoneWeight > Weight)
343     Записывает в Weight значение BoneWeight
344     Записывает в HighestIndex значение Index
347 Вызывает ensure(HighestIndex != INDEX_NONE)
348 Возвращает Collection.DataPtrs[Collection.WeightIndices.IndexOfByKey(HighestIndex)]
```

<a id="sym-1284145"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestBoneWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 352 · function

```
void UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetHighestBoneWeighted(const uint8 * OutAttributePtr,float & OutWeight) const
```

AST · строки 352–370

```
354 Вызывает check(Data.HasBoneWeights())
356 Объявляет — int32 HighestIndex = INDEX_NONE;
357 Объявляет — float Weight = -1.f;
358 Перебор — for (const int32 Index : Collection.WeightIndices)
360   Объявляет — const float BoneWeight = Data.GetBoneWeight(Index, Collection.Identifier->GetIndex());
361   Если (BoneWeight > Weight)
363     Записывает в Weight значение BoneWeight
364     Записывает в HighestIndex значение Index
367 Вызывает ensure(HighestIndex != INDEX_NONE)
368 Записывает в OutAttributePtr значение Collection.DataPtrs[Collection.WeightIndices.IndexOfByKey(HighestIndex)]
369 Записывает в OutWeight значение Weight
```

<a id="sym-1284146"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetIdentifier

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 373 · function

```
const FAttributeId & UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetIdentifier() const
```

Границы Ctags · строки 373–376

```
375 Возвращает *Collection.Identifier
```

<a id="sym-1284147"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetAdditiveType

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 378 · function

```
EAdditiveAnimationType UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetAdditiveType() const
```

AST · строки 378–381

```
380 Возвращает Data.AdditiveType
```

<a id="sym-1284148"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::IsFilteredBlend

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 383 · function

```
bool UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::IsFilteredBlend() const
```

AST · строки 383–386

```
385 Возвращает Data.bPerBoneFilter
```

<a id="sym-1284149"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::Next

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 389 · function

```
bool UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::Next()
```

AST · строки 389–393

```
391 Операция — ++CurrentIndex
392 Возвращает CurrentIndex < Collection.DataPtrs.Num()
```

<a id="sym-1284150"></a>

## UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetIndex

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 395 · function

```
int32 UE::Anim::FAttributeBlendData::TAttributeSetRawIterator::GetIndex() const
```

AST · строки 395–398

```
397 Возвращает CurrentIndex
```

<a id="sym-1284151"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::TSingleIterator

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 412 · function

```
UE::Anim::FAttributeBlendData::TSingleIterator::TSingleIterator(const FAttributeBlendData & InData,TArrayView<const FUniqueAttribute> InAttributes)
```

AST · строки 412–412

```
412 Инициализирует — : Data(InData), AttributesView(InAttributes), CurrentIndex(-1)
412 Пустое тело функции.
```

<a id="sym-1284152"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::Next

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 415 · function

```
bool UE::Anim::FAttributeBlendData::TSingleIterator::Next()
```

AST · строки 415–419

```
417 Операция — ++CurrentIndex
418 Возвращает CurrentIndex < AttributesView.Num()
```

<a id="sym-1284153"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetValue

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 422 · function

```
const AttributeType & UE::Anim::FAttributeBlendData::TSingleIterator::GetValue() const
```

Границы Ctags · строки 422–426

```
424 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
425 Возвращает *(const AttributeType*)AttributesView[CurrentIndex].DataPtr
```

<a id="sym-1284154"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 429 · function

```
const float UE::Anim::FAttributeBlendData::TSingleIterator::GetWeight() const
```

AST · строки 429–435

```
431 Вызывает check(Data.HasContainerWeights())
432 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
434 Возвращает Data.GetContainerWeight(AttributesView[CurrentIndex].WeightIndex)
```

<a id="sym-1284155"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetBoneWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 438 · function

```
const float UE::Anim::FAttributeBlendData::TSingleIterator::GetBoneWeight() const
```

AST · строки 438–444

```
440 Вызывает check(Data.HasBoneWeights())
441 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
443 Возвращает Data.GetBoneWeight(AttributesView[CurrentIndex].WeightIndex, AttributesView[CurrentIndex].Identifier->GetIndex())
```

<a id="sym-1284156"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::IsHighestBoneWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 447 · function

```
bool UE::Anim::FAttributeBlendData::TSingleIterator::IsHighestBoneWeighted() const
```

AST · строки 447–454

```
449 Вызывает check(Data.HasBoneWeights())
450 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
451 Вызывает check(Data.HighestBoneWeightedIndices.IsValidIndex(AttributesView[CurrentIndex].Identifier->GetIndex()))
453 Возвращает Data.HighestBoneWeightedIndices[AttributesView[CurrentIndex].Identifier->GetIndex()] == AttributesView[CurrentIndex].WeightIndex
```

<a id="sym-1284157"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetIdentifier

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 457 · function

```
const FAttributeId & UE::Anim::FAttributeBlendData::TSingleIterator::GetIdentifier() const
```

Границы Ctags · строки 457–461

```
459 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
460 Возвращает *AttributesView[CurrentIndex].Identifier
```

<a id="sym-1284158"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetAdditiveType

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 463 · function

```
EAdditiveAnimationType UE::Anim::FAttributeBlendData::TSingleIterator::GetAdditiveType() const
```

AST · строки 463–466

```
465 Возвращает Data.AdditiveType
```

<a id="sym-1284159"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::IsFilteredBlend

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 468 · function

```
bool UE::Anim::FAttributeBlendData::TSingleIterator::IsFilteredBlend() const
```

AST · строки 468–471

```
470 Возвращает Data.bPerBoneFilter
```

<a id="sym-1284160"></a>

## UE::Anim::FAttributeBlendData::TSingleIterator::GetWeightOverride

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 473 · function

```
const float UE::Anim::FAttributeBlendData::TSingleIterator::GetWeightOverride(const FAttributeId & InAttribute) const
```

AST · строки 473–482

```
475 Объявляет — const float* FoundWeight = Data.AttributeWeightOverrides.Find(InAttribute);
476 Если (FoundWeight)
478   Возвращает *FoundWeight
481 Возвращает -1.0f
```

<a id="sym-1284161"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::TSingleRawIterator

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 495 · function

```
UE::Anim::FAttributeBlendData::TSingleRawIterator::TSingleRawIterator(const FAttributeBlendData & InData,TArrayView<const FUniqueAttribute> InAttributes)
```

AST · строки 495–495

```
495 Инициализирует — : Data(InData), AttributesView(InAttributes), CurrentIndex(-1)
495 Пустое тело функции.
```

<a id="sym-1284162"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::Next

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 498 · function

```
bool UE::Anim::FAttributeBlendData::TSingleRawIterator::Next()
```

AST · строки 498–502

```
500 Операция — ++CurrentIndex
501 Возвращает CurrentIndex < AttributesView.Num()
```

<a id="sym-1284163"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetValuePtr

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 505 · function

```
const uint8 * UE::Anim::FAttributeBlendData::TSingleRawIterator::GetValuePtr() const
```

AST · строки 505–509

```
507 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
508 Возвращает AttributesView[CurrentIndex].DataPtr
```

<a id="sym-1284164"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 512 · function

```
const float UE::Anim::FAttributeBlendData::TSingleRawIterator::GetWeight() const
```

AST · строки 512–518

```
514 Вызывает check(Data.HasContainerWeights())
515 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
517 Возвращает Data.GetContainerWeight(AttributesView[CurrentIndex].WeightIndex)
```

<a id="sym-1284165"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetBoneWeight

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 521 · function

```
const float UE::Anim::FAttributeBlendData::TSingleRawIterator::GetBoneWeight() const
```

AST · строки 521–527

```
523 Вызывает check(Data.HasBoneWeights())
524 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
526 Возвращает Data.GetBoneWeight(AttributesView[CurrentIndex].WeightIndex, AttributesView[CurrentIndex].Identifier->GetIndex())
```

<a id="sym-1284166"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::IsHighestBoneWeighted

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 530 · function

```
bool UE::Anim::FAttributeBlendData::TSingleRawIterator::IsHighestBoneWeighted() const
```

AST · строки 530–537

```
532 Вызывает check(Data.HasBoneWeights())
533 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
534 Вызывает check(Data.HighestBoneWeightedIndices.IsValidIndex(AttributesView[CurrentIndex].Identifier->GetIndex()))
536 Возвращает Data.HighestBoneWeightedIndices[AttributesView[CurrentIndex].Identifier->GetIndex()] == AttributesView[CurrentIndex].WeightIndex
```

<a id="sym-1284167"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetIdentifier

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 540 · function

```
const FAttributeId & UE::Anim::FAttributeBlendData::TSingleRawIterator::GetIdentifier() const
```

Границы Ctags · строки 540–544

```
542 Вызывает check(CurrentIndex < AttributesView.Num() && AttributesView.IsValidIndex(CurrentIndex))
543 Возвращает *AttributesView[CurrentIndex].Identifier
```

<a id="sym-1284168"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetAdditiveType

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 546 · function

```
EAdditiveAnimationType UE::Anim::FAttributeBlendData::TSingleRawIterator::GetAdditiveType() const
```

AST · строки 546–549

```
548 Возвращает Data.AdditiveType
```

<a id="sym-1284169"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::IsFilteredBlend

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 551 · function

```
bool UE::Anim::FAttributeBlendData::TSingleRawIterator::IsFilteredBlend() const
```

AST · строки 551–554

```
553 Возвращает Data.bPerBoneFilter
```

<a id="sym-1284170"></a>

## UE::Anim::FAttributeBlendData::TSingleRawIterator::GetWeightOverride

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 556 · function

```
const float UE::Anim::FAttributeBlendData::TSingleRawIterator::GetWeightOverride(const FAttributeId & InAttribute) const
```

AST · строки 556–565

```
558 Объявляет — const float* FoundWeight = Data.AttributeWeightOverrides.Find(InAttribute);
559 Если (FoundWeight)
561   Возвращает *FoundWeight
564 Возвращает -1.0f
```

<a id="sym-1284171"></a>

## UE::Anim::FAttributeBlendData::ForEachAttributeSet

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 576 · function

```
void UE::Anim::FAttributeBlendData::ForEachAttributeSet(TFunctionRef<void (TAttributeSetIterator<AttributeType> &)> ForEachFunction) const
```

AST · строки 576–583

```
578 Перебор — for (const FAttributeSet& Collection : AttributeSets)
580   Объявляет — TAttributeSetIterator<AttributeType> It(*this, Collection);
581   Вызывает ForEachFunction(It)
```

<a id="sym-1284172"></a>

## UE::Anim::FAttributeBlendData::ForEachUniqueAttribute

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 586 · function

```
void UE::Anim::FAttributeBlendData::ForEachUniqueAttribute(TFunctionRef<void (TSingleIterator<AttributeType> &)> ForEachFunction) const
```

AST · строки 586–590

```
588 Объявляет — TSingleIterator<AttributeType> It(*this, UniqueAttributes);
589 Вызывает ForEachFunction(It)
```

<a id="sym-1284173"></a>

## UE::Anim::FAttributeBlendData::ForEachAttributeSet

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 592 · function

```
void UE::Anim::FAttributeBlendData::ForEachAttributeSet(TFunctionRef<void (TAttributeSetRawIterator &)> ForEachFunction) const
```

AST · строки 592–599

```
594 Перебор — for (const FAttributeSet& Collection : AttributeSets)
596   Объявляет — TAttributeSetRawIterator It(*this, Collection);
597   Вызывает ForEachFunction(It)
```

<a id="sym-1284174"></a>

## UE::Anim::FAttributeBlendData::ForEachUniqueAttribute

Source/Runtime/Engine/Classes/Animation/AttributeBlendData.h, строка 601 · function

```
void UE::Anim::FAttributeBlendData::ForEachUniqueAttribute(TFunctionRef<void (TSingleRawIterator &)> ForEachFunction) const
```

AST · строки 601–605

```
603 Объявляет — TSingleRawIterator It(*this, UniqueAttributes);
604 Вызывает ForEachFunction(It)
```

<a id="sym-1284175"></a>

## UE::Anim::TAttributeBlendOperator::Accumulate

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 24 · function

```
void UE::Anim::TAttributeBlendOperator::Accumulate(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 24–24

```
24 Вызывает Accumulate_Internal<AttributeType>(BlendData, OutAttributes)
```

<a id="sym-1284176"></a>

## UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 25 · function

```
void UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 25–25

```
25 Вызывает AccumulateWithOverrideWeights_Internal<AttributeType>(BlendData, OutAttributes)
```

<a id="sym-1284177"></a>

## UE::Anim::TAttributeBlendOperator::Interpolate

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 26 · function

```
void UE::Anim::TAttributeBlendOperator::Interpolate(const void * FromData,const void * ToData,float Alpha,void * InOutData) const
```

AST · строки 26–26

```
26 Вызывает Interpolate_Internal<AttributeType>(FromData, ToData, Alpha, InOutData)
```

<a id="sym-1284178"></a>

## UE::Anim::TAttributeBlendOperator::Override

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 27 · function

```
void UE::Anim::TAttributeBlendOperator::Override(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 27–27

```
27 Вызывает Override_Internal<AttributeType>(BlendData, OutAttributes)
```

<a id="sym-1284179"></a>

## UE::Anim::TAttributeBlendOperator::Blend

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 28 · function

```
void UE::Anim::TAttributeBlendOperator::Blend(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 28–28

```
28 Вызывает Blend_Internal<AttributeType>(BlendData, OutAttributes)
```

<a id="sym-1284180"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 29 · function

```
void UE::Anim::TAttributeBlendOperator::BlendPerBone(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 29–29

```
29 Вызывает BlendPerBone_Internal<AttributeType>(BlendData, OutAttributes)
```

<a id="sym-1284181"></a>

## UE::Anim::TAttributeBlendOperator::ConvertToAdditive

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 30 · function

```
void UE::Anim::TAttributeBlendOperator::ConvertToAdditive(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAdditiveAttributes) const
```

AST · строки 30–30

```
30 Вызывает ConvertToAdditive_Internal<AttributeType>(BlendData, OutAdditiveAttributes)
```

<a id="sym-1284182"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 36 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Blend_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 36–105

```
38 Вызывает BlendData.ForEachAttributeSet<AttributeType>([OutAttributes](typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = (*OutAttributePtr); if (BlendType == ECustomAttributeBlendType::Override) { // Not iterating over each attribute, but just picking highest weighted value OutAttribute = It.GetHighestWeightedValue(); } else { // Iterate over each attribute while accumulating final value according to provided weightings while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const float AttributeWeight = It.GetWeight(); if (It.GetIndex() == 0) { OutAttribute = Attribute; OutAttribute = Attribute.Multiply(AttributeWeight); } else { OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType()); } } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
77 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const float AttributeWeight = It.GetWeight(); const FAttributeId& Identifier = It.GetIdentifier(); const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = (*OutAttributePtr); // Choose between weighted (blended) assignment vs override if (BlendType == ECustomAttributeBlendType::Override) { OutAttribute = Attribute; } else { OutAttribute.Interpolate(Attribute, AttributeWeight); } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284183"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40102

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 39 · function

```
void UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40102(typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It)
```

Лямбда AST · строки 39–75

```
38 Захват лямбды — [OutAttributes]
40 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
41 Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
43 Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
44 Объявляет — AttributeType& OutAttribute = (*OutAttributePtr);
46 Если (BlendType == ECustomAttributeBlendType::Override)
49   Записывает в OutAttribute значение It.GetHighestWeightedValue()
51 Иначе
54   Цикл с условием — while (It.Next())
56     Объявляет — const AttributeType& Attribute = It.GetValue();
57     Объявляет — const float AttributeWeight = It.GetWeight();
59     Если (It.GetIndex() == 0)
61       Записывает в OutAttribute значение Attribute
62       Записывает в OutAttribute значение Attribute.Multiply(AttributeWeight)
64     Иначе
66       Вызывает OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType())
70   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
72     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284184"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40202

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 78 · function

```
void UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40202(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 78–104

```
77 Захват лямбды — [OutAttributes]
79 Цикл с условием — while (It.Next())
81   Объявляет — const AttributeType& Attribute = It.GetValue();
82   Объявляет — const float AttributeWeight = It.GetWeight();
83   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
84   Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
86   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
87   Объявляет — AttributeType& OutAttribute = (*OutAttributePtr);
90   Если (BlendType == ECustomAttributeBlendType::Override)
92     Записывает в OutAttribute значение Attribute
94   Иначе
96     Вызывает OutAttribute.Interpolate(Attribute, AttributeWeight)
99   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
101     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284185"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 109 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Blend_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 109–128

```
111 Вызывает BlendData.ForEachAttributeSet<AttributeType>([OutAttributes](typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); // Not iterating over each attribute, but just picking highest weighted value OutAttributes->Add<AttributeType>(Identifier, It.GetHighestWeightedValue()); })
120 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const FAttributeId& Identifier = It.GetIdentifier(); OutAttributes->Add<AttributeType>(Identifier, It.GetValue()); } })
```

<a id="sym-1284186"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40302

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 112 · function

```
void UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40302(typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It)
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [OutAttributes]
113 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
114 Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
117 Вызывает OutAttributes->Add<AttributeType>(Identifier, It.GetHighestWeightedValue())
```

<a id="sym-1284187"></a>

## UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40402

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 121 · function

```
void UE::Anim::TAttributeBlendOperator::Blend_Internal::__anon7a02bfa40402(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [OutAttributes]
122 Цикл с условием — while (It.Next())
124   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
125   Вызывает OutAttributes->Add<AttributeType>(Identifier, It.GetValue())
```

<a id="sym-1284188"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 132 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 132–214

```
134 Вызывает BlendData.ForEachAttributeSet<AttributeType>([this, OutAttributes](typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; if (BlendType == ECustomAttributeBlendType::Override) { // Not iterating over each attribute, but just picking highest weighted value OutAttribute = It.GetHighestBoneWeightedValue(); } else { while (It.Next()) { const float AttributeWeight = It.GetBoneWeight(); const AttributeType& Attribute = It.GetValue(); if (FAnimWeight::IsFullWeight(AttributeWeight)) { OutAttribute = Attribute; break; } else { if (It.GetIndex() == 0 && ExistingIndex == INDEX_NONE) { OutAttribute = Attribute.Multiply(AttributeWeight); } else { OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType()); } } } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
179 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); const float AttributeWeight = It.GetBoneWeight(); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); if (BlendType == ECustomAttributeBlendType::Override) { OutAttribute = It.GetValue(); } else { const AttributeType& Attribute = It.GetValue(); if (ExistingIndex == INDEX_NONE) { OutAttribute.Interpolate(Attribute, AttributeWeight); } else { OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType()); } } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284189"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40502

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 135 · function

```
void UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40502(typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It)
```

Лямбда AST · строки 135–177

```
134 Захват лямбды — [this, OutAttributes]
136 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
137 Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
139 Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
140 Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
141 Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
143 Если (BlendType == ECustomAttributeBlendType::Override)
146   Записывает в OutAttribute значение It.GetHighestBoneWeightedValue()
148 Иначе
150   Цикл с условием — while (It.Next())
152     Объявляет — const float AttributeWeight = It.GetBoneWeight();
153     Объявляет — const AttributeType& Attribute = It.GetValue();
154     Если (FAnimWeight::IsFullWeight(AttributeWeight))
156       Записывает в OutAttribute значение Attribute
157       Выходит из ближайшего цикла или switch — break;
159     Иначе
161       Если (It.GetIndex() == 0 && ExistingIndex == INDEX_NONE)
163         Записывает в OutAttribute значение Attribute.Multiply(AttributeWeight)
165       Иначе
167         Вызывает OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType())
172   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
174     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284190"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40602

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 180 · function

```
void UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40602(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 180–213

```
179 Захват лямбды — [OutAttributes]
181 Цикл с условием — while (It.Next())
183   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
184   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
186   Объявляет — const float AttributeWeight = It.GetBoneWeight();
187   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
188   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
190   Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
191   Если (BlendType == ECustomAttributeBlendType::Override)
193     Записывает в OutAttribute значение It.GetValue()
195   Иначе
197     Объявляет — const AttributeType& Attribute = It.GetValue();
198     Если (ExistingIndex == INDEX_NONE)
200       Вызывает OutAttribute.Interpolate(Attribute, AttributeWeight)
202     Иначе
204       Вызывает OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType())
208   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
210     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284191"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 218 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 218–250

```
220 Вызывает BlendData.ForEachAttributeSet<AttributeType>([OutAttributes](typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); AttributeType* OutAttribute = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType::StaticStruct()->CopyScriptStruct(OutAttribute, &It.GetHighestBoneWeightedValue()); })
227 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); const float BoneWeight = It.GetBoneWeight(); if (FAnimWeight::IsRelevant(BoneWeight) || ExistingIndex == INDEX_NONE) { AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; const AttributeType& Attribute = It.GetValue(); // 'Blend' value if the attribute did not yet exist, or based upon being the highest weighted attribute const bool bHighestWeight = It.IsHighestBoneWeighted(); if (bHighestWeight || ExistingIndex == INDEX_NONE) { AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute); } } } })
```

<a id="sym-1284192"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40702

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 221 · function

```
void UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40702(typename FAttributeBlendData::template TAttributeSetIterator<AttributeType>& It)
```

Лямбда AST · строки 221–225

```
220 Захват лямбды — [OutAttributes]
222 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
223 Объявляет — AttributeType* OutAttribute = OutAttributes->FindOrAdd<AttributeType>(Identifier);
224 Вызывает AttributeType::StaticStruct()->CopyScriptStruct(OutAttribute, &It.GetHighestBoneWeightedValue())
```

<a id="sym-1284193"></a>

## UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40802

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 228 · function

```
void UE::Anim::TAttributeBlendOperator::BlendPerBone_Internal::__anon7a02bfa40802(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 228–249

```
227 Захват лямбды — [OutAttributes]
229 Цикл с условием — while (It.Next())
231   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
232   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
233   Объявляет — const float BoneWeight = It.GetBoneWeight();
235   Если (FAnimWeight::IsRelevant(BoneWeight) || ExistingIndex == INDEX_NONE)
237     Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
238     Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
239     Объявляет — const AttributeType& Attribute = It.GetValue();
242     Объявляет — const bool bHighestWeight = It.IsHighestBoneWeighted();
243     Если (bHighestWeight || ExistingIndex == INDEX_NONE)
245       Вызывает AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute)
```

<a id="sym-1284194"></a>

## UE::Anim::TAttributeBlendOperator::Override_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 254 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Override_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 254–275

```
256 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); // Find or add as the attribute might already exist, so Add would fail AttributeType& OutAttribute = *OutAttributes->FindOrAdd<AttributeType>(Identifier); const float AttributeWeight = It.GetWeight(); OutAttribute = Attribute.Multiply(AttributeWeight); if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284195"></a>

## UE::Anim::TAttributeBlendOperator::Override_Internal::__anon7a02bfa40902

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 257 · function

```
void UE::Anim::TAttributeBlendOperator::Override_Internal::__anon7a02bfa40902(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 257–274

```
256 Захват лямбды — [OutAttributes]
258 Цикл с условием — while (It.Next())
260   Объявляет — const AttributeType& Attribute = It.GetValue();
261   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
264   Объявляет — AttributeType& OutAttribute = *OutAttributes->FindOrAdd<AttributeType>(Identifier);
266   Объявляет — const float AttributeWeight = It.GetWeight();
267   Записывает в OutAttribute значение Attribute.Multiply(AttributeWeight)
269   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
271     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284196"></a>

## UE::Anim::TAttributeBlendOperator::Override_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 279 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Override_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 279–293

```
281 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); // Find or add as the attribute might already exist, so Add would fail AttributeType& OutAttribute = *OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType::StaticStruct()->CopyScriptStruct(&OutAttribute, &Attribute); } })
```

<a id="sym-1284197"></a>

## UE::Anim::TAttributeBlendOperator::Override_Internal::__anon7a02bfa40a02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 282 · function

```
void UE::Anim::TAttributeBlendOperator::Override_Internal::__anon7a02bfa40a02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 282–292

```
281 Захват лямбды — [OutAttributes]
283 Цикл с условием — while (It.Next())
285   Объявляет — const AttributeType& Attribute = It.GetValue();
286   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
289   Объявляет — AttributeType& OutAttribute = *OutAttributes->FindOrAdd<AttributeType>(Identifier);
290   Вызывает AttributeType::StaticStruct()->CopyScriptStruct(&OutAttribute, &Attribute)
```

<a id="sym-1284198"></a>

## UE::Anim::TAttributeBlendOperator::Accumulate_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 297 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Accumulate_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 297–326

```
299 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; // Accumulate with weighted add const float AttributeWeight = It.GetWeight(); if (ExistingIndex != INDEX_NONE) { OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType()); } else { OutAttribute = Attribute.Multiply(AttributeWeight); } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284199"></a>

## UE::Anim::TAttributeBlendOperator::Accumulate_Internal::__anon7a02bfa40b02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 300 · function

```
void UE::Anim::TAttributeBlendOperator::Accumulate_Internal::__anon7a02bfa40b02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 300–325

```
299 Захват лямбды — [OutAttributes]
301 Цикл с условием — while (It.Next())
303   Объявляет — const AttributeType& Attribute = It.GetValue();
304   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
305   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
306   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
307   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
310   Объявляет — const float AttributeWeight = It.GetWeight();
311   Если (ExistingIndex != INDEX_NONE)
313     Вызывает OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType())
315   Иначе
317     Записывает в OutAttribute значение Attribute.Multiply(AttributeWeight)
320   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
322     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284200"></a>

## UE::Anim::TAttributeBlendOperator::Accumulate_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 330 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::Accumulate_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 330–350

```
332 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute const float AttributeWeight = It.GetWeight(); if (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f) { AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute); } } })
```

<a id="sym-1284201"></a>

## UE::Anim::TAttributeBlendOperator::Accumulate_Internal::__anon7a02bfa40c02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 333 · function

```
void UE::Anim::TAttributeBlendOperator::Accumulate_Internal::__anon7a02bfa40c02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 333–349

```
332 Захват лямбды — [OutAttributes]
334 Цикл с условием — while (It.Next())
336   Объявляет — const AttributeType& Attribute = It.GetValue();
337   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
338   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
339   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
340   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
343   Объявляет — const float AttributeWeight = It.GetWeight();
344   Если (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f)
346     Вызывает AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute)
```

<a id="sym-1284202"></a>

## UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 354 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 354–388

```
356 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; float AttributeWeight = It.GetWeightOverride(Identifier); if (AttributeWeight <= -1.0) { AttributeWeight = It.GetWeight(); } // Accumulate with weighted add if (ExistingIndex != INDEX_NONE) { OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType()); } else { OutAttribute = Attribute.Multiply(AttributeWeight); } if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284203"></a>

## UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal::__anon7a02bfa40d02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 357 · function

```
void UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal::__anon7a02bfa40d02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 357–387

```
356 Захват лямбды — [OutAttributes]
358 Цикл с условием — while (It.Next())
360   Объявляет — const AttributeType& Attribute = It.GetValue();
361   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
362   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
363   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
364   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
366   Объявляет — float AttributeWeight = It.GetWeightOverride(Identifier);
367   Если (AttributeWeight <= -1.0)
369     Записывает в AttributeWeight значение It.GetWeight()
373   Если (ExistingIndex != INDEX_NONE)
375     Вызывает OutAttribute.Accumulate(Attribute, AttributeWeight, It.GetAdditiveType())
377   Иначе
379     Записывает в OutAttribute значение Attribute.Multiply(AttributeWeight)
382   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
384     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284204"></a>

## UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 392 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 392–417

```
394 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; float AttributeWeight = It.GetWeightOverride(Identifier); if (AttributeWeight <= -1.0) { AttributeWeight = It.GetWeight(); } // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute if (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f) { AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute); } } })
```

<a id="sym-1284205"></a>

## UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal::__anon7a02bfa40e02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 395 · function

```
void UE::Anim::TAttributeBlendOperator::AccumulateWithOverrideWeights_Internal::__anon7a02bfa40e02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 395–416

```
394 Захват лямбды — [OutAttributes]
396 Цикл с условием — while (It.Next())
398   Объявляет — const AttributeType& Attribute = It.GetValue();
399   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
400   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey<AttributeType>(Identifier);
401   Объявляет — AttributeType* OutAttributePtr = OutAttributes->FindOrAdd<AttributeType>(Identifier);
402   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
404   Объявляет — float AttributeWeight = It.GetWeightOverride(Identifier);
405   Если (AttributeWeight <= -1.0)
407     Записывает в AttributeWeight значение It.GetWeight()
411   Если (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f)
413     Вызывает AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute)
```

<a id="sym-1284206"></a>

## UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 421 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAdditiveAttributes) const
```

AST · строки 421–441

```
423 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAdditiveAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAdditiveAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; OutAttribute.MakeAdditive(Attribute); if constexpr (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization) { OutAttribute.Normalize(); } } })
```

<a id="sym-1284207"></a>

## UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal::__anon7a02bfa40f02

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 424 · function

```
void UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal::__anon7a02bfa40f02(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 424–440

```
423 Захват лямбды — [OutAdditiveAttributes]
425 Цикл с условием — while (It.Next())
427   Объявляет — const AttributeType& Attribute = It.GetValue();
428   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
429   Объявляет — const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey<AttributeType>(Identifier);
430   Объявляет — AttributeType* OutAttributePtr = OutAdditiveAttributes->FindOrAdd<AttributeType>(Identifier);
431   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
433   Вызывает OutAttribute.MakeAdditive(Attribute)
435   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
437     Вызывает OutAttribute.Normalize()
```

<a id="sym-1284208"></a>

## UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 445 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable,void>::Type UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAdditiveAttributes) const
```

AST · строки 445–465

```
447 Вызывает BlendData.ForEachUniqueAttribute<AttributeType>([OutAdditiveAttributes](typename FAttributeBlendData::template TSingleIterator<AttributeType>& It) -> void { while (It.Next()) { const AttributeType& Attribute = It.GetValue(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey<AttributeType>(Identifier); AttributeType* OutAttributePtr = OutAdditiveAttributes->FindOrAdd<AttributeType>(Identifier); AttributeType& OutAttribute = *OutAttributePtr; // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute const float AttributeWeight = It.GetWeight(); if (ExistingIndex == INDEX_NONE) { AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute); } } })
```

<a id="sym-1284209"></a>

## UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal::__anon7a02bfa41002

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 448 · function

```
void UE::Anim::TAttributeBlendOperator::ConvertToAdditive_Internal::__anon7a02bfa41002(typename FAttributeBlendData::template TSingleIterator<AttributeType>& It)
```

Лямбда AST · строки 448–464

```
447 Захват лямбды — [OutAdditiveAttributes]
449 Цикл с условием — while (It.Next())
451   Объявляет — const AttributeType& Attribute = It.GetValue();
452   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
453   Объявляет — const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey<AttributeType>(Identifier);
454   Объявляет — AttributeType* OutAttributePtr = OutAdditiveAttributes->FindOrAdd<AttributeType>(Identifier);
455   Объявляет — AttributeType& OutAttribute = *OutAttributePtr;
458   Объявляет — const float AttributeWeight = It.GetWeight();
459   Если (ExistingIndex == INDEX_NONE)
461     Вызывает AttributeType::StaticStruct()->CopyScriptStruct(OutAttributePtr, &Attribute)
```

<a id="sym-1284210"></a>

## UE::Anim::TAttributeBlendOperator::Interpolate_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 469 · function

```
TEnableIf<TAttributeTypeTraits<Type>::IsBlendable &&!TAttributeTypeTraits<AttributeType>::StepInterpolate,void>::Type UE::Anim::TAttributeBlendOperator::Interpolate_Internal(const void * FromData,const void * ToData,float Alpha,void * InOutData) const
```

AST · строки 469–482

```
471 Объявляет — const AttributeType& TypedFrom = *(const AttributeType*)FromData;
472 Объявляет — const AttributeType& TypedTo = *(const AttributeType*)ToData;
473 Объявляет — AttributeType& Output = *(AttributeType*)InOutData;
475 Записывает в Output значение TypedFrom
476 Вызывает Output.Interpolate(TypedTo, Alpha)
478 Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
480   Вызывает Output.Normalize()
```

<a id="sym-1284211"></a>

## UE::Anim::TAttributeBlendOperator::Interpolate_Internal

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 486 · function

```
TEnableIf<!TAttributeTypeTraits<Type>::IsBlendable||TAttributeTypeTraits<AttributeType>::StepInterpolate,void>::Type UE::Anim::TAttributeBlendOperator::Interpolate_Internal(const void * FromData,const void * ToData,float Alpha,void * InOutData) const
```

AST · строки 486–492

```
489 Объявляет — const void* CopySource = Alpha > 0.5f ? ToData : FromData;
491 Вызывает AttributeType::StaticStruct()->CopyScriptStruct(InOutData, CopySource)
```

<a id="sym-1284212"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::FNonBlendableAttributeBlendOperator

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 498 · function

```
UE::Anim::FNonBlendableAttributeBlendOperator::FNonBlendableAttributeBlendOperator(const UScriptStruct * InScriptStruct)
```

AST · строки 498–498

```
498 Инициализирует — : ScriptStructPtr(InScriptStruct)
498 Пустое тело функции.
```

<a id="sym-1284213"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Accumulate

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 501 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Accumulate(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 501–520

```
503 Вызывает BlendData.ForEachUniqueAttribute([&, OutAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const uint8* Attribute= It.GetValuePtr(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier); uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier); // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute const float AttributeWeight = It.GetWeight(); if (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f) { ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute); } } })
```

<a id="sym-1284214"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Accumulate::__anon7a02bfa41102

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 504 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Accumulate::__anon7a02bfa41102(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 504–519

```
503 Захват лямбды — [&, OutAttributes]
505 Цикл с условием — while (It.Next())
507   Объявляет — const uint8* Attribute= It.GetValuePtr();
508   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
509   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier);
510   Объявляет — uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier);
513   Объявляет — const float AttributeWeight = It.GetWeight();
514   Если (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f)
516     Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute)
```

<a id="sym-1284215"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::AccumulateWithOverrideWeights

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 522 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::AccumulateWithOverrideWeights(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 522–546

```
524 Вызывает BlendData.ForEachUniqueAttribute([&, OutAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const uint8* Attribute= It.GetValuePtr(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier); uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier); float AttributeWeight = It.GetWeightOverride(Identifier); if (AttributeWeight <= -1.0) { AttributeWeight = It.GetWeight(); } // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute if (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f) { ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute); } } })
```

<a id="sym-1284216"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::AccumulateWithOverrideWeights::__anon7a02bfa41202

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 525 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::AccumulateWithOverrideWeights::__anon7a02bfa41202(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 525–545

```
524 Захват лямбды — [&, OutAttributes]
526 Цикл с условием — while (It.Next())
528   Объявляет — const uint8* Attribute= It.GetValuePtr();
529   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
530   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier);
531   Объявляет — uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier);
533   Объявляет — float AttributeWeight = It.GetWeightOverride(Identifier);
534   Если (AttributeWeight <= -1.0)
536     Записывает в AttributeWeight значение It.GetWeight()
540   Если (ExistingIndex == INDEX_NONE || AttributeWeight > 0.5f)
542     Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute)
```

<a id="sym-1284217"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Interpolate

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 548 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Interpolate(const void * FromData,const void * ToData,float Alpha,void * InOutData) const
```

AST · строки 548–554

```
551 Объявляет — const void* CopySource = Alpha > 0.5f ? ToData : FromData;
553 Вызывает ScriptStructPtr.Get()->CopyScriptStruct(InOutData, CopySource)
```

<a id="sym-1284218"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Override

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 555 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Override(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 555–569

```
557 Вызывает BlendData.ForEachUniqueAttribute([&, OutAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const uint8* Attribute = It.GetValuePtr(); const FAttributeId& Identifier = It.GetIdentifier(); // Find or add as the attribute might already exist, so Add would fail uint8* OutAttribute = OutAttributes->FindOrAdd(ScriptStructPtr.Get(),Identifier); ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, Attribute); } })
```

<a id="sym-1284219"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Override::__anon7a02bfa41302

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 558 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Override::__anon7a02bfa41302(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 558–568

```
557 Захват лямбды — [&, OutAttributes]
559 Цикл с условием — while (It.Next())
561   Объявляет — const uint8* Attribute = It.GetValuePtr();
562   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
565   Объявляет — uint8* OutAttribute = OutAttributes->FindOrAdd(ScriptStructPtr.Get(),Identifier);
566   Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, Attribute)
```

<a id="sym-1284220"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Blend

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 570 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Blend(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 570–593

```
572 Вызывает BlendData.ForEachAttributeSet([&, OutAttributes](FAttributeBlendData::TAttributeSetRawIterator& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier); // Not iterating over each attribute, but just picking highest weighted value uint8* OutAttribute = OutAttributes->Add(ScriptStructPtr.Get(), Identifier); ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetHighestWeightedValue()); })
583 Вызывает BlendData.ForEachUniqueAttribute([&, OutAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const FAttributeId& Identifier = It.GetIdentifier(); uint8* OutAttribute = OutAttributes->Add(ScriptStructPtr.Get(), Identifier); ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetValuePtr()); } })
```

<a id="sym-1284221"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Blend::__anon7a02bfa41402

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 573 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Blend::__anon7a02bfa41402(FAttributeBlendData::TAttributeSetRawIterator& It)
```

Лямбда AST · строки 573–581

```
572 Захват лямбды — [&, OutAttributes]
574 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
575 Объявляет — const ECustomAttributeBlendType BlendType = Attributes::GetAttributeBlendType(Identifier);
578 Объявляет — uint8* OutAttribute = OutAttributes->Add(ScriptStructPtr.Get(), Identifier);
580 Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetHighestWeightedValue())
```

<a id="sym-1284222"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::Blend::__anon7a02bfa41502

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 584 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::Blend::__anon7a02bfa41502(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 584–592

```
583 Захват лямбды — [&, OutAttributes]
585 Цикл с условием — while (It.Next())
587   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
589   Объявляет — uint8* OutAttribute = OutAttributes->Add(ScriptStructPtr.Get(), Identifier);
590   Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetValuePtr())
```

<a id="sym-1284223"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 594 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

AST · строки 594–625

```
596 Вызывает BlendData.ForEachAttributeSet([&, OutAttributes](FAttributeBlendData::TAttributeSetRawIterator& It) -> void { const FAttributeId& Identifier = It.GetIdentifier(); uint8* OutAttribute = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier); ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetHighestBoneWeightedValue()); })
603 Вызывает BlendData.ForEachUniqueAttribute([&, OutAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get() ,Identifier); const float BoneWeight = It.GetBoneWeight(); if (FAnimWeight::IsRelevant(BoneWeight) || ExistingIndex == INDEX_NONE) { uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier); const uint8* Attribute = It.GetValuePtr(); // 'Blend' value if the attribute did not yet exist, or based upon being the highest weighted attribute const bool bHighestWeight = It.IsHighestBoneWeighted(); if (bHighestWeight || ExistingIndex == INDEX_NONE) { ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute); } } } })
```

<a id="sym-1284224"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone::__anon7a02bfa41602

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 597 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone::__anon7a02bfa41602(FAttributeBlendData::TAttributeSetRawIterator& It)
```

Лямбда AST · строки 597–601

```
596 Захват лямбды — [&, OutAttributes]
598 Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
599 Объявляет — uint8* OutAttribute = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier);
600 Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttribute, It.GetHighestBoneWeightedValue())
```

<a id="sym-1284225"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone::__anon7a02bfa41702

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 604 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::BlendPerBone::__anon7a02bfa41702(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 604–624

```
603 Захват лямбды — [&, OutAttributes]
605 Цикл с условием — while (It.Next())
607   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
608   Объявляет — const int32 ExistingIndex = OutAttributes->IndexOfByKey(ScriptStructPtr.Get() ,Identifier);
609   Объявляет — const float BoneWeight = It.GetBoneWeight();
611   Если (FAnimWeight::IsRelevant(BoneWeight) || ExistingIndex == INDEX_NONE)
613     Объявляет — uint8* OutAttributePtr = OutAttributes->FindOrAdd(ScriptStructPtr.Get(), Identifier);
614     Объявляет — const uint8* Attribute = It.GetValuePtr();
617     Объявляет — const bool bHighestWeight = It.IsHighestBoneWeighted();
618     Если (bHighestWeight || ExistingIndex == INDEX_NONE)
620       Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, Attribute)
```

<a id="sym-1284226"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::ConvertToAdditive

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 626 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::ConvertToAdditive(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAdditiveAttributes) const
```

AST · строки 626–645

```
628 Вызывает BlendData.ForEachUniqueAttribute([&, OutAdditiveAttributes](FAttributeBlendData::TSingleRawIterator& It) -> void { while (It.Next()) { const uint8* Attribute = It.GetValuePtr(); const FAttributeId& Identifier = It.GetIdentifier(); const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier); uint8* OutAttributePtr = OutAdditiveAttributes->FindOrAdd(ScriptStructPtr.Get(),Identifier); // 'Accumulate' value if the attribute did not yet exist, or based upon being the highest weighted attribute const float AttributeWeight = It.GetWeight(); if (ExistingIndex == INDEX_NONE) { ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, &Attribute); } } })
```

<a id="sym-1284227"></a>

## UE::Anim::FNonBlendableAttributeBlendOperator::ConvertToAdditive::__anon7a02bfa41802

Source/Runtime/Engine/Classes/Animation/AttributeBlendOperator.h, строка 629 · function

```
void UE::Anim::FNonBlendableAttributeBlendOperator::ConvertToAdditive::__anon7a02bfa41802(FAttributeBlendData::TSingleRawIterator& It)
```

Лямбда AST · строки 629–644

```
628 Захват лямбды — [&, OutAdditiveAttributes]
630 Цикл с условием — while (It.Next())
632   Объявляет — const uint8* Attribute = It.GetValuePtr();
633   Объявляет — const FAttributeId& Identifier = It.GetIdentifier();
634   Объявляет — const int32 ExistingIndex = OutAdditiveAttributes->IndexOfByKey(ScriptStructPtr.Get(), Identifier);
635   Объявляет — uint8* OutAttributePtr = OutAdditiveAttributes->FindOrAdd(ScriptStructPtr.Get(),Identifier);
638   Объявляет — const float AttributeWeight = It.GetWeight();
639   Если (ExistingIndex == INDEX_NONE)
641     Вызывает ScriptStructPtr.Get()->CopyScriptStruct(OutAttributePtr, &Attribute)
```

<a id="sym-1284228"></a>

## FAttributeCurve::FAttributeCurve

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 11 · function

```
FAttributeCurve::FAttributeCurve(const FAttributeCurve & OtherCurve)
```

AST · строки 11–18

```
13 Записывает в Keys значение OtherCurve.Keys
14 Записывает в ScriptStructPath значение OtherCurve.ScriptStructPath
15 Записывает в ScriptStruct значение OtherCurve.ScriptStruct
16 Записывает в Operator значение OtherCurve.Operator
17 Записывает в bShouldInterpolate значение OtherCurve.bShouldInterpolate
```

<a id="sym-1284229"></a>

## FAttributeCurve::SetScriptStruct

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 20 · function

```
void FAttributeCurve::SetScriptStruct(UScriptStruct * InScriptStruct)
```

AST · строки 20–31

```
22 Если (InScriptStruct && ScriptStruct != InScriptStruct && (Keys.Num() == 0))
24   Записывает в ScriptStruct значение InScriptStruct
25   Записывает в ScriptStructPath значение InScriptStruct
27   Записывает в Operator значение UE::Anim::AttributeTypes::GetTypeOperator(ScriptStruct)
28   Вызывает ensure(Operator)
29   Записывает в bShouldInterpolate значение UE::Anim::AttributeTypes::CanInterpolateType(ScriptStruct)
```

<a id="sym-1284230"></a>

## FAttributeCurve::CanEvaluate

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 33 · function

```
bool FAttributeCurve::CanEvaluate() const
```

AST · строки 33–36

```
35 Возвращает ScriptStruct != nullptr && Keys.Num() > 0
```

<a id="sym-1284231"></a>

## FAttributeCurve::SetKeyTime

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 38 · function

```
void FAttributeCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 38–52

```
40 Если (IsKeyHandleValid(KeyHandle))
42   Объявляет — const FAttributeKey OldKey = GetKey(KeyHandle);
44   Вызывает DeleteKey(KeyHandle)
45   Вызывает AddKey(NewTime, (void*)OldKey.Value.GetPtr<void>(), KeyHandle)
48   Объявляет — FAttributeKey& NewKey = GetKey(KeyHandle);
49   Записывает в NewKey значение OldKey
50   Записывает в NewKey.Time значение NewTime
```

<a id="sym-1284232"></a>

## FAttributeCurve::GetKeyTime

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 54 · function

```
float FAttributeCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 54–62

```
56 Если (!IsKeyHandleValid(KeyHandle))
58   Возвращает 0.f
61 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1284233"></a>

## FAttributeCurve::EvaluateToPtr

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 64 · function

```
void FAttributeCurve::EvaluateToPtr(const UScriptStruct * InScriptStruct,float Time,uint8 * InOutDataPtr) const
```

AST · строки 64–158

```
66 Если (CanEvaluate() && InScriptStruct == ScriptStruct)
68   Объявляет — const void* DataPtr = Keys[0].Value.GetPtr<void>();
70   Если (bShouldInterpolate)
72     Объявляет — const int32 NumKeys = Keys.Num();
73     Если (NumKeys == 0)
75       Вызывает ensure(false)
78     Иначе
78       Если (NumKeys < 2 || (Time <= Keys[0].Time))
80         Записывает в DataPtr значение Keys[0].Value.GetPtr<void>()
82       Иначе
82         Если (Time < Keys[NumKeys - 1].Time)
85           Объявляет — int32 first = 1;
86           Объявляет — int32 last = NumKeys - 1;
87           Объявляет — int32 count = last - first;
89           Цикл с условием — while (count > 0)
91             Объявляет — int32 step = count / 2;
92             Объявляет — int32 middle = first + step;
94             Если (Time >= Keys[middle].Time)
96               Записывает в first значение middle + 1
97               Обновляет count операцией -= с step + 1
99             Иначе
101               Записывает в count значение step
105           Объявляет — const FAttributeKey& Key = Keys[first - 1];
106           Объявляет — const FAttributeKey& Key1 = Keys[first];
108           Объявляет — const float Diff = Key1.Time - Key.Time;
109           Если (Diff > 0.f)
111             Объявляет — const float Alpha = (Time - Key.Time) / Diff;
112             Вызывает Operator->Interpolate(Key.Value.GetPtr<void>(), Key1.Value.GetPtr<void>(), Alpha, InOutDataPtr)
113             Завершает вызов без значения
115           Иначе
117             Записывает в DataPtr значение Key.Value.GetPtr<void>()
120         Иначе
123           Записывает в DataPtr значение Keys[Keys.Num() - 1].Value.GetPtr<void>()
126   Иначе
128     Если (Keys.Num() == 0 || (Time < Keys[0].Time))
132     Иначе
132       Если (Keys.Num() < 2 || Time < Keys[0].Time)
135         Записывает в DataPtr значение Keys[0].Value.GetPtr<void>()
137       Иначе
137         Если (Time < Keys[Keys.Num() - 1].Time)
140           Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
142             Если (Time < Keys[i].Time)
144               Записывает в DataPtr значение Keys[FMath::Max(0, i - 1)].Value.GetPtr<void>()
145               Выходит из ближайшего цикла или switch — break;
149         Иначе
152           Записывает в DataPtr значение Keys[Keys.Num() - 1].Value.GetPtr<void>()
156   Вызывает ScriptStruct->CopyScriptStruct(InOutDataPtr, DataPtr, 1)
```

<a id="sym-1284234"></a>

## FAttributeCurve::HasAnyData

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 160 · function

```
bool FAttributeCurve::HasAnyData() const
```

AST · строки 160–163

```
162 Возвращает Keys.Num() != 0
```

<a id="sym-1284235"></a>

## FAttributeCurve::GetKeyIterator

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 165 · function

```
TArray<FAttributeKey>::TConstIterator FAttributeCurve::GetKeyIterator() const
```

Возвращает результат Keys.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Keys.CreateConstIterator()
```

<a id="sym-1284236"></a>

## FAttributeCurve::AddKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 170 · function

```
FKeyHandle FAttributeCurve::AddKey(float InTime,const void * InValue,FKeyHandle InKeyHandle)
```

AST · строки 170–183

```
172 Объявляет — int32 Index = 0;
173 Цикл — for (; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
173   Операция — ;
175 Объявляет — FAttributeKey& NewKey = Keys.Insert_GetRef(FAttributeKey(InTime), Index);
176 Вызывает NewKey.Value.Allocate(ScriptStruct)
177 Вызывает ScriptStruct->CopyScriptStruct(NewKey.Value.GetPtr<void>(), InValue)
180 Вызывает KeyHandlesToIndices.Add(InKeyHandle, Index)
182 Возвращает GetKeyHandle(Index)
```

<a id="sym-1284237"></a>

## FAttributeCurve::DeleteKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 185 · function

```
void FAttributeCurve::DeleteKey(FKeyHandle InKeyHandle)
```

AST · строки 185–192

```
187 Объявляет — int32 Index = GetIndex(InKeyHandle);
189 Вызывает Keys.RemoveAt(Index)
191 Вызывает KeyHandlesToIndices.Remove(InKeyHandle)
```

<a id="sym-1284238"></a>

## FAttributeCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 194 · function

```
FKeyHandle FAttributeCurve::UpdateOrAddKey(float InTime,const void * InValue,float KeyTimeTolerance)
```

AST · строки 194–216

```
196 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
198   Объявляет — float KeyTime = Keys[KeyIndex].Time;
200   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
202     Вызывает ScriptStruct->CopyScriptStruct(Keys[KeyIndex].Value.GetPtr<void>(), InValue, 1)
203     Возвращает GetKeyHandle(KeyIndex)
206   Если (KeyTime > InTime)
210     Выходит из ближайшего цикла или switch — break;
215 Возвращает AddKey(InTime, InValue)
```

<a id="sym-1284239"></a>

## FAttributeCurve::GetKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 218 · function

```
FAttributeKey & FAttributeCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 218–222

```
220 Вызывает EnsureAllIndicesHaveHandles()
221 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1284240"></a>

## FAttributeCurve::GetKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 224 · function

```
const FAttributeKey & FAttributeCurve::GetKey(FKeyHandle KeyHandle) const
```

Границы Ctags · строки 224–228

```
226 Вызывает EnsureAllIndicesHaveHandles()
227 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1284241"></a>

## FAttributeCurve::FindKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 230 · function

```
FKeyHandle FAttributeCurve::FindKey(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 230–256

```
232 Объявляет — int32 Start = 0;
233 Объявляет — int32 End = Keys.Num() - 1;
236 Цикл с условием — while (Start <= End)
238   Объявляет — int32 TestPos = Start + (End - Start) / 2;
239   Объявляет — float TestKeyTime = Keys[TestPos].Time;
241   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
243     Возвращает GetKeyHandle(TestPos)
245   Иначе
245     Если (TestKeyTime < KeyTime)
247       Записывает в Start значение TestPos + 1
249     Иначе
251       Записывает в End значение TestPos - 1
255 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1284242"></a>

## FAttributeCurve::FindKeyBeforeOrAt

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 258 · function

```
FKeyHandle FAttributeCurve::FindKeyBeforeOrAt(float KeyTime) const
```

AST · строки 258–298

```
261 Если (Keys.Num() == 0 || KeyTime < Keys[0].Time)
263   Возвращает FKeyHandle::Invalid()
267 Если (KeyTime >= Keys[Keys.Num() - 1].Time)
269   Возвращает GetKeyHandle(Keys.Num() - 1)
273 Объявляет — int32 Start = 0;
274 Объявляет — int32 End = Keys.Num() - 1;
275 Объявляет — int32 FoundIndex = -1;
276 Цикл с условием — while (FoundIndex < 0)
278   Объявляет — int32 TestPos = (Start + End) / 2;
279   Объявляет — float TestKeyTime = Keys[TestPos].Time;
280   Объявляет — float NextTestKeyTime = Keys[TestPos + 1].Time;
281   Если (TestKeyTime <= KeyTime)
283     Если (NextTestKeyTime > KeyTime)
285       Записывает в FoundIndex значение TestPos
287     Иначе
289       Записывает в Start значение TestPos + 1
292   Иначе
294     Записывает в End значение TestPos
297 Возвращает GetKeyHandle(FoundIndex)
```

<a id="sym-1284243"></a>

## FAttributeCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 300 · function

```
void FAttributeCurve::RemoveRedundantKeys()
```

AST · строки 300–341

```
302 Объявляет — TSet<int32> KeyIndicesToRemove;
303 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
305   Если (KeyIndex + 2 < Keys.Num())
307     Объявляет — const FAttributeKey& CurrentKey = Keys[KeyIndex];
308     Объявляет — const FAttributeKey& NextKeyOne = Keys[KeyIndex + 1];
309     Объявляет — const FAttributeKey& NextKeyTwo = Keys[KeyIndex + 2];
311     Если (ScriptStruct->CompareScriptStruct(CurrentKey.Value.GetPtr<void>(), NextKeyOne.Value.GetPtr<void>(), 0) && ScriptStruct->CompareScriptStruct(NextKeyOne.Value.GetPtr<void>(), NextKeyTwo.Value.GetPtr<void>(), 0))
314       Вызывает KeyIndicesToRemove.Add(KeyIndex + 1)
319 Если (KeyIndicesToRemove.Num())
321   Объявляет — TArray<FAttributeKey> NewKeys;
322   Вызывает NewKeys.Reserve(Keys.Num() - KeyIndicesToRemove.Num())
323   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
325     Если (!KeyIndicesToRemove.Contains(KeyIndex))
327       Вызывает NewKeys.Add(Keys[KeyIndex])
331   Вызывает Swap(Keys, NewKeys)
332   Вызывает KeyHandlesToIndices.Empty(Keys.Num())
333   Вызывает KeyHandlesToIndices.SetKeyHandles(Keys.Num())
337 Если (Keys.Num() == 2 && ScriptStruct->CompareScriptStruct(Keys[0].Value.GetPtr<void>(), Keys[1].Value.GetPtr<void>(), 0))
339   Вызывает DeleteKey(GetKeyHandle(1))
```

<a id="sym-1284244"></a>

## FAttributeCurve::Serialize

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 343 · function

```
bool FAttributeCurve::Serialize(FArchive & Ar)
```

AST · строки 343–377

```
345 Операция — Ar << Keys
346 Операция — Ar << ScriptStructPath
348 Если (!ScriptStructPath.IsNull())
350   Если (Ar.IsSaving())
352     Вызывает ensure(ScriptStruct)
353     Перебор — for (FAttributeKey& Key : Keys)
355       Вызывает ScriptStruct->SerializeItem(Ar, Key.Value.GetPtr<void>(), nullptr)
358   Иначе
358     Если (Ar.IsLoading())
360       Записывает в ScriptStruct значение Cast<UScriptStruct>(ScriptStructPath.ResolveObject())
361       Вызывает ensure(ScriptStruct)
363       Перебор — for (FAttributeKey& Key : Keys)
365         Вызывает Key.Value.Allocate(ScriptStruct)
366         Вызывает ScriptStruct->SerializeItem(Ar, Key.Value.GetPtr<void>(), nullptr)
369       Записывает в Operator значение UE::Anim::AttributeTypes::GetTypeOperator(ScriptStruct)
370       Вызывает ensure(Operator)
372       Записывает в bShouldInterpolate значение UE::Anim::AttributeTypes::CanInterpolateType(ScriptStruct)
376 Возвращает true
```

<a id="sym-1284245"></a>

## FAttributeCurve::Reset

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 379 · function

```
void FAttributeCurve::Reset()
```

AST · строки 379–383

```
381 Вызывает Keys.Empty()
382 Вызывает KeyHandlesToIndices.Empty()
```

<a id="sym-1284246"></a>

## FAttributeCurve::SetKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 385 · function

```
void FAttributeCurve::SetKeys(TArrayView<const float> InTimes,TArrayView<const void * > InValues)
```

AST · строки 385–400

```
387 Вызывает check(InTimes.Num() == InValues.Num())
389 Вызывает Reset()
391 Вызывает Keys.SetNum(InTimes.Num())
392 Вызывает KeyHandlesToIndices.SetKeyHandles(InTimes.Num())
393 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
395   Записывает в Keys[KeyIndex].Time значение InTimes[KeyIndex]
396   Вызывает Keys[KeyIndex].Value.Allocate(ScriptStruct)
398   Вызывает ScriptStruct->CopyScriptStruct(Keys[KeyIndex].Value.GetPtr<void>(), InValues[KeyIndex])
```

<a id="sym-1284247"></a>

## FAttributeCurve::ReadjustTimeRange

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 402 · function

```
void FAttributeCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 402–541

```
404 Вызывает EnsureAllIndicesHaveHandles()
407 Объявляет — float ModifiedDuration = OldEndTime - OldStartTime;
409 Если (bInsert)
411   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
413     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
414     Если (CurrentTime >= OldStartTime)
416       Обновляет CurrentTime операцией += с ModifiedDuration
420 Иначе
424   Объявляет — bool bAddNewKey = false;
425   Объявляет — FWrappedAttribute NewValue;
426   Вызывает NewValue.Allocate(ScriptStruct)
428   Объявляет — TArray<int32> KeysToDelete;
430   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
432     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
440     Если (CurrentTime >= OldStartTime && CurrentTime <= OldEndTime)
446       Записывает в bAddNewKey значение true
447       Если (OldStartTime != 0.f)
449         Вызывает ScriptStruct->InitializeDefaultValue(NewValue.GetPtr<uint8>())
450         Вызывает EvaluateToPtr(ScriptStruct, OldStartTime, NewValue.GetPtr<uint8>())
452       Иначе
454         Вызывает ScriptStruct->InitializeDefaultValue(NewValue.GetPtr<uint8>())
455         Вызывает EvaluateToPtr(ScriptStruct, OldEndTime, NewValue.GetPtr<uint8>())
458       Вызывает KeysToDelete.Add(KeyIndex)
460     Иначе
460       Если (CurrentTime > OldEndTime)
462         Обновляет CurrentTime операцией -= с ModifiedDuration
466   Если (bAddNewKey)
468     Цикл — for (int32 KeyIndex = KeysToDelete.Num() - 1; KeyIndex >= 0; --KeyIndex)
470       Объявляет — const FKeyHandle* KeyHandle = KeyHandlesToIndices.FindKey(KeysToDelete[KeyIndex]);
471       Если (KeyHandle)
473         Вызывает DeleteKey(*KeyHandle)
478     Вызывает UpdateOrAddKey(OldStartTime, (void*)NewValue.GetPtr<void>())
483 Вызывает RemoveRedundantKeys()
486 Объявляет — float MinTime, MaxTime;
488 Если (Keys.Num() == 0)
490   Записывает в MinTime значение 0.f
491   Записывает в MaxTime значение 0.f
493 Иначе
495   Записывает в MinTime значение Keys[0].Time
496   Записывает в MaxTime значение Keys[Keys.Num() - 1].Time
499 Объявляет — bool bNeedToDeleteKey = false;
502 Если (MinTime < NewMinTimeRange)
504   Объявляет — FWrappedAttribute NewValue;
505   Вызывает NewValue.Allocate(ScriptStruct)
506   Вызывает EvaluateToPtr(ScriptStruct, NewMinTimeRange, NewValue.GetPtr<uint8>())
508   Вызывает UpdateOrAddKey(NewMinTimeRange, (void*)NewValue.GetPtr<void>())
510   Записывает в bNeedToDeleteKey значение true
514 Если (MaxTime > NewMaxTimeRange)
516   Объявляет — FWrappedAttribute NewValue;
517   Вызывает NewValue.Allocate(ScriptStruct)
518   Вызывает EvaluateToPtr(ScriptStruct, NewMaxTimeRange, NewValue.GetPtr<uint8>())
520   Вызывает UpdateOrAddKey(NewMaxTimeRange, (void*)NewValue.GetPtr<void>())
522   Записывает в bNeedToDeleteKey значение true
526 Если (bNeedToDeleteKey)
528   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
530     Если (Keys[KeyIndex].Time < NewMinTimeRange || Keys[KeyIndex].Time > NewMaxTimeRange)
532       Объявляет — const FKeyHandle* KeyHandle = KeyHandlesToIndices.FindKey(KeyIndex);
533       Если (KeyHandle)
535         Вызывает DeleteKey(*KeyHandle)
536         Операция — --KeyIndex
```

<a id="sym-1284248"></a>

## FAttributeCurve::GetCopyOfKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 543 · function

```
TArray<FAttributeKey> FAttributeCurve::GetCopyOfKeys() const
```

AST · строки 543–546

```
545 Возвращает Keys
```

<a id="sym-1284249"></a>

## FAttributeCurve::GetConstRefOfKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.cpp, строка 548 · function

```
const TArray<FAttributeKey> & FAttributeCurve::GetConstRefOfKeys() const
```

Границы Ctags · строки 548–551

```
550 Возвращает Keys
```

<a id="sym-1284250"></a>

## FAttributeKey::FAttributeKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 27 · function

```
FAttributeKey::FAttributeKey(float InTime=0.f)
```

AST · строки 27–27

```
27 Инициализирует — : Time(InTime)
27 Пустое тело функции.
```

<a id="sym-1284251"></a>

## FAttributeKey::GetValue

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 34 · function

```
const AttributeType & FAttributeKey::GetValue() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Value.GetRef<AttributeType>()
```

<a id="sym-1284252"></a>

## FAttributeKey::GetValuePtr

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 40 · function

```
const AttributeType * FAttributeKey::GetValuePtr() const
```

AST · строки 40–43

```
42 Возвращает Value.GetPtr<AttributeType>()
```

<a id="sym-1284253"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 46 · function

```
FArchive & operator <<(FArchive & Ar,FAttributeKey & P)
```

Границы Ctags · строки 46–50

```
48 Операция — Ar << P.Time
49 Возвращает Ar
```

<a id="sym-1284254"></a>

## FAttributeCurve::FAttributeCurve

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 64 · function

```
FAttributeCurve::FAttributeCurve()
```

AST · строки 64–64

```
64 Инициализирует — : ScriptStruct(nullptr), bShouldInterpolate(false), Operator(nullptr)
64 Пустое тело функции.
```

<a id="sym-1284255"></a>

## FAttributeCurve::FAttributeCurve

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 65 · function

```
FAttributeCurve::FAttributeCurve(UScriptStruct * InScriptStruct)
```

AST · строки 65–65

```
65 Инициализирует — : ScriptStructPath(InScriptStruct), ScriptStruct(InScriptStruct), bShouldInterpolate(false), Operator(nullptr)
65 Пустое тело функции.
```

<a id="sym-1284256"></a>

## FAttributeCurve::FAttributeCurve

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 67 · prototype

```
FAttributeCurve::FAttributeCurve(const FAttributeCurve & OtherCurve)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284228)

<a id="sym-1284257"></a>

## FAttributeCurve::~FAttributeCurve

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 70 · prototype

```
FAttributeCurve::~FAttributeCurve()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284258"></a>

## FAttributeCurve::Serialize

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 72 · prototype

```
bool FAttributeCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284244)

<a id="sym-1284259"></a>

## FAttributeCurve::GetNumKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 75 · function

```
int32 FAttributeCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает Keys.Num()
```

<a id="sym-1284260"></a>

## FAttributeCurve::Duplicate

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 76 · function

```
FAttributeCurve * FAttributeCurve::Duplicate() const
```

AST · строки 76–76

```
76 Возвращает new FAttributeCurve(*this)
```

<a id="sym-1284261"></a>

## FAttributeCurve::SetKeyTime

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 77 · prototype

```
void FAttributeCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284231)

<a id="sym-1284262"></a>

## FAttributeCurve::GetKeyTime

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 78 · prototype

```
float FAttributeCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284232)

<a id="sym-1284263"></a>

## FAttributeCurve::SetScriptStruct

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 82 · prototype

```
void FAttributeCurve::SetScriptStruct(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284229)

Комментарий исходника

```
Sets the underlying type for the curve, only possible when not containing any keys (see ::Reset)
```

<a id="sym-1284264"></a>

## FAttributeCurve::GetScriptStruct

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 83 · function

```
const UScriptStruct * FAttributeCurve::GetScriptStruct() const
```

AST · строки 83–83

```
83 Возвращает ScriptStruct
```

<a id="sym-1284265"></a>

## FAttributeCurve::CanEvaluate

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 86 · prototype

```
bool FAttributeCurve::CanEvaluate() const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284230)

Комментарий исходника

```
Whether or not the curve can be evaluated, based upon having a valid type and any keys
```

<a id="sym-1284266"></a>

## FAttributeCurve::Evaluate

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 90 · function

```
AttributeType FAttributeCurve::Evaluate(float Time) const
```

AST · строки 90–95

```
92 Объявляет — AttributeType EvaluatedValue;
93 Вызывает EvaluateToPtr(AttributeType::StaticStruct(), Time, (uint8*)&EvaluatedValue)
94 Возвращает EvaluatedValue
```

<a id="sym-1284267"></a>

## FAttributeCurve::HasAnyData

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 98 · prototype

```
bool FAttributeCurve::HasAnyData() const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284234)

Комментарий исходника

```
Check whether this curve has any data or not
```

<a id="sym-1284268"></a>

## FAttributeCurve::Reset

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 101 · prototype

```
void FAttributeCurve::Reset()
```

[Разбор связанной реализации](symbols-1285.md#sym-1284245)

Комментарий исходника

```
Removes all key data
```

<a id="sym-1284269"></a>

## FAttributeCurve::GetKeyIterator

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 104 · prototype

```
TArray<FAttributeKey>::TConstIterator FAttributeCurve::GetKeyIterator() const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284235)

Комментарий исходника

```
Const iterator for the keys, so the indices and handles stay valid
```

<a id="sym-1284270"></a>

## FAttributeCurve::AddTypedKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 108 · function

```
FKeyHandle FAttributeCurve::AddTypedKey(float InTime,const AttributeType & InValue,FKeyHandle InKeyHandle=FKeyHandle ())
```

AST · строки 108–112

```
110 Вызывает check(AttributeType::StaticStruct() == ScriptStruct)
111 Возвращает AddKey(InTime, &InValue, InKeyHandle)
```

<a id="sym-1284271"></a>

## FAttributeCurve::DeleteKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 115 · prototype

```
void FAttributeCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284237)

Комментарий исходника

```
Remove the specified key from the curve.
```

<a id="sym-1284272"></a>

## FAttributeCurve::UpdateOrAddTypedKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 119 · function

```
FKeyHandle FAttributeCurve::UpdateOrAddTypedKey(float InTime,const AttributeType & InValue,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 119–123

```
121 Вызывает check(AttributeType::StaticStruct() == ScriptStruct)
122 Возвращает UpdateOrAddKey(InTime, &InValue, KeyTimeTolerance)
```

<a id="sym-1284273"></a>

## FAttributeCurve::UpdateOrAddTypedKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 126 · function

```
FKeyHandle FAttributeCurve::UpdateOrAddTypedKey(float InTime,const void * InValue,const UScriptStruct * ValueType,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 126–130

```
128 Вызывает check(ValueType == ScriptStruct)
129 Возвращает UpdateOrAddKey(InTime, InValue, KeyTimeTolerance)
```

<a id="sym-1284274"></a>

## FAttributeCurve::GetKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 133 · prototype

```
FAttributeKey & FAttributeCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284239)

Комментарий исходника

```
Functions for getting keys based on handles
```

<a id="sym-1284275"></a>

## FAttributeCurve::GetKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 134 · prototype

```
const FAttributeKey & FAttributeCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284240)

<a id="sym-1284276"></a>

## FAttributeCurve::FindKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 137 · prototype

```
FKeyHandle FAttributeCurve::FindKey(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284241)

Комментарий исходника

```
Finds the key at KeyTime and returns its handle. If it can't find the key within the KeyTimeTolerance, it will return an invalid handle
```

<a id="sym-1284277"></a>

## FAttributeCurve::FindKeyBeforeOrAt

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 140 · prototype

```
FKeyHandle FAttributeCurve::FindKeyBeforeOrAt(float KeyTime) const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284242)

Комментарий исходника

```
Gets the handle for the last key which is at or before the time requested.  If there are no keys at or before the requested time, an invalid handle is returned.
```

<a id="sym-1284278"></a>

## FAttributeCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 143 · prototype

```
void FAttributeCurve::RemoveRedundantKeys()
```

[Разбор связанной реализации](symbols-1285.md#sym-1284243)

Комментарий исходника

```
Tries to reduce the number of keys required for accurate evaluation (zero error threshold)
```

<a id="sym-1284279"></a>

## FAttributeCurve::SetKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 144 · prototype

```
void FAttributeCurve::SetKeys(TArrayView<const float> InTimes,TArrayView<const void * > InValues)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284246)

<a id="sym-1284280"></a>

## FAttributeCurve::GetTypedKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 148 · function

```
void FAttributeCurve::GetTypedKeys(TArray<const AttributeType * > & OutKeys) const
```

AST · строки 148–154

```
150 Перебор — for (const FAttributeKey& Key : Keys)
152   Вызывает OutKeys.Add(Key.Value.GetPtr<AttributeType>())
```

<a id="sym-1284281"></a>

## FAttributeCurve::GetCopyOfKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 157 · prototype

```
TArray<FAttributeKey> FAttributeCurve::GetCopyOfKeys() const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284248)

Комментарий исходника

```
Return copy of contained key-data
```

<a id="sym-1284282"></a>

## FAttributeCurve::GetConstRefOfKeys

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 158 · prototype

```
const TArray<FAttributeKey> & FAttributeCurve::GetConstRefOfKeys() const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284249)

<a id="sym-1284283"></a>

## FAttributeCurve::ReadjustTimeRange

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 161 · prototype

```
void FAttributeCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284247)

Комментарий исходника

```
Used for adjusting the internal key-data when owning object its playlength changes
```

<a id="sym-1284284"></a>

## FAttributeCurve::EvaluateToPtr

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 165 · prototype

```
void FAttributeCurve::EvaluateToPtr(const UScriptStruct * InScriptStruct,float Time,uint8 * InOutDataPtr) const
```

[Разбор связанной реализации](symbols-1285.md#sym-1284233)

Комментарий исходника

```
Evaluate the curve keys into the provided memory (should be appropriatedly sized)
```

<a id="sym-1284285"></a>

## FAttributeCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 168 · prototype

```
FKeyHandle FAttributeCurve::UpdateOrAddKey(float InTime,const void * InValue,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1285.md#sym-1284238)

Комментарий исходника

```
Finds the key at InTime, and updates its typed value. If it can't find the key within the KeyTimeTolerance, it adds one at that time
```

<a id="sym-1284286"></a>

## FAttributeCurve::AddKey

Source/Runtime/Engine/Classes/Animation/AttributeCurve.h, строка 171 · prototype

```
FKeyHandle FAttributeCurve::AddKey(float InTime,const void * InValue,FKeyHandle InKeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1285.md#sym-1284236)

Комментарий исходника

```
Add a new raw memory key (should be appropriately sized) to the curve with the supplied Time and Value.
```

<a id="sym-1284287"></a>

## UE::Anim::FAttributeId::FAttributeId

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 29 · function

```
UE::Anim::FAttributeId::FAttributeId(const FName & InName,const FCompactPoseBoneIndex & InCompactBoneIndex)
```

AST · строки 29–29

```
29 Инициализирует — : Namespace(BoneAttributeNamespace), Name(InName), Index(InCompactBoneIndex.GetInt())
29 Пустое тело функции.
```

<a id="sym-1284288"></a>

## UE::Anim::FAttributeId::FAttributeId

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 30 · function

```
UE::Anim::FAttributeId::FAttributeId(const FName & InName,int32 InIndex,const FName & InNamespace)
```

AST · строки 30–30

```
30 Инициализирует — : Namespace(InNamespace), Name(InName), Index(InIndex)
30 Пустое тело функции.
```

<a id="sym-1284289"></a>

## UE::Anim::FAttributeId::operator ==

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 32 · function

```
bool UE::Anim::FAttributeId::operator ==(const FAttributeId & Other) const
```

AST · строки 32–35

```
34 Возвращает Index == Other.Index && Name == Other.Name && Namespace == Other.Namespace
```

<a id="sym-1284290"></a>

## UE::Anim::GetTypeHash

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 37 · function

```
uint32 UE::Anim::GetTypeHash(const FAttributeId & AttributeId)
```

AST · строки 37–40

```
39 Возвращает HashCombine(GetTypeHash(AttributeId.Index), GetTypeHash(AttributeId.Name), GetTypeHash(AttributeId.Namespace))
```

<a id="sym-1284291"></a>

## UE::Anim::FAttributeId::GetIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 42 · function

```
int32 UE::Anim::FAttributeId::GetIndex() const
```

AST · строки 42–42

```
42 Возвращает Index
```

<a id="sym-1284292"></a>

## UE::Anim::FAttributeId::GetName

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 43 · function

```
const FName & UE::Anim::FAttributeId::GetName() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Name
```

<a id="sym-1284293"></a>

## UE::Anim::FAttributeId::GetNamespace

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 44 · function

```
const FName & UE::Anim::FAttributeId::GetNamespace() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Namespace
```

<a id="sym-1284294"></a>

## UE::Anim::Conversion::MakeIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 54 · function

```
BoneIndexTypeB UE::Anim::Conversion::MakeIndex(BoneIndexTypeA BoneIndex,const FBoneContainer & BoneContainer)
```

Возвращает результат BoneIndexTypeB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает BoneIndexTypeB()
```

<a id="sym-1284295"></a>

## UE::Anim::Conversion::MakeIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 60 · function

```
FMeshPoseBoneIndex UE::Anim::Conversion::MakeIndex(FCompactPoseBoneIndex BoneIndex,const FBoneContainer & BoneContainer)
```

AST · строки 60–65

```
63 Объявляет — const bool bValidBoneIndex = BoneContainer.GetBoneIndicesArray().IsValidIndex(BoneIndex.GetInt());
64 Возвращает bValidBoneIndex ? BoneContainer.MakeMeshPoseIndex(BoneIndex) : FMeshPoseBoneIndex(INDEX_NONE)
```

<a id="sym-1284296"></a>

## UE::Anim::Conversion::MakeIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 68 · function

```
FCompactPoseBoneIndex UE::Anim::Conversion::MakeIndex(FMeshPoseBoneIndex BoneIndex,const FBoneContainer & BoneContainer)
```

Возвращает результат BoneContainer.MakeCompactPoseIndex с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает BoneContainer.MakeCompactPoseIndex(BoneIndex)
```

<a id="sym-1284297"></a>

## UE::Anim::TAttributeContainer::CopyFrom

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 80 · function

```
void UE::Anim::TAttributeContainer::CopyFrom(const TAttributeContainer<BoneIndexType,OtherAllocator> & Other)
```

AST · строки 80–99

```
82 Записывает в AttributeIdentifiers значение Other.AttributeIdentifiers
83 Записывает в UniqueTypedBoneIndices значение Other.UniqueTypedBoneIndices
84 Записывает в UniqueTypes значение Other.UniqueTypes
85 Вызывает Values.Empty(Other.Values.Num())
86 Объявляет — const int32 NumTypes = UniqueTypes.Num();
87 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
89   Объявляет — const TArray<TWrappedAttribute<OtherAllocator>>& Array = Other.Values[TypeIndex];
90   Объявляет — TArray<TWrappedAttribute<InAllocator>>& ValuesArray = Values.AddDefaulted_GetRef();
92   Объявляет — const TWeakObjectPtr<const UScriptStruct>& WeakScriptStruct = UniqueTypes[TypeIndex];
93   Перебор — for (const TWrappedAttribute<OtherAllocator>& StructOnScope : Array)
95     Объявляет — TWrappedAttribute<InAllocator>& StructData = ValuesArray.Add_GetRef(WeakScriptStruct.Get());
96     Вызывает WeakScriptStruct->CopyScriptStruct(StructData.template GetPtr<void>(), StructOnScope.template GetPtr<void>())
```

<a id="sym-1284298"></a>

## UE::Anim::TAttributeContainer::CopyFrom

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 103 · function

```
void UE::Anim::TAttributeContainer::CopyFrom(const TAttributeContainer<OtherBoneIndexType,OtherAllocator> & Other,const TMap<OtherBoneIndexType,BoneIndexType> & IndexMapping)
```

AST · строки 103–140

```
105 Записывает в UniqueTypes значение Other.UniqueTypes
106 Вызывает AttributeIdentifiers.Empty(Other.AttributeIdentifiers.Num())
107 Вызывает UniqueTypedBoneIndices.Empty(Other.UniqueTypedBoneIndices.Num())
108 Вызывает Values.Empty(Other.Values.Num())
110 Объявляет — const int32 NumTypes = Other.UniqueTypedBoneIndices.Num();
111 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
113   Объявляет — const TWeakObjectPtr<const UScriptStruct>& WeakScriptStruct = UniqueTypes[TypeIndex];
114   Объявляет — const TArray<FAttributeId>& OtherTypeAttributeIdentifiers = Other.AttributeIdentifiers[TypeIndex];
115   Объявляет — const TArray<TWrappedAttribute<OtherAllocator>>& OtherValuesArray = Other.Values[TypeIndex];
118   Объявляет — TArray<FAttributeId>& TypeAttributeIdentifiers = AttributeIdentifiers.AddDefaulted_GetRef();
119   Объявляет — TArray<TWrappedAttribute<InAllocator>>& ValuesArray = Values.AddDefaulted_GetRef();
120   Объявляет — TArray<int32>& TypeBoneIndices = UniqueTypedBoneIndices.AddDefaulted_GetRef();
122   Объявляет — const int32 NumOtherAttributes = OtherTypeAttributeIdentifiers.Num();
123   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumOtherAttributes; ++AttributeIndex)
125     Объявляет — const FAttributeId& Id = OtherTypeAttributeIdentifiers[AttributeIndex];
126     Объявляет — const TWrappedAttribute<OtherAllocator>& Value = OtherValuesArray[AttributeIndex];
129     Если (const BoneIndexType* MyIndexPtr = IndexMapping.Find(OtherBoneIndexType(Id.GetIndex())))
131       Объявляет — FAttributeId MappedId(Id.GetName(), MyIndexPtr->GetInt(), Id.GetNamespace());
132       Вызывает TypeAttributeIdentifiers.Add(MappedId)
133       Объявляет — TWrappedAttribute<InAllocator>& StructData = ValuesArray.Add_GetRef(WeakScriptStruct.Get());
134       Вызывает WeakScriptStruct->CopyScriptStruct(StructData.template GetPtr<void>(), Value.template GetPtr<void>())
136       Вызывает TypeBoneIndices.AddUnique(MyIndexPtr->GetInt())
```

<a id="sym-1284299"></a>

## UE::Anim::TAttributeContainer::CopyFrom

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 143 · function

```
void UE::Anim::TAttributeContainer::CopyFrom(const TAttributeContainer<OtherBoneIndexType,OtherAllocator> & Other,const FBoneContainer & BoneContainer)
```

AST · строки 143–193

```
145 Записывает в UniqueTypes значение Other.UniqueTypes
146 Вызывает AttributeIdentifiers.Empty(Other.AttributeIdentifiers.Num())
147 Вызывает UniqueTypedBoneIndices.Empty(Other.UniqueTypedBoneIndices.Num())
148 Вызывает Values.Empty(Other.Values.Num())
150 Объявляет — const int32 NumTypes = Other.UniqueTypedBoneIndices.Num();
151 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
154   Объявляет — TMap<int32, BoneIndexType> IndexMapping;
155   Объявляет — const TArray<int32>& OtherTypeBoneIndices = Other.UniqueTypedBoneIndices[TypeIndex];
156   Перебор — for (int32 Index : OtherTypeBoneIndices)
158     Объявляет — OtherBoneIndexType OtherIndex(Index);
159     Объявляет — BoneIndexType MyIndex = Conversion::MakeIndex<OtherBoneIndexType, BoneIndexType>(OtherIndex, BoneContainer);
160     Если (MyIndex.IsValid())
162       Вызывает IndexMapping.Add(Index, MyIndex)
166   Объявляет — const TWeakObjectPtr<const UScriptStruct>& WeakScriptStruct = UniqueTypes[TypeIndex];
167   Объявляет — const TArray<FAttributeId>& OtherTypeAttributeIdentifiers = Other.AttributeIdentifiers[TypeIndex];
168   Объявляет — const TArray<TWrappedAttribute<OtherAllocator>>& OtherValuesArray = Other.Values[TypeIndex];
171   Объявляет — TArray<FAttributeId>& TypeAttributeIdentifiers = AttributeIdentifiers.AddDefaulted_GetRef();
172   Объявляет — TArray<TWrappedAttribute<InAllocator>>& ValuesArray = Values.AddDefaulted_GetRef();
173   Объявляет — TArray<int32>& TypeBoneIndices = UniqueTypedBoneIndices.AddDefaulted_GetRef();
175   Объявляет — const int32 NumOtherAttributes = OtherTypeAttributeIdentifiers.Num();
176   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumOtherAttributes; ++AttributeIndex)
178     Объявляет — const FAttributeId& Id = OtherTypeAttributeIdentifiers[AttributeIndex];
179     Объявляет — const TWrappedAttribute<OtherAllocator>& Value = OtherValuesArray[AttributeIndex];
182     Если (const BoneIndexType* MyIndexPtr = IndexMapping.Find(Id.GetIndex()))
184       Объявляет — FAttributeId MappedId(Id.GetName(), MyIndexPtr->GetInt(), Id.GetNamespace());
185       Вызывает TypeAttributeIdentifiers.Add(MappedId)
186       Объявляет — TWrappedAttribute<InAllocator>& StructData = ValuesArray.Add_GetRef(WeakScriptStruct.Get());
187       Вызывает WeakScriptStruct->CopyScriptStruct(StructData.template GetPtr<void>(), Value.template GetPtr<void>())
189       Вызывает TypeBoneIndices.AddUnique(MyIndexPtr->GetInt())
```

<a id="sym-1284300"></a>

## UE::Anim::TAttributeContainer::CopyFrom

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 196 · function

```
void UE::Anim::TAttributeContainer::CopyFrom(const TAttributeContainer<BoneIndexType,InAllocator> & Other)
```

AST · строки 196–220

```
199 Если (&Other != this)
201   Записывает в AttributeIdentifiers значение Other.AttributeIdentifiers
202   Записывает в UniqueTypedBoneIndices значение Other.UniqueTypedBoneIndices
203   Записывает в UniqueTypes значение Other.UniqueTypes
204   Вызывает Values.Empty(Other.Values.Num())
206   Объявляет — const int32 NumTypes = UniqueTypes.Num();
207   Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
209     Объявляет — const TArray<TWrappedAttribute<InAllocator>>& Array = Other.Values[TypeIndex];
210     Объявляет — TArray<TWrappedAttribute<InAllocator>>& ValuesArray = Values.AddDefaulted_GetRef();
212     Объявляет — const TWeakObjectPtr<const UScriptStruct>& WeakScriptStruct = UniqueTypes[TypeIndex];
213     Перебор — for (const TWrappedAttribute<InAllocator>& StructOnScope : Array)
215       Объявляет — TWrappedAttribute<InAllocator>& StructData = ValuesArray.Add_GetRef(WeakScriptStruct.Get());
216       Вызывает WeakScriptStruct->CopyScriptStruct(StructData.template GetPtr<void>(), StructOnScope.template GetPtr<void>())
```

<a id="sym-1284301"></a>

## UE::Anim::TAttributeContainer::MoveFrom

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 223 · function

```
void UE::Anim::TAttributeContainer::MoveFrom(TAttributeContainer<BoneIndexType,InAllocator> & Other)
```

AST · строки 223–229

```
225 Записывает в AttributeIdentifiers значение MoveTemp(Other.AttributeIdentifiers)
226 Записывает в UniqueTypedBoneIndices значение MoveTemp(Other.UniqueTypedBoneIndices)
227 Записывает в Values значение MoveTemp(Other.Values)
228 Записывает в UniqueTypes значение MoveTemp(Other.UniqueTypes)
```

<a id="sym-1284302"></a>

## UE::Anim::TAttributeContainer::ContainsData

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 232 · function

```
bool UE::Anim::TAttributeContainer::ContainsData() const
```

AST · строки 232–235

```
234 Возвращает Values.Num() != 0
```

<a id="sym-1284303"></a>

## UE::Anim::TAttributeContainer::Empty

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 238 · function

```
void UE::Anim::TAttributeContainer::Empty()
```

AST · строки 238–244

```
240 Вызывает AttributeIdentifiers.Empty()
241 Вызывает UniqueTypedBoneIndices.Empty()
242 Вызывает Values.Empty()
243 Вызывает UniqueTypes.Empty()
```

<a id="sym-1284304"></a>

## UE::Anim::TAttributeContainer::operator !=

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 246 · function

```
bool UE::Anim::TAttributeContainer::operator !=(const TAttributeContainer<BoneIndexType,InAllocator> & Other)
```

AST · строки 246–304

```
249 Если (UniqueTypes.Num() == Other.UniqueTypes.Num())
251   Цикл — for (int32 ThisTypeIndex = 0; ThisTypeIndex < UniqueTypes.Num(); ++ThisTypeIndex)
253     Объявляет — const TWeakObjectPtr<const UScriptStruct>& ThisType = UniqueTypes[ThisTypeIndex];
255     Объявляет — const int32 OtherTypeIndex = Other.FindTypeIndex(ThisType.Get());
258     Если (OtherTypeIndex != INDEX_NONE)
261       Если (Values[ThisTypeIndex].Num() == Other.Values[OtherTypeIndex].Num())
263         Цикл — for (int32 ThisAttributeIndex = 0; ThisAttributeIndex < Values[ThisTypeIndex].Num(); ++ThisAttributeIndex)
265           Объявляет — const FAttributeId& ThisAttributeId = AttributeIdentifiers[ThisTypeIndex][ThisAttributeIndex];
268           Объявляет — const int32 OtherAttributeIndex = Other.AttributeIdentifiers[OtherTypeIndex].IndexOfByKey(ThisAttributeId);
269           Если (OtherAttributeIndex != INDEX_NONE)
271             Объявляет — const TWrappedAttribute<InAllocator>& ThisAttributeValue = Values[ThisTypeIndex][ThisAttributeIndex];
272             Объявляет — const TWrappedAttribute<InAllocator>& OtherAttributeValue = Other.Values[OtherTypeIndex][OtherAttributeIndex];
275             Если (!ThisType->CompareScriptStruct(ThisAttributeValue.template GetPtr<void>(), OtherAttributeValue.template GetPtr<void>(), 0))
277               Возвращает true
280           Иначе
282             Возвращает true
286       Иначе
288         Возвращает true
291     Иначе
293       Возвращает true
297 Иначе
299   Возвращает true
303 Возвращает false
```

<a id="sym-1284305"></a>

## UE::Anim::TAttributeContainer::Add

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 315 · function

```
AttributeType * UE::Anim::TAttributeContainer::Add(const FAttributeId & InAttributeId,const AttributeType & Attribute)
```

AST · строки 315–324

```
317 Объявляет — AttributeType* AddedPtr = (AttributeType*)Add(AttributeType::StaticStruct(), InAttributeId);
318 Если (AddedPtr)
320   Вызывает AttributeType::StaticStruct()->CopyScriptStruct(AddedPtr, &Attribute)
323 Возвращает AddedPtr
```

<a id="sym-1284306"></a>

## UE::Anim::TAttributeContainer::Add

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 334 · function

```
uint8 * UE::Anim::TAttributeContainer::Add(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId)
```

AST · строки 334–363

```
336 Объявляет — const int32 TypeIndex = FindOrAddTypeIndex(InScriptStruct);
338 Объявляет — TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
340 Объявляет — const int32 ExistingAttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
343 Если (ensure(ExistingAttributeIndex == INDEX_NONE))
345   Объявляет — int32 NewIndex = INDEX_NONE;
347   Вызывает AttributeIds.Add(InAttributeId)
349   Вызывает UniqueTypedBoneIndices[TypeIndex].AddUnique(InAttributeId.GetIndex())
351   Объявляет — TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
352   Записывает в NewIndex значение TypedArray.Add(InScriptStruct)
353   Объявляет — TWrappedAttribute<InAllocator>& StructData = TypedArray[NewIndex];
354   Вызывает InScriptStruct->InitializeStruct(StructData.template GetPtr<void>())
357   Вызывает ensure(AttributeIds.Num() == TypedArray.Num())
359   Возвращает StructData.template GetPtr<uint8>()
362 Возвращает nullptr
```

<a id="sym-1284307"></a>

## UE::Anim::TAttributeContainer::FindOrAdd

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 373 · function

```
AttributeType * UE::Anim::TAttributeContainer::FindOrAdd(const FAttributeId & InAttributeId)
```

AST · строки 373–376

```
375 Возвращает (AttributeType*)FindOrAdd(AttributeType::StaticStruct(), InAttributeId)
```

<a id="sym-1284308"></a>

## UE::Anim::TAttributeContainer::FindOrAdd

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 386 · function

```
uint8 * UE::Anim::TAttributeContainer::FindOrAdd(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId)
```

AST · строки 386–417

```
388 Объявляет — const int32 TypeIndex = FindOrAddTypeIndex(InScriptStruct);
389 Объявляет — TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
391 Объявляет — int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
393 Вызывает ensure(Values.IsValidIndex(TypeIndex))
394 Объявляет — TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
397 Если (AttributeIndex == INDEX_NONE)
399   Вызывает AttributeIds.Add(InAttributeId)
401   Вызывает UniqueTypedBoneIndices[TypeIndex].AddUnique(InAttributeId.GetIndex())
403   Записывает в AttributeIndex значение TypedArray.Add(InScriptStruct)
404   Объявляет — TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
405   Вызывает InScriptStruct->InitializeStruct(StructData.template GetPtr<void>())
408   Вызывает ensure(AttributeIds.Num() == TypedArray.Num())
410   Возвращает StructData.template GetPtr<uint8>()
413 Вызывает ensure(TypedArray.IsValidIndex(AttributeIndex))
414 Объявляет — TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
416 Возвращает StructData.template GetPtr<uint8>()
```

<a id="sym-1284309"></a>

## UE::Anim::TAttributeContainer::Find

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 427 · function

```
AttributeType * UE::Anim::TAttributeContainer::Find(const FAttributeId & InAttributeId)
```

AST · строки 427–430

```
429 Возвращает (AttributeType*)Find(AttributeType::StaticStruct(), InAttributeId)
```

<a id="sym-1284310"></a>

## UE::Anim::TAttributeContainer::Find

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 440 · function

```
uint8 * UE::Anim::TAttributeContainer::Find(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId)
```

AST · строки 440–460

```
442 Объявляет — const int32 TypeIndex = FindTypeIndex(InScriptStruct);
443 Если (TypeIndex != INDEX_NONE)
445   Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
447   Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
448   Вызывает ensure(Values.IsValidIndex(TypeIndex))
449   Объявляет — TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
451   Если (AttributeIndex != INDEX_NONE)
453     Вызывает ensure(TypedArray.IsValidIndex(AttributeIndex))
454     Объявляет — TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
455     Возвращает StructData.template GetPtr<uint8>()
459 Возвращает nullptr
```

<a id="sym-1284311"></a>

## UE::Anim::TAttributeContainer::Find

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 470 · function

```
const AttributeType * UE::Anim::TAttributeContainer::Find(const FAttributeId & InAttributeId) const
```

AST · строки 470–473

```
472 Возвращает (AttributeType*)Find(AttributeType::StaticStruct(), InAttributeId)
```

<a id="sym-1284312"></a>

## UE::Anim::TAttributeContainer::Find

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 483 · function

```
const uint8 * UE::Anim::TAttributeContainer::Find(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId) const
```

AST · строки 483–503

```
485 Объявляет — const int32 TypeIndex = FindTypeIndex(InScriptStruct);
486 Если (TypeIndex != INDEX_NONE)
488   Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
489   Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
491   Вызывает ensure(Values.IsValidIndex(TypeIndex))
492   Объявляет — const TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
494   Если (AttributeIndex != INDEX_NONE)
496     Вызывает ensure(TypedArray.IsValidIndex(AttributeIndex))
497     Объявляет — const TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
498     Возвращает StructData.template GetPtr<uint8>()
502 Возвращает nullptr
```

<a id="sym-1284313"></a>

## UE::Anim::TAttributeContainer::FindChecked

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 514 · function

```
AttributeType & UE::Anim::TAttributeContainer::FindChecked(const FAttributeId & InAttributeId)
```

Границы Ctags · строки 514–539

```
516 Объявляет — const int32 TypeIndex = FindTypeIndex(AttributeType::StaticStruct());
517 Если (TypeIndex != INDEX_NONE)
519   Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
520   Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
522   Вызывает ensure(Values.IsValidIndex(TypeIndex))
523   Объявляет — const TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
525   Если (AttributeIndex != INDEX_NONE)
527     Вызывает ensure(TypedArray.IsValidIndex(AttributeIndex))
528     Объявляет — TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
529     Возвращает *(AttributeType*)(TypedArray[AttributeIndex].template GetPtr<void>())
531   Иначе
533     Вызывает checkf(false, TEXT("Failed TAttributeContainer::FindChecked"))
537 Вызывает checkf(false, TEXT("Failed TAttributeContainer::FindChecked"))
538 Возвращает AttributeType()
```

<a id="sym-1284314"></a>

## UE::Anim::TAttributeContainer::FindChecked

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 550 · function

```
const AttributeType & UE::Anim::TAttributeContainer::FindChecked(const FAttributeId & InAttributeId) const
```

Границы Ctags · строки 550–571

```
552 Объявляет — const int32 TypeIndex = FindTypeIndex(AttributeType::StaticStruct());
553 Если (TypeIndex != INDEX_NONE)
555   Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
556   Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
558   Вызывает ensure(Values.IsValidIndex(TypeIndex))
559   Объявляет — const TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
561   Если (AttributeIndex != INDEX_NONE)
563     Вызывает ensure(TypedArray.IsValidIndex(AttributeIndex))
564     Объявляет — const TWrappedAttribute<InAllocator>& StructData = TypedArray[AttributeIndex];
565     Возвращает *(const AttributeType*)(TypedArray[AttributeIndex].template GetPtr<void>())
569 Вызывает checkf(false, TEXT("Failed TAttributeContainer::FindChecked"))
570 Возвращает AttributeType()
```

<a id="sym-1284315"></a>

## UE::Anim::TAttributeContainer::IndexOfByKey

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 581 · function

```
int32 UE::Anim::TAttributeContainer::IndexOfByKey(const FAttributeId & InAttributeId) const
```

AST · строки 581–599

```
583 Объявляет — const int32 TypeIndex = FindTypeIndex(AttributeType::StaticStruct());
584 Если (TypeIndex != INDEX_NONE)
586   Объявляет — const TArray<int32>& UniqueBoneIndices = UniqueTypedBoneIndices[TypeIndex];
589   Если (UniqueBoneIndices.Contains(InAttributeId.GetIndex()))
591     Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
592     Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
594     Возвращает AttributeIndex
598 Возвращает INDEX_NONE
```

<a id="sym-1284316"></a>

## UE::Anim::TAttributeContainer::IndexOfByKey

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 608 · function

```
int32 UE::Anim::TAttributeContainer::IndexOfByKey(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId) const
```

AST · строки 608–626

```
610 Объявляет — const int32 TypeIndex = FindTypeIndex(InScriptStruct);
611 Если (TypeIndex != INDEX_NONE)
613   Объявляет — const TArray<int32>& UniqueBoneIndices = UniqueTypedBoneIndices[TypeIndex];
616   Если (UniqueBoneIndices.Contains(InAttributeId.GetIndex()))
618     Объявляет — const TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
619     Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
621     Возвращает AttributeIndex
625 Возвращает INDEX_NONE
```

<a id="sym-1284317"></a>

## UE::Anim::TAttributeContainer::Remove

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 636 · function

```
bool UE::Anim::TAttributeContainer::Remove(const FAttributeId & InAttributeId)
```

AST · строки 636–639

```
638 Возвращает Remove(AttributeType::StaticStruct(), InAttributeId)
```

<a id="sym-1284318"></a>

## UE::Anim::TAttributeContainer::Remove

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 648 · function

```
bool UE::Anim::TAttributeContainer::Remove(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId)
```

AST · строки 648–686

```
650 Объявляет — const int32 TypeIndex = FindTypeIndex(InScriptStruct);
651 Если (TypeIndex != INDEX_NONE)
653   Объявляет — TArray<FAttributeId>& AttributeIds = AttributeIdentifiers[TypeIndex];
655   Объявляет — const int32 AttributeIndex = AttributeIds.IndexOfByKey(InAttributeId);
658   Если (AttributeIndex != INDEX_NONE)
660     Объявляет — TArray<TWrappedAttribute<InAllocator>>& TypedArray = Values[TypeIndex];
663     Если (TypedArray.Num() == 1)
665       Вызывает UniqueTypes.RemoveAtSwap(TypeIndex)
666       Вызывает UniqueTypedBoneIndices.RemoveAtSwap(TypeIndex)
667       Вызывает AttributeIdentifiers.RemoveAtSwap(TypeIndex)
668       Вызывает Values.RemoveAtSwap(TypeIndex)
670       Вызывает check(UniqueTypedBoneIndices.Num() == UniqueTypes.Num())
671       Вызывает check(AttributeIdentifiers.Num() == UniqueTypes.Num())
672       Вызывает check(Values.Num() == UniqueTypes.Num())
674     Иначе
676       Вызывает AttributeIds.RemoveAtSwap(AttributeIndex)
677       Вызывает TypedArray.RemoveAtSwap(AttributeIndex)
680     Возвращает true
685 Возвращает false
```

<a id="sym-1284319"></a>

## UE::Anim::TAttributeContainer::RemoveAll

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 695 · function

```
bool UE::Anim::TAttributeContainer::RemoveAll()
```

AST · строки 695–698

```
697 Возвращает RemoveAll(AttributeType::StaticStruct())
```

<a id="sym-1284320"></a>

## UE::Anim::TAttributeContainer::RemoveAll

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 705 · function

```
bool UE::Anim::TAttributeContainer::RemoveAll(const UScriptStruct * InScriptStruct,const FAttributeId & InAttributeId)
```

AST · строки 705–724

```
707 Объявляет — const int32 TypeIndex = FindTypeIndex(InScriptStruct);
708 Если (TypeIndex != INDEX_NONE)
710   Вызывает AttributeIdentifiers.RemoveAtSwap(TypeIndex)
712   Вызывает UniqueTypedBoneIndices.RemoveAtSwap(TypeIndex)
713   Вызывает AttributeIdentifiers.RemoveAtSwap(TypeIndex)
714   Вызывает Values.RemoveAtSwap(TypeIndex)
716   Вызывает ensure(UniqueTypedBoneIndices.Num() == UniqueTypes.Num())
717   Вызывает ensure(AttributeIdentifiers.Num() == UniqueTypes.Num())
718   Вызывает ensure(Values.Num() == UniqueTypes.Num())
720   Возвращает true
723 Возвращает false
```

<a id="sym-1284321"></a>

## UE::Anim::TAttributeContainer::FindTypeIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 729 · function

```
int32 UE::Anim::TAttributeContainer::FindTypeIndex(const UScriptStruct * InScriptStruct) const
```

Возвращает результат UniqueTypes.IndexOfByKey с аргументами InScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает UniqueTypes.IndexOfByKey(InScriptStruct)
```

<a id="sym-1284322"></a>

## UE::Anim::TAttributeContainer::GetKeys

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 737 · function

```
const TArray<FAttributeId> & UE::Anim::TAttributeContainer::GetKeys(int32 TypeIndex) const
```

Возвращает результат индексирования AttributeIdentifiers значением TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeIdentifiers.

Границы Ctags · строки 737–737

```
737 Возвращает AttributeIdentifiers[TypeIndex]
```

<a id="sym-1284323"></a>

## UE::Anim::TAttributeContainer::GetValues

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 742 · function

```
const TArray<TWrappedAttribute<InAllocator>> & UE::Anim::TAttributeContainer::GetValues(int32 TypeIndex) const
```

Возвращает результат индексирования Values значением TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 742–742

```
742 Возвращает Values[TypeIndex]
```

<a id="sym-1284324"></a>

## UE::Anim::TAttributeContainer::GetUniqueTypes

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 747 · function

```
const TArray<TWeakObjectPtr<UScriptStruct>> & UE::Anim::TAttributeContainer::GetUniqueTypes() const
```

Границы Ctags · строки 747–747

```
747 Возвращает UniqueTypes
```

<a id="sym-1284325"></a>

## UE::Anim::TAttributeContainer::GetAllKeyNames

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 755 · function

```
bool UE::Anim::TAttributeContainer::GetAllKeyNames(TArray<FName,ArrayAllocator> & OutAttributeKeyNames) const
```

AST · строки 755–771

```
757 Если (!AttributeIdentifiers.IsEmpty())
759   Перебор — for (const TArray<FAttributeId>& AttributeTypeEntry : AttributeIdentifiers)
761     Перебор — for (const FAttributeId& AttributeId : AttributeTypeEntry)
763       Вызывает OutAttributeKeyNames.AddUnique(AttributeId.GetName())
767   Возвращает true
770 Возвращает false
```

<a id="sym-1284326"></a>

## UE::Anim::TAttributeContainer::GetUniqueTypedBoneIndices

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 776 · function

```
const TArray<int32> & UE::Anim::TAttributeContainer::GetUniqueTypedBoneIndices(int32 TypeIndex) const
```

Возвращает результат индексирования UniqueTypedBoneIndices значением TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа UniqueTypedBoneIndices.

Границы Ctags · строки 776–776

```
776 Возвращает UniqueTypedBoneIndices[TypeIndex]
```

<a id="sym-1284327"></a>

## UE::Anim::TAttributeContainer::Num

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 781 · function

```
int32 UE::Anim::TAttributeContainer::Num() const
```

AST · строки 781–790

```
783 Объявляет — int32 NumAttributes = 0;
784 Перебор — for (const TArray<FAttributeId>& AttributesPerType : AttributeIdentifiers)
786   Обновляет NumAttributes операцией += с AttributesPerType.Num()
789 Возвращает NumAttributes
```

<a id="sym-1284328"></a>

## UE::Anim::TAttributeContainer::GetValuesInternal

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 797 · function

```
TArray<TWrappedAttribute<InAllocator>> & UE::Anim::TAttributeContainer::GetValuesInternal(int32 TypeIndex)
```

Возвращает результат индексирования Values значением TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 797–797

```
797 Возвращает Values[TypeIndex]
```

<a id="sym-1284329"></a>

## UE::Anim::TAttributeContainer::GetKeysInternal

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 802 · function

```
TArray<FAttributeId> & UE::Anim::TAttributeContainer::GetKeysInternal(int32 TypeIndex)
```

Возвращает результат индексирования AttributeIdentifiers значением TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeIdentifiers.

Границы Ctags · строки 802–802

```
802 Возвращает AttributeIdentifiers[TypeIndex]
```

<a id="sym-1284330"></a>

## UE::Anim::TAttributeContainer::FindOrAddTypeIndex

Source/Runtime/Engine/Classes/Animation/AttributesContainer.h, строка 805 · function

```
int32 UE::Anim::TAttributeContainer::FindOrAddTypeIndex(const UScriptStruct * InScriptStruct)
```

AST · строки 805–823

```
807 Объявляет — const int32 OldNum = UniqueTypes.Num();
810 Объявляет — const int32 TypeIndex = UniqueTypes.AddUnique(const_cast<UScriptStruct*>(InScriptStruct));
812 Если (UniqueTypes.Num() > OldNum)
814   Вызывает UniqueTypedBoneIndices.AddDefaulted()
815   Вызывает AttributeIdentifiers.AddDefaulted()
816   Вызывает Values.AddDefaulted()
817   Вызывает ensure(UniqueTypedBoneIndices.Num() == UniqueTypes.Num())
818   Вызывает ensure(AttributeIdentifiers.Num() == UniqueTypes.Num())
819   Вызывает ensure(Values.Num() == UniqueTypes.Num())
822 Возвращает TypeIndex
```

<a id="sym-1284331"></a>

## IBlendProfileInterface::~IBlendProfileInterface

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 57 · prototype

```
IBlendProfileInterface::~IBlendProfileInterface()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284332"></a>

## IBlendProfileInterface::GetBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 59 · prototype

```
float IBlendProfileInterface::GetBoneBlendScale(int32 InBoneIdx) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284333"></a>

## IBlendProfileInterface::GetNumBlendEntries

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 61 · prototype

```
int32 IBlendProfileInterface::GetNumBlendEntries() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284334"></a>

## IBlendProfileInterface::GetSkeleton

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 63 · prototype

```
TObjectPtr<USkeleton> IBlendProfileInterface::GetSkeleton() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284335"></a>

## IBlendProfileInterface::GetMode

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 65 · prototype

```
EBlendProfileMode IBlendProfileInterface::GetMode() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284336"></a>

## IBlendProfileInterface::UpdateBoneWeights

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 67 · prototype

```
void IBlendProfileInterface::UpdateBoneWeights(FBlendSampleData & InOutCurrentData,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse=false) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315744)

<a id="sym-1284337"></a>

## IBlendProfileProviderInterface::ConstructBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 87 · prototype

```
void IBlendProfileProviderInterface::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284338"></a>

## FBlendProfileInterfaceWrapper::UpdateCachedBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 100 · prototype

```
UE_API void FBlendProfileInterfaceWrapper::UpdateCachedBlendProfile()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315745)

<a id="sym-1284339"></a>

## FBlendProfileInterfaceWrapper::GetBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 102 · function

```
const TObjectPtr<UBlendProfile> FBlendProfileInterfaceWrapper::GetBlendProfile() const
```

AST · строки 102–102

```
102 Возвращает BlendProfile
```

<a id="sym-1284340"></a>

## FBlendProfileInterfaceWrapper::GetCustomProviderObject

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 104 · function

```
TObjectPtr<UObject> FBlendProfileInterfaceWrapper::GetCustomProviderObject() const
```

Возвращает результат BlendProfileProvider.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает BlendProfileProvider.GetObject()
```

<a id="sym-1284341"></a>

## FBlendProfileInterfaceWrapper::SetBlendProfileProvider

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 106 · prototype

```
UE_API void FBlendProfileInterfaceWrapper::SetBlendProfileProvider(TObjectPtr<UObject> Provider,IBlendProfileProviderInterface * ProviderInterface,UObject * Outer)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315746)

<a id="sym-1284342"></a>

## FBlendProfileInterfaceWrapper::SetSkeletonBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 108 · prototype

```
UE_API void FBlendProfileInterfaceWrapper::SetSkeletonBlendProfile(TObjectPtr<UBlendProfile> InBlendProfile)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315747)

<a id="sym-1284343"></a>

## FBlendProfileInterfaceWrapper::UsesSkeletonBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 110 · function

```
bool FBlendProfileInterfaceWrapper::UsesSkeletonBlendProfile() const
```

AST · строки 110–110

```
110 Возвращает BlendProfileProvider.GetObject() == nullptr
```

<a id="sym-1284344"></a>

## UBlendProfile::UBlendProfile

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 137 · prototype

```
UBlendProfile::UBlendProfile()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315748)

<a id="sym-1284345"></a>

## UBlendProfile::GetNumBlendEntries

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 140 · function

```
int32 UBlendProfile::GetNumBlendEntries() const
```

Возвращает результат ProfileEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает ProfileEntries.Num()
```

<a id="sym-1284346"></a>

## UBlendProfile::SetBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 148 · prototype

```
void UBlendProfile::SetBoneBlendScale(int32 InBoneIdx,float InScale,bool bRecurse=false,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315749)

Комментарий исходника

```
Set the blend scale for a specific bone 
 @param InBoneIdx Index of the bone to set the blend scale of
 @param InScale The scale to set the bone to
 @param bRecurse Whether or not to set the scale on all children of this bone
 @param bCreate Whether or not to create a blend profile entry if one does not exist for the specified bone
```

<a id="sym-1284347"></a>

## UBlendProfile::SetBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 156 · prototype

```
void UBlendProfile::SetBoneBlendScale(const FName & InBoneName,float InScale,bool bRecurse=false,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315750)

Комментарий исходника

```
Set the blend scale for a specific bone 
 @param InBoneName Name of the bone to set the blend scale of
 @param InScale The scale to set the bone to
 @param bRecurse Whether or not to set the scale on all children of this bone
 @param bCreate Whether or not to create a blend profile entry if one does not exist for the specified bone
```

<a id="sym-1284348"></a>

## UBlendProfile::RemoveEntry

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 161 · prototype

```
void UBlendProfile::RemoveEntry(int32 InBoneIdx)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315751)

Комментарий исходника

```
Removes the entry for the specified bone index (does nothing if it doesn't exist) 
 @param InBoneIdx Index of the bone to remove from this blend profile
```

<a id="sym-1284349"></a>

## UBlendProfile::RefreshBoneEntry

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 166 · prototype

```
void UBlendProfile::RefreshBoneEntry(int32 InBoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315753)

Комментарий исходника

```
Ensures the bone name of the specified entry matches the skeleton index (does nothing if it doesn't exist)
 @param InBoneIdx Index of the bone to refresh
```

<a id="sym-1284350"></a>

## UBlendProfile::RefreshBoneEntriesFromName

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 169 · prototype

```
void UBlendProfile::RefreshBoneEntriesFromName()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315755)

Комментарий исходника

```
Ensures the bone names match the skeleton indices by using the bone name as our lookup key.
```

<a id="sym-1284351"></a>

## UBlendProfile::CleanupBoneEntries

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 172 · prototype

```
void UBlendProfile::CleanupBoneEntries()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315756)

Комментарий исходника

```
Removes entries with bone references to invalid bones
```

<a id="sym-1284352"></a>

## UBlendProfile::GetSkeleton

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 174 · function

```
TObjectPtr<USkeleton> UBlendProfile::GetSkeleton() const
```

AST · строки 174–174

```
174 Возвращает OwningSkeleton
```

<a id="sym-1284353"></a>

## UBlendProfile::GetEntry

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 181 · prototype

```
const FBlendProfileBoneEntry & UBlendProfile::GetEntry(const int32 InEntryIdx) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315758)

Комментарий исходника

```
Get the bone entry by entry index.
@param[in] InEntryIdx The index to the bone entry in range [0, GetNumBlendEntries()-1].
@return The bone entry containing the bone reference and blend scale.
```

<a id="sym-1284354"></a>

## UBlendProfile::GetBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 186 · prototype

```
float UBlendProfile::GetBoneBlendScale(int32 InBoneIdx) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315759)

Комментарий исходника

```
Get the set blend scale for the specified bone, will return 1.0f if no entry was found (no scale)
 @param InBoneIdx Index of the bone to retrieve
```

<a id="sym-1284355"></a>

## UBlendProfile::GetBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 191 · prototype

```
float UBlendProfile::GetBoneBlendScale(const FName & InBoneName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315761)

Комментарий исходника

```
Get the set blend scale for the specified bone, will return 1.0f if no entry was found (no scale). The term bone factor and entry or bone scale refer to the same thing.
 @param InBoneName Name of the bone to retrieve
```

<a id="sym-1284356"></a>

## UBlendProfile::GetEntryIndex

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 196 · prototype

```
int32 UBlendProfile::GetEntryIndex(const FSkeletonPoseBoneIndex InBoneIdx) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315767)

Комментарий исходника

```
Get the index of the entry for the specified bone
 @param InBoneIdx Skeleton index of the bone
```

<a id="sym-1284357"></a>

## UBlendProfile::GetEntryIndex

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 201 · prototype

```
int32 UBlendProfile::GetEntryIndex(const FName & BoneName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315768)

Комментарий исходника

```
Get the index of the entry for the specified bone
 @param InBoneIdx Index of the bone
```

<a id="sym-1284358"></a>

## UBlendProfile::GetEntryBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 206 · prototype

```
float UBlendProfile::GetEntryBlendScale(const int32 InEntryIdx) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315769)

Комментарий исходника

```
Get the blend scale stored in a specific entry. The term bone factor and entry scale refer to the same thing.
 @param InEntryIdx Index of the entry to retrieve
```

<a id="sym-1284359"></a>

## UBlendProfile::UpdateBoneWeights

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 217 · prototype

```
void UBlendProfile::UpdateBoneWeights(FBlendSampleData & InOutCurrentData,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315778)

Комментарий исходника

```
Update all the bone weights for some provided FBlendSampleData.
 This internally will iterate over all entries inside the InOutCurrentData::PerBoneBlendData parameter and call CalculateBoneWeight for each entry.
 @param InOutCurrentData This is both input and output. The FBlendSampleData::PerBoneBlendData member will be updated with the weight values as calculated by CalculateBoneWeight for each entry.
 @param BlendInfo Information about the blend. This contains things like the blend duration and current alpha. Not all blend profile modes might use this data.
 @param BlendStartAlpha The linear alpha value, so not sampled from the curve, of where the blend started. This is mostly used when we are in the middle of a blend and suddenly reverse its direction.
 This value basically should contain the alpha value of the blend at the point of reversal.
 @param MainWeight The weight of the blend. This is used in the weight factor based mode, where this weight is multiplied by the bone factors.
 @param bInverse Should we inverse the weights? This can be used for things like transition reversal. In most cases you would want it set to false.
```

<a id="sym-1284360"></a>

## UBlendProfile::CalculateBoneWeight

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 228 · prototype

```
float UBlendProfile::CalculateBoneWeight(float BoneFactor,EBlendProfileMode Mode,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315777)

Комментарий исходника

```
Calculate the blend weight for a given bone. This methoid basically defines how each blend profile mode works.
 @param BoneFactor This is the per bone value setup in the blend profile editor. The impact of this value depends on what blend profile mode is used.
 @param Mode The blend profile mode that should be used in combination with this bone factor.
 @param BlendInfo Information about the blend. This contains things like the blend duration and current alpha. Not all blend profile modes might use this data.
 @param BlendStartAlpha The linear alpha value, so not sampled from the curve, of where the blend started. This is mostly used when we are in the middle of a blend and suddenly reverse its direction.
 This value basically should contain the alpha value of the blend at the point of reversal.
 @param MainWeight The weight of the blend. This is used in the weight factor based mode, where this weight is multiplied by the bone factors.
 @param bInverse Should we inverse the weights? This can be used for things like transition reversal. In most cases you would want it set to false.
```

<a id="sym-1284361"></a>

## UBlendProfile::FillBoneScalesArray

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 234 · prototype

```
void UBlendProfile::FillBoneScalesArray(TArray<float> & OutBoneBlendProfileFactors,const FBoneContainer & BoneContainer) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315775)

Комментарий исходника

```
Resize and fill an array of floats with the bone factor values. One for each bone inside the compact pose.
 @param OutBoneBlendProfileFactors This array will be resized and filled with the factors for each bone in the compact pose, as setup in the blend profile editor.
 @param BoneContainer The bone container which is used to extract how many bones are inside the compact pose and to figure out what factor value to place at what array element.
```

<a id="sym-1284362"></a>

## UBlendProfile::FillSkeletonBoneDurationsArray

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 245 · prototype

```
void UBlendProfile::FillSkeletonBoneDurationsArray(TCustomBoneIndexArrayView<float,FSkeletonPoseBoneIndex> OutDurationPerBone,float Duration,const USkeleton * TargetSkeleton) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315776)

Комментарий исходника

```
Fill an array of floats with the bone duration values. One for each bone in the skeleton pose.
@param OutDurationPerBone Must be sized to the number bones in the skeleton pose. It will be filled with the durations of each bone as setup in the blend profile editor.
@param Duration The duration of the blend.
@param TargetSkeleton The target skeleton we are working on. If this is a nullptr, the owning skeleton of the blend profile is assumed. This can be used when using skeleton compatibility.
```

<a id="sym-1284363"></a>

## UBlendProfile::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 248 · prototype

```
int32 UBlendProfile::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & BoneContainer,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315770)

Комментарий исходника

```
IInterpolationIndexProvider
```

<a id="sym-1284364"></a>

## UBlendProfile::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 249 · prototype

```
int32 UBlendProfile::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315771)

<a id="sym-1284365"></a>

## UBlendProfile::IsSafeForRootSet

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 253 · function

```
bool UBlendProfile::IsSafeForRootSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 253–253

```
253 Возвращает false
```

<a id="sym-1284366"></a>

## UBlendProfile::PostLoad

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 254 · prototype

```
void UBlendProfile::PostLoad()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315765)

<a id="sym-1284367"></a>

## UBlendProfile::GetDefaultBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 258 · function

```
float UBlendProfile::GetDefaultBlendScale() const
```

AST · строки 258–258

```
258 Возвращает IsBlendMask() ? 0.0f : 1.0f
```

<a id="sym-1284368"></a>

## UBlendProfile::IsBlendMask

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 260 · function

```
bool UBlendProfile::IsBlendMask() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда EBlendProfileMode::BlendMask.

AST · строки 260–260

```
260 Возвращает Mode == EBlendProfileMode::BlendMask
```

<a id="sym-1284369"></a>

## UBlendProfile::GetMode

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 262 · function

```
EBlendProfileMode UBlendProfile::GetMode() const
```

AST · строки 262–262

```
262 Возвращает Mode
```

<a id="sym-1284370"></a>

## UBlendProfile::SetSkeleton

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 265 · prototype

```
void UBlendProfile::SetSkeleton(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315763)

Комментарий исходника

```
Sets the skeleton this blend profile is used with
```

<a id="sym-1284371"></a>

## UBlendProfile::ClearEntries

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 268 · prototype

```
void UBlendProfile::ClearEntries()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315779)

Комментарий исходника

```
Empties the bone enties array
```

<a id="sym-1284372"></a>

## UBlendProfile::SetSingleBoneBlendScale

Source/Runtime/Engine/Classes/Animation/BlendProfile.h, строка 272 · prototype

```
void UBlendProfile::SetSingleBoneBlendScale(int32 InBoneIdx,float InScale,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315772)

Комментарий исходника

```
Set the blend scale for a single bone (ignore children)
```

<a id="sym-1284373"></a>

## UAnalysisProperties::InitializeFromCache

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 35 · function

```
void UAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1284374"></a>

## UAnalysisProperties::MakeCache

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 36 · function

```
void UAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1284375"></a>

## FBlendParameter::FBlendParameter

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 141 · function

```
FBlendParameter::FBlendParameter()
```

AST · строки 141–149

```
142 Инициализирует — : DisplayName(TEXT("None")) , Min(0.f) , Max(100.f) , GridNum(4) // TODO when changing GridNum's default value, it breaks all grid samples ATM - provide way to rebuild grid samples during loading , bSnapToGrid(false) , bWrapInput(false)
148 Пустое тело функции.
```

<a id="sym-1284376"></a>

## FBlendParameter::GetRange

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 151 · function

```
float FBlendParameter::GetRange() const
```

AST · строки 151–154

```
153 Возвращает Max-Min
```

<a id="sym-1284377"></a>

## FBlendParameter::GetGridSize

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 156 · function

```
float FBlendParameter::GetGridSize() const
```

AST · строки 156–159

```
158 Возвращает GetRange()/(float)GridNum
```

<a id="sym-1284378"></a>

## FBlendSample::FBlendSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 205 · function

```
FBlendSample::FBlendSample()
```

AST · строки 205–215

```
206 Инициализирует — : Animation(nullptr) , SampleValue(0.f) , RateScale(1.0f) #if WITH_EDITORONLY_DATA , bIncludeInAnalyseAll(true) , bIsValid(false) , CachedMarkerDataUpdateCounter(INDEX_NONE)
214 Пустое тело функции.
```

<a id="sym-1284379"></a>

## FBlendSample::FBlendSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 217 · function

```
FBlendSample::FBlendSample(class UAnimSequence * InAnim,FVector InValue,bool bInIsSnapped,bool bInIsValid)
```

AST · строки 217–227

```
218 Инициализирует — : Animation(InAnim) , SampleValue(InValue) , RateScale(1.0f) #if WITH_EDITORONLY_DATA , bIncludeInAnalyseAll(true) , bIsValid(bInIsValid) , CachedMarkerDataUpdateCounter(INDEX_NONE)
226 Пустое тело функции.
```

<a id="sym-1284380"></a>

## FBlendSample::operator ==

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 229 · function

```
bool FBlendSample::operator ==(const FBlendSample & Other) const
```

AST · строки 229–232

```
231 Возвращает (Other.Animation == Animation && Other.SampleValue == SampleValue && Other.bUseSingleFrameForBlending == bUseSingleFrameForBlending && bMirror == Other.bMirror && Other.FrameIndexToSample == FrameIndexToSample && FMath::IsNearlyEqual(Other.RateScale, RateScale))
```

<a id="sym-1284381"></a>

## FBlendSample::GetSamplePlayLength

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 234 · prototype

```
float FBlendSample::GetSamplePlayLength() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315877)

<a id="sym-1284382"></a>

## FWeightedBlendSample::FWeightedBlendSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 320 · function

```
FWeightedBlendSample::FWeightedBlendSample(int32 Index=INDEX_NONE,float Weight=0)
```

AST · строки 320–320

```
320 Инициализирует — : SampleIndex(Index), SampleWeight(Weight)
320 Пустое тело функции.
```

<a id="sym-1284383"></a>

## FBlendSpaceData::GetSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 339 · prototype

```
void FBlendSpaceData::GetSamples(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InSamplePosition,int32 & InOutTriangulationIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315878)

<a id="sym-1284384"></a>

## FBlendSpaceData::Empty

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 345 · function

```
void FBlendSpaceData::Empty()
```

AST · строки 345–349

```
347 Вызывает Segments.Empty()
348 Вызывает Triangles.Empty()
```

<a id="sym-1284385"></a>

## FBlendSpaceData::IsEmpty

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 351 · function

```
bool FBlendSpaceData::IsEmpty() const
```

AST · строки 351–354

```
353 Возвращает Segments.Num() == 0 && Triangles.Num() == 0
```

<a id="sym-1284386"></a>

## FBlendSpaceData::GetSamples1D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 363 · prototype

```
void FBlendSpaceData::GetSamples1D(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InSamplePosition,int32 & InOutSegmentIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315875)

<a id="sym-1284387"></a>

## FBlendSpaceData::GetSamples2D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 369 · prototype

```
void FBlendSpaceData::GetSamples2D(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InSamplePosition,int32 & InOutTriangleIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315876)

<a id="sym-1284388"></a>

## FEditorElement::FEditorElement

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 393 · function

```
FEditorElement::FEditorElement()
```

AST · строки 393–400

```
395 Цикл — for (int32 ElementIndex = 0; ElementIndex < MAX_VERTICES; ElementIndex++)
397   Записывает в Indices[ElementIndex] значение INDEX_NONE
398   Записывает в Weights[ElementIndex] значение 0
```

<a id="sym-1284389"></a>

## FGridBlendSample::FGridBlendSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 416 · function

```
FGridBlendSample::FGridBlendSample()
```

AST · строки 416–419

```
417 Инициализирует — : BlendWeight(0)
418 Пустое тело функции.
```

<a id="sym-1284390"></a>

## FPerBoneInterpolation::FPerBoneInterpolation

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 445 · function

```
FPerBoneInterpolation::FPerBoneInterpolation()
```

AST · строки 445–447

```
446 Инициализирует — : InterpolationSpeedPerSec(6.f)
447 Пустое тело функции.
```

<a id="sym-1284391"></a>

## FPerBoneInterpolation::Initialize

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 449 · function

```
void FPerBoneInterpolation::Initialize(const USkeleton * Skeleton)
```

Передаёт управление BoneReference.Initialize с аргументами Skeleton. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает BoneReference.Initialize(Skeleton)
```

<a id="sym-1284392"></a>

## UBlendSpace::PostLoad

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 482 · prototype

```
void UBlendSpace::PostLoad()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315783)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1284393"></a>

## UBlendSpace::Serialize

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 483 · prototype

```
void UBlendSpace::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315784)

<a id="sym-1284394"></a>

## UBlendSpace::PreEditChange

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 485 · prototype

```
void UBlendSpace::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315785)

<a id="sym-1284395"></a>

## UBlendSpace::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 486 · prototype

```
void UBlendSpace::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315786)

<a id="sym-1284396"></a>

## UBlendSpace::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 488 · prototype

```
void UBlendSpace::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315787)

<a id="sym-1284397"></a>

## UBlendSpace::TickAssetPlayer

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 492 · prototype

```
void UBlendSpace::TickAssetPlayer(FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue,FAnimAssetTickContext & Context) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315795)

Комментарий исходника

```
~ Begin UAnimationAsset Interface
```

<a id="sym-1284398"></a>

## UBlendSpace::GetPlayLength

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 496 · function

```
float UBlendSpace::GetPlayLength() const
```

AST · строки 496–496

```
496 Возвращает 1.f
```

<a id="sym-1284399"></a>

## UBlendSpace::GetUniqueMarkerNames

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 497 · prototype

```
TArray<FName> * UBlendSpace::GetUniqueMarkerNames()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315861)

<a id="sym-1284400"></a>

## UBlendSpace::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 498 · prototype

```
bool UBlendSpace::IsValidAdditive() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315796)

<a id="sym-1284401"></a>

## UBlendSpace::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 500 · prototype

```
bool UBlendSpace::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315797)

<a id="sym-1284402"></a>

## UBlendSpace::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 501 · prototype

```
void UBlendSpace::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315798)

<a id="sym-1284403"></a>

## UBlendSpace::GetMarkerUpdateCounter

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 502 · prototype

```
int32 UBlendSpace::GetMarkerUpdateCounter() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315799)

<a id="sym-1284404"></a>

## UBlendSpace::RuntimeValidateMarkerData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 503 · prototype

```
void UBlendSpace::RuntimeValidateMarkerData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315800)

<a id="sym-1284405"></a>

## UBlendSpace::GetAuthoredSyncMarkers

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 507 · prototype

```
TConstArrayView<FAnimSyncMarker> UBlendSpace::GetAuthoredSyncMarkers() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315801)

<a id="sym-1284406"></a>

## UBlendSpace::GetPerBoneInterpolationData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 514 · prototype

```
TSharedPtr<IInterpolationIndexProvider::FPerBoneInterpolationData> UBlendSpace::GetPerBoneInterpolationData(const USkeleton * Skeleton) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315804)

Комментарий исходника

```
Sorts the PerBoneBlend data into a form that can be repeatedly used in GetPerBoneInterpolationIndex
```

<a id="sym-1284407"></a>

## UBlendSpace::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 520 · prototype

```
int32 UBlendSpace::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & RequiredBones,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315806)

Комментарий исходника

```
Get PerBoneInterpolationIndex for the input BoneIndex
If nothing found, return INDEX_NONE
```

<a id="sym-1284408"></a>

## UBlendSpace::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 526 · prototype

```
int32 UBlendSpace::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315807)

Комментарий исходника

```
Get PerBoneInterpolationIndex for the input BoneIndex
If nothing found, return INDEX_NONE
```

<a id="sym-1284409"></a>

## UBlendSpace::IsValidAdditiveType

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 530 · prototype

```
bool UBlendSpace::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315808)

Комментарий исходника

```
Returns whether or not the given additive animation type is compatible with the blendspace type
```

<a id="sym-1284410"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 536 · prototype

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315810)

Комментарий исходника

```
BlendSpace Get Animation Pose function
```

<a id="sym-1284411"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 538 · prototype

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,const FAnimExtractContext & ExtractionContext,FAnimationPoseData & OutAnimationPoseData) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315811)

<a id="sym-1284412"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 540 · prototype

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,TArrayView<FPoseLink> InPoseLinks,const FAnimExtractContext & ExtractionContext,FPoseContext & Output) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315812)

<a id="sym-1284413"></a>

## UBlendSpace::GetBlendParameter

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 543 · prototype

```
const FBlendParameter & UBlendSpace::GetBlendParameter(const int32 Index) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315814)

Комментарий исходника

```
Accessor for blend parameter *
```

<a id="sym-1284414"></a>

## UBlendSpace::GetBlendSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 546 · function

```
const TArray<struct FBlendSample> & UBlendSpace::GetBlendSamples() const
```

Границы Ctags · строки 546–546

```
546 Возвращает SampleData
```

<a id="sym-1284415"></a>

## UBlendSpace::GetBlendSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 549 · prototype

```
const struct FBlendSample & UBlendSpace::GetBlendSample(const int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315815)

Комментарий исходника

```
Returns the Blend Sample at the given index, will assert on invalid indices
```

<a id="sym-1284416"></a>

## UBlendSpace::GetSamplesFromBlendInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 561 · prototype

```
bool UBlendSpace::GetSamplesFromBlendInput(const FVector & BlendInput,TArray<FBlendSampleData> & OutSampleDataList,int32 & InOutCachedTriangulationIndex,bool bCombineAnimations) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315816)

Комментарий исходника

```
Get Grid Samples from BlendInput
It will return all samples that has weight > KINDA_SMALL_NUMBER

@param	BlendInput	BlendInput X, Y, Z corresponds to BlendParameters[0], [1], [2]
@param	InOutCachedTriangulationIndex	The previous index into triangulation/segmentation to warm-start the search. 
@param	bCombineAnimations	Will combine samples that point to the same animation. Useful when processing, but confusing when viewing

@return	true if it has valid OutSampleDataList, false otherwise
```

<a id="sym-1284417"></a>

## UBlendSpace::GetAnimationLengthFromSampleData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 564 · prototype

```
float UBlendSpace::GetAnimationLengthFromSampleData(const TArray<FBlendSampleData> & SampleDataList) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315847)

Комментарий исходника

```
Utility function to calculate animation length from sample data list *
```

<a id="sym-1284418"></a>

## UBlendSpace::InitializeFilter

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 570 · prototype

```
void UBlendSpace::InitializeFilter(FBlendFilter * Filter,int NumDimensions=2) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315818)

Комментарий исходника

```
Initialize BlendSpace filtering for runtime. Filtering supports multiple dimensions, defaulting to
two (since we don't have 3D BlendSpaces yet)
```

<a id="sym-1284419"></a>

## UBlendSpace::UpdateFilterParams

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 573 · prototype

```
void UBlendSpace::UpdateFilterParams(FBlendFilter * Filter) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315819)

Комментарий исходника

```
Update BlendSpace filtering parameters - values that don't require a full initialization *
```

<a id="sym-1284420"></a>

## UBlendSpace::GetClampedAndWrappedBlendInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 576 · prototype

```
FVector UBlendSpace::GetClampedAndWrappedBlendInput(const FVector & BlendInput) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315849)

Комментарий исходника

```
Returns the blend input after clamping and/or wrapping
```

<a id="sym-1284421"></a>

## UBlendSpace::UpdateBlendSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 585 · prototype

```
bool UBlendSpace::UpdateBlendSamples(const FVector & InBlendSpacePosition,float InDeltaTime,TArray<FBlendSampleData> & InOutSampleDataCache,int32 & InOutCachedTriangulationIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315791)

Комментарий исходника

```
Updates a cached set of blend samples according to internal parameters, blendspace position and a delta time. Used internally to GetAnimationPose().
Note that this function does not perform any filtering internally.
@param	InBlendSpacePosition	The current position parameter of the blendspace
@param	InOutSampleDataCache	The sample data cache. Previous frames samples are re-used in the case of target weight interpolation
@param	InDeltaTime				The tick time for this update
```

<a id="sym-1284422"></a>

## UBlendSpace::ResetBlendSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 595 · prototype

```
void UBlendSpace::ResetBlendSamples(TArray<FBlendSampleData> & InOutSampleDataCache,float InNormalizedCurrentTime,bool bLooping,bool bMatchSyncPhases=true) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315792)

Комментарий исходника

```
Resets a cached set of blend samples to match a given input time. All samples will be advanced using sync marker if possible, otherwise, their time will just be set match the input normalized time.

@param	InOutSampleDataCache			The sample data cache to use.
@param	InNormalizedCurrentTime			The time to match when advancing samples. 
@param	bLooping						If true, advance samples as a looping blend space would.
@param	bMatchSyncPhases				If true, all follower samples will pass the same amount of markers the leader sample has passed to match its sync phase. Otherwise, followers samples will only match their next valid sync position.
```

<a id="sym-1284423"></a>

## UBlendSpace::ForEachImmutableSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 601 · prototype

```
void UBlendSpace::ForEachImmutableSample(const TFunctionRef<void (const FBlendSample &)> Func) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315793)

Комментарий исходника

```
Allows the user to iterate through all the data samples available in the blend space.
@param Func The function to run for each blend sample
```

<a id="sym-1284424"></a>

## UBlendSpace::FilterInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 604 · prototype

```
FVector UBlendSpace::FilterInput(FBlendFilter * Filter,const FVector & BlendInput,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315855)

Комментарий исходника

```
Interpolate BlendInput based on Filter data *
```

<a id="sym-1284425"></a>

## UBlendSpace::ComputeAxisScaleFactor

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 607 · prototype

```
float UBlendSpace::ComputeAxisScaleFactor(const FVector & BlendSpacePosition,const FVector & FilteredBlendInput) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315794)

Комментарий исходника

```
Computes the axis scale factor. See AxisToScaleAnimation.
```

<a id="sym-1284426"></a>

## UBlendSpace::UpdateBlendSpacesUsingAnimSequence

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 611 · prototype

```
void UBlendSpace::UpdateBlendSpacesUsingAnimSequence(UAnimSequenceBase * Sequence)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315860)

Комментарий исходника

```
Validates sample data for blendspaces using the given animation sequence
```

<a id="sym-1284427"></a>

## UBlendSpace::ValidateSampleData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 614 · prototype

```
void UBlendSpace::ValidateSampleData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315820)

Комментарий исходника

```
Validates the contained data
```

<a id="sym-1284428"></a>

## UBlendSpace::AddSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 617 · prototype

```
int32 UBlendSpace::AddSample(const FVector & SampleValue)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315823)

Комментарий исходника

```
Add samples
```

<a id="sym-1284429"></a>

## UBlendSpace::AddSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 618 · prototype

```
int32 UBlendSpace::AddSample(UAnimSequence * AnimationSequence,const FVector & SampleValue)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315824)

<a id="sym-1284430"></a>

## UBlendSpace::ExpandRangeForSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 620 · prototype

```
void UBlendSpace::ExpandRangeForSample(const FVector & SampleValue)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315822)

<a id="sym-1284431"></a>

## UBlendSpace::EditSampleValue

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 623 · prototype

```
bool UBlendSpace::EditSampleValue(const int32 BlendSampleIndex,const FVector & NewValue)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315825)

Комментарий исходника

```
edit samples
```

<a id="sym-1284432"></a>

## UBlendSpace::ReplaceSampleAnimation

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 626 · prototype

```
bool UBlendSpace::ReplaceSampleAnimation(const int32 BlendSampleIndex,UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315826)

Комментарий исходника

```
update animation on grid sample
```

<a id="sym-1284433"></a>

## UBlendSpace::DeleteSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 629 · prototype

```
bool UBlendSpace::DeleteSample(const int32 BlendSampleIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315827)

Комментарий исходника

```
delete samples
```

<a id="sym-1284434"></a>

## UBlendSpace::GetNumberOfBlendSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 632 · function

```
int32 UBlendSpace::GetNumberOfBlendSamples() const
```

Возвращает результат SampleData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает SampleData.Num()
```

<a id="sym-1284435"></a>

## UBlendSpace::IsValidBlendSampleIndex

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 635 · prototype

```
bool UBlendSpace::IsValidBlendSampleIndex(const int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315828)

Комментарий исходника

```
Check whether or not the sample index is valid in combination with the stored sample data
```

<a id="sym-1284436"></a>

## UBlendSpace::GetGridSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 644 · prototype

```
const TArray<FEditorElement> & UBlendSpace::GetGridSamples() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315830)

Комментарий исходника

```
return GridSamples from this BlendSpace

@param	OutGridElements

@return	Number of OutGridElements
```

<a id="sym-1284437"></a>

## UBlendSpace::GetGridPosition

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 647 · prototype

```
FVector UBlendSpace::GetGridPosition(int32 GridIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315867)

Комментарий исходника

```
Returns the sample position associated with the elements returned by GetGridSamples
```

<a id="sym-1284438"></a>

## UBlendSpace::GetGridPosition

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 650 · prototype

```
FVector UBlendSpace::GetGridPosition(int32 GridX,int32 GridY) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315866)

Комментарий исходника

```
Returns the sample position associated with the coordinates
```

<a id="sym-1284439"></a>

## UBlendSpace::GetBlendSpaceData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 655 · prototype

```
const FBlendSpaceData & UBlendSpace::GetBlendSpaceData() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315831)

Комментарий исходника

```
Returns the runtime triangulation etc data
```

<a id="sym-1284440"></a>

## UBlendSpace::ResampleData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 660 · prototype

```
void UBlendSpace::ResampleData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315872)

Комментарий исходника

```
Runs triangulation/segmentation to update our grid and BlendSpaceData structures
```

<a id="sym-1284441"></a>

## UBlendSpace::SetBlendSpaceData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 665 · prototype

```
void UBlendSpace::SetBlendSpaceData(const TArray<FBlendSpaceSegment> & Segments)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315871)

Комментарий исходника

```
Sets up BlendSpaceData based on Line elements
```

<a id="sym-1284442"></a>

## UBlendSpace::ValidateAnimationSequence

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 668 · prototype

```
bool UBlendSpace::ValidateAnimationSequence(const UAnimSequence * AnimationSequence) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315834)

Комментарий исходника

```
Validate that the given animation sequence and contained blendspace data
```

<a id="sym-1284443"></a>

## UBlendSpace::DoesAnimationMatchExistingSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 671 · prototype

```
bool UBlendSpace::DoesAnimationMatchExistingSamples(const UAnimSequence * AnimationSequence) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315835)

Комментарий исходника

```
Check if the blend spaces contains samples whos additive type match that of the animation sequence
```

<a id="sym-1284444"></a>

## UBlendSpace::ShouldAnimationBeAdditive

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 674 · prototype

```
bool UBlendSpace::ShouldAnimationBeAdditive() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315836)

Комментарий исходника

```
Check if the the blendspace contains additive samples only
```

<a id="sym-1284445"></a>

## UBlendSpace::IsAnimationCompatibleWithSkeleton

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 677 · prototype

```
bool UBlendSpace::IsAnimationCompatibleWithSkeleton(const UAnimSequence * AnimationSequence) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315837)

Комментарий исходника

```
Check if the animation sequence's skeleton is compatible with this blendspace
```

<a id="sym-1284446"></a>

## UBlendSpace::IsAnimationCompatible

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 680 · prototype

```
bool UBlendSpace::IsAnimationCompatible(const UAnimSequence * AnimationSequence) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315838)

Комментарий исходника

```
Check if the animation sequence additive type is compatible with this blend space
```

<a id="sym-1284447"></a>

## UBlendSpace::ValidateSampleValue

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 683 · prototype

```
bool UBlendSpace::ValidateSampleValue(const FVector & SampleValue,int32 OriginalIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315839)

Комментарий исходника

```
Validates supplied blend sample against current contents of blendspace
```

<a id="sym-1284448"></a>

## UBlendSpace::IsSampleWithinBounds

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 685 · prototype

```
bool UBlendSpace::IsSampleWithinBounds(const FVector & SampleValue) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315840)

<a id="sym-1284449"></a>

## UBlendSpace::IsTooCloseToExistingSamplePoint

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 688 · prototype

```
bool UBlendSpace::IsTooCloseToExistingSamplePoint(const FVector & SampleValue,int32 OriginalIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315841)

Комментарий исходника

```
Check if given sample value isn't too close to existing sample point *
```

<a id="sym-1284450"></a>

## UBlendSpace::GetRawSamplesFromBlendInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 699 · prototype

```
void UBlendSpace::GetRawSamplesFromBlendInput(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315862)

Комментарий исходника

```
Get Grid Samples from BlendInput, From Input, it will populate OutGridSamples with the closest grid points.

@param	BlendInput			BlendInput X, Y, Z corresponds to BlendParameters[0], [1], [2]
@param	OutBlendSamples		Populated with the samples nearest the BlendInput
```

<a id="sym-1284451"></a>

## UBlendSpace::GetAxisToScale

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 702 · function

```
EBlendSpaceAxis UBlendSpace::GetAxisToScale() const
```

AST · строки 702–702

```
702 Возвращает AxisToScaleAnimation
```

<a id="sym-1284452"></a>

## UBlendSpace::InitializePerBoneBlend

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 705 · prototype

```
void UBlendSpace::InitializePerBoneBlend()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315844)

Комментарий исходника

```
Initialize Per Bone Blend *
```

<a id="sym-1284453"></a>

## UBlendSpace::TickFollowerSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 708 · prototype

```
void UBlendSpace::TickFollowerSamples(TArray<FBlendSampleData> & SampleDataList,const int32 HighestWeightIndex,FAnimAssetTickContext & Context,bool bResetMarkerDataOnFollowers,bool bLooping,const UMirrorDataTable * MirrorDataTable=nullptr) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315845)

<a id="sym-1284454"></a>

## UBlendSpace::TickFollowerSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 713 · prototype

```
void UBlendSpace::TickFollowerSamples(TArray<FBlendSampleData> & SampleDataList,const int32 HighestWeightIndex,FAnimAssetTickContext & Context,bool bResetMarkerDataOnFollowers,bool bLooping,const FAnimTickRecord & BlendSpaceInstance) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315846)

Комментарий исходника

```
Ticks the samples in SampleDataList apart from the HighestWeightIndex one.
```

<a id="sym-1284455"></a>

## UBlendSpace::GetClampedBlendInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 717 · prototype

```
FVector UBlendSpace::GetClampedBlendInput(const FVector & BlendInput) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315848)

Комментарий исходника

```
Returns the blend input clamped to the valid range, unless that axis has been set to wrap in which case no clamping is done *
```

<a id="sym-1284456"></a>

## UBlendSpace::ConvertBlendInputToGridSpace

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 720 · prototype

```
FVector UBlendSpace::ConvertBlendInputToGridSpace(const FVector & BlendInput) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315850)

Комментарий исходника

```
Translates BlendInput to grid space
```

<a id="sym-1284457"></a>

## UBlendSpace::GetNormalizedBlendInput

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 723 · prototype

```
FVector UBlendSpace::GetNormalizedBlendInput(const FVector & BlendInput) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315851)

Комментарий исходника

```
Translates BlendInput to grid space
```

<a id="sym-1284458"></a>

## UBlendSpace::GetGridSampleInternal

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 726 · prototype

```
const FEditorElement * UBlendSpace::GetGridSampleInternal(int32 Index) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315852)

Комментарий исходника

```
Returns the grid element at Index or NULL if Index is not valid
```

<a id="sym-1284459"></a>

## UBlendSpace::InterpolateWeightOfSampleData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 729 · prototype

```
bool UBlendSpace::InterpolateWeightOfSampleData(float DeltaTime,const TArray<FBlendSampleData> & OldSampleDataList,const TArray<FBlendSampleData> & NewSampleDataList,TArray<FBlendSampleData> & FinalSampleDataList) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315854)

Комментарий исходника

```
Utility function to interpolate weight of samples from OldSampleDataList to NewSampleDataList and copy back the interpolated result to FinalSampleDataList *
```

<a id="sym-1284460"></a>

## UBlendSpace::ContainsMatchingSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 732 · prototype

```
bool UBlendSpace::ContainsMatchingSamples(EAdditiveAnimationType AdditiveType) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315856)

Комментарий исходника

```
Returns whether or not all animation set on the blend space samples match the given additive type
```

<a id="sym-1284461"></a>

## UBlendSpace::IsSameSamplePoint

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 735 · prototype

```
bool UBlendSpace::IsSameSamplePoint(const FVector & SamplePointA,const FVector & SamplePointB) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315857)

Комментарий исходника

```
Checks if the given samples points overlap
```

<a id="sym-1284462"></a>

## UBlendSpace::ContainsNonAdditiveSamples

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 738 · prototype

```
bool UBlendSpace::ContainsNonAdditiveSamples() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315858)

<a id="sym-1284463"></a>

## UBlendSpace::UpdatePreviewBasePose

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 739 · prototype

```
void UBlendSpace::UpdatePreviewBasePose()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315859)

<a id="sym-1284464"></a>

## UBlendSpace::SnapSamplesToClosestGridPoint

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 741 · prototype

```
void UBlendSpace::SnapSamplesToClosestGridPoint()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315868)

Комментарий исходника

```
If around border, snap to the border to avoid empty hole of data that is not valid *
```

<a id="sym-1284465"></a>

## UBlendSpace::IsSingleFrameBlendingIndexInBounds

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 744 · prototype

```
bool UBlendSpace::IsSingleFrameBlendingIndexInBounds(const FBlendSample & BlendSample)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315829)

<a id="sym-1284466"></a>

## UBlendSpace::GetAnimationPose_Internal

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 747 · prototype

```
void UBlendSpace::GetAnimationPose_Internal(TArray<FBlendSampleData> & BlendSampleDataCache,TArrayView<FPoseLink> InPoseLinks,FAnimInstanceProxy * InProxy,bool bInExpectsAdditivePose,const FAnimExtractContext & ExtractionContext,FAnimationPoseData & OutAnimationPoseData) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315813)

Комментарий исходника

```
Internal helper function for GetAnimationPose variants
```

<a id="sym-1284467"></a>

## UBlendSpace::UpdateBlendSamples_Internal

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 750 · prototype

```
bool UBlendSpace::UpdateBlendSamples_Internal(const FVector & InBlendSpacePosition,float InDeltaTime,TArray<FBlendSampleData> & InOutOldSampleDataList,TArray<FBlendSampleData> & InOutSampleDataCache,int32 & InOutCachedTriangulationIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315788)

Комментарий исходника

```
Internal helper function for UpdateBlendSamples and TickAssetPlayer
```

<a id="sym-1284468"></a>

## UBlendSpace::GetEffectiveMirrorDataTableForSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 753 · prototype

```
const UMirrorDataTable * UBlendSpace::GetEffectiveMirrorDataTableForSample(const FAnimTickRecord & InInstance,const FBlendSample & InBlendSample) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315789)

Комментарий исходника

```
Gets the appropriate mirror data table for tick record's blend sample.
```

<a id="sym-1284469"></a>

## UBlendSpace::GetEffectiveMirrorDataTableForSample

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 756 · prototype

```
const UMirrorDataTable * UBlendSpace::GetEffectiveMirrorDataTableForSample(const FBlendSample & InBlendSample,const UMirrorDataTable * InUpStreamMirrorDataTable=nullptr) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315790)

Комментарий исходника

```
Gets the appropriate mirror data table for a blend sample taking into account any upstream mirror requests
```

<a id="sym-1284470"></a>

## UBlendSpace::ResetToRefPose

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 937 · prototype

```
void UBlendSpace::ResetToRefPose(FCompactPose & OutPose) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315809)

Комментарий исходника

```
Reset to reference pose. It does apply different refpose based on additive or not
```

<a id="sym-1284471"></a>

## UBlendSpace::GetRawSamplesFromBlendInput1D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 954 · prototype

```
void UBlendSpace::GetRawSamplesFromBlendInput1D(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315863)

<a id="sym-1284472"></a>

## UBlendSpace::GetRawSamplesFromBlendInput2D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 956 · prototype

```
void UBlendSpace::GetRawSamplesFromBlendInput2D(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315865)

<a id="sym-1284473"></a>

## UBlendSpace::FillupGridElements

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 965 · prototype

```
void UBlendSpace::FillupGridElements(const TArray<FEditorElement> & GridElements,const TArray<int32> & InDimensionIndices)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315832)

Комментарий исходника

```
Fill up local GridElements from the grid elements that are created using the sorted points
This will map back to original index for result

 @param	SortedPointList		This is the pointlist that are used to create the given GridElements
							This list contains subsets of the points it originally requested for visualization and sorted
```

<a id="sym-1284474"></a>

## UBlendSpace::EmptyGridElements

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 967 · prototype

```
void UBlendSpace::EmptyGridElements()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315833)

<a id="sym-1284475"></a>

## UBlendSpace::ClearBlendSpaceData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 969 · prototype

```
void UBlendSpace::ClearBlendSpaceData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315869)

<a id="sym-1284476"></a>

## UBlendSpace::SetBlendSpaceData

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 971 · prototype

```
void UBlendSpace::SetBlendSpaceData(const TArray<FBlendSpaceTriangle> & Triangles)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315870)

<a id="sym-1284477"></a>

## UBlendSpace::ResampleData1D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 973 · prototype

```
void UBlendSpace::ResampleData1D()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315873)

<a id="sym-1284478"></a>

## UBlendSpace::ResampleData2D

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 974 · prototype

```
void UBlendSpace::ResampleData2D()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315874)

<a id="sym-1284479"></a>

## UBlendSpace::GetEditorElement

Source/Runtime/Engine/Classes/Animation/BlendSpace.h, строка 984 · prototype

```
const FEditorElement * UBlendSpace::GetEditorElement(int32 XIndex,int32 YIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315864)

Комментарий исходника

```
Get the Editor Element from Index

@param	XIndex	Index of X
@param	YIndex	Index of Y

@return	FEditorElement * return the grid data
```

<a id="sym-1284480"></a>

## UBlendSpace1D::GetAxisToScale

Source/Runtime/Engine/Classes/Animation/BlendSpace1D.h, строка 40 · prototype

```
EBlendSpaceAxis UBlendSpace1D::GetAxisToScale() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315880)

Комментарий исходника

```
~ Begin UBlendSpace Interface
```

<a id="sym-1284481"></a>

## UBlendSpace1D::SnapSamplesToClosestGridPoint

Source/Runtime/Engine/Classes/Animation/BlendSpace1D.h, строка 42 · prototype

```
void UBlendSpace1D::SnapSamplesToClosestGridPoint()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315881)

<a id="sym-1284482"></a>

## FFloatAnimationAttribute::Accumulate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 23 · function

```
void FFloatAnimationAttribute::Accumulate(const FFloatAnimationAttribute & Attribute,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 23–26

```
25 Обновляет Value операцией += с Attribute.Value * Weight
```

<a id="sym-1284483"></a>

## FFloatAnimationAttribute::MakeAdditive

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 28 · function

```
void FFloatAnimationAttribute::MakeAdditive(const FFloatAnimationAttribute & BaseAttribute)
```

AST · строки 28–31

```
30 Обновляет Value операцией -= с BaseAttribute.Value
```

<a id="sym-1284484"></a>

## FFloatAnimationAttribute::Multiply

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 33 · function

```
FFloatAnimationAttribute FFloatAnimationAttribute::Multiply(float Weight) const
```

AST · строки 33–38

```
35 Объявляет — FFloatAnimationAttribute Out;
36 Записывает в Out.Value значение Value * Weight
37 Возвращает Out
```

<a id="sym-1284485"></a>

## FFloatAnimationAttribute::Interpolate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 40 · function

```
void FFloatAnimationAttribute::Interpolate(const FFloatAnimationAttribute & Attribute,float Alpha)
```

AST · строки 40–44

```
42 Обновляет Value операцией *= с (1.f - Alpha)
43 Обновляет Value операцией += с (Attribute.Value * Alpha)
```

<a id="sym-1284486"></a>

## FIntegerAnimationAttribute::Accumulate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 56 · function

```
void FIntegerAnimationAttribute::Accumulate(const FIntegerAnimationAttribute & Attribute,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 56–59

```
58 Обновляет Value операцией += с (int32)(Attribute.Value * Weight)
```

<a id="sym-1284487"></a>

## FIntegerAnimationAttribute::MakeAdditive

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 61 · function

```
void FIntegerAnimationAttribute::MakeAdditive(const FIntegerAnimationAttribute & BaseAttribute)
```

AST · строки 61–64

```
63 Обновляет Value операцией -= с BaseAttribute.Value
```

<a id="sym-1284488"></a>

## FIntegerAnimationAttribute::Multiply

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 66 · function

```
FIntegerAnimationAttribute FIntegerAnimationAttribute::Multiply(float Weight) const
```

AST · строки 66–71

```
68 Объявляет — FIntegerAnimationAttribute Out;
69 Записывает в Out.Value значение (int32)(Value * Weight)
70 Возвращает Out
```

<a id="sym-1284489"></a>

## FIntegerAnimationAttribute::Interpolate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 73 · function

```
void FIntegerAnimationAttribute::Interpolate(const FIntegerAnimationAttribute & Attribute,float Alpha)
```

AST · строки 73–77

```
75 Записывает в Value значение FMath::TruncToInt32(Value * (1.f - Alpha))
76 Обновляет Value операцией += с FMath::TruncToInt32(Attribute.Value * Alpha)
```

<a id="sym-1284490"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 90 · function

```
uint32 GetTypeHash(const FStringAnimationAttribute & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetTypeHash(Key.Value)
```

<a id="sym-1284491"></a>

## FTransformAnimationAttribute::Accumulate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 104 · function

```
void FTransformAnimationAttribute::Accumulate(const FTransformAnimationAttribute & Attribute,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 104–126

```
108 Объявляет — const ScalarRegister VBlendWeight(Weight);
110 Если (AdditiveType == AAT_None)
112   Вызывает Value.AccumulateWithShortestRotation(Attribute.Value, VBlendWeight)
114 Иначе
116   Если (FAnimWeight::IsFullWeight(Weight))
118     Вызывает Value.AccumulateWithAdditiveScale(Attribute.Value, VBlendWeight)
120   Иначе
122     Вызывает FTransform::BlendFromIdentityAndAccumulate(Value, Attribute.Value, VBlendWeight)
```

<a id="sym-1284492"></a>

## FTransformAnimationAttribute::MakeAdditive

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 128 · function

```
void FTransformAnimationAttribute::MakeAdditive(const FTransformAnimationAttribute & BaseAttribute)
```

Передаёт управление FAnimationRuntime::ConvertTransformToAdditive с аргументами Value, BaseAttribute.Value. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает FAnimationRuntime::ConvertTransformToAdditive(Value, BaseAttribute.Value)
```

<a id="sym-1284493"></a>

## FTransformAnimationAttribute::Normalize

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 133 · function

```
void FTransformAnimationAttribute::Normalize()
```

Передаёт управление Value.NormalizeRotation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Value.NormalizeRotation()
```

<a id="sym-1284494"></a>

## FTransformAnimationAttribute::Multiply

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 138 · function

```
FTransformAnimationAttribute FTransformAnimationAttribute::Multiply(const float Weight) const
```

AST · строки 138–146

```
140 Объявляет — FTransformAnimationAttribute Out;
142 Объявляет — const ScalarRegister VBlendWeight(Weight);
143 Записывает в Out.Value значение Value * VBlendWeight
145 Возвращает Out
```

<a id="sym-1284495"></a>

## FTransformAnimationAttribute::Interpolate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 148 · function

```
void FTransformAnimationAttribute::Interpolate(const FTransformAnimationAttribute & Attribute,float Alpha)
```

Передаёт управление Value.BlendWith с аргументами Attribute.Value, Alpha. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Value.BlendWith(Attribute.Value, Alpha)
```

<a id="sym-1284496"></a>

## FVectorAnimationAttribute::Accumulate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 163 · function

```
void FVectorAnimationAttribute::Accumulate(const FVectorAnimationAttribute & Attribute,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 163–169

```
167 Обновляет Value операцией += с Attribute.Value * Weight
```

<a id="sym-1284497"></a>

## FVectorAnimationAttribute::MakeAdditive

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 171 · function

```
void FVectorAnimationAttribute::MakeAdditive(const FVectorAnimationAttribute & BaseAttribute)
```

AST · строки 171–174

```
173 Записывает в Value значение Value - BaseAttribute.Value
```

<a id="sym-1284498"></a>

## FVectorAnimationAttribute::Normalize

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 176 · function

```
void FVectorAnimationAttribute::Normalize()
```

Передаёт управление Value.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Value.Normalize()
```

<a id="sym-1284499"></a>

## FVectorAnimationAttribute::Multiply

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 181 · function

```
FVectorAnimationAttribute FVectorAnimationAttribute::Multiply(const float Weight) const
```

AST · строки 181–187

```
183 Объявляет — FVectorAnimationAttribute Out;
184 Записывает в Out.Value значение Value * Weight
186 Возвращает Out
```

<a id="sym-1284500"></a>

## FVectorAnimationAttribute::Interpolate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 189 · function

```
void FVectorAnimationAttribute::Interpolate(const FVectorAnimationAttribute & Attribute,float Alpha)
```

AST · строки 189–192

```
191 Записывает в Value значение FMath::Lerp<FVector>(Value, Attribute.Value, Alpha)
```

<a id="sym-1284501"></a>

## FQuaternionAnimationAttribute::Accumulate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 203 · function

```
void FQuaternionAnimationAttribute::Accumulate(const FQuaternionAnimationAttribute & Attribute,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 203–229

```
207 Если (AdditiveType == AAT_None)
209   Объявляет — const FQuat WeightedRotation = Attribute.Value * Weight;
216   Объявляет — const FQuat::FReal DotResult = (Value | WeightedRotation);
217   Объявляет — const FQuat::FReal Bias = FMath::FloatSelect(DotResult, FQuat::FReal(1.0f), FQuat::FReal(-1.0f));
219   Обновляет Value операцией += с WeightedRotation * Bias
221 Иначе
224   Объявляет — const FQuat WeightedRotation = FQuat::FastLerp(FQuat::Identity, Attribute.Value, Weight).GetNormalized();
225   Записывает в Value значение WeightedRotation * Value
```

<a id="sym-1284502"></a>

## FQuaternionAnimationAttribute::MakeAdditive

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 231 · function

```
void FQuaternionAnimationAttribute::MakeAdditive(const FQuaternionAnimationAttribute & BaseAttribute)
```

AST · строки 231–235

```
233 Записывает в Value значение Value * BaseAttribute.Value.Inverse()
234 Вызывает Value.Normalize()
```

<a id="sym-1284503"></a>

## FQuaternionAnimationAttribute::Normalize

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 237 · function

```
void FQuaternionAnimationAttribute::Normalize()
```

Передаёт управление Value.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает Value.Normalize()
```

<a id="sym-1284504"></a>

## FQuaternionAnimationAttribute::Multiply

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 242 · function

```
FQuaternionAnimationAttribute FQuaternionAnimationAttribute::Multiply(const float Weight) const
```

AST · строки 242–248

```
244 Объявляет — FQuaternionAnimationAttribute Out;
245 Записывает в Out.Value значение Value * Weight
247 Возвращает Out
```

<a id="sym-1284505"></a>

## FQuaternionAnimationAttribute::Interpolate

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 250 · function

```
void FQuaternionAnimationAttribute::Interpolate(const FQuaternionAnimationAttribute & Attribute,float Alpha)
```

AST · строки 250–253

```
252 Записывает в Value значение FQuat::FastLerp(Value, Attribute.Value, Alpha).GetNormalized()
```

<a id="sym-1284506"></a>

## UE::Anim::AddTypedCustomAttribute

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 381 · function

```
bool UE::Anim::AddTypedCustomAttribute(const FName & AttributeName,const FName & BoneName,UAnimSequenceBase * AnimSequenceBase,TArrayView<const float> Keys,TArrayView<const ValueType> Values,bool bShouldTransact=true)
```

AST · строки 381–400

```
383 Объявляет — const FAnimationAttributeIdentifier Identifier = UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier(AnimSequenceBase, AttributeName, BoneName, AttributeType::StaticStruct());
385 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
386 Если (AnimSequenceBase->GetDataModelInterface()->FindAttribute(Identifier) || Controller.AddAttribute(Identifier))
388   Объявляет — TArray<AttributeType> AttributeValues;
389   Вызывает Algo::Transform(Values, AttributeValues, [](const ValueType& Value) { AttributeType Attribute; Attribute.Value = Value; return Attribute; })
396   Возвращает Controller.SetTypedAttributeKeys<AttributeType>(Identifier, Keys, MakeArrayView(AttributeValues), bShouldTransact)
399 Возвращает false
```

<a id="sym-1284507"></a>

## UE::Anim::AddTypedCustomAttribute::__anona9e230df0a02

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 390 · function

```
UE::Anim::AddTypedCustomAttribute::__anona9e230df0a02(const ValueType& Value)
```

Лямбда AST · строки 390–394

```
389 Захват лямбды — []
391 Объявляет — AttributeType Attribute;
392 Записывает в Attribute.Value значение Value
393 Возвращает Attribute
```

<a id="sym-1284508"></a>

## UBuiltInAttributesExtensions::AddTransformAttribute

Source/Runtime/Engine/Classes/Animation/BuiltInAttributeTypes.h, строка 414 · function

```
bool UBuiltInAttributesExtensions::AddTransformAttribute(UAnimSequenceBase * AnimSequenceBase,const FName & AttributeName,const FName & BoneName,const TArray<float> & Keys,const TArray<FTransform> & Values)
```

AST · строки 414–417

```
416 Возвращает UE::Anim::AddTypedCustomAttribute<FTransformAnimationAttribute, FTransform>(AttributeName, BoneName, AnimSequenceBase, MakeArrayView(Keys), MakeArrayView(Values))
```

<a id="sym-1284509"></a>

## ICurveSourceInterface::GetBindingName

Source/Runtime/Engine/Classes/Animation/CurveSourceInterface.h, строка 46 · prototype

```
FName ICurveSourceInterface::GetBindingName() const
```

Явное объявление · строки 46–46

```
46 Событие ICurveSourceInterface::GetBindingName допускает переопределение в Blueprint. Нативная точка реализации — GetBindingName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1284510"></a>

## ICurveSourceInterface::GetCurveValue

Source/Runtime/Engine/Classes/Animation/CurveSourceInterface.h, строка 50 · prototype

```
float ICurveSourceInterface::GetCurveValue(FName CurveName) const
```

Явное объявление · строки 50–50

```
50 Событие ICurveSourceInterface::GetCurveValue допускает переопределение в Blueprint. Нативная точка реализации — GetCurveValue_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1284511"></a>

## ICurveSourceInterface::GetCurves

Source/Runtime/Engine/Classes/Animation/CurveSourceInterface.h, строка 54 · prototype

```
void ICurveSourceInterface::GetCurves(TArray<FNamedCurveValue> & OutValues) const
```

Явное объявление · строки 54–54

```
54 Событие ICurveSourceInterface::GetCurves допускает переопределение в Blueprint. Нативная точка реализации — GetCurves_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1284512"></a>

## FCustomAttribute::Serialize

Source/Runtime/Engine/Classes/Animation/CustomAttributes.h, строка 102 · function

```
bool FCustomAttribute::Serialize(FArchive & Ar)
```

AST · строки 102–110

```
104 Операция — Ar << Name
105 Операция — Ar << VariantType
106 Операция — Ar << Times
107 Операция — Ar << Values
109 Возвращает true
```

<a id="sym-1284513"></a>

## UE::Anim::IAttributeBlendOperator::~IAttributeBlendOperator

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 18 · prototype

```
UE::Anim::IAttributeBlendOperator::~IAttributeBlendOperator()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284514"></a>

## UE::Anim::IAttributeBlendOperator::Blend

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 21 · prototype

```
void UE::Anim::IAttributeBlendOperator::Blend(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284515"></a>

## UE::Anim::IAttributeBlendOperator::BlendPerBone

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 24 · prototype

```
void UE::Anim::IAttributeBlendOperator::BlendPerBone(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284516"></a>

## UE::Anim::IAttributeBlendOperator::Override

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 27 · prototype

```
void UE::Anim::IAttributeBlendOperator::Override(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284517"></a>

## UE::Anim::IAttributeBlendOperator::Accumulate

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 30 · prototype

```
void UE::Anim::IAttributeBlendOperator::Accumulate(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284518"></a>

## UE::Anim::IAttributeBlendOperator::AccumulateWithOverrideWeights

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 33 · prototype

```
void UE::Anim::IAttributeBlendOperator::AccumulateWithOverrideWeights(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAttributes) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284519"></a>

## UE::Anim::IAttributeBlendOperator::ConvertToAdditive

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 36 · prototype

```
void UE::Anim::IAttributeBlendOperator::ConvertToAdditive(const FAttributeBlendData & BlendData,FStackAttributeContainer * OutAdditiveAttributes) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284520"></a>

## UE::Anim::IAttributeBlendOperator::Interpolate

Source/Runtime/Engine/Classes/Animation/IAttributeBlendOperator.h, строка 39 · prototype

```
void UE::Anim::IAttributeBlendOperator::Interpolate(const void * FromData,const void * ToData,float Alpha,void * InOutData) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284521"></a>

## FInputScaleBias::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 16 · prototype

```
FInputScaleBias::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284522"></a>

## FInputScaleBias::FInputScaleBias

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 25 · function

```
FInputScaleBias::FInputScaleBias()
```

AST · строки 25–29

```
26 Инициализирует — : Scale(1.0f) , Bias(0.0f)
28 Пустое тело функции.
```

<a id="sym-1284523"></a>

## FInputScaleBias::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 31 · prototype

```
float FInputScaleBias::ApplyTo(float Value) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316063)

<a id="sym-1284524"></a>

## FInputScaleBias::GetFriendlyName

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 33 · prototype

```
FText FInputScaleBias::GetFriendlyName(FText InFriendlyName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316064)

<a id="sym-1284525"></a>

## FInputRange::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 40 · prototype

```
FInputRange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284526"></a>

## FInputRange::FInputRange

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 49 · function

```
FInputRange::FInputRange()
```

AST · строки 49–53

```
50 Инициализирует — : Min(0.0f) , Max(1.0f)
52 Пустое тело функции.
```

<a id="sym-1284527"></a>

## FInputRange::FInputRange

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 55 · function

```
FInputRange::FInputRange(const float InMin,const float InMax)
```

AST · строки 55–58

```
56 Инициализирует — : Min(InMin) , Max(InMax)
58 Пустое тело функции.
```

<a id="sym-1284528"></a>

## FInputRange::ToVector2f

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 60 · function

```
FVector2f FInputRange::ToVector2f() const
```

Возвращает результат FVector2f с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает FVector2f(Min, Max)
```

<a id="sym-1284529"></a>

## FInputRange::ToVector2D

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 61 · function

```
FVector2D FInputRange::ToVector2D() const
```

AST · строки 61–61

```
61 Возвращает (FVector2D)ToVector2f()
```

<a id="sym-1284530"></a>

## FInputRange::ClampValue

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 63 · function

```
bool FInputRange::ClampValue(float & InOutValue) const
```

AST · строки 63–68

```
65 Объявляет — const float OriginalValue = InOutValue;
66 Записывает в InOutValue значение FMath::Clamp(InOutValue, Min, Max)
67 Возвращает (OriginalValue != InOutValue)
```

<a id="sym-1284531"></a>

## FInputScaleBiasClamp::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 75 · prototype

```
FInputScaleBiasClamp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284532"></a>

## FInputScaleBiasClamp::FInputScaleBiasClamp

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 115 · function

```
FInputScaleBiasClamp::FInputScaleBiasClamp()
```

AST · строки 115–128

```
116 Инициализирует — : bMapRange(false) , bClampResult(false) , bInterpResult(false) , bInitialized(false) , Scale(1.0f) , Bias(0.0f) , ClampMin(0.f) , ClampMax(1.f) , InterpSpeedIncreasing(10.f) , InterpSpeedDecreasing(10.f) , InterpolatedResult(0.f)
127 Пустое тело функции.
```

<a id="sym-1284533"></a>

## FInputScaleBiasClamp::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 130 · prototype

```
float FInputScaleBiasClamp::ApplyTo(float Value,float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316067)

<a id="sym-1284534"></a>

## FInputScaleBiasClamp::Reinitialize

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 132 · function

```
void FInputScaleBiasClamp::Reinitialize()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в bInitialized значение false
```

<a id="sym-1284535"></a>

## FInputScaleBiasClamp::GetFriendlyName

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 134 · prototype

```
FText FInputScaleBiasClamp::GetFriendlyName(FText InFriendlyName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316068)

<a id="sym-1284536"></a>

## FInputClampConstants::GetFriendlyName

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 164 · prototype

```
FText FInputClampConstants::GetFriendlyName(FText InFriendlyName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316065)

Комментарий исходника

```
Get a friendly name to display on a pin
```

<a id="sym-1284537"></a>

## FInputClampState::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 181 · prototype

```
float FInputClampState::ApplyTo(const FInputClampConstants & InConstants,float InValue,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316066)

Комментарий исходника

```
Apply scale, bias, and clamp to value
```

<a id="sym-1284538"></a>

## FInputClampState::Reinitialize

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 183 · function

```
void FInputClampState::Reinitialize()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в bInitialized значение false
```

<a id="sym-1284539"></a>

## FInputScaleBiasClampConstants::FInputScaleBiasClampConstants

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 225 · function

```
FInputScaleBiasClampConstants::FInputScaleBiasClampConstants()
```

AST · строки 225–236

```
226 Инициализирует — : bMapRange(false) , bClampResult(false) , bInterpResult(false) , Scale(1.0f) , Bias(0.0f) , ClampMin(0.f) , ClampMax(1.f) , InterpSpeedIncreasing(10.f) , InterpSpeedDecreasing(10.f)
235 Пустое тело функции.
```

<a id="sym-1284540"></a>

## FInputScaleBiasClampConstants::GetFriendlyName

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 240 · prototype

```
FText FInputScaleBiasClampConstants::GetFriendlyName(FText InFriendlyName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316073)

Комментарий исходника

```
Get a friendly name to display on a pin
```

<a id="sym-1284541"></a>

## FInputScaleBiasClampConstants::CopyFromLegacy

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 243 · prototype

```
void FInputScaleBiasClampConstants::CopyFromLegacy(const FInputScaleBiasClamp & InLegacy)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316074)

Комментарий исходника

```
Copy parameters from the legacy combined constants/state structure
```

<a id="sym-1284542"></a>

## FInputScaleBiasClampState::FInputScaleBiasClampState

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 260 · function

```
FInputScaleBiasClampState::FInputScaleBiasClampState()
```

AST · строки 260–264

```
261 Инициализирует — : InterpolatedResult(0.f) , bInitialized(false)
263 Пустое тело функции.
```

<a id="sym-1284543"></a>

## FInputScaleBiasClampState::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 267 · prototype

```
float FInputScaleBiasClampState::ApplyTo(const FInputScaleBiasClampConstants & InConstants,float Value,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316069)

Комментарий исходника

```
Apply scale, bias, and clamp to value
```

<a id="sym-1284544"></a>

## FInputScaleBiasClampState::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 270 · prototype

```
float FInputScaleBiasClampState::ApplyTo(const FInputScaleBiasClampConstants & InConstants,float Value) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316070)

Комментарий исходника

```
Apply but dont modify InterpolatedResult
```

<a id="sym-1284545"></a>

## FInputScaleBiasClampState::Reinitialize

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 272 · function

```
void FInputScaleBiasClampState::Reinitialize()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в bInitialized значение false
```

<a id="sym-1284546"></a>

## FInputAlphaBoolBlend::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 287 · prototype

```
FInputAlphaBoolBlend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284547"></a>

## FInputAlphaBoolBlend::Serialize

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 291 · prototype

```
bool FInputAlphaBoolBlend::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316072)

<a id="sym-1284548"></a>

## FInputAlphaBoolBlend::FInputAlphaBoolBlend

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 312 · function

```
FInputAlphaBoolBlend::FInputAlphaBoolBlend()
```

AST · строки 312–318

```
313 Инициализирует — : BlendInTime(0.0f) , BlendOutTime(0.0f) , BlendOption(UE::Anim::DefaultBlendOption) , bInitialized(false) , CustomCurve(nullptr)
318 Пустое тело функции.
```

<a id="sym-1284549"></a>

## FInputAlphaBoolBlend::ApplyTo

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 320 · prototype

```
float FInputAlphaBoolBlend::ApplyTo(bool bEnabled,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316075)

<a id="sym-1284550"></a>

## FInputAlphaBoolBlend::Reinitialize

Source/Runtime/Engine/Classes/Animation/InputScaleBias.h, строка 322 · function

```
void FInputAlphaBoolBlend::Reinitialize()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–322

```
322 Записывает в bInitialized значение false
```

<a id="sym-1284551"></a>

## UMeshDeformer::CreateSettingsInstance

Source/Runtime/Engine/Classes/Animation/MeshDeformer.h, строка 24 · prototype

```
UMeshDeformerInstanceSettings * UMeshDeformer::CreateSettingsInstance(UMeshComponent * InMeshComponent)
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284552"></a>

## UMeshDeformer::CreateInstance

Source/Runtime/Engine/Classes/Animation/MeshDeformer.h, строка 29 · prototype

```
UMeshDeformerInstance * UMeshDeformer::CreateInstance(UMeshComponent * InMeshComponent,UMeshDeformerInstanceSettings * InSettings)
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284553"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EMeshDeformerOutputBuffer)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1284554"></a>

## UMeshDeformerInstance::AllocateResources

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 52 · prototype

```
void UMeshDeformerInstance::AllocateResources()
```

Явное объявление · строки 52–52

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284555"></a>

## UMeshDeformerInstance::ReleaseResources

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 55 · prototype

```
void UMeshDeformerInstance::ReleaseResources()
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284556"></a>

## UMeshDeformerInstance::EnqueueWork

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 87 · prototype

```
void UMeshDeformerInstance::EnqueueWork(FEnqueueWorkDesc const & InDesc)
```

Явное объявление · строки 87–87

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284557"></a>

## UMeshDeformerInstance::GetOutputBuffers

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 90 · prototype

```
EMeshDeformerOutputBuffer UMeshDeformerInstance::GetOutputBuffers() const
```

Явное объявление · строки 90–90

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284558"></a>

## UMeshDeformerInstance::RequestReadbackDeformerGeometry

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 94 · prototype

```
bool UMeshDeformerInstance::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284559"></a>

## UMeshDeformerInstance::GetInstanceForSourceDeformer

Source/Runtime/Engine/Classes/Animation/MeshDeformerInstance.h, строка 100 · prototype

```
UMeshDeformerInstance * UMeshDeformerInstance::GetInstanceForSourceDeformer()
```

Явное объявление · строки 100–100

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1284560"></a>

## IMeshDeformerProducer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Animation/MeshDeformerProducer.h, строка 23 · prototype

```
IMeshDeformerProducer::DECLARE_EVENT_OneParam(UMeshDeformerInstance,FMeshDeformerBeginDestroyEvent,class IMeshDeformerProducer *)
```

Явное объявление · строки 23–23

```
Объявляет событие. Аргументы объявления — (UMeshDeformerInstance,FMeshDeformerBeginDestroyEvent,class IMeshDeformerProducer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1284561"></a>

## IMeshDeformerProducer::OnBeginDestroy

Source/Runtime/Engine/Classes/Animation/MeshDeformerProducer.h, строка 24 · prototype

```
FMeshDeformerBeginDestroyEvent & IMeshDeformerProducer::OnBeginDestroy()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284562"></a>

## FMirrorTableRow::FMirrorTableRow

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 74 · prototype

```
FMirrorTableRow::FMirrorTableRow()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284563"></a>

## FMirrorTableRow::FMirrorTableRow

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 76 · function

```
FMirrorTableRow::FMirrorTableRow(const FName & InName,const FName & InMirroredName,const TEnumAsByte<EMirrorRowType::Type> & InMirrorEntryType,bool bInEnabled)
```

AST · строки 76–82

```
77 Инициализирует — : Name(InName) , MirroredName(InMirroredName) , MirrorEntryType(InMirrorEntryType) , bEnabled(bInEnabled)
81 Пустое тело функции.
```

<a id="sym-1284564"></a>

## FMirrorTableRow::FMirrorTableRow

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 84 · prototype

```
FMirrorTableRow::FMirrorTableRow(const FMirrorTableRow & Other)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316101)

<a id="sym-1284565"></a>

## FMirrorTableRow::operator =

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 85 · prototype

```
FMirrorTableRow & FMirrorTableRow::operator =(FMirrorTableRow const & Other)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316102)

<a id="sym-1284566"></a>

## FMirrorTableRow::operator ==

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 86 · prototype

```
bool FMirrorTableRow::operator ==(FMirrorTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316103)

<a id="sym-1284567"></a>

## FMirrorTableRow::operator !=

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 87 · prototype

```
bool FMirrorTableRow::operator !=(FMirrorTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316104)

<a id="sym-1284568"></a>

## FMirrorTableRow::operator <

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 88 · prototype

```
bool FMirrorTableRow::operator <(FMirrorTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316105)

<a id="sym-1284569"></a>

## FMirrorFindReplaceExpression::FMirrorFindReplaceExpression

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 107 · function

```
FMirrorFindReplaceExpression::FMirrorFindReplaceExpression()
```

AST · строки 107–110

```
108 Инициализирует — : FindExpression(NAME_None) , ReplaceExpression(NAME_None) , FindReplaceMethod(EMirrorFindReplaceMethod::Prefix)
110 Пустое тело функции.
```

<a id="sym-1284570"></a>

## FMirrorFindReplaceExpression::FMirrorFindReplaceExpression

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 112 · function

```
FMirrorFindReplaceExpression::FMirrorFindReplaceExpression(FName InFindExpression,FName InReplaceExpression,EMirrorFindReplaceMethod::Type Method)
```

AST · строки 112–117

```
113 Инициализирует — : FindExpression(InFindExpression) , ReplaceExpression(InReplaceExpression) , FindReplaceMethod(Method)
116 Пустое тело функции.
```

<a id="sym-1284571"></a>

## UMirrorDataTable::UMirrorDataTable

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 131 · prototype

```
UMirrorDataTable::UMirrorDataTable(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316106)

<a id="sym-1284572"></a>

## UMirrorDataTable::PostLoad

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 133 · prototype

```
void UMirrorDataTable::PostLoad()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316107)

<a id="sym-1284573"></a>

## UMirrorDataTable::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 136 · prototype

```
void UMirrorDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316108)

<a id="sym-1284574"></a>

## UMirrorDataTable::GetSettingsMirrorName

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 146 · prototype

```
FName UMirrorDataTable::GetSettingsMirrorName(FName InName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316109)

Комментарий исходника

```
Apply the animation settings mirroring find and replace strings against the given name, returning
the mirrored name or NAME_None if none of the find strings are found in the name. 

@param	InName		Name to map against animation settings mirroring find and replace 
@return				The mirrored name or NAME_None
```

<a id="sym-1284575"></a>

## UMirrorDataTable::GetMirrorName

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 156 · prototype

```
FName UMirrorDataTable::GetMirrorName(FName InName,const TArray<FMirrorFindReplaceExpression> & MirrorFindReplaceExpressions)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316110)

Комментарий исходника

```
Apply the provided find and replace strings against the given name, returning
the mirrored name or NAME_None if none of the find strings are found in the name. 

@param	MirrorFindReplaceExpressions		Find and replace expressions.  The first matching expression will be returned
@param	InName								Name to find and replace 
@return										The mirrored name or NAME_None if none of the expressions match
```

<a id="sym-1284576"></a>

## UMirrorDataTable::FillCompactPoseMirrorBones

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 165 · prototype

```
void UMirrorDataTable::FillCompactPoseMirrorBones(const FBoneContainer & BoneContainer,const TCustomBoneIndexArray<FSkeletonPoseBoneIndex,FSkeletonPoseBoneIndex> & MirrorBoneIndexes,TCustomBoneIndexArray<FCompactPoseBoneIndex,FCompactPoseBoneIndex> & OutCompactPoseMirrorBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316125)

Комментарий исходника

```
Create Mirror Bone Indices for the provided BoneContainer.  The CompactBonePoseMirrorBones provides an index map which can be used to mirror at runtime

@param	BoneContainer					The Bone Container that the OutCompactPaseMirrorBones should match
@param	MirrorBoneIndexes				Mirror bone indexes created for the ReferenceSkeleton used by the BoneContainer 
@param	OutCompactPoseMirrorBones		An efficient representation of the bones to mirror which can be used at runtime
```

<a id="sym-1284577"></a>

## UMirrorDataTable::FillMirrorBoneIndexes

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 174 · prototype

```
void UMirrorDataTable::FillMirrorBoneIndexes(const USkeleton * Skeleton,TCustomBoneIndexArray<FSkeletonPoseBoneIndex,FSkeletonPoseBoneIndex> & OutMirrorBoneIndexes) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316126)

Комментарий исходника

```
Converts the mirror data table Name -> MirrorName map into an index map for the given ReferenceSkeleton

@param	ReferenceSkeleton		The ReferenceSkeleton to compute the mirror index against
@param	OutMirrorBoneIndexes	An array that provides the bone index of the mirror bone, or INDEX_NONE if the bone is not mirrored
```

<a id="sym-1284578"></a>

## UMirrorDataTable::FillCompactPoseAndComponentRefRotations

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 183 · prototype

```
void UMirrorDataTable::FillCompactPoseAndComponentRefRotations(const FBoneContainer & BoneContainer,TCustomBoneIndexArray<FCompactPoseBoneIndex,FCompactPoseBoneIndex> & OutCompactPoseMirrorBones,TCustomBoneIndexArray<FQuat,FCompactPoseBoneIndex> & OutComponentSpaceRefRotations) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316128)

Комментарий исходника

```
Populates two arrays with a mapping of compact pose mirror bones and reference rotations

@param	BoneContainer					Structure which holds the required bones
@param	OutCompactPoseMirrorBones		Output array mapping compact pose mirror bones
@param	OutComponentSpaceRefRotations	Output array mapping reference rotations
```

<a id="sym-1284579"></a>

## UMirrorDataTable::FFindReplaceOptions::AddMissingOnly

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 218 · prototype

```
FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::AddMissingOnly()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316113)

Комментарий исходника

```
Preset: Only add missing rows.
```

<a id="sym-1284580"></a>

## UMirrorDataTable::FFindReplaceOptions::UpdateExisting

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 221 · prototype

```
FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::UpdateExisting()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316114)

Комментарий исходника

```
Preset: Updates existing rows and disables stale rows.
```

<a id="sym-1284581"></a>

## UMirrorDataTable::FFindReplaceOptions::Sync

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 224 · prototype

```
FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::Sync()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316115)

Комментарий исходника

```
Preset: Update existing rows, adds missing rows, and disables stale rows.
```

<a id="sym-1284582"></a>

## UMirrorDataTable::FFindReplaceOptions::WithNotification

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 227 · prototype

```
FFindReplaceOptions & UMirrorDataTable::FFindReplaceOptions::WithNotification(bool bInShowNotification=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316116)

Комментарий исходника

```
Sets whether to show a completion notification.
```

<a id="sym-1284583"></a>

## UMirrorDataTable::FindReplaceMirroredNames

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 235 · prototype

```
void UMirrorDataTable::FindReplaceMirroredNames()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316117)

Комментарий исходника

```
Populates the table by running the MirrorFindReplaceExpressions on bone names in the Skeleton.  If the mirrored name is also found 
on the Skeleton it is added to the table.
```

<a id="sym-1284584"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 238 · prototype

```
void UMirrorDataTable::UpdateFromFindReplaceExpressions(const FFindReplaceOptions & Options)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316118)

Комментарий исходника

```
Updates the table from the current find/replace expressions and skeleton data.
```

<a id="sym-1284585"></a>

## UMirrorDataTable::GetSkeletonSyncStatus

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 241 · prototype

```
ESyncStatus UMirrorDataTable::GetSkeletonSyncStatus() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316123)

Комментарий исходника

```
Returns the sync status of the table relative to its associated skeleton.
```

<a id="sym-1284586"></a>

## UMirrorDataTable::InvalidateCachedSkeletonData

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 244 · prototype

```
void UMirrorDataTable::InvalidateCachedSkeletonData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316124)

Комментарий исходника

```
Marks the cached skeleton data as stale. The next call to GetSkeletonSyncStatus() will return Stale until the table is refreshed from the skeleton.
```

<a id="sym-1284587"></a>

## UMirrorDataTable::FindReplace

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 254 · prototype

```
FName UMirrorDataTable::FindReplace(FName InName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316111)

Комментарий исходника

```
Evaluate the MirrorFindReplaceExpressions on InName and return the replaced value of the first entry that matches

@param	InName		The input string to find & replace
@return				The replaced result of the first MirrorFindReplaceExpression where the find pattern matched
```

<a id="sym-1284588"></a>

## UMirrorDataTable::FindBestMirroredBone

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 271 · prototype

```
FName UMirrorDataTable::FindBestMirroredBone(const FName InBoneName,const FReferenceSkeleton & InRefSkeleton,EAxis::Type InMirrorAxis,const float SearchThreshold=2.0f)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316112)

Комментарий исходника

```
Finds the "best matching" mirrored bone across the specified axis. Priority is given to bones with the mirrored name,
falling back to spatial proximity if no mirrored bone is found using the naming rules.

When falling back to proximity, bones within the SearchThreshold distance are considered coincident and a fuzzy string
comparison is used to find the most likely bone that matches the input bone.

NOTE: The naming scheme assumes a mirror axis of X (Left/Right). Naming rules for other axes are not supported.

@param	InBoneName		The input bone for which you want to find the mirrored equivalent
@param	InRefSkeleton	The reference skeleton used to find bone names and their spatial relationships (in ref pose)
@param	InMirrorAxis	The axis to cross when searching for a mirrored bone
@param	SearchThreshold	The distance in Unreal units to consider when trying to "tie-break" coincident bones
@return					The "best match" mirrored bone
```

<a id="sym-1284589"></a>

## UMirrorDataTable::FillMirrorArrays

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 324 · prototype

```
void UMirrorDataTable::FillMirrorArrays()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316129)

Комментарий исходника

```
Fill BoneToMirrorBoneIndex, CurveMirrorSourceUIDArray, CurveMirrorTargetUIDArray and NotifyToMirrorNotifyIndex based on the Skeleton and Table Contents
```

<a id="sym-1284590"></a>

## UMirrorDataTable::InitCategoryEntryStates

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 350 · prototype

```
void UMirrorDataTable::InitCategoryEntryStates(TStaticArray<FCategoryState,5> & OutStates) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316131)

Комментарий исходника

```
Collects all the existing mirror entries and categorizes them by their mirror row type.
```

<a id="sym-1284591"></a>

## UMirrorDataTable::MakeUniqueMirrorRowName

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 353 · prototype

```
FName UMirrorDataTable::MakeUniqueMirrorRowName(const FName EntryName,const EMirrorRowType::Type RowType) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316133)

Комментарий исходника

```
Generates a unique row name for a mirror data table entry.
```

<a id="sym-1284592"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Animation/MirrorDataTable.h, строка 368 · prototype

```
ENUM_CLASS_FLAGS(UMirrorDataTable::FFindReplaceOptions::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1284593"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 28 · function

```
FArchive & operator <<(FArchive & Ar,FMorphTargetDelta & V)
```

Границы Ctags · строки 28–42

```
30 Если ((Ar.UEVer() < VER_UE4_MORPHTARGET_CPU_TANGENTZDELTA_FORMATCHANGE) && Ar.IsLoading())
33   Объявляет — FDeprecatedSerializedPackedNormal TangentZDelta_DEPRECATED;
34   Операция — Ar << V.PositionDelta << TangentZDelta_DEPRECATED << V.SourceIdx
35   Записывает в V.TangentZDelta значение TangentZDelta_DEPRECATED
37 Иначе
39   Операция — Ar << V.PositionDelta << V.TangentZDelta << V.SourceIdx
41 Возвращает Ar
```

<a id="sym-1284594"></a>

## FMorphTargetDeltaIterator::FMorphTargetDeltaIterator

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 64 · prototype

```
FMorphTargetDeltaIterator::FMorphTargetDeltaIterator()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284595"></a>

## FMorphTargetDeltaIterator::FMorphTargetDeltaIterator

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 65 · prototype

```
FMorphTargetDeltaIterator::FMorphTargetDeltaIterator(const FMorphTargetDeltaIterator &)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284596"></a>

## FMorphTargetDeltaIterator::FMorphTargetDeltaIterator

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 66 · prototype

```
FMorphTargetDeltaIterator::FMorphTargetDeltaIterator(FMorphTargetDeltaIterator &&)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284597"></a>

## FMorphTargetDeltaIterator::operator =

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 67 · prototype

```
FMorphTargetDeltaIterator & FMorphTargetDeltaIterator::operator =(const FMorphTargetDeltaIterator &)
```

Явное объявление · строки 67–67

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284598"></a>

## FMorphTargetDeltaIterator::operator *

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 70 · function

```
const FMorphTargetDelta & FMorphTargetDeltaIterator::operator *() const
```

Границы Ctags · строки 70–73

```
72 Возвращает CurrentDelta
```

<a id="sym-1284599"></a>

## FMorphTargetDeltaIterator::operator ->

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 75 · function

```
const FMorphTargetDelta * FMorphTargetDeltaIterator::operator ->() const
```

Применяет унарный оператор & к CurrentDelta и возвращает результат.

AST · строки 75–78

```
77 Возвращает &CurrentDelta
```

<a id="sym-1284600"></a>

## FMorphTargetDeltaIterator::operator ++

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 80 · function

```
FMorphTargetDeltaIterator & FMorphTargetDeltaIterator::operator ++()
```

Границы Ctags · строки 80–84

```
82 Вызывает Advance()
83 Возвращает *this
```

<a id="sym-1284601"></a>

## FMorphTargetDeltaIterator::AtEnd

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 86 · function

```
bool FMorphTargetDeltaIterator::AtEnd() const
```

Результат определяет оператор == для левого операнда Token и правого операнда InvalidToken.

AST · строки 86–89

```
88 Возвращает Token == InvalidToken
```

<a id="sym-1284602"></a>

## FMorphTargetDeltaIterator::FMorphTargetDeltaIterator

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 95 · function

```
FMorphTargetDeltaIterator::FMorphTargetDeltaIterator(TConstArrayView<FMorphTargetDelta> InRawDeltas)
```

AST · строки 95–102

```
97 Инициализирует — : Token(0), RawDeltas(InRawDeltas)
101 Вызывает Advance()
```

<a id="sym-1284603"></a>

## FMorphTargetDeltaIterator::FMorphTargetDeltaIterator

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 104 · function

```
FMorphTargetDeltaIterator::FMorphTargetDeltaIterator(const FMorphTargetCompressedLODModel & InCompressedDeltas)
```

AST · строки 104–118

```
106 Инициализирует — : Token(0), CompressedDelta(&InCompressedDeltas)
110 Если (!InCompressedDeltas.PackedDeltaHeaders.IsEmpty() && !InCompressedDeltas.PackedDeltaData.IsEmpty())
112   Вызывает Advance()
114 Иначе
116   Вызывает Clear()
```

<a id="sym-1284604"></a>

## FMorphTargetDeltaIterator::Advance

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 121 · function

```
void FMorphTargetDeltaIterator::Advance()
```

AST с фрагментами · строки 121–141

```
123 Если (!RawDeltas.IsEmpty())
125   Если (Token < RawDeltas.Num())
127     Записывает в CurrentDelta значение RawDeltas[static_cast<int32>(Token++)]
129   Иначе
131     Вызывает Clear()
134 Ветка препроцессора — #if !WITH_EDITOR
135   Объявляет — else if (!CompressedDelta || !IterativeDecode(Token, CompressedDelta->PackedDeltaHeaders, CompressedDelta->PackedDeltaData, CompressedDelta->PositionPrecision, CompressedDelta->TangentPrecision, CurrentDelta))
138   Вызывает Clear()
```

<a id="sym-1284605"></a>

## FMorphTargetDeltaIterator::Clear

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 143 · function

```
void FMorphTargetDeltaIterator::Clear()
```

AST · строки 143–150

```
145 Записывает в Token значение InvalidToken
146 Записывает в RawDeltas значение {}
147 Ветка препроцессора — #if !WITH_EDITOR
148   Записывает в CompressedDelta значение nullptr
```

<a id="sym-1284606"></a>

## FMorphTargetLODModel::FMorphTargetLODModel

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 186 · prototype

```
FMorphTargetLODModel::FMorphTargetLODModel()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284607"></a>

## FMorphTargetLODModel::Reset

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 191 · function

```
void FMorphTargetLODModel::Reset()
```

AST · строки 191–201

```
193 Вызывает Vertices.Reset()
194 Записывает в NumVertices значение 0
195 Записывает в NumBaseMeshVerts значение 0
196 Вызывает SectionIndices.Reset()
199 Записывает в bGeneratedByEngine значение true
200 Вызывает SourceFilename.Empty()
```

<a id="sym-1284608"></a>

## FFinishBuildMorphTargetData::~FFinishBuildMorphTargetData

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 212 · prototype

```
FFinishBuildMorphTargetData::~FFinishBuildMorphTargetData()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284609"></a>

## FFinishBuildMorphTargetData::LoadFromMemoryArchive

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 215 · prototype

```
void FFinishBuildMorphTargetData::LoadFromMemoryArchive(FMemoryArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339325)

Комментарий исходника

```
Load morph target data
```

<a id="sym-1284610"></a>

## FFinishBuildMorphTargetData::ApplyEditorData

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 218 · prototype

```
void FFinishBuildMorphTargetData::ApplyEditorData(USkeletalMesh * SkeletalMesh,bool bIsSerializeSaving) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339344)

Комментарий исходника

```
Apply serialized data to skeletal mesh in game thread
```

<a id="sym-1284611"></a>

## UMorphTarget::GetMorphLODModels

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 239 · function

```
const TArray<FMorphTargetLODModel> & UMorphTarget::GetMorphLODModels() const
```

Границы Ctags · строки 239–239

```
239 Возвращает MorphLODModels
```

<a id="sym-1284612"></a>

## UMorphTarget::GetMorphLODModels

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 242 · function

```
TArray<FMorphTargetLODModel> & UMorphTarget::GetMorphLODModels()
```

Границы Ctags · строки 242–242

```
242 Возвращает MorphLODModels
```

<a id="sym-1284613"></a>

## UMorphTarget::GetCompressedLODModels

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 247 · function

```
const TArray<FMorphTargetCompressedLODModel> & UMorphTarget::GetCompressedLODModels() const
```

Границы Ctags · строки 247–247

```
247 Возвращает CompressedLODModels
```

<a id="sym-1284614"></a>

## UMorphTarget::GetCompressedLODModels

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 250 · function

```
TArray<FMorphTargetCompressedLODModel> & UMorphTarget::GetCompressedLODModels()
```

Границы Ctags · строки 250–250

```
250 Возвращает CompressedLODModels
```

<a id="sym-1284615"></a>

## UMorphTarget::GetMorphTargetDelta

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 265 · prototype

```
const FMorphTargetDelta * UMorphTarget::GetMorphTargetDelta(int32 LODIndex,int32 & OutNumDeltas) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339327)

Комментарий исходника

```
Get Morphtarget Delta array for the given input Index
```

<a id="sym-1284616"></a>

## UMorphTarget::GetMorphTargetDeltas

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 269 · prototype

```
TConstArrayView<FMorphTargetDelta> UMorphTarget::GetMorphTargetDeltas(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339328)

Комментарий исходника

```
Get the morph target vertex delta array for a given LOD. Only available in editor targets, since cooked builds
 store the deltas internally in a compressed format. For non-editor builds, use GetDeltaIteratorForLOD
```

<a id="sym-1284617"></a>

## UMorphTarget::GetDeltaIteratorForLOD

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 275 · prototype

```
FMorphTargetDeltaIterator UMorphTarget::GetDeltaIteratorForLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339329)

Комментарий исходника

```
Returns an iterator that runs over vertices, either the raw delta form or the cooked compressed form. Use this
 function at runtime to avoid the overhead of keeping the uncompressed raw deltas in memory.
```

<a id="sym-1284618"></a>

## UMorphTarget::GetNumDeltasForLOD

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 282 · prototype

```
int32 UMorphTarget::GetNumDeltasForLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339330)

Комментарий исходника

```
Returns the number of morph deltas for the given LOD. If 0, there is no morph for this LOD.
 At runtime, this value may be non-zero, even if GetDeltaIteratorForLOD returns no morph deltas, since
 the morphs might be tuned to only compress the deltas for the GPU, leaving no CPU deltas in memory.
 In editor, this value will always match the number of entries returned by GetMorphTargetDeltas.
```

<a id="sym-1284619"></a>

## UMorphTarget::HasDataForLOD

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 285 · prototype

```
bool UMorphTarget::HasDataForLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339331)

Комментарий исходника

```
Returns true if the given LOD has morph data
```

<a id="sym-1284620"></a>

## UMorphTarget::HasDataForSection

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 288 · prototype

```
bool UMorphTarget::HasDataForSection(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339333)

Комментарий исходника

```
return true if this morphtarget contains data for section within LOD
```

<a id="sym-1284621"></a>

## UMorphTarget::HasValidData

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 291 · prototype

```
bool UMorphTarget::HasValidData() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339332)

Комментарий исходника

```
return true if this morphtarget contains valid vertices
```

<a id="sym-1284622"></a>

## UMorphTarget::EmptyMorphLODModels

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 292 · prototype

```
void UMorphTarget::EmptyMorphLODModels()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339334)

<a id="sym-1284623"></a>

## UMorphTarget::IsCustomImported

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 295 · prototype

```
bool UMorphTarget::IsCustomImported(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339335)

Комментарий исходника

```
return true if this morphtarget was custom imported from a file
```

<a id="sym-1284624"></a>

## UMorphTarget::GetCustomImportedSourceFilename

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 296 · prototype

```
const FString & UMorphTarget::GetCustomImportedSourceFilename(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339336)

<a id="sym-1284625"></a>

## UMorphTarget::SetCustomImportedSourceFilename

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 297 · prototype

```
void UMorphTarget::SetCustomImportedSourceFilename(int32 LODIndex,const FString & InSourceFilename)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339337)

<a id="sym-1284626"></a>

## UMorphTarget::IsGeneratedByEngine

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 300 · prototype

```
bool UMorphTarget::IsGeneratedByEngine(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339338)

Комментарий исходника

```
return true if this morphtarget was generated by an engine tool
```

<a id="sym-1284627"></a>

## UMorphTarget::SetGeneratedByEngine

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 301 · prototype

```
void UMorphTarget::SetGeneratedByEngine(int32 LODIndex,bool bInGeneratedByEngine)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339339)

<a id="sym-1284628"></a>

## UMorphTarget::UsesBuiltinMorphTargetCompression

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 304 · function

```
bool UMorphTarget::UsesBuiltinMorphTargetCompression() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 304–304

```
304 Возвращает true
```

<a id="sym-1284629"></a>

## UMorphTarget::PopulateDeltas

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 308 · prototype

```
void UMorphTarget::PopulateDeltas(const TArray<FMorphTargetDelta> & Deltas,const int32 LODIndex,const TArray<struct FSkelMeshSection> & Sections,const bool bCompareNormal=false,const bool bGeneratedByReductionSetting=false,const float PositionThreshold=UE_THRESH_POINTS_ARE_NEAR)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339340)

Комментарий исходника

```
Populates the given morph target LOD model with the provided deltas
```

<a id="sym-1284630"></a>

## UMorphTarget::RemoveEmptyMorphTargets

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 310 · prototype

```
void UMorphTarget::RemoveEmptyMorphTargets()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339342)

Комментарий исходника

```
Remove empty LODModels
```

<a id="sym-1284631"></a>

## UMorphTarget::CreateFinishBuildMorphTargetData

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 312 · prototype

```
TUniquePtr<FFinishBuildMorphTargetData> UMorphTarget::CreateFinishBuildMorphTargetData() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339343)

Комментарий исходника

```
Factory function to define type of FinishBuildData needed
```

<a id="sym-1284632"></a>

## UMorphTarget::Serialize

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 317 · prototype

```
void UMorphTarget::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339321)

<a id="sym-1284633"></a>

## UMorphTarget::DeclareCustomVersions

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 319 · prototype

```
void UMorphTarget::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339322)

<a id="sym-1284634"></a>

## UMorphTarget::PostLoad

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 321 · prototype

```
void UMorphTarget::PostLoad()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339326)

<a id="sym-1284635"></a>

## UMorphTarget::SerializeMemoryArchive

Source/Runtime/Engine/Classes/Animation/MorphTarget.h, строка 324 · prototype

```
void UMorphTarget::SerializeMemoryArchive(FMemoryArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339324)

Комментарий исходника

```
UObject does not support serialization via FMemoryArchive, so manually handle separately
```

<a id="sym-1284636"></a>

## FPoseData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 37 · prototype

```
FPoseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284637"></a>

## FPoseAssetInfluence::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 64 · prototype

```
FPoseAssetInfluence::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284638"></a>

## FPoseAssetInfluences::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 76 · prototype

```
FPoseAssetInfluences::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284639"></a>

## FPoseAssetInfluenceForPose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 85 · prototype

```
FPoseAssetInfluenceForPose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284640"></a>

## FPoseAssetExtractionContext::FPoseAssetExtractionContext

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 101 · function

```
FPoseAssetExtractionContext::FPoseAssetExtractionContext()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1284641"></a>

## FPoseAssetExtractionContext::~FPoseAssetExtractionContext

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 102 · function

```
FPoseAssetExtractionContext::~FPoseAssetExtractionContext()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1284642"></a>

## FPoseAssetExtractionContext::NumPoses

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 108 · prototype

```
int32 FPoseAssetExtractionContext::NumPoses() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284643"></a>

## FPoseAssetExtractionContext::GetPoseName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 115 · prototype

```
const FName & FPoseAssetExtractionContext::GetPoseName(const int32 & InPoseIndexInContext) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284644"></a>

## FPoseAssetExtractionContext::GetPoseIndexInPoseAsset

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 122 · prototype

```
int32 FPoseAssetExtractionContext::GetPoseIndexInPoseAsset(const int32 & InPoseIndexInContext) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284645"></a>

## FPoseAssetExtractionContext::GetPoseWeight

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 129 · prototype

```
float FPoseAssetExtractionContext::GetPoseWeight(const int32 & InPoseIndexInContext) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284646"></a>

## FPoseAssetExtractionContext::GetPoseCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 136 · function

```
FPoseCurve FPoseAssetExtractionContext::GetPoseCurve(const int32 & InPoseIndexInContext) const
```

AST · строки 136–143

```
138 Возвращает FPoseCurve( GetPoseIndexInPoseAsset(InPoseIndexInContext), GetPoseName(InPoseIndexInContext), GetPoseWeight(InPoseIndexInContext) )
```

<a id="sym-1284647"></a>

## FPoseAssetExtractionContext::NumCurves

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 149 · prototype

```
int32 FPoseAssetExtractionContext::NumCurves() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284648"></a>

## FPoseAssetExtractionContext::BlendPoseCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 156 · prototype

```
void FPoseAssetExtractionContext::BlendPoseCurve(const FBlendedCurve & InCurve,float InWeight)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284649"></a>

## FPoseAssetExtractionContext::GetTargetSkeleton

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 163 · prototype

```
const USkeleton * FPoseAssetExtractionContext::GetTargetSkeleton(bool bEvenIfUnreachable=false) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284650"></a>

## FPoseAssetExtractionContext::IsOutputBoneRequired

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 170 · prototype

```
bool FPoseAssetExtractionContext::IsOutputBoneRequired(const int32 & InOutputBoneIndex) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284651"></a>

## FPoseAssetExtractionContext::GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 177 · prototype

```
int32 FPoseAssetExtractionContext::GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex(const int32 & InSkeletonBoneIndex) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284652"></a>

## FPoseAssetExtractionContext::GetCurveFilter

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 183 · prototype

```
const UE::Anim::FCurveFilter * FPoseAssetExtractionContext::GetCurveFilter() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284653"></a>

## FPoseAssetExtractionContext::ResetPoseToAdditiveIdentity

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 188 · prototype

```
void FPoseAssetExtractionContext::ResetPoseToAdditiveIdentity()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284654"></a>

## FPoseAssetExtractionContext::ResetPoseToRefPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 193 · prototype

```
void FPoseAssetExtractionContext::ResetPoseToRefPose()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284655"></a>

## FPoseAssetExtractionContext::GetOutputTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 200 · prototype

```
FTransform & FPoseAssetExtractionContext::GetOutputTransform(const int32 & InOutputBoneIndex)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284656"></a>

## FPoseAssetExtractionContext::GetRetargetBoneTransformContext

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 206 · prototype

```
const FAnimationRuntimeRetargetBoneTransformContext * FPoseAssetExtractionContext::GetRetargetBoneTransformContext() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1284657"></a>

## FPoseDataContainer::Serialize

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 221 · prototype

```
bool FPoseDataContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316161)

Комментарий исходника

```
For StructOpsTypeTraits
```

<a id="sym-1284658"></a>

## FPoseDataContainer::PostSerialize

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 222 · prototype

```
void FPoseDataContainer::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316162)

<a id="sym-1284659"></a>

## FPoseDataContainer::Reset

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 260 · prototype

```
void FPoseDataContainer::Reset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316163)

<a id="sym-1284660"></a>

## FPoseDataContainer::FindPoseData

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 262 · prototype

```
FPoseData * FPoseDataContainer::FindPoseData(FName PoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316170)

<a id="sym-1284661"></a>

## FPoseDataContainer::FindOrAddPoseData

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 263 · prototype

```
FPoseData * FPoseDataContainer::FindOrAddPoseData(FName PoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316171)

<a id="sym-1284662"></a>

## FPoseDataContainer::GetNumPoses

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 265 · function

```
int32 FPoseDataContainer::GetNumPoses() const
```

Возвращает результат Poses.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает Poses.Num()
```

<a id="sym-1284663"></a>

## FPoseDataContainer::Contains

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 266 · function

```
bool FPoseDataContainer::Contains(FName PoseName) const
```

Возвращает результат PoseFNames.Contains с аргументами PoseName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает PoseFNames.Contains(PoseName)
```

<a id="sym-1284664"></a>

## FPoseDataContainer::IsValid

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 268 · function

```
bool FPoseDataContainer::IsValid() const
```

AST · строки 268–268

```
268 Возвращает PoseFNames.Num() == Poses.Num() && Tracks.Num() == TrackBoneIndices.Num()
```

<a id="sym-1284665"></a>

## FPoseDataContainer::GetPoseCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 269 · prototype

```
void FPoseDataContainer::GetPoseCurve(const FPoseData * PoseData,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316164)

<a id="sym-1284666"></a>

## FPoseDataContainer::BlendPoseCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 270 · prototype

```
void FPoseDataContainer::BlendPoseCurve(const FPoseData * PoseData,FBlendedCurve & OutCurve,float Weight) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316167)

<a id="sym-1284667"></a>

## FPoseDataContainer::BlendPoseCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 271 · prototype

```
void FPoseDataContainer::BlendPoseCurve(const FPoseData * PoseData,FPoseAssetExtractionContext * InOutContext,float Weight) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316169)

<a id="sym-1284668"></a>

## FPoseDataContainer::DeleteTrack

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 275 · prototype

```
void FPoseDataContainer::DeleteTrack(int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316272)

Комментарий исходника

```
we have to delete tracks if skeleton has modified
usually this may not be issue since once cooked, it should match
```

<a id="sym-1284669"></a>

## FPoseDataContainer::GetDefaultTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 278 · prototype

```
FTransform FPoseDataContainer::GetDefaultTransform(const FName & InTrackName,USkeleton * InSkeleton,const TArray<FTransform> & RefPose) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316172)

Комментарий исходника

```
get default transform - it considers for retarget source if exists
```

<a id="sym-1284670"></a>

## FPoseDataContainer::GetDefaultTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 279 · prototype

```
FTransform FPoseDataContainer::GetDefaultTransform(int32 SkeletonIndex,const TArray<FTransform> & RefPose) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316173)

<a id="sym-1284671"></a>

## FPoseDataContainer::AddOrUpdatePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 282 · prototype

```
void FPoseDataContainer::AddOrUpdatePose(const FName & InPoseName,const TArray<FTransform> & InlocalSpacePose,const TArray<float> & InCurveData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316174)

<a id="sym-1284672"></a>

## FPoseDataContainer::RenamePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 283 · prototype

```
void FPoseDataContainer::RenamePose(FName OldPoseName,FName NewPoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316177)

<a id="sym-1284673"></a>

## FPoseDataContainer::DeletePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 284 · prototype

```
int32 FPoseDataContainer::DeletePose(FName PoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316178)

<a id="sym-1284674"></a>

## FPoseDataContainer::DeleteCurve

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 285 · prototype

```
bool FPoseDataContainer::DeleteCurve(FName CurveName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316179)

<a id="sym-1284675"></a>

## FPoseDataContainer::InsertTrack

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 286 · prototype

```
bool FPoseDataContainer::InsertTrack(const FName & InTrackName,USkeleton * InSkeleton,const TArray<FTransform> & RefPose)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316175)

<a id="sym-1284676"></a>

## FPoseDataContainer::FillUpSkeletonPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 288 · prototype

```
bool FPoseDataContainer::FillUpSkeletonPose(FPoseData * PoseData,const USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316176)

<a id="sym-1284677"></a>

## FPoseDataContainer::RetrieveSourcePoseFromExistingPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 289 · prototype

```
void FPoseDataContainer::RetrieveSourcePoseFromExistingPose(bool bAdditive,int32 InBasePoseIndex,const TArray<FTransform> & InBasePose,const TArray<float> & InBaseCurve)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316180)

<a id="sym-1284678"></a>

## FPoseDataContainer::ConvertToFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 292 · prototype

```
void FPoseDataContainer::ConvertToFullPose(USkeleton * InSkeleton,const TArray<FTransform> & RefPose)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316181)

Комментарий исходника

```
editor features for full pose <-> additive pose
```

<a id="sym-1284679"></a>

## FPoseDataContainer::ConvertToAdditivePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 293 · prototype

```
void FPoseDataContainer::ConvertToAdditivePose(const TArray<FTransform> & InBasePose,const TArray<float> & InBaseCurve)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316182)

<a id="sym-1284680"></a>

## FPoseDataContainer::RebuildCurveIndexTable

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 296 · prototype

```
void FPoseDataContainer::RebuildCurveIndexTable()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316183)

<a id="sym-1284681"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 367 · prototype

```
bool UPoseAsset::GetAnimationPose(struct FCompactPose & OutPose,FBlendedCurve & OutCurve,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316192)

Комментарий исходника

```
Get Animation Pose from one pose of PoseIndex and with PoseWeight
This returns OutPose and OutCurve of one pose of PoseIndex with PoseWeight

@param	OutPose				Pose object to fill
@param	InOutCurve			Curves to fill
@param	PoseIndex			Index of Pose
@param	PoseWeight			Weight of pose
```

<a id="sym-1284682"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 368 · prototype

```
bool UPoseAsset::GetAnimationPose(struct FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext,const bool bIgnoreSourceAnimationCurves=false,const bool bAllowNegativeWeights=false) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316209)

<a id="sym-1284683"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 369 · prototype

```
bool UPoseAsset::GetAnimationPose(FPoseAssetExtractionContext * InOutContext,const bool bIgnoreSourceAnimationCurves=false,const bool bAllowNegativeWeights=false) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316210)

<a id="sym-1284684"></a>

## UPoseAsset::GetBaseAnimationPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 372 · prototype

```
void UPoseAsset::GetBaseAnimationPose(struct FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316187)

<a id="sym-1284685"></a>

## UPoseAsset::GetBaseAnimationPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 373 · prototype

```
void UPoseAsset::GetBaseAnimationPose(struct FAnimationPoseData & OutAnimationPoseData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316188)

<a id="sym-1284686"></a>

## UPoseAsset::HasRootMotion

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 375 · function

```
bool UPoseAsset::HasRootMotion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 375–375

```
375 Возвращает false
```

<a id="sym-1284687"></a>

## UPoseAsset::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 376 · function

```
bool UPoseAsset::IsValidAdditive() const
```

AST · строки 376–376

```
376 Возвращает bAdditivePose
```

<a id="sym-1284688"></a>

## UPoseAsset::GetAnimationCurveOnly

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 380 · prototype

```
void UPoseAsset::GetAnimationCurveOnly(TArray<FName> & InCurveNames,TArray<float> & InCurveValues,TArray<FName> & OutCurveNames,TArray<float> & OutCurveValues) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316190)

Комментарий исходника

```
this is utility function that just cares by names to be used by live link
this isn't fast. Use it at your caution
```

<a id="sym-1284689"></a>

## UPoseAsset::PostLoad

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 383 · prototype

```
void UPoseAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316213)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1284690"></a>

## UPoseAsset::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 384 · prototype

```
bool UPoseAsset::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316212)

<a id="sym-1284691"></a>

## UPoseAsset::Serialize

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 385 · prototype

```
void UPoseAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316214)

<a id="sym-1284692"></a>

## UPoseAsset::PreSave

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 386 · prototype

```
void UPoseAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316215)

<a id="sym-1284693"></a>

## UPoseAsset::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 387 · prototype

```
void UPoseAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316216)

<a id="sym-1284694"></a>

## UPoseAsset::GetNumPoses

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 391 · prototype

```
int32 UPoseAsset::GetNumPoses() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316217)

<a id="sym-1284695"></a>

## UPoseAsset::GetNumCurves

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 392 · prototype

```
int32 UPoseAsset::GetNumCurves() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316218)

<a id="sym-1284696"></a>

## UPoseAsset::GetNumTracks

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 393 · prototype

```
int32 UPoseAsset::GetNumTracks() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316219)

<a id="sym-1284697"></a>

## UPoseAsset::GetPoseFNames

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 395 · prototype

```
const TArray<FName> & UPoseAsset::GetPoseFNames() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316220)

<a id="sym-1284698"></a>

## UPoseAsset::GetTrackNames

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 396 · prototype

```
const TArray<FName> & UPoseAsset::GetTrackNames() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316221)

<a id="sym-1284699"></a>

## UPoseAsset::GetCurveFNames

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 398 · prototype

```
const TArray<FName> UPoseAsset::GetCurveFNames() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316222)

<a id="sym-1284700"></a>

## UPoseAsset::GetCurveData

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 399 · prototype

```
const TArray<FAnimCurveBase> & UPoseAsset::GetCurveData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316223)

<a id="sym-1284701"></a>

## UPoseAsset::GetCurveValues

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 400 · prototype

```
const TArray<float> & UPoseAsset::GetCurveValues(const int32 PoseIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316224)

<a id="sym-1284702"></a>

## UPoseAsset::GetFullCurveValues

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 404 · prototype

```
const TArray<float> & UPoseAsset::GetFullCurveValues(const int32 PoseIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316225)

Комментарий исходника

```
Return full / absolute curve values. Will do conversion if PoseAsset is Additive.
```

<a id="sym-1284703"></a>

## UPoseAsset::GetRawCurveValues

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 408 · prototype

```
const TArray<float> & UPoseAsset::GetRawCurveValues(const int32 PoseIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316226)

Комментарий исходника

```
Return relative / additive curve values. Will give access to raw data and won't do conversion.
This is the same as GetCurveValues
```

<a id="sym-1284704"></a>

## UPoseAsset::GetTrackIndexByName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 411 · prototype

```
const int32 UPoseAsset::GetTrackIndexByName(const FName & InTrackName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316228)

Комментарий исходника

```
Find index of a track with a given bone name. Returns INDEX_NONE if not found.
```

<a id="sym-1284705"></a>

## UPoseAsset::GetCurveValue

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 417 · prototype

```
bool UPoseAsset::GetCurveValue(const int32 PoseIndex,const int32 CurveIndex,float & OutValue) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316227)

Комментарий исходника

```
Return value of a curve for a particular pose 
@return	Returns true if OutValue is valid, false if not
```

<a id="sym-1284706"></a>

## UPoseAsset::ContainsPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 419 · prototype

```
bool UPoseAsset::ContainsPose(const FName & InPoseName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316229)

<a id="sym-1284707"></a>

## UPoseAsset::RenamePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 424 · prototype

```
void UPoseAsset::RenamePose(const FName & OriginalPoseName,const FName & NewPoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316230)

Комментарий исходника

```
Renames a specific pose
```

<a id="sym-1284708"></a>

## UPoseAsset::GetPoseNames

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 428 · prototype

```
void UPoseAsset::GetPoseNames(TArray<FName> & PoseNames) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316233)

Комментарий исходника

```
Returns the name of all contained poses
```

<a id="sym-1284709"></a>

## UPoseAsset::GetBasePoseName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 432 · prototype

```
FName UPoseAsset::GetBasePoseName() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316231)

Комментарий исходника

```
Returns base pose name, only valid when additive, NAME_None indicates reference pose
```

<a id="sym-1284710"></a>

## UPoseAsset::SetBasePoseName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 436 · prototype

```
bool UPoseAsset::SetBasePoseName(const FName & NewBasePoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316232)

Комментарий исходника

```
Set base pose index by name, NAME_None indicates reference pose - returns true if set successfully
```

<a id="sym-1284711"></a>

## UPoseAsset::AddPoseWithUniqueName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 438 · prototype

```
FName UPoseAsset::AddPoseWithUniqueName(const USkeletalMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316236)

<a id="sym-1284712"></a>

## UPoseAsset::AddOrUpdatePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 440 · prototype

```
void UPoseAsset::AddOrUpdatePose(const FName & PoseName,const USkeletalMeshComponent * MeshComponent,bool bUpdateCurves=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316238)

<a id="sym-1284713"></a>

## UPoseAsset::AddReferencePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 442 · prototype

```
void UPoseAsset::AddReferencePose(const FName & PoseName,const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316237)

<a id="sym-1284714"></a>

## UPoseAsset::CreatePoseFromAnimation

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 444 · prototype

```
void UPoseAsset::CreatePoseFromAnimation(class UAnimSequence * AnimSequence,const TArray<FName> * InPoseNames=nullptr)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316246)

<a id="sym-1284715"></a>

## UPoseAsset::UpdatePoseFromAnimation

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 448 · prototype

```
void UPoseAsset::UpdatePoseFromAnimation(class UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316248)

Комментарий исходника

```
Contained poses are re-generated from the provided Animation Sequence
```

<a id="sym-1284716"></a>

## UPoseAsset::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 451 · prototype

```
bool UPoseAsset::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316276)

Комментарий исходника

```
Begin AnimationAsset interface
```

<a id="sym-1284717"></a>

## UPoseAsset::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 452 · prototype

```
void UPoseAsset::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316277)

<a id="sym-1284718"></a>

## UPoseAsset::ModifyPoseName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 455 · prototype

```
bool UPoseAsset::ModifyPoseName(FName OldPoseName,FName NewPoseName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316249)

<a id="sym-1284719"></a>

## UPoseAsset::RenamePoseOrCurveName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 458 · prototype

```
void UPoseAsset::RenamePoseOrCurveName(const FName & InOriginalName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316243)

Комментарий исходника

```
Rename poses or curves using the names supplied
```

<a id="sym-1284720"></a>

## UPoseAsset::RemovePoseOrCurveNames

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 461 · prototype

```
void UPoseAsset::RemovePoseOrCurveNames(const TArray<FName> & InNamesToRemove)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316245)

Комментарий исходника

```
Remove poses or curves using the names supplied
```

<a id="sym-1284721"></a>

## UPoseAsset::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 464 · prototype

```
void UPoseAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316240)

Комментарий исходника

```
editor interface
```

<a id="sym-1284722"></a>

## UPoseAsset::GetFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 466 · prototype

```
bool UPoseAsset::GetFullPose(int32 PoseIndex,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316254)

Комментарий исходника

```
Return full (local space, non additive) pose. Will do conversion if PoseAsset is Additive.
```

<a id="sym-1284723"></a>

## UPoseAsset::GetFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 467 · prototype

```
const TArray<FTransform> & UPoseAsset::GetFullPose(int32 PoseIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316255)

<a id="sym-1284724"></a>

## UPoseAsset::GetRawPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 471 · prototype

```
bool UPoseAsset::GetRawPose(int32 PoseIndex,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316256)

Комментарий исходника

```
Return local (local space, additive) pose. Will give access to raw data and won't do conversion
```

<a id="sym-1284725"></a>

## UPoseAsset::GetRawPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 472 · prototype

```
const TArray<FTransform> & UPoseAsset::GetRawPose(int32 PoseIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316257)

<a id="sym-1284726"></a>

## UPoseAsset::GetComponentSpaceTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 476 · prototype

```
FTransform UPoseAsset::GetComponentSpaceTransform(FName BoneName,const TArray<FTransform> & LocalTransforms) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316258)

Комментарий исходника

```
Contained poses are re-generated from the provided Animation Sequence*/
UFUNCTION(BlueprintCallable, Category=PoseAsset)
ENGINE_API void UpdatePoseFromAnimation(class UAnimSequence* AnimSequence);

// Begin AnimationAsset interface
virtual bool GetAllAnimationSequencesReferred(TArray<UAnimationAsset*>& AnimationAssets, bool bRecursive = true) override;
virtual void ReplaceReferredAnimations(const TMap<UAnimationAsset*, UAnimationAsset*>& ReplacementMap) override;
// End AnimationAsset interface

ENGINE_API bool ModifyPoseName(FName OldPoseName, FName NewPoseName);

// Rename poses or curves using the names supplied
ENGINE_API void RenamePoseOrCurveName(const FName& InOriginalName, const FName& InNewName);

// Remove poses or curves using the names supplied
ENGINE_API void RemovePoseOrCurveNames(const TArray<FName>& InNamesToRemove);

// editor interface
virtual void PostEditChangeProperty(FPropertyChangedEvent& PropertyChangedEvent) override;
// Return full (local space, non additive) pose. Will do conversion if PoseAsset is Additive. 
ENGINE_API bool GetFullPose(int32 PoseIndex, TArray<FTransform>& OutTransforms) const;
ENGINE_API const TArray<FTransform>& GetFullPose(int32 PoseIndex) const;
#endif

// Return local (local space, additive) pose. Will give access to raw data and won't do conversion 
ENGINE_API bool GetRawPose(int32 PoseIndex, TArray<FTransform>& OutTransforms) const;
ENGINE_API const TArray<FTransform>& GetRawPose(int32 PoseIndex) const;

#if WITH_EDITOR
// util to return transform of a bone from the pose asset in component space, by walking up tracks in pose asset
```

<a id="sym-1284727"></a>

## UPoseAsset::GetLocalSpaceTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 479 · prototype

```
const FTransform & UPoseAsset::GetLocalSpaceTransform(FName BoneName,int32 PoseIndex=0) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316259)

Комментарий исходника

```
Contained poses are re-generated from the provided Animation Sequence*/
UFUNCTION(BlueprintCallable, Category=PoseAsset)
ENGINE_API void UpdatePoseFromAnimation(class UAnimSequence* AnimSequence);

// Begin AnimationAsset interface
virtual bool GetAllAnimationSequencesReferred(TArray<UAnimationAsset*>& AnimationAssets, bool bRecursive = true) override;
virtual void ReplaceReferredAnimations(const TMap<UAnimationAsset*, UAnimationAsset*>& ReplacementMap) override;
// End AnimationAsset interface

ENGINE_API bool ModifyPoseName(FName OldPoseName, FName NewPoseName);

// Rename poses or curves using the names supplied
ENGINE_API void RenamePoseOrCurveName(const FName& InOriginalName, const FName& InNewName);

// Remove poses or curves using the names supplied
ENGINE_API void RemovePoseOrCurveNames(const TArray<FName>& InNamesToRemove);

// editor interface
virtual void PostEditChangeProperty(FPropertyChangedEvent& PropertyChangedEvent) override;
// Return full (local space, non additive) pose. Will do conversion if PoseAsset is Additive. 
ENGINE_API bool GetFullPose(int32 PoseIndex, TArray<FTransform>& OutTransforms) const;
ENGINE_API const TArray<FTransform>& GetFullPose(int32 PoseIndex) const;
#endif

// Return local (local space, additive) pose. Will give access to raw data and won't do conversion 
ENGINE_API bool GetRawPose(int32 PoseIndex, TArray<FTransform>& OutTransforms) const;
ENGINE_API const TArray<FTransform>& GetRawPose(int32 PoseIndex) const;

#if WITH_EDITOR
// util to return transform of a bone from the pose asset in component space, by walking up tracks in pose asset */
ENGINE_API FTransform GetComponentSpaceTransform(FName BoneName, const TArray<FTransform>& LocalTransforms) const;

// util to return transform of a bone from the pose asset in local space
```

<a id="sym-1284728"></a>

## UPoseAsset::GetLocalSpaceTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 480 · prototype

```
const FTransform & UPoseAsset::GetLocalSpaceTransform(int32 TrackIndex,int32 PoseIndex=0) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316260)

<a id="sym-1284729"></a>

## UPoseAsset::DeletePoses

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 482 · prototype

```
int32 UPoseAsset::DeletePoses(TArray<FName> PoseNamesToDelete)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316250)

<a id="sym-1284730"></a>

## UPoseAsset::DeleteCurves

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 483 · prototype

```
int32 UPoseAsset::DeleteCurves(TArray<FName> CurveNamesToDelete)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316251)

<a id="sym-1284731"></a>

## UPoseAsset::ConvertSpace

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 484 · prototype

```
bool UPoseAsset::ConvertSpace(bool bNewAdditivePose,int32 NewBasePoseInde)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316261)

<a id="sym-1284732"></a>

## UPoseAsset::GetPoseNameByIndex

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 485 · function

```
const FName UPoseAsset::GetPoseNameByIndex(int32 InBasePoseIndex) const
```

AST · строки 485–485

```
485 Возвращает PoseContainer.PoseFNames.IsValidIndex(InBasePoseIndex) ? PoseContainer.PoseFNames[InBasePoseIndex] : NAME_None
```

<a id="sym-1284733"></a>

## UPoseAsset::GetBasePoseIndex

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 488 · function

```
int32 UPoseAsset::GetBasePoseIndex() const
```

AST · строки 488–488

```
488 Возвращает BasePoseIndex
```

<a id="sym-1284734"></a>

## UPoseAsset::GetPoseIndexByName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 489 · prototype

```
const int32 UPoseAsset::GetPoseIndexByName(const FName & InBasePoseName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316262)

<a id="sym-1284735"></a>

## UPoseAsset::GetCurveIndexByName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 490 · prototype

```
const int32 UPoseAsset::GetCurveIndexByName(const FName & InCurveName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316263)

<a id="sym-1284736"></a>

## UPoseAsset::GetBasePoseTransform

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 492 · prototype

```
bool UPoseAsset::GetBasePoseTransform(TArray<FTransform> & OutBasePose,TArray<float> & OutBaseCurve) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316278)

<a id="sym-1284737"></a>

## UPoseAsset::GetTrackInfluencesForPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 493 · prototype

```
bool UPoseAsset::GetTrackInfluencesForPose(const int32 PoseIndex,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316279)

<a id="sym-1284738"></a>

## UPoseAsset::GetTrackInfluencesForPoses

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 494 · prototype

```
bool UPoseAsset::GetTrackInfluencesForPoses(const TArrayView<const FPoseCurve> & InPoses,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316280)

<a id="sym-1284739"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 495 · prototype

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<FTransform> & OutFullPose,TArray<FPoseAssetInfluenceForPose> & OutInfluences,TArray<float> & OutFullCurves) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316281)

<a id="sym-1284740"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 496 · prototype

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<FTransform> & OutFullPose,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316282)

<a id="sym-1284741"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 497 · prototype

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<float> & OutFullCurves) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316283)

<a id="sym-1284742"></a>

## UPoseAsset::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 501 · prototype

```
UPoseAsset::DECLARE_MULTICAST_DELEGATE(FOnPoseListChangedMulticaster)
```

Явное объявление · строки 501–501

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPoseListChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1284743"></a>

## UPoseAsset::RegisterOnPoseListChanged

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 508 · function

```
FDelegateHandle UPoseAsset::RegisterOnPoseListChanged(const FOnPoseListChanged & Delegate)
```

Возвращает результат OnPoseListChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает OnPoseListChanged.Add(Delegate)
```

<a id="sym-1284744"></a>

## UPoseAsset::UnregisterOnPoseListChanged

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 513 · function

```
void UPoseAsset::UnregisterOnPoseListChanged(FDelegateHandle Handle)
```

Передаёт управление OnPoseListChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает OnPoseListChanged.Remove(Handle)
```

<a id="sym-1284745"></a>

## UPoseAsset::GetUniquePoseName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 518 · prototype

```
FName UPoseAsset::GetUniquePoseName(UPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316273)

<a id="sym-1284746"></a>

## UPoseAsset::GetSourceAnimationGuid

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 519 · prototype

```
FGuid UPoseAsset::GetSourceAnimationGuid() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316274)

<a id="sym-1284747"></a>

## UPoseAsset::RemapTracksToNewSkeleton

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 522 · prototype

```
void UPoseAsset::RemapTracksToNewSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316275)

<a id="sym-1284748"></a>

## UPoseAsset::CombineTracks

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 526 · prototype

```
void UPoseAsset::CombineTracks(const TArray<FName> & NewTracks)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316241)

Комментарий исходника

```
this will do multiple things, it will add tracks and make sure it fix up all poses with it
use same as retarget source system we have for animation
```

<a id="sym-1284749"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 528 · prototype

```
void UPoseAsset::ConvertToFullPose()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316252)

<a id="sym-1284750"></a>

## UPoseAsset::ConvertToAdditivePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 529 · prototype

```
void UPoseAsset::ConvertToAdditivePose(int32 NewBasePoseIndex)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316253)

<a id="sym-1284751"></a>

## UPoseAsset::Reinitialize

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 530 · prototype

```
void UPoseAsset::Reinitialize()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316242)

<a id="sym-1284752"></a>

## UPoseAsset::AddOrUpdatePose

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 533 · prototype

```
void UPoseAsset::AddOrUpdatePose(const FName & PoseName,const TArray<FName> & TrackNames,const TArray<FTransform> & LocalTransform,const TArray<float> & CurveValues)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316239)

Комментарий исходника

```
After any update to SourceLocalPoses, this does update runtime data
```

<a id="sym-1284753"></a>

## UPoseAsset::PostProcessData

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 534 · prototype

```
void UPoseAsset::PostProcessData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316234)

<a id="sym-1284754"></a>

## UPoseAsset::BreakAnimationSequenceGUIDComparison

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 535 · prototype

```
void UPoseAsset::BreakAnimationSequenceGUIDComparison()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316235)

<a id="sym-1284755"></a>

## UPoseAsset::UpdateTrackBoneIndices

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 539 · prototype

```
void UPoseAsset::UpdateTrackBoneIndices()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316264)

<a id="sym-1284756"></a>

## UPoseAsset::RemoveInvalidTracks

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 540 · prototype

```
bool UPoseAsset::RemoveInvalidTracks()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316265)

<a id="sym-1284757"></a>

## UPoseAsset::SetRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 546 · prototype

```
void UPoseAsset::SetRetargetSourceAsset(USkeletalMesh * InRetargetSourceAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316266)

Комментарий исходника

```
Assigns the passed skeletal mesh to the retarget source
```

<a id="sym-1284758"></a>

## UPoseAsset::ClearRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 550 · prototype

```
void UPoseAsset::ClearRetargetSourceAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316267)

Комментарий исходника

```
Resets the retarget source asset
```

<a id="sym-1284759"></a>

## UPoseAsset::GetRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 554 · prototype

```
const TSoftObjectPtr<USkeletalMesh> & UPoseAsset::GetRetargetSourceAsset() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316268)

Комментарий исходника

```
Returns the retarget source asset soft object pointer.
```

<a id="sym-1284760"></a>

## UPoseAsset::UpdateRetargetSourceAssetData

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 559 · prototype

```
void UPoseAsset::UpdateRetargetSourceAssetData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316269)

Комментарий исходника

```
Update the retarget data pose from the source, if it exist, else clears the retarget data pose saved in RetargetSourceAssetReferencePose.
Warning : This function calls LoadSynchronous at the retarget source asset soft object pointer, so it can not be used at PostLoad
```

<a id="sym-1284761"></a>

## UPoseAsset::GetRetargetTransforms

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 562 · prototype

```
const TArray<FTransform> & UPoseAsset::GetRetargetTransforms() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316270)

<a id="sym-1284762"></a>

## UPoseAsset::GetRetargetTransformsSourceName

Source/Runtime/Engine/Classes/Animation/PoseAsset.h, строка 563 · prototype

```
FName UPoseAsset::GetRetargetTransformsSourceName() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316271)

<a id="sym-1284763"></a>

## FPreviewAttachedObjectPair::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 21 · prototype

```
FPreviewAttachedObjectPair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284764"></a>

## FPreviewAttachedObjectPair::FPreviewAttachedObjectPair

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 35 · function

```
FPreviewAttachedObjectPair::FPreviewAttachedObjectPair()
```

Границы Ctags · строки 35–39

```
39 Пустое тело функции.
```

<a id="sym-1284765"></a>

## FPreviewAttachedObjectPair::SaveAttachedObjectFromDeprecatedProperty

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 45 · function

```
void FPreviewAttachedObjectPair::SaveAttachedObjectFromDeprecatedProperty()
```

AST · строки 45–54

```
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Если (Object_DEPRECATED)
50     Записывает в AttachedObject значение Object_DEPRECATED
51     Записывает в Object_DEPRECATED значение NULL
```

<a id="sym-1284766"></a>

## FPreviewAttachedObjectPair::GetAttachedObject

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 56 · function

```
UObject * FPreviewAttachedObjectPair::GetAttachedObject() const
```

Возвращает результат AttachedObject.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает AttachedObject.LoadSynchronous()
```

<a id="sym-1284767"></a>

## FPreviewAttachedObjectPair::SetAttachedObject

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 61 · function

```
void FPreviewAttachedObjectPair::SetAttachedObject(UObject * InObject)
```

Выполняет присваивание AttachedObject из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в AttachedObject значение InObject
```

<a id="sym-1284768"></a>

## FPreviewAssetAttachContainer::AddAttachedObject

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 84 · prototype

```
void FPreviewAssetAttachContainer::AddAttachedObject(UObject * AttachObject,FName AttachPointName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316284)

Комментарий исходника

```
Adds the given Name/Object to the PreviewAttachedObjects list. Allows us to recreate the attached objects later

@param	AttachObject		The object that is being attached
@param	AttachPointName		The place where the object is attached (bone or socket)
```

<a id="sym-1284769"></a>

## FPreviewAssetAttachContainer::AddUniqueAttachedObject

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 92 · prototype

```
void FPreviewAssetAttachContainer::AddUniqueAttachedObject(UObject * AttachObject,FName AttachPointName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316285)

Комментарий исходника

```
Adds the given Name/Object uniquely to the PreviewAttachedObjects list. Allows us to recreate the attached objects later

@param	AttachObject		The object that is being attached
@param	AttachPointName		The place where the object is attached (bone or socket)
```

<a id="sym-1284770"></a>

## FPreviewAssetAttachContainer::RemoveAttachedObject

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 99 · prototype

```
void FPreviewAssetAttachContainer::RemoveAttachedObject(UObject * ObjectToRemove,FName AttachName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316286)

Комментарий исходника

```
Remove the given object from the attached list

@param	ObjectToRemove		The object that is being removed
```

<a id="sym-1284771"></a>

## FPreviewAssetAttachContainer::GetAttachedObjectByAttachName

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 107 · prototype

```
UObject * FPreviewAssetAttachContainer::GetAttachedObjectByAttachName(FName AttachName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316287)

Комментарий исходника

```
Grab the asset (if any) attached at the place given

@param	AttachName		The name of the attach point (Bone name or socket name) to look for an asset
@return					UObject or NULL if nothing is attached at that location.
```

<a id="sym-1284772"></a>

## FPreviewAssetAttachContainer::ClearAllAttachedObjects

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 112 · prototype

```
void FPreviewAssetAttachContainer::ClearAllAttachedObjects()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316288)

Комментарий исходника

```
Clears all the preview attached objects
```

<a id="sym-1284773"></a>

## FPreviewAssetAttachContainer::Num

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 117 · prototype

```
int32 FPreviewAssetAttachContainer::Num() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316289)

Комментарий исходника

```
Returns the number of attached objects
```

<a id="sym-1284774"></a>

## FPreviewAssetAttachContainer::operator []

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 122 · prototype

```
FPreviewAttachedObjectPair & FPreviewAssetAttachContainer::operator [](int32 i)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316290)

Комментарий исходника

```
operator [] - pipes through to AttachedObjects
```

<a id="sym-1284775"></a>

## FPreviewAssetAttachContainer::operator []

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 127 · prototype

```
const FPreviewAttachedObjectPair & FPreviewAssetAttachContainer::operator [](int32 i) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316291)

Комментарий исходника

```
operator [] - pipes through to AttachedObjects
```

<a id="sym-1284776"></a>

## FPreviewAssetAttachContainer::CreateConstIterator

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 132 · prototype

```
TConstIterator FPreviewAssetAttachContainer::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316292)

Комментарий исходника

```
Const iterator creator for AttachedObjects
```

<a id="sym-1284777"></a>

## FPreviewAssetAttachContainer::CreateIterator

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 137 · prototype

```
TIterator FPreviewAssetAttachContainer::CreateIterator()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316293)

Комментарий исходника

```
Iterator creator for AttachedObjects
```

<a id="sym-1284778"></a>

## FPreviewAssetAttachContainer::RemoveAtSwap

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 142 · prototype

```
void FPreviewAssetAttachContainer::RemoveAtSwap(int32 Index,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316294)

Комментарий исходника

```
RemoveAtSwap passthrough
```

<a id="sym-1284779"></a>

## FPreviewAssetAttachContainer::RemoveAtSwap

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 143 · prototype

```
void FPreviewAssetAttachContainer::RemoveAtSwap(int32 Index,int32 Count,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316295)

<a id="sym-1284780"></a>

## FPreviewAssetAttachContainer::SaveAttachedObjectsFromDeprecatedProperties

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 148 · prototype

```
void FPreviewAssetAttachContainer::SaveAttachedObjectsFromDeprecatedProperties()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316296)

Комментарий исходника

```
Helper function to fix up attached objects after property deprecation
```

<a id="sym-1284781"></a>

## FPreviewAssetAttachContainer::ValidatePreviewAttachedObjects

Source/Runtime/Engine/Classes/Animation/PreviewAssetAttachComponent.h, строка 153 · prototype

```
int32 FPreviewAssetAttachContainer::ValidatePreviewAttachedObjects()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316297)

Комментарий исходника

```
Helper function to remove invalid attached object references
```

<a id="sym-1284782"></a>

## ASkeletalMeshActor::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 26 · prototype

```
void ASkeletalMeshActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316347)

<a id="sym-1284783"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMesh

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 59 · prototype

```
void ASkeletalMeshActor::OnRep_ReplicatedMesh()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316351)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1284784"></a>

## ASkeletalMeshActor::OnRep_ReplicatedPhysAsset

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 62 · prototype

```
void ASkeletalMeshActor::OnRep_ReplicatedPhysAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316352)

<a id="sym-1284785"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMaterial0

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 65 · prototype

```
void ASkeletalMeshActor::OnRep_ReplicatedMaterial0()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316353)

<a id="sym-1284786"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMaterial1

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 68 · prototype

```
void ASkeletalMeshActor::OnRep_ReplicatedMaterial1()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316354)

<a id="sym-1284787"></a>

## ASkeletalMeshActor::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 73 · prototype

```
FString ASkeletalMeshActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316349)

<a id="sym-1284788"></a>

## ASkeletalMeshActor::CheckForErrors

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 79 · prototype

```
void ASkeletalMeshActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316348)

<a id="sym-1284789"></a>

## ASkeletalMeshActor::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 80 · prototype

```
bool ASkeletalMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316355)

<a id="sym-1284790"></a>

## ASkeletalMeshActor::EditorReplacedActor

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 81 · prototype

```
void ASkeletalMeshActor::EditorReplacedActor(AActor * OldActor)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316356)

<a id="sym-1284791"></a>

## ASkeletalMeshActor::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 82 · prototype

```
void ASkeletalMeshActor::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316357)

<a id="sym-1284792"></a>

## ASkeletalMeshActor::PostInitializeComponents

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 84 · prototype

```
void ASkeletalMeshActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316350)

<a id="sym-1284793"></a>

## ASkeletalMeshActor::GetSkeletalMeshComponent

Source/Runtime/Engine/Classes/Animation/SkeletalMeshActor.h, строка 93 · function

```
class:USkeletalMeshComponent * ASkeletalMeshActor::GetSkeletalMeshComponent() const
```

AST · строки 93–93

```
93 Возвращает SkeletalMeshComponent
```

<a id="sym-1284794"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 43 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FAreAllSkeletonsCompatible)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAreAllSkeletonsCompatible). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1284795"></a>

## FSkeletonToMeshLinkup::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 49 · prototype

```
FSkeletonToMeshLinkup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284796"></a>

## FBoneNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 95 · prototype

```
FBoneNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284797"></a>

## FBoneNode::FBoneNode

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 111 · function

```
FBoneNode::FBoneNode()
```

Границы Ctags · строки 111–118

```
117 Пустое тело функции.
```

<a id="sym-1284798"></a>

## FBoneNode::FBoneNode

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 120 · function

```
FBoneNode::FBoneNode(FName InBoneName,int32 InParentIndex)
```

Границы Ctags · строки 120–128

```
127 Пустое тело функции.
```

<a id="sym-1284799"></a>

## FReferencePose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 135 · prototype

```
FReferencePose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284800"></a>

## FBoneReductionSetting::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 161 · prototype

```
FBoneReductionSetting::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284801"></a>

## FBoneReductionSetting::Add

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 166 · function

```
bool FBoneReductionSetting::Add(FName BoneName)
```

AST · строки 166–175

```
168 Если ( BoneName!=NAME_None && !BonesToRemove.Contains(BoneName) )
170   Вызывает BonesToRemove.Add(BoneName)
171   Возвращает true
174 Возвращает false
```

<a id="sym-1284802"></a>

## FBoneReductionSetting::Remove

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 177 · function

```
void FBoneReductionSetting::Remove(FName BoneName)
```

Передаёт управление BonesToRemove.Remove с аргументами BoneName. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает BonesToRemove.Remove(BoneName)
```

<a id="sym-1284803"></a>

## FBoneReductionSetting::Contains

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 182 · function

```
bool FBoneReductionSetting::Contains(FName BoneName)
```

AST · строки 182–185

```
184 Возвращает (BonesToRemove.Contains(BoneName))
```

<a id="sym-1284804"></a>

## FNameMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 191 · prototype

```
FNameMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284805"></a>

## FNameMapping::FNameMapping

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 199 · function

```
FNameMapping::FNameMapping()
```

AST · строки 199–203

```
200 Инициализирует — : NodeName(NAME_None) , BoneName(NAME_None)
202 Пустое тело функции.
```

<a id="sym-1284806"></a>

## FNameMapping::FNameMapping

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 205 · function

```
FNameMapping::FNameMapping(FName InNodeName)
```

AST · строки 205–209

```
206 Инициализирует — : NodeName(InNodeName) , BoneName(NAME_None)
208 Пустое тело функции.
```

<a id="sym-1284807"></a>

## FNameMapping::FNameMapping

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 211 · function

```
FNameMapping::FNameMapping(FName InNodeName,FName InBoneName)
```

AST · строки 211–215

```
212 Инициализирует — : NodeName(InNodeName) , BoneName(InBoneName)
214 Пустое тело функции.
```

<a id="sym-1284808"></a>

## FAnimSlotGroup::FAnimSlotGroup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 233 · function

```
FAnimSlotGroup::FAnimSlotGroup()
```

AST · строки 233–236

```
234 Инициализирует — : GroupName(DefaultGroupName)
235 Пустое тело функции.
```

<a id="sym-1284809"></a>

## FAnimSlotGroup::FAnimSlotGroup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 238 · function

```
FAnimSlotGroup::FAnimSlotGroup(FName InGroupName)
```

AST · строки 238–241

```
239 Инициализирует — : GroupName(InGroupName)
240 Пустое тело функции.
```

<a id="sym-1284810"></a>

## VirtualBoneNameHelpers::AddVirtualBonePrefix

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 248 · prototype

```
FString VirtualBoneNameHelpers::AddVirtualBonePrefix(const FString & InName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316370)

<a id="sym-1284811"></a>

## VirtualBoneNameHelpers::RemoveVirtualBonePrefix

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 249 · prototype

```
FName VirtualBoneNameHelpers::RemoveVirtualBonePrefix(const FString & InName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316371)

<a id="sym-1284812"></a>

## VirtualBoneNameHelpers::CheckVirtualBonePrefix

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 250 · prototype

```
bool VirtualBoneNameHelpers::CheckVirtualBonePrefix(const FString & InName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316372)

<a id="sym-1284813"></a>

## FVirtualBone::FVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 268 · function

```
FVirtualBone::FVirtualBone()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1284814"></a>

## FVirtualBone::FVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 270 · function

```
FVirtualBone::FVirtualBone(FName InSource,FName InTarget,FName InVirtual)
```

AST · строки 270–275

```
271 Инициализирует — : SourceBoneName(InSource) , TargetBoneName(InTarget) , VirtualBoneName(InVirtual)
274 Пустое тело функции.
```

<a id="sym-1284815"></a>

## FVirtualBone::FVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 277 · function

```
FVirtualBone::FVirtualBone(FName InSource,FName InTarget)
```

AST · строки 277–283

```
278 Инициализирует — : SourceBoneName(InSource) , TargetBoneName(InTarget)
281 Объявляет — FString VBNameString = VirtualBoneNameHelpers::AddVirtualBonePrefix(SourceBoneName.ToString() + TEXT("_") + TargetBoneName.ToString());
282 Записывает в VirtualBoneName значение FName(*VBNameString)
```

<a id="sym-1284816"></a>

## USkeleton::ConvertToFReferenceSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 328 · prototype

```
void USkeleton::ConvertToFReferenceSkeleton()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316393)

Комментарий исходника

```
Conversion function. Remove when VER_UE4_REFERENCE_SKELETON_REFACTOR is removed.
```

<a id="sym-1284817"></a>

## USkeleton::PreEditUndo

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 359 · prototype

```
void USkeleton::PreEditUndo()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316391)

<a id="sym-1284818"></a>

## USkeleton::PostEditUndo

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 360 · prototype

```
void USkeleton::PostEditUndo()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316392)

<a id="sym-1284819"></a>

## USkeleton::GetPreviewForwardAxis

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 361 · function

```
EAxis::Type USkeleton::GetPreviewForwardAxis() const
```

AST · строки 361–361

```
361 Возвращает PreviewForwardAxis
```

<a id="sym-1284820"></a>

## USkeleton::BeginDestroy

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 363 · prototype

```
void USkeleton::BeginDestroy()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316384)

<a id="sym-1284821"></a>

## USkeleton::GetReferenceSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 366 · function

```
const FReferenceSkeleton & USkeleton::GetReferenceSkeleton() const
```

Границы Ctags · строки 366–369

```
368 Возвращает ReferenceSkeleton
```

<a id="sym-1284822"></a>

## USkeleton::GetVirtualBones

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 372 · function

```
const TArray<FVirtualBone> & USkeleton::GetVirtualBones() const
```

Границы Ctags · строки 372–372

```
372 Возвращает VirtualBones
```

<a id="sym-1284823"></a>

## USkeleton::GetCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 387 · prototype

```
FCurveMetaData * USkeleton::GetCurveMetaData(FName CurveName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316465)

<a id="sym-1284824"></a>

## USkeleton::GetCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 388 · prototype

```
const FCurveMetaData * USkeleton::GetCurveMetaData(FName CurveName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316466)

<a id="sym-1284825"></a>

## USkeleton::ForEachCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 394 · prototype

```
void USkeleton::ForEachCurveMetaData(TFunctionRef<void (FName,const FCurveMetaData &)> InFunction) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316467)

Комментарий исходника

```
Iterate over all curve metadata entries, calling InFunction on each
@param	InFunction	The function to call
```

<a id="sym-1284826"></a>

## USkeleton::GetNumCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 397 · prototype

```
int32 USkeleton::GetNumCurveMetaData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316468)

Комментарий исходника

```
@return the number of curve metadata entries *
```

<a id="sym-1284827"></a>

## USkeleton::AddCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 405 · prototype

```
bool USkeleton::AddCurveMetaData(FName CurveName,bool bTransact=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316453)

Комментарий исходника

```
Adds a curve metadata entry with the specified name
@param	InCurveName			The name of the curve to find
@param   bTransact           If true record a new transaction
@return true if an entry was added, false if an entry already existed
```

<a id="sym-1284828"></a>

## USkeleton::GetCurveMetaDataNames

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 411 · prototype

```
void USkeleton::GetCurveMetaDataNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316462)

Комментарий исходника

```
Get an array of all curve metadata names
@param	OutNames		The array to receive the metadata names
```

<a id="sym-1284829"></a>

## USkeleton::RenameCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 421 · prototype

```
bool USkeleton::RenameCurveMetaData(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316454)

Комментарий исходника

```
Renames a curve metadata entry. Metadata is preserved, but assigned to a different curve name.
@param OldName	The name of an existing curve entry
@param NewName	The name to change the entry to
@return			true if the rename was successful (the old name was found and the new name didnt collide with an
				existing entry)
```

<a id="sym-1284830"></a>

## USkeleton::RemoveCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 428 · prototype

```
bool USkeleton::RemoveCurveMetaData(FName CurveName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316455)

Комментарий исходника

```
Removes a curve metadata entry for the specified name.
@param CurveName	The name of the curve to remove the metadata for
@return true if the entry was successfully removed (i.e. it existed)
```

<a id="sym-1284831"></a>

## USkeleton::RemoveCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 435 · prototype

```
bool USkeleton::RemoveCurveMetaData(TArrayView<FName> CurveNames)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316456)

Комментарий исходника

```
Removes a group of curve metadata entries for the specified names.
@param CurveNames	The names of the curves to remove the metadata for
@return true if any of the entries were successfully removed (i.e. something changed)
```

<a id="sym-1284832"></a>

## USkeleton::GetCurveMetaDataMaterial

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 442 · prototype

```
bool USkeleton::GetCurveMetaDataMaterial(FName CurveName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316457)

Комментарий исходника

```
Gets the material flag for a curve's metadata
@param	CurveName	The name of the curve to check
@return true if the flag has been set
```

<a id="sym-1284833"></a>

## USkeleton::GetCurveMetaDataMorphTarget

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 449 · prototype

```
bool USkeleton::GetCurveMetaDataMorphTarget(FName CurveName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316458)

Комментарий исходника

```
Gets the morph target flag for a curve's metadata
@param	CurveName	The name of the curve to check
@return true if the flag has been set
```

<a id="sym-1284834"></a>

## USkeleton::SetCurveMetaDataMaterial

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 456 · prototype

```
void USkeleton::SetCurveMetaDataMaterial(FName CurveName,bool bOverrideMaterial)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316459)

Комментарий исходника

```
Set the material flag for a curve's metadata
@param	CurveName			The name of the curve to set
@param	bOverrideMaterial	Whether to set the material flag
```

<a id="sym-1284835"></a>

## USkeleton::SetCurveMetaDataMorphTarget

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 463 · prototype

```
void USkeleton::SetCurveMetaDataMorphTarget(FName CurveName,bool bOverrideMorphTarget)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316460)

Комментарий исходника

```
Set the morph target flag for a curve's metadata
@param	CurveName				The name of the curve to set
@param	bOverrideMorphTarget	Whether to set the morph target flag
```

<a id="sym-1284836"></a>

## USkeleton::AccumulateCurveMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 467 · prototype

```
void USkeleton::AccumulateCurveMetaData(FName CurveName,bool bMaterialSet,bool bMorphtargetSet)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316469)

Комментарий исходника

```
this is called when you know both flags - called by post serialize and import
```

<a id="sym-1284837"></a>

## USkeleton::AddNewVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 469 · prototype

```
bool USkeleton::AddNewVirtualBone(const FName SourceBoneName,const FName TargetBoneName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316470)

<a id="sym-1284838"></a>

## USkeleton::AddNewVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 471 · prototype

```
bool USkeleton::AddNewVirtualBone(const FName SourceBoneName,const FName TargetBoneName,FName & NewVirtualBoneName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316471)

<a id="sym-1284839"></a>

## USkeleton::AddNewNamedVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 473 · prototype

```
bool USkeleton::AddNewNamedVirtualBone(const FName SourceBoneName,const FName TargetBoneName,const FName NewVirtualBoneName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316472)

<a id="sym-1284840"></a>

## USkeleton::RemoveVirtualBones

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 475 · prototype

```
void USkeleton::RemoveVirtualBones(const TArray<FName> & BonesToRemove)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316474)

<a id="sym-1284841"></a>

## USkeleton::RenameVirtualBone

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 477 · prototype

```
void USkeleton::RenameVirtualBone(const FName OriginalBoneName,const FName NewBoneName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316475)

<a id="sym-1284842"></a>

## USkeleton::HandleVirtualBoneChanges

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 479 · prototype

```
void USkeleton::HandleVirtualBoneChanges()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316476)

<a id="sym-1284843"></a>

## USkeleton::GetAnimCurveUidVersion

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 482 · prototype

```
uint16 USkeleton::GetAnimCurveUidVersion() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316461)

Комментарий исходника

```
return version of AnimCurveUidVersion
```

<a id="sym-1284844"></a>

## USkeleton::GetCompatibleSkeletons

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 484 · function

```
const TArray<TSoftObjectPtr<USkeleton>> & USkeleton::GetCompatibleSkeletons() const
```

Границы Ctags · строки 484–484

```
484 Возвращает CompatibleSkeletons
```

<a id="sym-1284845"></a>

## USkeleton::GetUseRetargetModesFromCompatibleSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 486 · prototype

```
bool USkeleton::GetUseRetargetModesFromCompatibleSkeleton() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316491)

<a id="sym-1284846"></a>

## USkeleton::SetUseRetargetModesFromCompatibleSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 487 · prototype

```
void USkeleton::SetUseRetargetModesFromCompatibleSkeleton(bool bUse)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316492)

<a id="sym-1284847"></a>

## USkeleton::GetExistingMarkerNames

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 491 · function

```
const TArray<FName> & USkeleton::GetExistingMarkerNames() const
```

Границы Ctags · строки 491–491

```
491 Возвращает ExistingMarkerNames
```

<a id="sym-1284848"></a>

## USkeleton::RegisterMarkerName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 494 · function

```
void USkeleton::RegisterMarkerName(FName MarkerName)
```

AST · строки 494–494

```
494 Вызывает ExistingMarkerNames.AddUnique(MarkerName)
494 Вызывает ExistingMarkerNames.Sort(FNameLexicalLess())
```

<a id="sym-1284849"></a>

## USkeleton::RemoveMarkerName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 497 · prototype

```
bool USkeleton::RemoveMarkerName(FName MarkerName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316394)

Комментарий исходника

```
Remove a sync marker name
```

<a id="sym-1284850"></a>

## USkeleton::RenameMarkerName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 500 · prototype

```
bool USkeleton::RenameMarkerName(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316395)

Комментарий исходника

```
Rename a sync marker name
```

<a id="sym-1284851"></a>

## USkeleton::RefreshSkeletonMetaData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 515 · prototype

```
void USkeleton::RefreshSkeletonMetaData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316489)

Комментарий исходника

```
Refresh skeleton metadata (updates bone indices for linked bone references)
```

<a id="sym-1284852"></a>

## USkeleton::GetOrCreateCurveMetaDataObject

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 518 · prototype

```
UAnimCurveMetaData * USkeleton::GetOrCreateCurveMetaDataObject()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316490)

Комментарий исходника

```
Returns the UAnimCurveMetaData from this skeleton's AssetUserData, creating one if it doesn't exist
```

<a id="sym-1284853"></a>

## USkeleton::GetBlendProfile

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 530 · prototype

```
UBlendProfile * USkeleton::GetBlendProfile(const FName & InProfileName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316479)

Комментарий исходника

```
Get the specified blend profile by name
```

<a id="sym-1284854"></a>

## USkeleton::CreateNewBlendProfile

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 533 · prototype

```
UBlendProfile * USkeleton::CreateNewBlendProfile(const FName & InProfileName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316480)

Комментарий исходника

```
Create a new blend profile with the specified name
```

<a id="sym-1284855"></a>

## USkeleton::RenameBlendProfile

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 536 · prototype

```
UBlendProfile * USkeleton::RenameBlendProfile(const FName & InProfileName,const FName & InNewProfileName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316481)

Комментарий исходника

```
Rename an existing blend profile with the specified name. Returns the pointer if success, nullptr on failure
```

<a id="sym-1284856"></a>

## USkeleton::BuildSlotToGroupMap

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 551 · prototype

```
void USkeleton::BuildSlotToGroupMap(bool bInRemoveDuplicates=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316439)

<a id="sym-1284857"></a>

## USkeleton::FindAnimSlotGroup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 554 · prototype

```
FAnimSlotGroup * USkeleton::FindAnimSlotGroup(const FName & InGroupName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316440)

<a id="sym-1284858"></a>

## USkeleton::FindAnimSlotGroup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 555 · prototype

```
const FAnimSlotGroup * USkeleton::FindAnimSlotGroup(const FName & InGroupName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316442)

<a id="sym-1284859"></a>

## USkeleton::GetSlotGroups

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 556 · prototype

```
const TArray<FAnimSlotGroup> & USkeleton::GetSlotGroups() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316438)

<a id="sym-1284860"></a>

## USkeleton::ContainsSlotName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 557 · prototype

```
bool USkeleton::ContainsSlotName(const FName & InSlotName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316444)

<a id="sym-1284861"></a>

## USkeleton::RegisterSlotNode

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 560 · prototype

```
bool USkeleton::RegisterSlotNode(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316445)

Комментарий исходника

```
Register a slot name. Return true if a slot was registered, false if it was already registered.
```

<a id="sym-1284862"></a>

## USkeleton::SetSlotGroupName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 562 · prototype

```
void USkeleton::SetSlotGroupName(const FName & InSlotName,const FName & InGroupName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316446)

<a id="sym-1284863"></a>

## USkeleton::AddSlotGroupName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 564 · prototype

```
bool USkeleton::AddSlotGroupName(const FName & InNewGroupName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316447)

Комментарий исходника

```
Returns true if Group is added, false if it already exists
```

<a id="sym-1284864"></a>

## USkeleton::GetSlotGroupName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 565 · prototype

```
FName USkeleton::GetSlotGroupName(const FName & InSlotName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316448)

<a id="sym-1284865"></a>

## USkeleton::RemoveSlotName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 570 · prototype

```
void USkeleton::RemoveSlotName(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316449)

Комментарий исходника

```
Edits/removes slot group data
WARNING: Does not verify that the names aren't used anywhere - if it isn't checked
by the caller the names will be recreated when referencing assets load again.
```

<a id="sym-1284866"></a>

## USkeleton::RemoveSlotGroup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 571 · prototype

```
void USkeleton::RemoveSlotGroup(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316450)

<a id="sym-1284867"></a>

## USkeleton::RenameSlotName

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 572 · prototype

```
void USkeleton::RenameSlotName(const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316452)

<a id="sym-1284868"></a>

## USkeleton::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 585 · prototype

```
void USkeleton::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316478)

Комментарий исходника

```
rig property will be saved separately
```

<a id="sym-1284869"></a>

## USkeleton::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 599 · prototype

```
USkeleton::DECLARE_MULTICAST_DELEGATE(FOnRetargetSourceChangedMulticaster)
```

Явное объявление · строки 599–599

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRetargetSourceChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1284870"></a>

## USkeleton::RegisterOnRetargetSourceChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 606 · function

```
FDelegateHandle USkeleton::RegisterOnRetargetSourceChanged(const FOnRetargetSourceChanged & Delegate)
```

Возвращает результат OnRetargetSourceChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает OnRetargetSourceChanged.Add(Delegate)
```

<a id="sym-1284871"></a>

## USkeleton::GetGuid

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 611 · function

```
const FGuid USkeleton::GetGuid() const
```

AST · строки 611–614

```
613 Возвращает Guid
```

<a id="sym-1284872"></a>

## USkeleton::GetVirtualBoneGuid

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 616 · function

```
FGuid USkeleton::GetVirtualBoneGuid() const
```

AST · строки 616–619

```
618 Возвращает VirtualBoneGuid
```

<a id="sym-1284873"></a>

## USkeleton::UnregisterOnRetargetSourceChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 622 · function

```
void USkeleton::UnregisterOnRetargetSourceChanged(FDelegateHandle Handle)
```

Передаёт управление OnRetargetSourceChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает OnRetargetSourceChanged.Remove(Handle)
```

<a id="sym-1284874"></a>

## USkeleton::CallbackRetargetSourceChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 627 · function

```
void USkeleton::CallbackRetargetSourceChanged()
```

Передаёт управление OnRetargetSourceChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает OnRetargetSourceChanged.Broadcast()
```

<a id="sym-1284875"></a>

## USkeleton::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 647 · prototype

```
USkeletalMesh * USkeleton::GetPreviewMesh(bool bFindIfNotSet=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316415)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-1284876"></a>

## USkeleton::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 648 · prototype

```
USkeletalMesh * USkeleton::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316416)

<a id="sym-1284877"></a>

## USkeleton::SetPreviewMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 649 · prototype

```
void USkeleton::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316417)

<a id="sym-1284878"></a>

## USkeleton::CollectAnimationNotifies

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 657 · prototype

```
void USkeleton::CollectAnimationNotifies(TArray<FName> & OutNotifies) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316421)

Комментарий исходника

```
Collect animation notifies that are referenced in all animations that use this skeleton (uses the asset registry).
@param	OutNotifies		All the notifies that were found
```

<a id="sym-1284879"></a>

## USkeleton::AddNewAnimationNotify

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 660 · prototype

```
void USkeleton::AddNewAnimationNotify(FName NewAnimNotifyName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316422)

Комментарий исходника

```
Adds a new anim notify to the cached AnimationNotifies array.
```

<a id="sym-1284880"></a>

## USkeleton::RemoveAnimationNotify

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 663 · prototype

```
void USkeleton::RemoveAnimationNotify(FName AnimNotifyName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316423)

Комментарий исходника

```
Removes an anim notify from the cached AnimationNotifies array.
```

<a id="sym-1284881"></a>

## USkeleton::RenameAnimationNotify

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 666 · prototype

```
void USkeleton::RenameAnimationNotify(FName OldAnimNotifyName,FName NewAnimNotifyName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316424)

Комментарий исходника

```
Renames an anim notify
```

<a id="sym-1284882"></a>

## USkeleton::GetAssetPreviewMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 668 · prototype

```
USkeletalMesh * USkeleton::GetAssetPreviewMesh(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316426)

<a id="sym-1284883"></a>

## USkeleton::FindCompatibleMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 671 · prototype

```
USkeletalMesh * USkeleton::FindCompatibleMesh() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316425)

Комментарий исходника

```
Find the first compatible mesh for this skeleton
```

<a id="sym-1284884"></a>

## USkeleton::LoadAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 674 · prototype

```
void USkeleton::LoadAdditionalPreviewSkeletalMeshes()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316427)

Комментарий исходника

```
Load any additional meshes we may have
```

<a id="sym-1284885"></a>

## USkeleton::GetAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 677 · prototype

```
UDataAsset * USkeleton::GetAdditionalPreviewSkeletalMeshes() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316428)

Комментарий исходника

```
Get the additional skeletal meshes we use when previewing this skeleton
```

<a id="sym-1284886"></a>

## USkeleton::SetAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 680 · prototype

```
void USkeleton::SetAdditionalPreviewSkeletalMeshes(UDataAsset * InPreviewCollectionAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316429)

Комментарий исходника

```
Set the additional skeletal meshes we use when previewing this skeleton
```

<a id="sym-1284887"></a>

## USkeleton::ValidatePreviewAttachedObjects

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 687 · prototype

```
int32 USkeleton::ValidatePreviewAttachedObjects()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316430)

Комментарий исходника

```
Makes sure all attached objects are valid and removes any that aren't.

@return		NumberOfBrokenAssets
```

<a id="sym-1284888"></a>

## USkeleton::GetChildBones

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 695 · prototype

```
int32 USkeleton::GetChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316420)

Комментарий исходника

```
Get List of Child Bones of the ParentBoneIndex

@param	Parent Bone Index
@param	(out) List of Direct Children
```

<a id="sym-1284889"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 702 · prototype

```
bool USkeleton::IsCompatibleForEditor(const USkeleton * InSkeleton) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316373)

Комментарий исходника

```
Check if animation content authored on the supplied skeleton may be played on this skeleton.
Note that animations may not always be correct if they were not authored on this skeleton, and may require
retargeting or other fixup.
```

<a id="sym-1284890"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 707 · prototype

```
bool USkeleton::IsCompatibleForEditor(const FAssetData & AssetData,const TCHAR * InTag=TEXT ("Skeleton")) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316374)

Комментарий исходника

```
Check if this skeleton is compatible with a given other asset, if that is a skeleton.
```

<a id="sym-1284891"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 712 · prototype

```
bool USkeleton::IsCompatibleForEditor(const FString & SkeletonAssetString) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316375)

Комментарий исходника

```
Check if this skeleton is compatible with another skeleton asset that is identified by the string returned by AssetData(SkeletonPtr).GetExportTextName().
```

<a id="sym-1284892"></a>

## USkeleton::ShouldFilterAsset

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 715 · prototype

```
bool USkeleton::ShouldFilterAsset(const FAssetData & InAssetData,const TCHAR * InTag=TEXT ("Skeleton")) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316376)

Комментарий исходника

```
Wrapper for !IsCompatibleForEditor, used as a convenience function for binding to FOnShouldFilterAsset in asset pickers.
```

<a id="sym-1284893"></a>

## USkeleton::GetCompatibleSkeletonAssets

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 718 · prototype

```
void USkeleton::GetCompatibleSkeletonAssets(TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316377)

Комментарий исходника

```
Get all skeleton assets that are compatible with this skeleton (not just the internal list, but also reciprocally and implicitly compatible skeletons)
```

<a id="sym-1284894"></a>

## USkeleton::GetCompatibleAssets

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 721 · prototype

```
void USkeleton::GetCompatibleAssets(UClass * AssetClass,const TCHAR * InTag,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316378)

Комментарий исходника

```
Get compatible assets given the asset's class and skeleton tag.
```

<a id="sym-1284895"></a>

## USkeleton::DECLARE_EVENT

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 724 · prototype

```
USkeleton::DECLARE_EVENT(USkeleton,FSmartNamesChangedEvent)
```

Явное объявление · строки 724–724

```
Объявляет событие. Аргументы объявления — (USkeleton,FSmartNamesChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1284896"></a>

## USkeleton::AddCompatibleSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 736 · prototype

```
void USkeleton::AddCompatibleSkeleton(const USkeleton * SourceSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316379)

<a id="sym-1284897"></a>

## USkeleton::AddCompatibleSkeletonSoft

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 739 · prototype

```
void USkeleton::AddCompatibleSkeletonSoft(const TSoftObjectPtr<USkeleton> & SourceSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316380)

<a id="sym-1284898"></a>

## USkeleton::RemoveCompatibleSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 741 · prototype

```
void USkeleton::RemoveCompatibleSkeleton(const USkeleton * SourceSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316381)

<a id="sym-1284899"></a>

## USkeleton::RemoveCompatibleSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 742 · prototype

```
void USkeleton::RemoveCompatibleSkeleton(const TSoftObjectPtr<USkeleton> & SourceSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316382)

<a id="sym-1284900"></a>

## USkeleton::IsCompatibleMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 766 · prototype

```
bool USkeleton::IsCompatibleMesh(const USkinnedAsset * InSkinnedAsset,bool bDoParentChainCheck=true) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316397)

Комментарий исходника

```
Verify to see if we can match this skeleton with the provided SkinnedAsset.

Returns true 
	- if bone hierarchy matches (at least needs to have matching parent) 
	- and if parent chain matches - meaning if bone tree has A->B->C and if ref pose has A->C, it will fail
	- and if more than 50 % of bones matches
 
@param	InSkinnedAsset	SkinnedAsset to compare the Skeleton against.
@param   bDoParentChainCheck When true (the default) this method also compares if chains match with the parent. 

@return				true if animation set can play on supplied SkinnedAsset, false if not.
```

<a id="sym-1284901"></a>

## USkeleton::ClearCacheData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 769 · prototype

```
void USkeleton::ClearCacheData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316398)

Комментарий исходника

```
Clears all cache data *
```

<a id="sym-1284902"></a>

## USkeleton::FindOrAddMeshLinkupData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 775 · prototype

```
const FSkeletonToMeshLinkup & USkeleton::FindOrAddMeshLinkupData(const USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316399)

Комментарий исходника

```
Find a mesh linkup table (mapping of skeleton bone tree indices to refpose indices) for a particular SkinnedAsset
If one does not already exist, create it now.
```

<a id="sym-1284903"></a>

## USkeleton::AddMeshLinkupData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 783 · prototype

```
const FSkeletonToMeshLinkup & USkeleton::AddMeshLinkupData(const USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316400)

Комментарий исходника

```
Adds a new Mesh Linkup Table to the map  for a particular SkinnedAsset

@param	InSkinnedAsset	: SkinnedAsset to build look up for
@return	Const ref to the added FSkeletonToMeshLinkup unique ptr
```

<a id="sym-1284904"></a>

## USkeleton::MergeBonesToBoneTree

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 797 · prototype

```
bool USkeleton::MergeBonesToBoneTree(const USkinnedAsset * InSkinnedAsset,const TArray<int32> & RequiredRefBones,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316408)

Комментарий исходника

```
Merge Bones (RequiredBones from InSkinnedAsset) to BoneTrees if not exists

Note that this bonetree can't ever clear up because doing so will corrupt all animation data that was imported based on this
If nothing exists, it will build new bone tree 

@param InSkinnedAsset		: Mesh to build from. 
@param RequiredRefBones		: RequiredBones are subset of list of bones (index to InSkinnedAsset->RefSkeleton)
Most of cases, you don't like to add all bones to skeleton, so you'll have choice of cull out some

@return true if success
```

<a id="sym-1284905"></a>

## USkeleton::MergeAllBonesToBoneTree

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 809 · prototype

```
bool USkeleton::MergeAllBonesToBoneTree(const USkinnedAsset * InSkinnedAsset,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316406)

Комментарий исходника

```
Merge all Bones to BoneTrees if not exists

Note that this bonetree can't ever clear up because doing so will corrupt all animation data that was imported based on this
If nothing exists, it will build new bone tree 

@param InSkinnedAsset		: Mesh to build from. 

@return true if success
```

<a id="sym-1284906"></a>

## USkeleton::RecreateBoneTree

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 820 · prototype

```
bool USkeleton::RecreateBoneTree(USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316405)

Комментарий исходника

```
Merge has failed, then Recreate BoneTree

This will invalidate all animations that were linked before, but this is needed 

@param InSkinnedAsset		: Mesh to build from. 

@return true if success
```

<a id="sym-1284907"></a>

## USkeleton::GetRefLocalPoses

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 828 · prototype

```
const TArray<FTransform> & USkeleton::GetRefLocalPoses(FName RetargetSource=NAME_None) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316410)

Комментарий исходника

```
Get the local-space ref pose for the specified retarget source.
@param	RetargetSource	The name of the retarget source to find
@return the transforms for the retarget source reference pose. If the retarget source is not found, this returns the skeleton's reference pose.
```

<a id="sym-1284908"></a>

## USkeleton::GetRetargetSourceForMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 836 · prototype

```
FName USkeleton::GetRetargetSourceForMesh(USkinnedAsset * InSkinnedAsset) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316411)

Комментарий исходника

```
Find a retarget source for a particular mesh.
@param	InSkinnedAsset	The skinned asset mesh to find a source for
@return NAME_None if a retarget source was not found, or a valid name if it was
```

<a id="sym-1284909"></a>

## USkeleton::GetRetargetSources

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 842 · prototype

```
void USkeleton::GetRetargetSources(TArray<FName> & OutRetargetSources) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316412)

Комментарий исходника

```
Get all the retarget source names for this skeleton.
@param	OutRetargetSources	The retarget source names array to be filled
```

<a id="sym-1284910"></a>

## USkeleton::GetSkeletonBoneIndexFromMeshBoneIndex

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 851 · prototype

```
int32 USkeleton::GetSkeletonBoneIndexFromMeshBoneIndex(const USkinnedAsset * InSkinnedAsset,const int32 MeshBoneIndex)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316413)

Комментарий исходника

```
Get Bone Tree Index from Reference Bone Index
@param	InSkinnedAsset	SkinnedAsset for the ref bone idx
@param	InRefBoneIdx	Reference Bone Index to look for - index of USkinnedAsset.RefSkeleton
@return	Index of BoneTree Index
```

<a id="sym-1284911"></a>

## USkeleton::GetMeshBoneIndexFromSkeletonBoneIndex

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 859 · prototype

```
int32 USkeleton::GetMeshBoneIndexFromSkeletonBoneIndex(const USkinnedAsset * InSkinnedAsset,const int32 SkeletonBoneIndex)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316414)

Комментарий исходника

```
Get Reference Bone Index from Bone Tree Index
@param	InSkinnedAsset	SkinnedAsset for the ref bone idx
@param	InBoneTreeIdx	Bone Tree Index to look for - index of USkeleton.BoneTree
@return	Index of BoneTree Index
```

<a id="sym-1284912"></a>

## USkeleton::GetBoneTranslationRetargetingMode

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 861 · function

```
EBoneTranslationRetargetingMode::Type USkeleton::GetBoneTranslationRetargetingMode(const int32 BoneTreeIdx,bool bDisableRetargeting=false) const
```

AST · строки 861–868

```
863 Если (!bDisableRetargeting && BoneTree.IsValidIndex(BoneTreeIdx))
865   Возвращает BoneTree[BoneTreeIdx].TranslationRetargetingMode
867 Возвращает EBoneTranslationRetargetingMode::Animation
```

<a id="sym-1284913"></a>

## USkeleton::RebuildLinkup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 875 · prototype

```
void USkeleton::RebuildLinkup(const USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316403)

Комментарий исходника

```
Rebuild Look up between SkelMesh to BoneTree - this should only get called when SkelMesh is re-imported or so, where the mapping may be no longer valid

@param	InSkinnedAsset	: SkinnedAsset to build look up for
```

<a id="sym-1284914"></a>

## USkeleton::RemoveLinkup

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 882 · prototype

```
void USkeleton::RemoveLinkup(const USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316401)

Комментарий исходника

```
Remove Link up cache for the SkelMesh

@param	InSkinnedAsset	: SkinnedAsset to remove linkup cache for
```

<a id="sym-1284915"></a>

## USkeleton::SetBoneTranslationRetargetingMode

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 884 · prototype

```
void USkeleton::SetBoneTranslationRetargetingMode(const int32 BoneIndex,EBoneTranslationRetargetingMode::Type NewRetargetingMode,bool bChildrenToo=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316409)

<a id="sym-1284916"></a>

## USkeleton::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 886 · prototype

```
bool USkeleton::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316386)

<a id="sym-1284917"></a>

## USkeleton::PostLoad

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 887 · prototype

```
void USkeleton::PostLoad()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316387)

<a id="sym-1284918"></a>

## USkeleton::PostDuplicate

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 888 · prototype

```
void USkeleton::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316389)

<a id="sym-1284919"></a>

## USkeleton::PostInitProperties

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 889 · prototype

```
void USkeleton::PostInitProperties()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316385)

<a id="sym-1284920"></a>

## USkeleton::Serialize

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 890 · prototype

```
void USkeleton::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316390)

<a id="sym-1284921"></a>

## USkeleton::UpdateReferencePoseFromMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 901 · prototype

```
void USkeleton::UpdateReferencePoseFromMesh(const USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316404)

Комментарий исходника

```
Create RefLocalPoses from InSkinnedAsset. Note InSkinnedAsset cannot be null and this function will assert if it is.

If bClearAll is false, it will overwrite ref pose of bones that are found in InSkelMesh
If bClearAll is true, it will reset all Reference Poses 
Note that this means it will remove transforms of extra bones that might not be found in this InSkinnedAsset

@return true if successful. false if InSkinnedAsset wasn't compatible with the bone hierarchy
```

<a id="sym-1284922"></a>

## USkeleton::UpdateRetargetSource

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 909 · prototype

```
void USkeleton::UpdateRetargetSource(const FName InName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316418)

Комментарий исходника

```
Update Retarget Source with given name

@param Name	Name of pose to update
```

<a id="sym-1284923"></a>

## USkeleton::DoesParentChainMatch

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 923 · prototype

```
bool USkeleton::DoesParentChainMatch(int32 StartBoneTreeIndex,const USkinnedAsset * InSkinnedAsset) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316396)

Комментарий исходника

```
Check if Parent Chain Matches between BoneTree, and SkinnedAsset 
Meaning if BoneTree has A->B->C (top to bottom) and if SkinnedAsset has A->C
It will fail since it's missing B
We ensure this chain matches to play animation properly

@param StartBoneIndex	: BoneTreeIndex to start from in BoneTree 
@param InSkinnedAsset	: InSkinnedAsset to compare

@return true if matches till root. false if not.
```

<a id="sym-1284924"></a>

## USkeleton::BuildLinkupData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 931 · prototype

```
void USkeleton::BuildLinkupData(const USkinnedAsset * InSkinnedAsset,FSkeletonToMeshLinkup & NewMeshLinkup)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316402)

Комментарий исходника

```
Build Look up between SkinnedAsset to BoneTree

@param	InSkinnedAsset			: SkinnedAsset to build look up for
@param	FSkeletonToMeshLinkup	: Out mesh linkup data
```

<a id="sym-1284925"></a>

## USkeleton::RefreshAllRetargetSources

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 937 · prototype

```
void USkeleton::RefreshAllRetargetSources()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316419)

Комментарий исходника

```
Refresh All Retarget Sources
```

<a id="sym-1284926"></a>

## USkeleton::CreateReferenceSkeletonFromMesh

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 947 · prototype

```
bool USkeleton::CreateReferenceSkeletonFromMesh(const USkinnedAsset * InSkinnedAsset,const TArray<int32> & RequiredRefBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316407)

Комментарий исходника

```
Create Reference Skeleton From the given Mesh 

@param InSkinnedAsset	SkinnedAsset that this Skeleton is based on
@param RequiredRefBones	List of required bones to create skeleton from

@return true if successful
```

<a id="sym-1284927"></a>

## USkeleton::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 950 · prototype

```
USkeleton::DECLARE_TS_MULTICAST_DELEGATE(FOnSkeletonHierarchyChangedMulticaster)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1284928"></a>

## USkeleton::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 953 · prototype

```
USkeleton::DECLARE_TS_MULTICAST_DELEGATE(FOnReferenceSkeletonChangedMulticaster)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1284929"></a>

## USkeleton::HandleSkeletonHierarchyChange

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 957 · prototype

```
void USkeleton::HandleSkeletonHierarchyChange(bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316432)

Комментарий исходника

```
Call this when the skeleton has changed to fix dependent assets
```

<a id="sym-1284930"></a>

## USkeleton::HandleReferenceSkeletonChange

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 960 · prototype

```
void USkeleton::HandleReferenceSkeletonChange() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316433)

Комментарий исходника

```
Call this when the reference skeleton has changed to fix dependent assets
```

<a id="sym-1284931"></a>

## USkeleton::RegisterOnSkeletonHierarchyChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 967 · prototype

```
void USkeleton::RegisterOnSkeletonHierarchyChanged(const FOnSkeletonHierarchyChanged & Delegate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316434)

Комментарий исходника

```
Registers a delegate to be called after the skeleton hierarchy has changed
```

<a id="sym-1284932"></a>

## USkeleton::UnregisterOnSkeletonHierarchyChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 968 · prototype

```
void USkeleton::UnregisterOnSkeletonHierarchyChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316435)

<a id="sym-1284933"></a>

## USkeleton::RegisterOnReferenceSkeletonChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 971 · prototype

```
void USkeleton::RegisterOnReferenceSkeletonChanged(const FOnReferenceSkeletonChanged & Delegate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316436)

Комментарий исходника

```
Registers a delegate to be called after the reference skeleton has changed
```

<a id="sym-1284934"></a>

## USkeleton::UnregisterOnReferenceSkeletonChanged

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 972 · prototype

```
void USkeleton::UnregisterOnReferenceSkeletonChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316437)

<a id="sym-1284935"></a>

## USkeleton::RemoveBonesFromSkeleton

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 975 · prototype

```
void USkeleton::RemoveBonesFromSkeleton(const TArray<FName> & BonesToRemove,bool bRemoveChildBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316431)

Комментарий исходника

```
Removes the supplied bones from the skeleton
```

<a id="sym-1284936"></a>

## USkeleton::FindSocketAndIndex

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 999 · prototype

```
USkeletalMeshSocket * USkeleton::FindSocketAndIndex(FName InSocketName,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316483)

<a id="sym-1284937"></a>

## USkeleton::FindSocket

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1000 · prototype

```
USkeletalMeshSocket * USkeleton::FindSocket(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316482)

<a id="sym-1284938"></a>

## USkeleton::RegenerateGuid

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1004 · prototype

```
void USkeleton::RegenerateGuid()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316463)

Комментарий исходника

```
Regenerate new Guid
```

<a id="sym-1284939"></a>

## USkeleton::RegenerateVirtualBoneGuid

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1005 · prototype

```
void USkeleton::RegenerateVirtualBoneGuid()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316464)

<a id="sym-1284940"></a>

## USkeleton::HandlePackageReloaded

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1008 · prototype

```
void USkeleton::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316488)

Комментарий исходника

```
Handle skeletons being reloaded via the content browser
```

<a id="sym-1284941"></a>

## USkeleton::AddAssetUserData

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1012 · prototype

```
void USkeleton::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316484)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1284942"></a>

## USkeleton::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1013 · prototype

```
void USkeleton::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316486)

<a id="sym-1284943"></a>

## USkeleton::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1014 · prototype

```
UAssetUserData * USkeleton::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316485)

<a id="sym-1284944"></a>

## USkeleton::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Animation/Skeleton.h, строка 1015 · prototype

```
const TArray<UAssetUserData * > * USkeleton::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316487)

<a id="sym-1284945"></a>

## FSmartNameMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 27 · prototype

```
FSmartNameMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284946"></a>

## FSmartNameMapping::FSmartNameMapping

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 29 · prototype

```
FSmartNameMapping::FSmartNameMapping()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316535)

<a id="sym-1284947"></a>

## FSmartNameMapping::~FSmartNameMapping

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 32 · prototype

```
FSmartNameMapping::~FSmartNameMapping()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284948"></a>

## FSmartNameMapping::FSmartNameMapping

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 33 · prototype

```
FSmartNameMapping::FSmartNameMapping(const FSmartNameMapping &)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284949"></a>

## FSmartNameMapping::FSmartNameMapping

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 34 · prototype

```
FSmartNameMapping::FSmartNameMapping(FSmartNameMapping &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284950"></a>

## FSmartNameMapping::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 35 · prototype

```
FSmartNameMapping & FSmartNameMapping::operator =(const FSmartNameMapping &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284951"></a>

## FSmartNameMapping::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 36 · prototype

```
FSmartNameMapping & FSmartNameMapping::operator =(FSmartNameMapping &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284952"></a>

## FSmartNameMapping::Serialize

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 39 · prototype

```
void FSmartNameMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316536)

<a id="sym-1284953"></a>

## FSmartNameMappingIterator::FSmartNameMappingIterator

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 63 · prototype

```
FSmartNameMappingIterator::FSmartNameMappingIterator()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284954"></a>

## FSmartNameMappingIterator::~FSmartNameMappingIterator

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 64 · prototype

```
FSmartNameMappingIterator::~FSmartNameMappingIterator()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284955"></a>

## FSmartNameMappingIterator::FSmartNameMappingIterator

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 65 · prototype

```
FSmartNameMappingIterator::FSmartNameMappingIterator(const FSmartNameMappingIterator &)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284956"></a>

## FSmartNameMappingIterator::FSmartNameMappingIterator

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 66 · prototype

```
FSmartNameMappingIterator::FSmartNameMappingIterator(FSmartNameMappingIterator &&)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284957"></a>

## FSmartNameMappingIterator::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 67 · prototype

```
FSmartNameMappingIterator & FSmartNameMappingIterator::operator =(const FSmartNameMappingIterator &)
```

Явное объявление · строки 67–67

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284958"></a>

## FSmartNameMappingIterator::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 68 · prototype

```
FSmartNameMappingIterator & FSmartNameMappingIterator::operator =(FSmartNameMappingIterator &&)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284959"></a>

## FSmartNameMappingIterator::FSmartNameMappingIterator

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 72 · function

```
FSmartNameMappingIterator::FSmartNameMappingIterator(const FSmartNameMapping * InMapping,SmartName::UID_Type InIndex)
```

AST · строки 72–74

```
72 Инициализирует — : Mapping(InMapping), Index(InIndex)
74 Пустое тело функции.
```

<a id="sym-1284960"></a>

## FSmartNameContainer::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 84 · prototype

```
FSmartNameContainer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284961"></a>

## FSmartNameContainer::FSmartNameContainer

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 87 · prototype

```
FSmartNameContainer::FSmartNameContainer()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284962"></a>

## FSmartNameContainer::~FSmartNameContainer

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 88 · prototype

```
FSmartNameContainer::~FSmartNameContainer()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284963"></a>

## FSmartNameContainer::FSmartNameContainer

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 89 · prototype

```
FSmartNameContainer::FSmartNameContainer(const FSmartNameContainer &)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284964"></a>

## FSmartNameContainer::FSmartNameContainer

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 90 · prototype

```
FSmartNameContainer::FSmartNameContainer(FSmartNameContainer &&)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284965"></a>

## FSmartNameContainer::Serialize

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 92 · prototype

```
void FSmartNameContainer::Serialize(FArchive & Ar,bool bIsTemplate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316540)

<a id="sym-1284966"></a>

## FSmartNameContainer::GetContainerInternal

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 99 · prototype

```
FSmartNameMapping * FSmartNameContainer::GetContainerInternal(const FName & ContainerName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316538)

<a id="sym-1284967"></a>

## FSmartNameContainer::GetContainerInternal

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 100 · prototype

```
const FSmartNameMapping * FSmartNameContainer::GetContainerInternal(const FName & ContainerName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316539)

<a id="sym-1284968"></a>

## FSmartName::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 125 · prototype

```
FSmartName::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284969"></a>

## FSmartName::~FSmartName

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 128 · prototype

```
FSmartName::~FSmartName()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284970"></a>

## FSmartName::FSmartName

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 129 · prototype

```
FSmartName::FSmartName(const FSmartName &)
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284971"></a>

## FSmartName::FSmartName

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 130 · prototype

```
FSmartName::FSmartName(FSmartName &&)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1284972"></a>

## FSmartName::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 131 · prototype

```
FSmartName & FSmartName::operator =(const FSmartName &)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284973"></a>

## FSmartName::operator =

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 132 · prototype

```
FSmartName & FSmartName::operator =(FSmartName &&)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1284974"></a>

## FSmartName::FSmartName

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 141 · function

```
FSmartName::FSmartName()
```

AST · строки 141–144

```
142 Инициализирует — : DisplayName(NAME_None) , UID(SmartName::MaxUID)
144 Пустое тело функции.
```

<a id="sym-1284975"></a>

## FSmartName::operator ==

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 146 · function

```
bool FSmartName::operator ==(FSmartName const & Other) const
```

AST · строки 146–149

```
148 Возвращает (DisplayName == Other.DisplayName && UID == Other.UID)
```

<a id="sym-1284976"></a>

## FSmartName::operator !=

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 151 · function

```
bool FSmartName::operator !=(const FSmartName & Other) const
```

AST · строки 151–154

```
153 Возвращает !(*this == Other)
```

<a id="sym-1284977"></a>

## FSmartName::Serialize

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 156 · prototype

```
bool FSmartName::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316541)

<a id="sym-1284978"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/SmartName.h, строка 158 · function

```
FArchive & operator <<(FArchive & Ar,FSmartName & P)
```

Границы Ctags · строки 158–162

```
160 Вызывает P.Serialize(Ar)
161 Возвращает Ar
```

<a id="sym-1284979"></a>

## FTimeStretchCurveMarker::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 23 · prototype

```
FTimeStretchCurveMarker::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284980"></a>

## FTimeStretchCurveMarker::FTimeStretchCurveMarker

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 31 · function

```
FTimeStretchCurveMarker::FTimeStretchCurveMarker()
```

AST · строки 31–37

```
32 Инициализирует — : Alpha(0.f)
34 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_Original] значение 0.0f
35 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение 0.0f
36 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение 0.0f
```

<a id="sym-1284981"></a>

## FTimeStretchCurveMarker::FTimeStretchCurveMarker

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 39 · function

```
FTimeStretchCurveMarker::FTimeStretchCurveMarker(float InT_Original,float InAlpha)
```

AST · строки 39–45

```
40 Инициализирует — : Alpha(InAlpha)
42 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_Original] значение InT_Original
43 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение 0.0f
44 Записывает в Time[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение 0.0f
```

<a id="sym-1284982"></a>

## FTimeStretchCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 198 · prototype

```
FTimeStretchCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284983"></a>

## FTimeStretchCurve::FTimeStretchCurve

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 203 · function

```
FTimeStretchCurve::FTimeStretchCurve()
```

AST · строки 203–210

```
204 Инициализирует — : SamplingRate(60.f) , CurveValueMinPrecision(0.01f)
207 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_Original] значение 0.0f
208 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение 0.0f
209 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение 0.0f
```

<a id="sym-1284984"></a>

## FTimeStretchCurve::IsValid

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 212 · prototype

```
bool FTimeStretchCurve::IsValid() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316542)

<a id="sym-1284985"></a>

## FTimeStretchCurve::Reset

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 213 · prototype

```
void FTimeStretchCurve::Reset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316543)

<a id="sym-1284986"></a>

## FTimeStretchCurve::BakeFromFloatCurve

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 214 · prototype

```
void FTimeStretchCurve::BakeFromFloatCurve(const FFloatCurve & TimeStretchCurve,float InSequenceLength)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316544)

<a id="sym-1284987"></a>

## FTimeStretchCurveInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 245 · prototype

```
FTimeStretchCurveInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1284988"></a>

## FTimeStretchCurveInstance::FTimeStretchCurveInstance

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 248 · function

```
FTimeStretchCurveInstance::FTimeStretchCurveInstance()
```

AST · строки 248–250

```
249 Инициализирует — : bHasValidData(false)
250 Пустое тело функции.
```

<a id="sym-1284989"></a>

## FTimeStretchCurveInstance::InitializeFromPlayRate

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 252 · prototype

```
void FTimeStretchCurveInstance::InitializeFromPlayRate(float InPlayRate,const FTimeStretchCurve & TimeStretchCurve)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316545)

<a id="sym-1284990"></a>

## FTimeStretchCurveInstance::HasValidData

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 253 · function

```
bool FTimeStretchCurveInstance::HasValidData() const
```

AST · строки 253–253

```
253 Возвращает bHasValidData
```

<a id="sym-1284991"></a>

## FTimeStretchCurveInstance::UpdateMarkerIndexForPosition

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 259 · prototype

```
void FTimeStretchCurveInstance::UpdateMarkerIndexForPosition(int32 & InOutMarkerIndex,float InPosition,const TArray<float> & InMarkerPositions) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316546)

Комментарий исходника

```
Updates InOutMarkerIndex as needed based on 'InPosition' in 'InMarkerPositions'
So that InOutMarkerIndex satisfies 'IsValidMarkerForPosition'
```

<a id="sym-1284992"></a>

## FTimeStretchCurveInstance::IsValidMarkerForPosition

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 262 · prototype

```
bool FTimeStretchCurveInstance::IsValidMarkerForPosition(int32 InMarkerIndex,float InPosition,const TArray<float> & InMarkerPositions) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316547)

Комментарий исходника

```
Validates that the supplied marker index correctly bookends supplied position.
```

<a id="sym-1284993"></a>

## FTimeStretchCurveInstance::AreValidMarkerBookendsForPosition

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 265 · prototype

```
bool FTimeStretchCurveInstance::AreValidMarkerBookendsForPosition(float InPosition,float InP_CurrMarker,float InP_NextMarker) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316548)

Комментарий исходника

```
Validates that the supplied marker positions bookend supplied position.
```

<a id="sym-1284994"></a>

## FTimeStretchCurveInstance::BinarySearchMarkerIndex

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 271 · prototype

```
int32 FTimeStretchCurveInstance::BinarySearchMarkerIndex(float InPosition,const TArray<float> & InMarkerPositions) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316549)

Комментарий исходника

```
Find marker index that bookends supplied position, using supplied markers,
doing a binary search to find match. Most steps taken are Log2(N).
```

<a id="sym-1284995"></a>

## FTimeStretchCurveInstance::Convert_P_Original_To_Target

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 278 · prototype

```
float FTimeStretchCurveInstance::Convert_P_Original_To_Target(int32 InMarkerIndex,float In_P_Original) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316550)

Комментарий исходника

```
Converts a Position from Original Space to Target Space.
This requires a Marker Index that satisfies 'IsValidMarkerForPosition'
for the supplied position.
```

<a id="sym-1284996"></a>

## FTimeStretchCurveInstance::Convert_P_Target_To_Original

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 285 · prototype

```
float FTimeStretchCurveInstance::Convert_P_Target_To_Original(int32 InMarkerIndex,float In_P_Target) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316551)

Комментарий исходника

```
Converts a Position from Target Space to Original Space.
This requires a Marker Index that satisfies 'IsValidMarkerForPosition'
for the supplied position.
```

<a id="sym-1284997"></a>

## FTimeStretchCurveInstance::Clamp_P_Target

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 288 · prototype

```
float FTimeStretchCurveInstance::Clamp_P_Target(float In_P_Target) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316552)

Комментарий исходника

```
Make sure In_P_Target stays in valid marker range.
```

<a id="sym-1284998"></a>

## FTimeStretchCurveInstance::GetMarkers_Original

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 291 · function

```
const TArray<float> & FTimeStretchCurveInstance::GetMarkers_Original() const
```

Границы Ctags · строки 291–291

```
291 Возвращает P_Marker_Original
```

<a id="sym-1284999"></a>

## FTimeStretchCurveInstance::GetMarkers_Target

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 294 · function

```
const TArray<float> & FTimeStretchCurveInstance::GetMarkers_Target() const
```

Границы Ctags · строки 294–294

```
294 Возвращает P_Marker_Target
```

<a id="sym-1285000"></a>

## FTimeStretchCurveInstance::Get_T_Original

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 297 · function

```
float FTimeStretchCurveInstance::Get_T_Original() const
```

AST · строки 297–297

```
297 Возвращает T_Original
```

