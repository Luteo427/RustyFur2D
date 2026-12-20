# Записи 87001–88000

[По модулям](README.md) · [Предыдущий том](symbols-0087.md) · [Следующий том](symbols-0089.md)

<a id="sym-87001"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 42 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractPose(float Time,FCompactPose & OutPose) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85750)

Комментарий исходника

```
Extracts pose for this asset at a given Time
```

<a id="sym-87002"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 43 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractPose(float Time,FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85751)

<a id="sym-87003"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 47 · prototype

```
FTransform UE::PoseSearch::FAnimationAssetSampler::ExtractRootTransform(float Time) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85752)

Комментарий исходника

```
Extracts root transform at the given time, using the extremities of the sequence to extrapolate beyond the
sequence limits when Time is less than zero or greater than the sequence length.
```

<a id="sym-87004"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 50 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyContext(float Time,FAnimNotifyContext & PreAllocatedNotifyContext) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85754)

Комментарий исходника

```
Populates FAnimNotifyContext from the animation asset at Time
```

<a id="sym-87005"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyStates

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 52 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyStates(float Time,FAnimNotifyContext & PreAllocatedNotifyContext,const TFunction<bool (UAnimNotifyState *)> & ProcessAnimNotifyState) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85755)

Комментарий исходника

```
Extracts notify states present in the animation asset at Time
```

<a id="sym-87006"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 54 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyEvents(float Time,FAnimNotifyContext & PreAllocatedNotifyContext,const TFunction<bool (const FAnimNotifyEvent *)> & ProcessAnimNotifyEvent) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85756)

Комментарий исходника

```
Extracts notify events present in the animation asset at Time
```

<a id="sym-87007"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetAllAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 56 · prototype

```
TConstArrayView<FAnimNotifyEvent> UE::PoseSearch::FAnimationAssetSampler::GetAllAnimNotifyEvents() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85757)

<a id="sym-87008"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 58 · prototype

```
const UAnimationAsset * UE::PoseSearch::FAnimationAssetSampler::GetAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85743)

<a id="sym-87009"></a>

## UE::PoseSearch::FAnimationAssetSampler::Process

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 60 · prototype

```
void UE::PoseSearch::FAnimationAssetSampler::Process()
```

[Разбор связанной реализации](symbols-0086.md#sym-85753)

<a id="sym-87010"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 62 · prototype

```
float UE::PoseSearch::FAnimationAssetSampler::GetPlayLength(const UAnimationAsset * AnimAsset,const FVector & BlendParameters=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0086.md#sym-85741)

<a id="sym-87011"></a>

## UE::PoseSearch::FAnimationAssetSampler::WrapOrClampTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 63 · prototype

```
float UE::PoseSearch::FAnimationAssetSampler::WrapOrClampTime(float Time,float PlayLength,bool bLoopable)
```

[Разбор связанной реализации](symbols-0086.md#sym-85742)

<a id="sym-87012"></a>

## UE::PoseSearch::FAnimationAssetSampler::SetRootTransformOrigin

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 65 · function

```
void UE::PoseSearch::FAnimationAssetSampler::SetRootTransformOrigin(const FTransform & InRootTransformOrigin)
```

Выполняет присваивание RootTransformOrigin из InRootTransformOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в RootTransformOrigin значение InRootTransformOrigin
```

<a id="sym-87013"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetRootTransformOrigin

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSampler.h, строка 66 · function

```
const FTransform & UE::PoseSearch::FAnimationAssetSampler::GetRootTransformOrigin() const
```

Границы Ctags · строки 66–66

```
66 Возвращает RootTransformOrigin
```

<a id="sym-87014"></a>

## FPoseSearchAssetSamplerPose::FPoseSearchAssetSamplerPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 48 · prototype

```
FPoseSearchAssetSamplerPose::FPoseSearchAssetSamplerPose()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87015"></a>

## FPoseSearchAssetSamplerPose::FPoseSearchAssetSamplerPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 50 · function

```
FPoseSearchAssetSamplerPose::FPoseSearchAssetSamplerPose(const FPoseSearchAssetSamplerPose & Other)
```

AST · строки 50–59

```
51 Инициализирует — : RootTransform(Other.RootTransform) , BoneContainer(Other.BoneContainer) , Pose(Other.Pose) , Curve(Other.Curve) , ComponentSpacePose(Other.ComponentSpacePose)
57 Вызывает Pose.SetBoneContainer(&BoneContainer)
58 Вызывает const_cast<FCompactHeapPose&>(ComponentSpacePose.GetPose()).SetBoneContainer(&BoneContainer)
```

<a id="sym-87016"></a>

## FPoseSearchAssetSamplerPose::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 61 · function

```
FPoseSearchAssetSamplerPose & FPoseSearchAssetSamplerPose::operator =(const FPoseSearchAssetSamplerPose & Other)
```

Границы Ctags · строки 61–69

```
63 Если (this != &Other)
65   Вызывает this->~FPoseSearchAssetSamplerPose()
66   Операция — new(this) FPoseSearchAssetSamplerPose(Other)
68 Возвращает *this
```

<a id="sym-87017"></a>

## UPoseSearchAssetSamplerLibrary::SamplePose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 96 · prototype

```
UE_API FPoseSearchAssetSamplerPose UPoseSearchAssetSamplerLibrary::SamplePose(const FPoseSearchAssetSamplerInput Input,const UAnimInstance * AnimInstance=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85758)

<a id="sym-87018"></a>

## UPoseSearchAssetSamplerLibrary::SamplePose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 98 · prototype

```
UE_API FPoseSearchAssetSamplerPose UPoseSearchAssetSamplerLibrary::SamplePose(const FBoneContainer & BoneContainer,const FPoseSearchAssetSamplerInput Input)
```

[Разбор связанной реализации](symbols-0086.md#sym-85759)

<a id="sym-87019"></a>

## UPoseSearchAssetSamplerLibrary::GetTransformByName

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 101 · prototype

```
UE_API FTransform UPoseSearchAssetSamplerLibrary::GetTransformByName(FPoseSearchAssetSamplerPose & AssetSamplerPose,FName BoneName,EPoseSearchAssetSamplerSpace Space=EPoseSearchAssetSamplerSpace::World)
```

[Разбор связанной реализации](symbols-0086.md#sym-85761)

<a id="sym-87020"></a>

## UPoseSearchAssetSamplerLibrary::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 103 · prototype

```
UE_API FTransform UPoseSearchAssetSamplerLibrary::GetTransform(FPoseSearchAssetSamplerPose & AssetSamplerPose,FCompactPoseBoneIndex CompactPoseBoneIndex=FCompactPoseBoneIndex (INDEX_NONE),EPoseSearchAssetSamplerSpace Space=EPoseSearchAssetSamplerSpace::World)
```

[Разбор связанной реализации](symbols-0086.md#sym-85760)

<a id="sym-87021"></a>

## UPoseSearchAssetSamplerLibrary::Draw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 107 · prototype

```
UE_API void UPoseSearchAssetSamplerLibrary::Draw(const UAnimInstance * AnimInstance,FPoseSearchAssetSamplerPose & AssetSamplerPose)
```

[Разбор связанной реализации](symbols-0086.md#sym-85762)

Комментарий исходника

```
@todo: it'd be nice if it was threadsafe...
```

<a id="sym-87022"></a>

## UPoseSearchAssetSamplerLibrary::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 110 · function

```
FTransform UPoseSearchAssetSamplerLibrary::GetTransform(FComponentSpacePoseType & ComponentSpacePose,const FTransform & RootTransform,FCompactPoseBoneIndex CompactPoseBoneIndex=FCompactPoseBoneIndex (INDEX_NONE),EPoseSearchAssetSamplerSpace Space=EPoseSearchAssetSamplerSpace::World)
```

AST · строки 110–147

```
112 Если (!ComponentSpacePose.GetPose().IsValid())
114   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransform invalid Pose")
115   Возвращает FTransform::Identity
118 Если (CompactPoseBoneIndex.GetInt() == INDEX_NONE)
120   Если (Space != EPoseSearchAssetSamplerSpace::World)
122     Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransform invalid Space %ls to get the RootTransform. Expected space: %ls", *UEnum::GetDisplayValueAsText(Space).ToString(), *UEnum::GetDisplayValueAsText(EPoseSearchAssetSamplerSpace::World).ToString())
124   Возвращает RootTransform
127 Если (!ComponentSpacePose.GetPose().IsValidIndex(CompactPoseBoneIndex))
129   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransform invalid CompactPoseBoneIndex %d", CompactPoseBoneIndex.GetInt())
130   Возвращает FTransform::Identity
133 Выбор ветви — switch (Space)
135   Ветка EPoseSearchAssetSamplerSpace::Local
136     Возвращает ComponentSpacePose.GetPose()[CompactPoseBoneIndex]
138   Ветка EPoseSearchAssetSamplerSpace::Component
139     Возвращает ComponentSpacePose.GetComponentSpaceTransform(CompactPoseBoneIndex)
141   Ветка EPoseSearchAssetSamplerSpace::World
142     Возвращает ComponentSpacePose.GetComponentSpaceTransform(CompactPoseBoneIndex) * RootTransform
145 Вызывает checkNoEntry()
146 Возвращает FTransform::Identity
```

<a id="sym-87023"></a>

## UPoseSearchAssetSamplerLibrary::Draw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 151 · function

```
void UPoseSearchAssetSamplerLibrary::Draw(const UWorld * World,FComponentSpacePoseType & ComponentSpacePose,const FTransform & RootTransform,const FColor Color=FColor::Red,float DebugDrawSamplerRootAxisLength=20.f,float DebugDrawSamplerSize=6.f)
```

AST · строки 151–169

```
153 Если (World)
155   Если (DebugDrawSamplerRootAxisLength > 0.f)
157     Объявляет — const FTransform AxisWorldTransform = GetTransform(ComponentSpacePose, RootTransform);
158     Вызывает DrawDebugLine(World, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::X) * DebugDrawSamplerRootAxisLength, FColor::Red, false, 0.f, SDPG_Foreground)
159     Вызывает DrawDebugLine(World, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Y) * DebugDrawSamplerRootAxisLength, FColor::Green, false, 0.f, SDPG_Foreground)
160     Вызывает DrawDebugLine(World, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Z) * DebugDrawSamplerRootAxisLength, FColor::Blue, false, 0.f, SDPG_Foreground)
163   Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentSpacePose.GetPose().GetNumBones(); ++BoneIndex)
165     Объявляет — const FTransform BoneWorldTransform = GetTransform(ComponentSpacePose, RootTransform, FCompactPoseBoneIndex(BoneIndex), EPoseSearchAssetSamplerSpace::World);
166     Вызывает DrawDebugPoint(World, BoneWorldTransform.GetTranslation(), DebugDrawSamplerSize, Color, false, 0.f, SDPG_Foreground)
```

<a id="sym-87024"></a>

## UPoseSearchAssetSamplerLibrary::VLogDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 174 · function

```
void UPoseSearchAssetSamplerLibrary::VLogDraw(const UObject * VLogContext,FComponentSpacePoseType & ComponentSpacePose,const FTransform & RootTransform,const TCHAR * VLogName,const FColor Color=FColor::Red,float DebugDrawSamplerRootAxisLength=20.f)
```

AST · строки 174–199

```
176 Вызывает check(IsInGameThread())
178 Вызывает check(VLogName)
179 Если (VLogContext)
181   Если (DebugDrawSamplerRootAxisLength > 0.f)
183     Объявляет — const FTransform AxisWorldTransform = GetTransform(ComponentSpacePose, RootTransform);
184     Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::X) * DebugDrawSamplerRootAxisLength, FColor::Red, TEXT(""))
185     Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Y) * DebugDrawSamplerRootAxisLength, FColor::Green, TEXT(""))
186     Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Z) * DebugDrawSamplerRootAxisLength, FColor::Blue, TEXT(""))
189   Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentSpacePose.GetPose().GetNumBones(); ++BoneIndex)
191     Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex(BoneIndex);
192     Объявляет — const FCompactPoseBoneIndex ParentCompactPoseBoneIndex = ComponentSpacePose.GetPose().GetParentBoneIndex(CompactPoseBoneIndex);
194     Объявляет — const FTransform BoneWorldTransform = GetTransform(ComponentSpacePose, RootTransform, CompactPoseBoneIndex, EPoseSearchAssetSamplerSpace::World);
195     Объявляет — const FTransform ParentBoneWorldTransform = GetTransform(ComponentSpacePose, RootTransform, ParentCompactPoseBoneIndex, EPoseSearchAssetSamplerSpace::World);
196     Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, BoneWorldTransform.GetTranslation(), ParentBoneWorldTransform.GetTranslation(), Color, TEXT(""))
```

<a id="sym-87025"></a>

## UPoseSearchAssetSamplerLibrary::VLogDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchAssetSamplerLibrary.h, строка 201 · prototype

```
UE_API void UPoseSearchAssetSamplerLibrary::VLogDraw(const UObject * VLogContext,const USkeletalMeshComponent * Mesh,const TCHAR * VLogName,const FColor Color=FColor::Red,float DebugDrawSamplerRootAxisLength=20.f)
```

[Разбор связанной реализации](symbols-0086.md#sym-85763)

<a id="sym-87026"></a>

## FPoseSearchConstraint::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchConstraints.h, строка 24 · prototype

```
void FPoseSearchConstraint::Initialize(const UAnimNotifyState_PoseSearchConstraint * ConstraintNotifyState)
```

[Разбор связанной реализации](symbols-0086.md#sym-85764)

<a id="sym-87027"></a>

## FPoseSearchConstraint::GetSocketTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchConstraints.h, строка 25 · prototype

```
const FTransform * FPoseSearchConstraint::GetSocketTransform(UE::PoseSearch::FRole Role,FName SocketName) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85765)

<a id="sym-87028"></a>

## FPoseSearchConstraint::HasTheSameRoledSockets

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchConstraints.h, строка 28 · function

```
bool FPoseSearchConstraint::HasTheSameRoledSockets(const T & Other) const
```

AST · строки 28–43

```
31 Если (FromSocketRole == Other.FromSocketRole && FromSocketName == Other.FromSocketName && ToSocketRole == Other.ToSocketRole && ToSocketName == Other.ToSocketName)
33   Возвращает true
37 Если (FromSocketRole == Other.ToSocketRole && FromSocketName == Other.ToSocketName && ToSocketRole == Other.FromSocketRole && ToSocketName == Other.FromSocketName)
39   Возвращает true
42 Возвращает false
```

<a id="sym-87029"></a>

## UE::PoseSearch::FStackAssetSet::ContainsAnyOf

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 26 · function

```
bool UE::PoseSearch::FStackAssetSet::ContainsAnyOf(TConstArrayView<const UObject * > Objects) const
```

AST · строки 26–36

```
28 Перебор — for (const UObject* Object : Objects)
30   Если (Contains(Object))
32     Возвращает true
35 Возвращает false
```

<a id="sym-87030"></a>

## UE::PoseSearch::GetAnimContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 47 · prototype

```
const UObject * UE::PoseSearch::GetAnimContext(const FChooserEvaluationContext * Context)
```

[Разбор связанной реализации](symbols-0086.md#sym-85766)

Комментарий исходника

```
Utils functions
```

<a id="sym-87031"></a>

## UE::PoseSearch::GetContextTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 49 · prototype

```
UE_API const FTransform & UE::PoseSearch::GetContextTransform(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85767)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87032"></a>

## UE::PoseSearch::GetContextSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 50 · prototype

```
const USkeleton * UE::PoseSearch::GetContextSkeleton(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85768)

<a id="sym-87033"></a>

## UE::PoseSearch::GetContextOwningActor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 51 · prototype

```
const AActor * UE::PoseSearch::GetContextOwningActor(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85771)

<a id="sym-87034"></a>

## UE::PoseSearch::GetContextLocation

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 52 · prototype

```
FVector UE::PoseSearch::GetContextLocation(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85772)

<a id="sym-87035"></a>

## UE::PoseSearch::GetContextSkeletalMeshComponent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 55 · prototype

```
const USkeletalMeshComponent * UE::PoseSearch::GetContextSkeletalMeshComponent(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85769)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87036"></a>

## UE::PoseSearch::GetBoneContainer

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 57 · prototype

```
const FBoneContainer UE::PoseSearch::GetBoneContainer(const UObject * AnimContext,bool bCheckIsInGameThread=true)
```

[Разбор связанной реализации](symbols-0086.md#sym-85770)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87037"></a>

## UE::PoseSearch::ENUM_CLASS_FLAGS

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 82 · prototype

```
UE::PoseSearch::ENUM_CLASS_FLAGS(EPoseCandidateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-87038"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 93 · prototype

```
UE_API UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(TConstArrayView<FChooserEvaluationContext * > InAnimContexts,TConstArrayView<const IPoseHistory * > InPoseHistories,const FRoleToIndex & InRoleToIndex,const UPoseSearchDatabase * InDatabase,EDrawContext InDrawContext=EDrawContext::DrawQuery)
```

[Разбор связанной реализации](symbols-0086.md#sym-85777)

<a id="sym-87039"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 94 · prototype

```
UE::PoseSearch::FDebugDrawParams::FDebugDrawParams()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87040"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 96 · prototype

```
UE_API UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(const FDebugDrawParams & Other)
```

[Разбор связанной реализации](symbols-0086.md#sym-85778)

<a id="sym-87041"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 97 · prototype

```
UE_API UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(FDebugDrawParams && Other)
```

[Разбор связанной реализации](symbols-0086.md#sym-85779)

<a id="sym-87042"></a>

## UE::PoseSearch::FDebugDrawParams::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 98 · prototype

```
UE_API FDebugDrawParams & UE::PoseSearch::FDebugDrawParams::operator =(const FDebugDrawParams & Other)
```

[Разбор связанной реализации](symbols-0086.md#sym-85780)

<a id="sym-87043"></a>

## UE::PoseSearch::FDebugDrawParams::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 99 · prototype

```
UE_API FDebugDrawParams & UE::PoseSearch::FDebugDrawParams::operator =(FDebugDrawParams && Other)
```

[Разбор связанной реализации](symbols-0086.md#sym-85781)

<a id="sym-87044"></a>

## UE::PoseSearch::FDebugDrawParams::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 101 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::Init(TConstArrayView<FChooserEvaluationContext * > InAnimContexts,TConstArrayView<const IPoseHistory * > InPoseHistories,const FRoleToIndex & InRoleToIndex,const UPoseSearchDatabase * InDatabase,EDrawContext InDrawContext=EDrawContext::DrawQuery)
```

[Разбор связанной реализации](symbols-0086.md#sym-85782)

<a id="sym-87045"></a>

## UE::PoseSearch::FDebugDrawParams::GetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 103 · prototype

```
UE_API const FSearchIndex * UE::PoseSearch::FDebugDrawParams::GetSearchIndex() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85784)

<a id="sym-87046"></a>

## UE::PoseSearch::FDebugDrawParams::GetSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 104 · prototype

```
UE_API const UPoseSearchSchema * UE::PoseSearch::FDebugDrawParams::GetSchema() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85785)

<a id="sym-87047"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 106 · prototype

```
UE_API float UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime(TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85786)

<a id="sym-87048"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPosition

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 107 · prototype

```
UE_API FVector UE::PoseSearch::FDebugDrawParams::ExtractPosition(TConstArrayView<float> PoseVector,float SampleTimeOffset,int8 SchemaBoneIdx,const FRole & Role,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,int32 SamplingAttributeId=INDEX_NONE,float PermutationSampleTimeOffset=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85788)

<a id="sym-87049"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractRotation

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 108 · prototype

```
UE_API FQuat UE::PoseSearch::FDebugDrawParams::ExtractRotation(TConstArrayView<float> PoseVector,float SampleTimeOffset,int8 SchemaBoneIdx,const FRole & Role,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,int32 SamplingAttributeId=INDEX_NONE,float PermutationSampleTimeOffset=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85790)

<a id="sym-87050"></a>

## UE::PoseSearch::FDebugDrawParams::GetRootBoneTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 109 · prototype

```
UE_API FTransform UE::PoseSearch::FDebugDrawParams::GetRootBoneTransform(const FRole & Role,float SampleTimeOffset=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85792)

<a id="sym-87051"></a>

## UE::PoseSearch::FDebugDrawParams::DrawLine

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 111 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawLine(const FVector & LineStart,const FVector & LineEnd,const FColor & Color,float Thickness=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85793)

<a id="sym-87052"></a>

## UE::PoseSearch::FDebugDrawParams::DrawPoint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 112 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawPoint(const FVector & Position,const FColor & Color,float Thickness=6.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85794)

<a id="sym-87053"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCircle

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 113 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawCircle(const FVector & Center,const FVector & UpVector,float Radius,int32 Segments,const FColor & Color,float Thickness=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85795)

<a id="sym-87054"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCircle

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 114 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawCircle(const FMatrix & TransformMatrix,float Radius,int32 Segments,const FColor & Color,float Thickness=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85796)

<a id="sym-87055"></a>

## UE::PoseSearch::FDebugDrawParams::DrawWedge

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 115 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawWedge(const FVector & Origin,const FVector & Direction,float InnerRadius,float OuterRadius,float WidthInDegrees,int32 Segments,const FColor & Color,float Thickness=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85797)

<a id="sym-87056"></a>

## UE::PoseSearch::FDebugDrawParams::DrawSphere

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 116 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,float Thickness=0.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85798)

<a id="sym-87057"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 117 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline(TConstArrayView<FVector> Points,TConstArrayView<FColor> Colors,float Alpha,int32 NumSamplesPerSegment,float Thickness=1.f) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85799)

<a id="sym-87058"></a>

## UE::PoseSearch::FDebugDrawParams::DrawFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 119 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawFeatureVector(TConstArrayView<float> PoseVector)
```

[Разбор связанной реализации](symbols-0086.md#sym-85802)

<a id="sym-87059"></a>

## UE::PoseSearch::FDebugDrawParams::DrawFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 120 · prototype

```
UE_API void UE::PoseSearch::FDebugDrawParams::DrawFeatureVector(int32 PoseIdx)
```

[Разбор связанной реализации](symbols-0086.md#sym-85803)

<a id="sym-87060"></a>

## UE::PoseSearch::FDebugDrawParams::IsAnyWeightRelevant

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 122 · prototype

```
UE_API bool UE::PoseSearch::FDebugDrawParams::IsAnyWeightRelevant(const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85804)

<a id="sym-87061"></a>

## UE::PoseSearch::FDebugDrawParams::GetDrawContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 124 · function

```
EDrawContext UE::PoseSearch::FDebugDrawParams::GetDrawContext() const
```

AST · строки 124–124

```
124 Возвращает DrawContext
```

<a id="sym-87062"></a>

## UE::PoseSearch::FDebugDrawParams::CanDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 127 · prototype

```
bool UE::PoseSearch::FDebugDrawParams::CanDraw() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85783)

<a id="sym-87063"></a>

## UE::PoseSearch::FCachedQuery::FCachedQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 149 · prototype

```
UE::PoseSearch::FCachedQuery::FCachedQuery(const UPoseSearchSchema * InSchema)
```

[Разбор связанной реализации](symbols-0086.md#sym-85805)

<a id="sym-87064"></a>

## UE::PoseSearch::FCachedQuery::GetSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 150 · function

```
const UPoseSearchSchema * UE::PoseSearch::FCachedQuery::GetSchema() const
```

AST · строки 150–150

```
150 Возвращает Schema
```

<a id="sym-87065"></a>

## UE::PoseSearch::FCachedQuery::EditValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 151 · function

```
TArrayView<float> UE::PoseSearch::FCachedQuery::EditValues()
```

AST · строки 151–151

```
151 Возвращает Values
```

<a id="sym-87066"></a>

## UE::PoseSearch::FCachedQuery::GetValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 152 · function

```
TConstArrayView<float> UE::PoseSearch::FCachedQuery::GetValues() const
```

AST · строки 152–152

```
152 Возвращает Values
```

<a id="sym-87067"></a>

## UE::PoseSearch::FCachedPCAQuery::FCachedPCAQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 165 · prototype

```
UE::PoseSearch::FCachedPCAQuery::FCachedPCAQuery(const UPoseSearchDatabase * InDatabase)
```

[Разбор связанной реализации](symbols-0086.md#sym-85806)

<a id="sym-87068"></a>

## UE::PoseSearch::FCachedPCAQuery::GetDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 166 · function

```
const UPoseSearchDatabase * UE::PoseSearch::FCachedPCAQuery::GetDatabase() const
```

AST · строки 166–166

```
166 Возвращает Database
```

<a id="sym-87069"></a>

## UE::PoseSearch::FCachedPCAQuery::EditValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 167 · function

```
TArrayView<float> UE::PoseSearch::FCachedPCAQuery::EditValues()
```

AST · строки 167–167

```
167 Возвращает Values
```

<a id="sym-87070"></a>

## UE::PoseSearch::FCachedPCAQuery::GetValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 168 · function

```
TConstArrayView<float> UE::PoseSearch::FCachedPCAQuery::GetValues() const
```

AST · строки 168–168

```
168 Возвращает Values
```

<a id="sym-87071"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 190 · prototype

```
UE_API UE::PoseSearch::FSearchContext::FSearchContext(float InDesiredPermutationTimeOffset,const FPoseIndicesHistory * InPoseIndicesHistory,const FSearchResult & InCurrentResult,const FFloatInterval & InPoseJumpThresholdTime,const FPoseSearchEvent & InEventToSearch)
```

[Разбор связанной реализации](symbols-0086.md#sym-85812)

<a id="sym-87072"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 193 · prototype

```
UE_API UE::PoseSearch::FSearchContext::FSearchContext(float InDesiredPermutationTimeOffset,const FFloatInterval & InPoseJumpThresholdTime,const FPoseSearchEvent & InEventToSearch)
```

[Разбор связанной реализации](symbols-0086.md#sym-85813)

<a id="sym-87073"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 196 · prototype

```
UE::PoseSearch::FSearchContext::FSearchContext(const FSearchContext & Other)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-87074"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 197 · prototype

```
UE::PoseSearch::FSearchContext::FSearchContext(FSearchContext && Other)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-87075"></a>

## UE::PoseSearch::FSearchContext::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 198 · prototype

```
FSearchContext & UE::PoseSearch::FSearchContext::operator =(const FSearchContext & Other)
```

Явное объявление · строки 198–198

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-87076"></a>

## UE::PoseSearch::FSearchContext::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 199 · prototype

```
FSearchContext & UE::PoseSearch::FSearchContext::operator =(FSearchContext && Other)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-87077"></a>

## UE::PoseSearch::FSearchContext::AddRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 201 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::AddRole(const FRole & Role,FChooserEvaluationContext * AnimContext,const IPoseHistory * PoseHistory)
```

[Разбор связанной реализации](symbols-0086.md#sym-85814)

<a id="sym-87078"></a>

## UE::PoseSearch::FSearchContext::GetSampleCurveValue

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 205 · prototype

```
UE_API float UE::PoseSearch::FSearchContext::GetSampleCurveValue(float SampleTimeOffset,const FName & CurveName,const FRole & SampleRole)
```

[Разбор связанной реализации](symbols-0086.md#sym-85818)

Комментарий исходника

```
Returns the curve value of name CurveName at an offset time of SampleTimeOffset.
If the curve is not found, assume value of 0, which is consistent with curve behavior in the animation update.
```

<a id="sym-87079"></a>

## UE::PoseSearch::FSearchContext::GetSampleRotation

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 210 · prototype

```
UE_API FQuat UE::PoseSearch::FSearchContext::GetSampleRotation(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,const FQuat * SampleBoneRotationWorldOverride=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85820)

Комментарий исходника

```
Returns the rotation of the bone with index Schema.BoneReferences[SchemaSampleBoneIdx] at an offset time of SampleTimeOffset relative to the
transform of the bone with index Schema.BoneReferences[SchemaOriginBoneIdx] at an offset time of time OriginTimeOffset
Times will be processed by GetPermutationTimeOffsets(PermutationTimeType, ...)
```

<a id="sym-87080"></a>

## UE::PoseSearch::FSearchContext::GetSamplePosition

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 215 · prototype

```
UE_API FVector UE::PoseSearch::FSearchContext::GetSamplePosition(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,const FVector * SampleBonePositionWorldOverride=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85821)

Комментарий исходника

```
Returns the displacement of the bone with index Schema.BoneReferences[SchemaSampleBoneIdx] at an offset time of SampleTimeOffset relative to the
position of the bone with index Schema.BoneReferences[SchemaOriginBoneIdx] at an offset time of OriginTimeOffset in root bone space
Times will be processed by GetPermutationTimeOffsets(PermutationTimeType, ...)
```

<a id="sym-87081"></a>

## UE::PoseSearch::FSearchContext::GetSampleVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 221 · prototype

```
UE_API FVector UE::PoseSearch::FSearchContext::GetSampleVelocity(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,bool bUseCharacterSpaceVelocities=true,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,const FVector * SampleBoneVelocityWorldOverride=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85822)

Комментарий исходника

```
Returns the delta velocity of the velocity of the bone with index Schema.BoneReferences[SchemaSampleBoneIdx] at an offset time of SampleTimeOffset minus
the velocity of the bone with index Schema.BoneReferences[SchemaOriginBoneIdx] at an offset time of OriginTimeOffset
Times will be processed by GetPermutationTimeOffsets(PermutationTimeType, ...)
if bUseCharacterSpaceVelocities is true, velocities will be computed in root bone space, rather than world space
```

<a id="sym-87082"></a>

## UE::PoseSearch::FSearchContext::ResetCurrentBestCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 224 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::ResetCurrentBestCost()
```

[Разбор связанной реализации](symbols-0086.md#sym-85834)

<a id="sym-87083"></a>

## UE::PoseSearch::FSearchContext::UpdateCurrentBestCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 227 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::UpdateCurrentBestCost(const FPoseSearchCost & PoseSearchCost)
```

[Разбор связанной реализации](symbols-0086.md#sym-85835)

<a id="sym-87084"></a>

## UE::PoseSearch::FSearchContext::GetCurrentBestTotalCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 230 · function

```
float UE::PoseSearch::FSearchContext::GetCurrentBestTotalCost() const
```

AST · строки 230–230

```
230 Возвращает MAX_FLT
```

<a id="sym-87085"></a>

## UE::PoseSearch::FSearchContext::GetCachedQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 232 · prototype

```
UE_API TConstArrayView<float> UE::PoseSearch::FSearchContext::GetCachedQuery(const UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85836)

<a id="sym-87086"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 233 · prototype

```
UE_API TConstArrayView<float> UE::PoseSearch::FSearchContext::GetOrBuildQuery(const UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0086.md#sym-85838)

<a id="sym-87087"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 235 · prototype

```
UE_API TConstArrayView<float> UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery(const UPoseSearchDatabase * Database)
```

[Разбор связанной реализации](symbols-0086.md#sym-85840)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87088"></a>

## UE::PoseSearch::FSearchContext::IsCurrentResultFromDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 238 · prototype

```
UE_API bool UE::PoseSearch::FSearchContext::IsCurrentResultFromDatabase(const UPoseSearchDatabase * Database) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85842)

<a id="sym-87089"></a>

## UE::PoseSearch::FSearchContext::IsContinuingPoseDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 239 · prototype

```
bool UE::PoseSearch::FSearchContext::IsContinuingPoseDatabase(const UPoseSearchDatabase * Database) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85843)

<a id="sym-87090"></a>

## UE::PoseSearch::FSearchContext::CanUseCurrentResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 242 · prototype

```
UE_API bool UE::PoseSearch::FSearchContext::CanUseCurrentResult() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85844)

<a id="sym-87091"></a>

## UE::PoseSearch::FSearchContext::CanUseContinuingPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 243 · prototype

```
UE_API bool UE::PoseSearch::FSearchContext::CanUseContinuingPoseValues() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85845)

<a id="sym-87092"></a>

## UE::PoseSearch::FSearchContext::GetCurrentResultPoseVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 246 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchContext::GetCurrentResultPoseVector() const
```

AST · строки 246–246

```
246 Возвращает ContinuingPoseValues
```

<a id="sym-87093"></a>

## UE::PoseSearch::FSearchContext::GetContinuingPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 247 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchContext::GetContinuingPoseValues() const
```

AST · строки 247–247

```
247 Возвращает ContinuingPoseValues
```

<a id="sym-87094"></a>

## UE::PoseSearch::FSearchContext::UpdateCurrentResultPoseVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 250 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::UpdateCurrentResultPoseVector()
```

[Разбор связанной реализации](symbols-0086.md#sym-85815)

<a id="sym-87095"></a>

## UE::PoseSearch::FSearchContext::UpdateContinuingPoseSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 251 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::UpdateContinuingPoseSearchResult(const FSearchResult & InContinuingPoseSearchResult,const FDatabasePoseIdx & InContinuingPoseValuesDatabasePoseIdx)
```

[Разбор связанной реализации](symbols-0086.md#sym-85817)

<a id="sym-87096"></a>

## UE::PoseSearch::FSearchContext::GetCurrentResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 254 · function

```
const FSearchResult & UE::PoseSearch::FSearchContext::GetCurrentResult() const
```

Границы Ctags · строки 254–254

```
254 Возвращает ContinuingPoseSearchResult
```

<a id="sym-87097"></a>

## UE::PoseSearch::FSearchContext::GetContinuingPoseSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 255 · function

```
const FSearchResult & UE::PoseSearch::FSearchContext::GetContinuingPoseSearchResult() const
```

Границы Ctags · строки 255–255

```
255 Возвращает ContinuingPoseSearchResult
```

<a id="sym-87098"></a>

## UE::PoseSearch::FSearchContext::GetPoseJumpThresholdTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 257 · function

```
const FFloatInterval & UE::PoseSearch::FSearchContext::GetPoseJumpThresholdTime() const
```

Границы Ctags · строки 257–257

```
257 Возвращает PoseJumpThresholdTime
```

<a id="sym-87099"></a>

## UE::PoseSearch::FSearchContext::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 260 · prototype

```
const FPoseIndicesHistory * UE::PoseSearch::FSearchContext::GetPoseIndicesHistory() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85824)

<a id="sym-87100"></a>

## UE::PoseSearch::FSearchContext::ArePoseHistoriesValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 263 · prototype

```
UE_API bool UE::PoseSearch::FSearchContext::ArePoseHistoriesValid() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85825)

<a id="sym-87101"></a>

## UE::PoseSearch::FSearchContext::GetPoseHistories

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 265 · function

```
TConstArrayView<const IPoseHistory * > UE::PoseSearch::FSearchContext::GetPoseHistories() const
```

AST · строки 265–265

```
265 Возвращает PoseHistories
```

<a id="sym-87102"></a>

## UE::PoseSearch::FSearchContext::GetPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 266 · prototype

```
UE_API const IPoseHistory * UE::PoseSearch::FSearchContext::GetPoseHistory(const FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85826)

<a id="sym-87103"></a>

## UE::PoseSearch::FSearchContext::GetDesiredPermutationTimeOffset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 268 · function

```
float UE::PoseSearch::FSearchContext::GetDesiredPermutationTimeOffset() const
```

AST · строки 268–268

```
268 Возвращает DesiredPermutationTimeOffset
```

<a id="sym-87104"></a>

## UE::PoseSearch::FSearchContext::GetContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 270 · prototype

```
UE_API const FChooserEvaluationContext * UE::PoseSearch::FSearchContext::GetContext(const FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85827)

<a id="sym-87105"></a>

## UE::PoseSearch::FSearchContext::GetContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 271 · prototype

```
UE_API FChooserEvaluationContext * UE::PoseSearch::FSearchContext::GetContext(const FRole & Role)
```

[Разбор связанной реализации](symbols-0086.md#sym-85828)

<a id="sym-87106"></a>

## UE::PoseSearch::FSearchContext::GetContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 273 · function

```
TArrayView<FChooserEvaluationContext * > UE::PoseSearch::FSearchContext::GetContexts()
```

AST · строки 273–273

```
273 Возвращает AnimContexts
```

<a id="sym-87107"></a>

## UE::PoseSearch::FSearchContext::GetRoleToIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 275 · function

```
const FRoleToIndex & UE::PoseSearch::FSearchContext::GetRoleToIndex() const
```

Границы Ctags · строки 275–275

```
275 Возвращает RoleToIndex
```

<a id="sym-87108"></a>

## UE::PoseSearch::FSearchContext::SetAssetsToConsider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 278 · function

```
void UE::PoseSearch::FSearchContext::SetAssetsToConsider(TConstArrayView<const UObject * > InAssetsToConsider)
```

AST с фрагментами · строки 278–285

```
281 Вызывает check(AssetsToConsider == nullptr)
282 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetsToConsider_DEPRECATED = InAssetsToConsider;
284 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87109"></a>

## UE::PoseSearch::FSearchContext::GetAssetsToConsider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 288 · function

```
TConstArrayView<const UObject * > UE::PoseSearch::FSearchContext::GetAssetsToConsider() const
```

AST с фрагментами · строки 288–295

```
291 Вызывает check(AssetsToConsider == nullptr)
292 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetsToConsider_DEPRECATED;
294 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87110"></a>

## UE::PoseSearch::FSearchContext::GetInternalDeprecatedAssetsToConsider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 298 · function

```
const TArray<const UObject * > & UE::PoseSearch::FSearchContext::GetInternalDeprecatedAssetsToConsider() const
```

Границы Ctags с фрагментами · строки 298–303

```
300 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetsToConsider_DEPRECATED;
302 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87111"></a>

## UE::PoseSearch::FSearchContext::SetInternalDeprecatedAssetsToConsider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 306 · function

```
void UE::PoseSearch::FSearchContext::SetInternalDeprecatedAssetsToConsider(TArray<const UObject * > & InAssetsToConsider)
```

AST с фрагментами · строки 306–311

```
308 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetsToConsider_DEPRECATED = InAssetsToConsider;
310 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87112"></a>

## UE::PoseSearch::FSearchContext::SetAssetsToConsiderSet

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 313 · function

```
void UE::PoseSearch::FSearchContext::SetAssetsToConsiderSet(const FStackAssetSet * InAssetsToConsider)
```

AST · строки 313–320

```
315 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // you cannot call GetAssetsToConsiderSet / SetAssetsToConsiderSet with GetAssetsToConsider / SetAssetsToConsider check(AssetsToConsider_DEPRECATED.IsEmpty());
318 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AssetsToConsider = InAssetsToConsider;
```

<a id="sym-87113"></a>

## UE::PoseSearch::FSearchContext::GetAssetsToConsiderSet

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 322 · function

```
const FStackAssetSet * UE::PoseSearch::FSearchContext::GetAssetsToConsiderSet() const
```

AST с фрагментами · строки 322–329

```
324 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // you cannot call GetAssetsToConsiderSet / SetAssetsToConsiderSet with GetAssetsToConsider / SetAssetsToConsider check(AssetsToConsider_DEPRECATED.IsEmpty());
327 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return AssetsToConsider;
```

<a id="sym-87114"></a>

## UE::PoseSearch::FSearchContext::SetAssetIndexesToConsiderPerDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 331 · function

```
void UE::PoseSearch::FSearchContext::SetAssetIndexesToConsiderPerDatabase(const FStackDatabaseToAssetIndexes * InAssetIndexesToConsiderPerDatabase)
```

Выполняет присваивание AssetIndexesToConsiderPerDatabase из InAssetIndexesToConsiderPerDatabase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в AssetIndexesToConsiderPerDatabase значение InAssetIndexesToConsiderPerDatabase
```

<a id="sym-87115"></a>

## UE::PoseSearch::FSearchContext::GetAssetIndexesToConsiderPerDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 336 · function

```
const FStackDatabaseToAssetIndexes * UE::PoseSearch::FSearchContext::GetAssetIndexesToConsiderPerDatabase() const
```

AST · строки 336–339

```
338 Возвращает AssetIndexesToConsiderPerDatabase
```

<a id="sym-87116"></a>

## UE::PoseSearch::FSearchContext::GetEventToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 342 · function

```
const FPoseSearchEvent & UE::PoseSearch::FSearchContext::GetEventToSearch() const
```

Границы Ctags · строки 342–342

```
342 Возвращает EventToSearch
```

<a id="sym-87117"></a>

## UE::PoseSearch::FSearchContext::GetWorldBoneTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 345 · prototype

```
UE_API FTransform UE::PoseSearch::FSearchContext::GetWorldBoneTransformAtTime(float SampleTime,const FRole & SampleRole,int8 SchemaBoneIdx)
```

[Разбор связанной реализации](symbols-0086.md#sym-85829)

Комментарий исходника

```
returns the world space transform of the bone SchemaBoneIdx at time SampleTime
```

<a id="sym-87118"></a>

## UE::PoseSearch::FSearchContext::SetAsyncBuildIndexInProgress

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 348 · function

```
void UE::PoseSearch::FSearchContext::SetAsyncBuildIndexInProgress()
```

Выполняет присваивание bAsyncBuildIndexInProgress из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–348

```
348 Записывает в bAsyncBuildIndexInProgress значение true
```

<a id="sym-87119"></a>

## UE::PoseSearch::FSearchContext::ResetAsyncBuildIndexInProgress

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 349 · function

```
void UE::PoseSearch::FSearchContext::ResetAsyncBuildIndexInProgress()
```

Выполняет присваивание bAsyncBuildIndexInProgress из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–349

```
349 Записывает в bAsyncBuildIndexInProgress значение false
```

<a id="sym-87120"></a>

## UE::PoseSearch::FSearchContext::IsAsyncBuildIndexInProgress

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 350 · function

```
bool UE::PoseSearch::FSearchContext::IsAsyncBuildIndexInProgress() const
```

AST · строки 350–350

```
350 Возвращает bAsyncBuildIndexInProgress
```

<a id="sym-87121"></a>

## UE::PoseSearch::FSearchContext::AnyCachedQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 353 · function

```
bool UE::PoseSearch::FSearchContext::AnyCachedQuery() const
```

AST · строки 353–353

```
353 Возвращает !CachedQueries.IsEmpty()
```

<a id="sym-87122"></a>

## UE::PoseSearch::FSearchContext::AddNewFeatureVectorBuilder

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 354 · function

```
void UE::PoseSearch::FSearchContext::AddNewFeatureVectorBuilder(const UPoseSearchSchema * Schema)
```

Передаёт управление CachedQueries.Emplace с аргументами Schema. Сам вызов записан как отдельная инструкция.

AST · строки 354–354

```
354 Вызывает CachedQueries.Emplace(Schema)
```

<a id="sym-87123"></a>

## UE::PoseSearch::FSearchContext::EditFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 355 · prototype

```
UE_API TArrayView<float> UE::PoseSearch::FSearchContext::EditFeatureVector()
```

[Разбор связанной реализации](symbols-0086.md#sym-85832)

<a id="sym-87124"></a>

## UE::PoseSearch::FSearchContext::GetCachedChannelData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 357 · prototype

```
UE_API const UPoseSearchFeatureChannel * UE::PoseSearch::FSearchContext::GetCachedChannelData(uint32 ChannelUniqueIdentifier,const UPoseSearchFeatureChannel * Channel,TConstArrayView<float> & CachedChannelData)
```

[Разбор связанной реализации](symbols-0086.md#sym-85833)

<a id="sym-87125"></a>

## UE::PoseSearch::FSearchContext::IsUseCachedChannelData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 358 · function

```
bool UE::PoseSearch::FSearchContext::IsUseCachedChannelData() const
```

AST · строки 358–358

```
358 Возвращает bUseCachedChannelData
```

<a id="sym-87126"></a>

## UE::PoseSearch::FSearchContext::SetUseCachedChannelData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 359 · function

```
void UE::PoseSearch::FSearchContext::SetUseCachedChannelData(bool bInUseCachedChannelData)
```

Выполняет присваивание bUseCachedChannelData из bInUseCachedChannelData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–359

```
359 Записывает в bUseCachedChannelData значение bInUseCachedChannelData
```

<a id="sym-87127"></a>

## UE::PoseSearch::FSearchContext::IsContinuingInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 362 · function

```
bool UE::PoseSearch::FSearchContext::IsContinuingInteraction() const
```

AST · строки 362–362

```
362 Возвращает bIsContinuingInteraction
```

<a id="sym-87128"></a>

## UE::PoseSearch::FSearchContext::SetContinuingInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 364 · function

```
void UE::PoseSearch::FSearchContext::SetContinuingInteraction(bool bInIsContinuingInteraction)
```

Выполняет присваивание bIsContinuingInteraction из bInIsContinuingInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–364

```
364 Записывает в bIsContinuingInteraction значение bInIsContinuingInteraction
```

<a id="sym-87129"></a>

## UE::PoseSearch::FSearchContext::IsContinuingContextInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 367 · function

```
bool UE::PoseSearch::FSearchContext::IsContinuingContextInteraction() const
```

AST · строки 367–367

```
367 Возвращает bIsContinuingContextInteraction
```

<a id="sym-87130"></a>

## UE::PoseSearch::FSearchContext::SetContinuingContextInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 369 · function

```
void UE::PoseSearch::FSearchContext::SetContinuingContextInteraction(bool bInIsContinuingContextInteraction)
```

Выполняет присваивание bIsContinuingContextInteraction из bInIsContinuingContextInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–369

```
369 Записывает в bIsContinuingContextInteraction значение bInIsContinuingContextInteraction
```

<a id="sym-87131"></a>

## UE::PoseSearch::FSearchContext::GetSampleCurveValueInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 372 · prototype

```
float UE::PoseSearch::FSearchContext::GetSampleCurveValueInternal(float SampleTime,const FName & CurveName,const FRole & SampleRole)
```

[Разбор связанной реализации](symbols-0086.md#sym-85819)

<a id="sym-87132"></a>

## UE::PoseSearch::FSearchContext::GetSamplePositionInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 373 · prototype

```
FVector UE::PoseSearch::FSearchContext::GetSamplePositionInternal(float SampleTime,float OriginTime,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,const FVector * SampleBonePositionWorldOverride=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85830)

<a id="sym-87133"></a>

## UE::PoseSearch::FSearchContext::GetSampleRotationInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 374 · prototype

```
FQuat UE::PoseSearch::FSearchContext::GetSampleRotationInternal(float SampleTime,float OriginTime,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,const FQuat * SampleBoneRotationWorldOverride=nullptr)
```

[Разбор связанной реализации](symbols-0086.md#sym-85831)

<a id="sym-87134"></a>

## UE::PoseSearch::FSearchContext::GetWorldRootBoneTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 375 · prototype

```
FTransform UE::PoseSearch::FSearchContext::GetWorldRootBoneTransformAtTime(float SampleTime,const FRole & SampleRole) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85823)

<a id="sym-87135"></a>

## UE::PoseSearch::FSearchContext::UpdateContinuingPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 376 · prototype

```
void UE::PoseSearch::FSearchContext::UpdateContinuingPoseValues()
```

[Разбор связанной реализации](symbols-0086.md#sym-85816)

<a id="sym-87136"></a>

## UE::PoseSearch::FSearchContext::FPoseCandidate::FPoseCandidate

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 441 · function

```
UE::PoseSearch::FSearchContext::FPoseCandidate::FPoseCandidate(int32 InPoseIdx=0,FPoseSearchCost InCost=FPoseSearchCost (),EPoseCandidateFlags InPoseCandidateFlags=EPoseCandidateFlags::None)
```

AST · строки 441–446

```
442 Инициализирует — : PoseIdx(InPoseIdx) , Cost(InCost) , PoseCandidateFlags(InPoseCandidateFlags)
445 Пустое тело функции.
```

<a id="sym-87137"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FBestPoseCandidates

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 455 · prototype

```
UE_API UE::PoseSearch::FSearchContext::FBestPoseCandidates::FBestPoseCandidates()
```

[Разбор связанной реализации](symbols-0086.md#sym-85807)

<a id="sym-87138"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::Add

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 456 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::FBestPoseCandidates::Add(int32 PoseIdx,EPoseCandidateFlags PoseCandidateFlags,const FPoseSearchCost & Cost)
```

[Разбор связанной реализации](symbols-0086.md#sym-85808)

<a id="sym-87139"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::IterateOverBestPoseCandidates

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 457 · prototype

```
UE_API bool UE::PoseSearch::FSearchContext::FBestPoseCandidates::IterateOverBestPoseCandidates(const TFunctionRef<bool (const FPoseCandidate & PoseCandidate)> IterateOverBestPoseCandidatesFunction) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85809)

<a id="sym-87140"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::Num

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 460 · prototype

```
UE_API int32 UE::PoseSearch::FSearchContext::FBestPoseCandidates::Num() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85810)

<a id="sym-87141"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::GetUnsortedCandidate

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 462 · prototype

```
UE_API FPoseCandidate UE::PoseSearch::FSearchContext::FBestPoseCandidates::GetUnsortedCandidate(int32 Index) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85811)

<a id="sym-87142"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidateHeapCompare::operator ()

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 468 · function

```
bool UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidateHeapCompare::operator ()(const FPoseCandidate & A,const FPoseCandidate & B) const
```

Результат определяет оператор > для левого операнда A.Cost и правого операнда B.Cost.

AST · строки 468–472

```
471 Возвращает A.Cost > B.Cost
```

<a id="sym-87143"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::GetSetKey

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 480 · function

```
KeyInitType UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::GetSetKey(ElementInitType & Element)
```

AST · строки 480–480

```
480 Возвращает Element
```

<a id="sym-87144"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::Matches

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 481 · function

```
bool UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A.PoseIdx и правого операнда B.PoseIdx.

AST · строки 481–481

```
481 Возвращает A.PoseIdx == B.PoseIdx
```

<a id="sym-87145"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::GetKeyHash

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 482 · function

```
uint32 UE::PoseSearch::FSearchContext::FBestPoseCandidates::FPoseCandidatePoseIdxKeyFunc::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key.PoseIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает GetTypeHash(Key.PoseIdx)
```

<a id="sym-87146"></a>

## UE::PoseSearch::FSearchContext::Track

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 489 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::Track(const UPoseSearchDatabase * Database,int32 PoseIdx=INDEX_NONE,EPoseCandidateFlags PoseCandidateFlags=EPoseCandidateFlags::None,const FPoseSearchCost & Cost=FPoseSearchCost ())
```

[Разбор связанной реализации](symbols-0086.md#sym-85846)

<a id="sym-87147"></a>

## UE::PoseSearch::FSearchContext::Track

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 490 · prototype

```
UE_API void UE::PoseSearch::FSearchContext::Track(const UPoseSearchDatabase * Database,int32 PoseIdx,EPoseCandidateFlags PoseCandidateFlags,TConstArrayView<float> DynamicWeightsSqrt,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend)
```

[Разбор связанной реализации](symbols-0086.md#sym-85847)

<a id="sym-87148"></a>

## UE::PoseSearch::FSearchContext::GetBestPoseCandidatesMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchContext.h, строка 492 · function

```
const TMap<const UPoseSearchDatabase *,FBestPoseCandidates> & UE::PoseSearch::FSearchContext::GetBestPoseCandidatesMap() const
```

Границы Ctags · строки 492–495

```
494 Возвращает BestPoseCandidatesMap
```

<a id="sym-87149"></a>

## FPoseSearchCost::FPoseSearchCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 13 · prototype

```
FPoseSearchCost::FPoseSearchCost()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87150"></a>

## FPoseSearchCost::~FPoseSearchCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 14 · prototype

```
FPoseSearchCost::~FPoseSearchCost()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87151"></a>

## FPoseSearchCost::FPoseSearchCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 15 · prototype

```
FPoseSearchCost::FPoseSearchCost(const FPoseSearchCost &)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87152"></a>

## FPoseSearchCost::FPoseSearchCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 16 · prototype

```
FPoseSearchCost::FPoseSearchCost(FPoseSearchCost &&)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87153"></a>

## FPoseSearchCost::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 17 · prototype

```
FPoseSearchCost & FPoseSearchCost::operator =(const FPoseSearchCost &)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87154"></a>

## FPoseSearchCost::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 18 · prototype

```
FPoseSearchCost & FPoseSearchCost::operator =(FPoseSearchCost &&)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87155"></a>

## FPoseSearchCost::FPoseSearchCost

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 20 · function

```
FPoseSearchCost::FPoseSearchCost(float DissimilarityCost,float InNotifyCostAddend=0.f,float InContinuingPoseCostAddend=0.f,float InContinuingInteractionCostAddend=0.f,float InContinuingContextInteractionCostAddend=0.f)
```

AST · строки 20–29

```
21 Инициализирует — : TotalCost(DissimilarityCost + InNotifyCostAddend + InContinuingPoseCostAddend + InContinuingInteractionCostAddend + InContinuingContextInteractionCostAddend) #if WITH_EDITORONLY_DATA , NotifyCostAddend(InNotifyCostAddend) , ContinuingPoseCostAddend(InContinuingPoseCostAddend) , ContinuingInteractionCostAddend(InContinuingInteractionCostAddend) , ContinuingContextInteractionCostAddend(InContinuingContextInteractionCostAddend)
28 Пустое тело функции.
```

<a id="sym-87156"></a>

## FPoseSearchCost::IsCostValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 31 · function

```
bool FPoseSearchCost::IsCostValid(const float Cost)
```

Результат определяет оператор != для левого операнда Cost и правого операнда MAX_flt.

AST · строки 31–31

```
31 Возвращает Cost != MAX_flt
```

<a id="sym-87157"></a>

## FPoseSearchCost::IsValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 32 · function

```
bool FPoseSearchCost::IsValid() const
```

Возвращает результат IsCostValid с аргументами TotalCost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает IsCostValid(TotalCost)
```

<a id="sym-87158"></a>

## FPoseSearchCost::operator float

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 34 · function

```
FPoseSearchCost::operator float() const
```

Границы Ctags · строки 34–34

```
34 Возвращает TotalCost
```

<a id="sym-87159"></a>

## FPoseSearchCost::GetCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 37 · function

```
float FPoseSearchCost::GetCostAddend() const
```

AST · строки 37–37

```
37 Возвращает NotifyCostAddend + ContinuingPoseCostAddend + ContinuingInteractionCostAddend + ContinuingContextInteractionCostAddend
```

<a id="sym-87160"></a>

## FPoseSearchCost::GetNotifyCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 39 · function

```
float FPoseSearchCost::GetNotifyCostAddend() const
```

AST · строки 39–39

```
39 Возвращает NotifyCostAddend
```

<a id="sym-87161"></a>

## FPoseSearchCost::GetContinuingPoseCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 40 · function

```
float FPoseSearchCost::GetContinuingPoseCostAddend() const
```

AST · строки 40–40

```
40 Возвращает ContinuingPoseCostAddend
```

<a id="sym-87162"></a>

## FPoseSearchCost::GetContinuingInteractionCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 41 · function

```
float FPoseSearchCost::GetContinuingInteractionCostAddend() const
```

AST · строки 41–41

```
41 Возвращает ContinuingInteractionCostAddend
```

<a id="sym-87163"></a>

## FPoseSearchCost::GetContinuingContextInteractionCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 42 · function

```
float FPoseSearchCost::GetContinuingContextInteractionCostAddend() const
```

AST · строки 42–42

```
42 Возвращает ContinuingContextInteractionCostAddend
```

<a id="sym-87164"></a>

## operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCost.h, строка 45 · function

```
FArchive & operator <<(FArchive & Ar,FPoseSearchCost & PoseSearchCost)
```

Границы Ctags · строки 45–74

```
47 Операция — Ar << PoseSearchCost.TotalCost
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Операция — Ar << PoseSearchCost.NotifyCostAddend
55   Операция — Ar << PoseSearchCost.ContinuingPoseCostAddend
56   Операция — Ar << PoseSearchCost.ContinuingInteractionCostAddend
57   Операция — Ar << PoseSearchCost.ContinuingContextInteractionCostAddend
59   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
61     Объявляет — float NotifyCostAddend = 0.f;
62     Объявляет — float ContinuingPoseCostAddend = 0.f;
63     Объявляет — float ContinuingInteractionCostAddend = 0.f;
64     Объявляет — float ContinuingContextInteractionCostAddend = 0.f;
66     Операция — Ar << NotifyCostAddend
67     Операция — Ar << ContinuingPoseCostAddend
68     Операция — Ar << ContinuingInteractionCostAddend
69     Операция — Ar << ContinuingContextInteractionCostAddend
73 Возвращает Ar
```

<a id="sym-87165"></a>

## FPoseSearchCustomVersion::FPoseSearchCustomVersion

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchCustomVersion.h, строка 36 · function

```
FPoseSearchCustomVersion::FPoseSearchCustomVersion()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-87166"></a>

## UE::PoseSearch::UpgradeToDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 26 · prototype

```
UE_API FPoseSearchDatabaseAnimationAsset UE::PoseSearch::UpgradeToDatabaseAnimationAsset(FInstancedStruct & AnimationAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85852)

<a id="sym-87167"></a>

## FPoseSearchDatabaseAnimationAssetBase::~FPoseSearchDatabaseAnimationAssetBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 59 · prototype

```
FPoseSearchDatabaseAnimationAssetBase::~FPoseSearchDatabaseAnimationAssetBase()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87168"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 60 · function

```
UObject * FPoseSearchDatabaseAnimationAssetBase::GetAnimationAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-87169"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 62 · prototype

```
UE_API float FPoseSearchDatabaseAnimationAssetBase::GetPlayLength(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85857)

<a id="sym-87170"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 64 · function

```
int32 FPoseSearchDatabaseAnimationAssetBase::GetNumRoles() const
```

AST · строки 64–64

```
64 Возвращает 1
```

<a id="sym-87171"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 65 · function

```
UE::PoseSearch::FRole FPoseSearchDatabaseAnimationAssetBase::GetRole(int32 RoleIndex) const
```

AST · строки 65–65

```
65 Вызывает check(GetNumRoles() == 1)
65 Возвращает UE::PoseSearch::DefaultRole
```

<a id="sym-87172"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 66 · prototype

```
UE_API UAnimationAsset * FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85863)

<a id="sym-87173"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 67 · prototype

```
UE_API FTransform FPoseSearchDatabaseAnimationAssetBase::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85864)

<a id="sym-87174"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsSkeletonCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 69 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAssetBase::IsSkeletonCompatible(TObjectPtr<const UPoseSearchSchema> InSchema) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85858)

<a id="sym-87175"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsMirrorOptionCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 71 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAssetBase::IsMirrorOptionCompatible(TObjectPtr<const UPoseSearchSchema> InSchema) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85859)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87176"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 73 · prototype

```
UE_API USkeletalMesh * FPoseSearchDatabaseAnimationAssetBase::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85860)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87177"></a>

## FPoseSearchDatabaseAnimationAssetBase::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 74 · prototype

```
UE_API void FPoseSearchDatabaseAnimationAssetBase::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85861)

<a id="sym-87178"></a>

## FPoseSearchDatabaseAnimationAssetBase::UpdateFrom

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 78 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAssetBase::UpdateFrom(const FPoseSearchDatabaseAnimationAssetBase & Source)
```

[Разбор связанной реализации](symbols-0086.md#sym-85865)

<a id="sym-87179"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsDisableReselection

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 79 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsDisableReselection() const
```

AST · строки 79–79

```
79 Возвращает bDisableReselection
```

<a id="sym-87180"></a>

## FPoseSearchDatabaseAnimationAssetBase::SetDisableReselection

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 80 · function

```
void FPoseSearchDatabaseAnimationAssetBase::SetDisableReselection(bool bValue)
```

Выполняет присваивание bDisableReselection из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в bDisableReselection значение bValue
```

<a id="sym-87181"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 81 · function

```
UClass * FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetStaticClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-87182"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 82 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsLooping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-87183"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetName

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 83 · prototype

```
UE_API const FString FPoseSearchDatabaseAnimationAssetBase::GetName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85862)

<a id="sym-87184"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 84 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsEnabled() const
```

AST · строки 84–84

```
84 Возвращает bEnabled
```

<a id="sym-87185"></a>

## FPoseSearchDatabaseAnimationAssetBase::SetIsEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 85 · function

```
void FPoseSearchDatabaseAnimationAssetBase::SetIsEnabled(bool bValue)
```

Выполняет присваивание bEnabled из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bEnabled значение bValue
```

<a id="sym-87186"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 86 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsRootMotionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-87187"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetMirrorOption

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 87 · function

```
EPoseSearchMirrorOption FPoseSearchDatabaseAnimationAssetBase::GetMirrorOption() const
```

AST · строки 87–87

```
87 Возвращает MirrorOption
```

<a id="sym-87188"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 90 · function

```
FFloatInterval FPoseSearchDatabaseAnimationAssetBase::GetSamplingRange() const
```

Возвращает результат FFloatInterval с аргументами 0.f, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FFloatInterval(0.f, 0.f)
```

<a id="sym-87189"></a>

## FPoseSearchDatabaseAnimationAssetBase::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 91 · function

```
void FPoseSearchDatabaseAnimationAssetBase::SetSamplingRange(const FFloatInterval & NewRange)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-87190"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 92 · prototype

```
UE_API FFloatInterval FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85867)

<a id="sym-87191"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 94 · prototype

```
UE_API FFloatInterval FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(float PlayLength,const FFloatInterval & SamplingRange)
```

[Разбор связанной реализации](symbols-0086.md#sym-85868)

<a id="sym-87192"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEditorMemSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 96 · prototype

```
UE_API int64 FPoseSearchDatabaseAnimationAssetBase::GetEditorMemSize() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85866)

<a id="sym-87193"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetApproxCookedSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 97 · function

```
int64 FPoseSearchDatabaseAnimationAssetBase::GetApproxCookedSize() const
```

Возвращает результат GetEditorMemSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает GetEditorMemSize()
```

<a id="sym-87194"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsSynchronizedWithExternalDependency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 99 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsSynchronizedWithExternalDependency() const
```

Результат определяет оператор != для левого операнда BranchInId и правого операнда 0.

AST · строки 99–99

```
99 Возвращает BranchInId != 0
```

<a id="sym-87195"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 120 · function

```
bool operator ==(const FPoseSearchDatabaseAnimationAssetBase & A,const FPoseSearchDatabaseAnimationAssetBase & B)
```

AST · строки 120–130

```
122 Ветка препроцессора — #if WITH_EDITORONLY_DATA
123   Возвращает A.bEnabled == B.bEnabled && A.bDisableReselection == B.bDisableReselection && A.MirrorOption == B.MirrorOption && A.BranchInId == B.BranchInId
127   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
128     Возвращает true
```

<a id="sym-87196"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 178 · prototype

```
UE_API UClass * FPoseSearchDatabaseAnimationAsset::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85875)

<a id="sym-87197"></a>

## FPoseSearchDatabaseAnimationAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 179 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAsset::IsLooping(const UObject * AnimAsset,const FFloatInterval & SamplingRange)
```

[Разбор связанной реализации](symbols-0086.md#sym-85876)

<a id="sym-87198"></a>

## FPoseSearchDatabaseAnimationAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 180 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAsset::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85877)

<a id="sym-87199"></a>

## FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 182 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled(const UObject * AnimAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85878)

<a id="sym-87200"></a>

## FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 183 · prototype

```
UE_API bool FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85879)

<a id="sym-87201"></a>

## FPoseSearchDatabaseAnimationAsset::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 185 · function

```
FFloatInterval FPoseSearchDatabaseAnimationAsset::GetSamplingRange() const
```

AST · строки 185–185

```
185 Возвращает SamplingRange
```

<a id="sym-87202"></a>

## FPoseSearchDatabaseAnimationAsset::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 186 · prototype

```
UE_API FFloatInterval FPoseSearchDatabaseAnimationAsset::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85880)

<a id="sym-87203"></a>

## FPoseSearchDatabaseAnimationAsset::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 187 · prototype

```
UE_API void FPoseSearchDatabaseAnimationAsset::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85881)

<a id="sym-87204"></a>

## FPoseSearchDatabaseAnimationAsset::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 188 · function

```
void FPoseSearchDatabaseAnimationAsset::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в SamplingRange значение NewRange
```

<a id="sym-87205"></a>

## FPoseSearchDatabaseAnimationAsset::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 192 · prototype

```
UE_API USkeletalMesh * FPoseSearchDatabaseAnimationAsset::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85882)

<a id="sym-87206"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 195 · prototype

```
UE_API UObject * FPoseSearchDatabaseAnimationAsset::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85869)

<a id="sym-87207"></a>

## FPoseSearchDatabaseAnimationAsset::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 196 · prototype

```
UE_API float FPoseSearchDatabaseAnimationAsset::GetPlayLength(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85870)

<a id="sym-87208"></a>

## FPoseSearchDatabaseAnimationAsset::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 198 · prototype

```
UE_API int32 FPoseSearchDatabaseAnimationAsset::GetNumRoles() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85871)

<a id="sym-87209"></a>

## FPoseSearchDatabaseAnimationAsset::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 199 · prototype

```
UE_API UE::PoseSearch::FRole FPoseSearchDatabaseAnimationAsset::GetRole(int32 RoleIndex) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85872)

<a id="sym-87210"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 200 · prototype

```
UE_API UAnimationAsset * FPoseSearchDatabaseAnimationAsset::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85873)

<a id="sym-87211"></a>

## FPoseSearchDatabaseAnimationAsset::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 201 · prototype

```
UE_API FTransform FPoseSearchDatabaseAnimationAsset::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85874)

<a id="sym-87212"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 203 · function

```
bool operator ==(const FPoseSearchDatabaseAnimationAsset & A,const FPoseSearchDatabaseAnimationAsset & B)
```

Текст тела в диапазоне Ctags · строки 203–217

```
205 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
206 Строка реализации — && A.AnimAsset == B.AnimAsset
207 Директива препроцессора — #if WITH_EDITORONLY_DATA
208 Строка реализации — && A.bUseSingleSample == B.bUseSingleSample
209 Строка реализации — && A.bUseGridForSampling == B.bUseGridForSampling
210 Строка реализации — && A.NumberOfHorizontalSamples == B.NumberOfHorizontalSamples
211 Строка реализации — && A.NumberOfVerticalSamples == B.NumberOfVerticalSamples
212 Строка реализации — && A.BlendParamX == B.BlendParamX
213 Строка реализации — && A.BlendParamY == B.BlendParamY
214 Строка реализации — && A.SamplingRange == B.SamplingRange
215 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
216 Строка реализации — ;
```

<a id="sym-87213"></a>

## FPoseSearchDatabaseSequence::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 244 · prototype

```
UE_API UClass * FPoseSearchDatabaseSequence::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85884)

<a id="sym-87214"></a>

## FPoseSearchDatabaseSequence::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 245 · prototype

```
UE_API bool FPoseSearchDatabaseSequence::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85885)

<a id="sym-87215"></a>

## FPoseSearchDatabaseSequence::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 246 · prototype

```
UE_API bool FPoseSearchDatabaseSequence::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85886)

<a id="sym-87216"></a>

## FPoseSearchDatabaseSequence::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 247 · function

```
FFloatInterval FPoseSearchDatabaseSequence::GetSamplingRange() const
```

AST · строки 247–247

```
247 Возвращает SamplingRange
```

<a id="sym-87217"></a>

## FPoseSearchDatabaseSequence::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 248 · function

```
void FPoseSearchDatabaseSequence::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в SamplingRange значение NewRange
```

<a id="sym-87218"></a>

## FPoseSearchDatabaseSequence::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 251 · prototype

```
UE_API UObject * FPoseSearchDatabaseSequence::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85883)

<a id="sym-87219"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 253 · function

```
bool operator ==(const FPoseSearchDatabaseSequence & A,const FPoseSearchDatabaseSequence & B)
```

Текст тела в диапазоне Ctags · строки 253–261

```
255 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
256 Строка реализации — && A.Sequence == B.Sequence
257 Директива препроцессора — #if WITH_EDITORONLY_DATA
258 Строка реализации — && A.SamplingRange == B.SamplingRange
259 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
260 Строка реализации — ;
```

<a id="sym-87220"></a>

## FPoseSearchDatabaseBlendSpace::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 312 · prototype

```
UE_API UClass * FPoseSearchDatabaseBlendSpace::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85889)

<a id="sym-87221"></a>

## FPoseSearchDatabaseBlendSpace::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 313 · prototype

```
UE_API bool FPoseSearchDatabaseBlendSpace::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85890)

<a id="sym-87222"></a>

## FPoseSearchDatabaseBlendSpace::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 314 · prototype

```
UE_API bool FPoseSearchDatabaseBlendSpace::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85891)

<a id="sym-87223"></a>

## FPoseSearchDatabaseBlendSpace::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 315 · function

```
FFloatInterval FPoseSearchDatabaseBlendSpace::GetSamplingRange() const
```

AST · строки 315–315

```
315 Возвращает SamplingRange
```

<a id="sym-87224"></a>

## FPoseSearchDatabaseBlendSpace::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 316 · prototype

```
UE_API FFloatInterval FPoseSearchDatabaseBlendSpace::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85892)

<a id="sym-87225"></a>

## FPoseSearchDatabaseBlendSpace::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 317 · prototype

```
UE_API void FPoseSearchDatabaseBlendSpace::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85893)

<a id="sym-87226"></a>

## FPoseSearchDatabaseBlendSpace::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 318 · function

```
void FPoseSearchDatabaseBlendSpace::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–318

```
318 Записывает в SamplingRange значение NewRange
```

<a id="sym-87227"></a>

## FPoseSearchDatabaseBlendSpace::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 321 · prototype

```
UE_API UObject * FPoseSearchDatabaseBlendSpace::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85887)

<a id="sym-87228"></a>

## FPoseSearchDatabaseBlendSpace::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 322 · prototype

```
UE_API float FPoseSearchDatabaseBlendSpace::GetPlayLength(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85888)

<a id="sym-87229"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 324 · function

```
bool operator ==(const FPoseSearchDatabaseBlendSpace & A,const FPoseSearchDatabaseBlendSpace & B)
```

Текст тела в диапазоне Ctags · строки 324–338

```
326 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
327 Строка реализации — && A.BlendSpace == B.BlendSpace
328 Директива препроцессора — #if WITH_EDITORONLY_DATA
329 Строка реализации — && A.bUseSingleSample == B.bUseSingleSample
330 Строка реализации — && A.bUseGridForSampling == B.bUseGridForSampling
331 Строка реализации — && A.NumberOfHorizontalSamples == B.NumberOfHorizontalSamples
332 Строка реализации — && A.NumberOfVerticalSamples == B.NumberOfVerticalSamples
333 Строка реализации — && A.BlendParamX == B.BlendParamX
334 Строка реализации — && A.BlendParamY == B.BlendParamY
335 Строка реализации — && A.SamplingRange == B.SamplingRange
336 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
337 Строка реализации — ;
```

<a id="sym-87230"></a>

## FPoseSearchDatabaseAnimComposite::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 366 · prototype

```
UE_API UClass * FPoseSearchDatabaseAnimComposite::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85895)

<a id="sym-87231"></a>

## FPoseSearchDatabaseAnimComposite::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 367 · prototype

```
UE_API bool FPoseSearchDatabaseAnimComposite::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85896)

<a id="sym-87232"></a>

## FPoseSearchDatabaseAnimComposite::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 368 · prototype

```
UE_API bool FPoseSearchDatabaseAnimComposite::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85897)

<a id="sym-87233"></a>

## FPoseSearchDatabaseAnimComposite::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 369 · function

```
FFloatInterval FPoseSearchDatabaseAnimComposite::GetSamplingRange() const
```

AST · строки 369–369

```
369 Возвращает SamplingRange
```

<a id="sym-87234"></a>

## FPoseSearchDatabaseAnimComposite::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 370 · function

```
void FPoseSearchDatabaseAnimComposite::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в SamplingRange значение NewRange
```

<a id="sym-87235"></a>

## FPoseSearchDatabaseAnimComposite::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 373 · prototype

```
UE_API UObject * FPoseSearchDatabaseAnimComposite::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85894)

<a id="sym-87236"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 375 · function

```
bool operator ==(const FPoseSearchDatabaseAnimComposite & A,const FPoseSearchDatabaseAnimComposite & B)
```

Текст тела в диапазоне Ctags · строки 375–383

```
377 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
378 Строка реализации — && A.AnimComposite == B.AnimComposite
379 Директива препроцессора — #if WITH_EDITORONLY_DATA
380 Строка реализации — && A.SamplingRange == B.SamplingRange
381 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
382 Строка реализации — ;
```

<a id="sym-87237"></a>

## FPoseSearchDatabaseAnimMontage::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 411 · prototype

```
UE_API UClass * FPoseSearchDatabaseAnimMontage::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85899)

<a id="sym-87238"></a>

## FPoseSearchDatabaseAnimMontage::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 412 · prototype

```
UE_API bool FPoseSearchDatabaseAnimMontage::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85900)

<a id="sym-87239"></a>

## FPoseSearchDatabaseAnimMontage::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 413 · prototype

```
UE_API bool FPoseSearchDatabaseAnimMontage::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85901)

<a id="sym-87240"></a>

## FPoseSearchDatabaseAnimMontage::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 414 · function

```
FFloatInterval FPoseSearchDatabaseAnimMontage::GetSamplingRange() const
```

AST · строки 414–414

```
414 Возвращает SamplingRange
```

<a id="sym-87241"></a>

## FPoseSearchDatabaseAnimMontage::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 415 · function

```
void FPoseSearchDatabaseAnimMontage::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 415–415

```
415 Записывает в SamplingRange значение NewRange
```

<a id="sym-87242"></a>

## FPoseSearchDatabaseAnimMontage::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 418 · prototype

```
UE_API UObject * FPoseSearchDatabaseAnimMontage::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85898)

<a id="sym-87243"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 420 · function

```
bool operator ==(const FPoseSearchDatabaseAnimMontage & A,const FPoseSearchDatabaseAnimMontage & B)
```

Текст тела в диапазоне Ctags · строки 420–428

```
422 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
423 Строка реализации — && A.AnimMontage == B.AnimMontage
424 Директива препроцессора — #if WITH_EDITORONLY_DATA
425 Строка реализации — && A.SamplingRange == B.SamplingRange
426 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
427 Строка реализации — ;
```

<a id="sym-87244"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 461 · prototype

```
UE_API UClass * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetStaticClass() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85909)

<a id="sym-87245"></a>

## FPoseSearchDatabaseMultiAnimAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 462 · prototype

```
UE_API bool FPoseSearchDatabaseMultiAnimAsset::IsLooping() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85910)

<a id="sym-87246"></a>

## FPoseSearchDatabaseMultiAnimAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 463 · prototype

```
UE_API bool FPoseSearchDatabaseMultiAnimAsset::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85911)

<a id="sym-87247"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 464 · function

```
FFloatInterval FPoseSearchDatabaseMultiAnimAsset::GetSamplingRange() const
```

AST · строки 464–464

```
464 Возвращает SamplingRange
```

<a id="sym-87248"></a>

## FPoseSearchDatabaseMultiAnimAsset::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 465 · prototype

```
UE_API void FPoseSearchDatabaseMultiAnimAsset::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85912)

<a id="sym-87249"></a>

## FPoseSearchDatabaseMultiAnimAsset::SetSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 466 · function

```
void FPoseSearchDatabaseMultiAnimAsset::SetSamplingRange(const FFloatInterval & NewRange)
```

Выполняет присваивание SamplingRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–466

```
466 Записывает в SamplingRange значение NewRange
```

<a id="sym-87250"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 470 · prototype

```
UE_API USkeletalMesh * FPoseSearchDatabaseMultiAnimAsset::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85902)

<a id="sym-87251"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 473 · prototype

```
UE_API UObject * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85903)

<a id="sym-87252"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 474 · prototype

```
UE_API float FPoseSearchDatabaseMultiAnimAsset::GetPlayLength(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85904)

<a id="sym-87253"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 475 · prototype

```
UE_API int32 FPoseSearchDatabaseMultiAnimAsset::GetNumRoles() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85905)

<a id="sym-87254"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 476 · prototype

```
UE_API UE::PoseSearch::FRole FPoseSearchDatabaseMultiAnimAsset::GetRole(int32 RoleIndex) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85906)

<a id="sym-87255"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 477 · prototype

```
UE_API UAnimationAsset * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85907)

<a id="sym-87256"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 478 · prototype

```
UE_API FTransform FPoseSearchDatabaseMultiAnimAsset::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85908)

<a id="sym-87257"></a>

## operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 480 · function

```
bool operator ==(const FPoseSearchDatabaseMultiAnimAsset & A,const FPoseSearchDatabaseMultiAnimAsset & B)
```

Текст тела в диапазоне Ctags · строки 480–490

```
482 Возвращает — return static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(A) == static_cast<const FPoseSearchDatabaseAnimationAssetBase&>(B)
483 Строка реализации — && A.MultiAnimAsset == B.MultiAnimAsset
484 Директива препроцессора — #if WITH_EDITORONLY_DATA
485 Строка реализации — && A.NumberOfHorizontalSamples == B.NumberOfHorizontalSamples
486 Строка реализации — && A.NumberOfVerticalSamples == B.NumberOfVerticalSamples
487 Строка реализации — && A.SamplingRange == B.SamplingRange
488 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
489 Строка реализации — ;
```

<a id="sym-87258"></a>

## UPoseSearchDatabase::DECLARE_MULTICAST_DELEGATE

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 627 · prototype

```
UPoseSearchDatabase::DECLARE_MULTICAST_DELEGATE(FOnDerivedDataRebuildMulticaster)
```

Явное объявление · строки 627–627

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDerivedDataRebuildMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-87259"></a>

## UPoseSearchDatabase::DECLARE_MULTICAST_DELEGATE

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 630 · prototype

```
UPoseSearchDatabase::DECLARE_MULTICAST_DELEGATE(FOnSynchronizeWithExternalDependenciesMulticaster)
```

Явное объявление · строки 630–630

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSynchronizeWithExternalDependenciesMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-87260"></a>

## UPoseSearchDatabase::~UPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 635 · prototype

```
UE_API UPoseSearchDatabase::~UPoseSearchDatabase()
```

[Разбор связанной реализации](symbols-0086.md#sym-85913)

<a id="sym-87261"></a>

## UPoseSearchDatabase::SetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 637 · prototype

```
UE_API void UPoseSearchDatabase::SetSearchIndex(const UE::PoseSearch::FSearchIndex & SearchIndex)
```

[Разбор связанной реализации](symbols-0086.md#sym-85914)

<a id="sym-87262"></a>

## UPoseSearchDatabase::GetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 638 · prototype

```
UE_API const UE::PoseSearch::FSearchIndex & UPoseSearchDatabase::GetSearchIndex() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85920)

<a id="sym-87263"></a>

## UPoseSearchDatabase::GetSkipSearchIfPossible

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 641 · prototype

```
UE_API bool UPoseSearchDatabase::GetSkipSearchIfPossible() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85934)

<a id="sym-87264"></a>

## UPoseSearchDatabase::GetPoseIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 646 · prototype

```
UE_API int32 UPoseSearchDatabase::GetPoseIndex(const UObject * AnimationAsset,float AnimationAssetTime,bool bMirrored,const FVector & BlendParameters,const UE::PoseSearch::FStackAssetIndexes * AssetIndexesToConsider=nullptr) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85921)

Комментарий исходника

```
given an AnimationAsset, a normalized time AnimationAssetTime (in [0-1] range for blend spaces), and mirror state bMirrored
will retrieve the associated pose index from this database closest in distance to BlendParameters.
It'll return INDEX_NONE if it cannot find a pose
```

<a id="sym-87265"></a>

## UPoseSearchDatabase::AddAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 650 · prototype

```
UE_API void UPoseSearchDatabase::AddAnimationAsset(FInstancedStruct AnimationAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85922)

<a id="sym-87266"></a>

## UPoseSearchDatabase::AddAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 652 · prototype

```
UE_API void UPoseSearchDatabase::AddAnimationAsset(const FPoseSearchDatabaseAnimationAsset & AnimationAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85923)

<a id="sym-87267"></a>

## UPoseSearchDatabase::InsertAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 654 · prototype

```
UE_API void UPoseSearchDatabase::InsertAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0086.md#sym-85924)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87268"></a>

## UPoseSearchDatabase::RemoveAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 655 · prototype

```
UE_API void UPoseSearchDatabase::RemoveAnimationAssetAt(int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0086.md#sym-85925)

<a id="sym-87269"></a>

## UPoseSearchDatabase::SetAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 657 · prototype

```
UE_API void UPoseSearchDatabase::SetAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0086.md#sym-85926)

<a id="sym-87270"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 660 · prototype

```
UE_API const FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(int32 AnimationAssetIndex) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85927)

<a id="sym-87271"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 663 · prototype

```
UE_API const FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85931)

<a id="sym-87272"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 666 · prototype

```
UE_API FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0086.md#sym-85928)

<a id="sym-87273"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 668 · prototype

```
UE_API FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85932)

<a id="sym-87274"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 670 · prototype

```
const TDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(int32 AnimationAssetIndex) const
```

[Разбор связанной реализации](symbols-0088.md#sym-87315)

<a id="sym-87275"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 671 · prototype

```
const TDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset) const
```

[Разбор связанной реализации](symbols-0088.md#sym-87316)

<a id="sym-87276"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 672 · prototype

```
TDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0088.md#sym-87317)

<a id="sym-87277"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 673 · prototype

```
TDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset)
```

[Разбор связанной реализации](symbols-0088.md#sym-87318)

<a id="sym-87278"></a>

## UPoseSearchDatabase::GetRealAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 675 · prototype

```
UE_API float UPoseSearchDatabase::GetRealAssetTime(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85946)

<a id="sym-87279"></a>

## UPoseSearchDatabase::GetNormalizedAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 676 · prototype

```
UE_API float UPoseSearchDatabase::GetNormalizedAssetTime(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85947)

<a id="sym-87280"></a>

## UPoseSearchDatabase::PostLoad

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 679 · prototype

```
UE_API void UPoseSearchDatabase::PostLoad()
```

[Разбор связанной реализации](symbols-0086.md#sym-85935)

Комментарий исходника

```
Begin UObject
```

<a id="sym-87281"></a>

## UPoseSearchDatabase::PreSaveRoot

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 680 · prototype

```
UE_API void UPoseSearchDatabase::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0086.md#sym-85944)

<a id="sym-87282"></a>

## UPoseSearchDatabase::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 681 · prototype

```
UE_API void UPoseSearchDatabase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0086.md#sym-85945)

<a id="sym-87283"></a>

## UPoseSearchDatabase::Search

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 685 · prototype

```
UE_API UE::PoseSearch::FSearchResult UPoseSearchDatabase::Search(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85954)

Комментарий исходника

```
deprecate in favor of Search(UE::PoseSearch::FSearchContext& SearchContext, UE::PoseSearch::FSearchResults& SearchResults) once we settle on FSearchResults API signatures
```

<a id="sym-87284"></a>

## UPoseSearchDatabase::SearchContinuingPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 687 · prototype

```
UE_API UE::PoseSearch::FSearchResult UPoseSearchDatabase::SearchContinuingPose(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85955)

Комментарий исходника

```
deprecate in favor of SearchContinuingPose(UE::PoseSearch::FSearchContext& SearchContext, UE::PoseSearch::FSearchResults& SearchResults) once we settle on FSearchResults API signatures
```

<a id="sym-87285"></a>

## UPoseSearchDatabase::Search

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 690 · prototype

```
UE_API void UPoseSearchDatabase::Search(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85948)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87286"></a>

## UPoseSearchDatabase::SearchContinuingPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 692 · prototype

```
UE_API void UPoseSearchDatabase::SearchContinuingPose(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85958)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87287"></a>

## UPoseSearchDatabase::Contains

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 694 · prototype

```
UE_API bool UPoseSearchDatabase::Contains(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85936)

<a id="sym-87288"></a>

## UPoseSearchDatabase::GetNumAnimationAssets

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 697 · prototype

```
UE_API int32 UPoseSearchDatabase::GetNumAnimationAssets() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85929)

<a id="sym-87289"></a>

## UPoseSearchDatabase::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 700 · prototype

```
UE_API UObject * UPoseSearchDatabase::GetAnimationAsset(int32 Index) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85930)

<a id="sym-87290"></a>

## UPoseSearchDatabase::GetNumberOfPrincipalComponents

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 703 · prototype

```
UE_API int32 UPoseSearchDatabase::GetNumberOfPrincipalComponents() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85933)

<a id="sym-87291"></a>

## UPoseSearchDatabase::BeginCacheForCookedPlatformData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 705 · prototype

```
UE_API void UPoseSearchDatabase::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0086.md#sym-85941)

<a id="sym-87292"></a>

## UPoseSearchDatabase::IsCachedCookedPlatformDataLoaded

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 706 · prototype

```
UE_API bool UPoseSearchDatabase::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0086.md#sym-85942)

<a id="sym-87293"></a>

## UPoseSearchDatabase::RegisterOnDerivedDataRebuild

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 709 · function

```
void UPoseSearchDatabase::RegisterOnDerivedDataRebuild(const FOnDerivedDataRebuild & Delegate)
```

Передаёт управление OnDerivedDataRebuild.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 709–709

```
709 Вызывает OnDerivedDataRebuild.Add(Delegate)
```

<a id="sym-87294"></a>

## UPoseSearchDatabase::UnregisterOnDerivedDataRebuild

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 710 · function

```
void UPoseSearchDatabase::UnregisterOnDerivedDataRebuild(FDelegateUserObject Unregister)
```

Передаёт управление OnDerivedDataRebuild.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 710–710

```
710 Вызывает OnDerivedDataRebuild.RemoveAll(Unregister)
```

<a id="sym-87295"></a>

## UPoseSearchDatabase::NotifyDerivedDataRebuild

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 711 · function

```
void UPoseSearchDatabase::NotifyDerivedDataRebuild() const
```

Передаёт управление OnDerivedDataRebuild.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 711–711

```
711 Вызывает OnDerivedDataRebuild.Broadcast()
```

<a id="sym-87296"></a>

## UPoseSearchDatabase::RegisterOnSynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 714 · function

```
void UPoseSearchDatabase::RegisterOnSynchronizeWithExternalDependencies(const FOnSynchronizeWithExternalDependencies & Delegate)
```

Передаёт управление OnSynchronizeWithExternalDependencies.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 714–714

```
714 Вызывает OnSynchronizeWithExternalDependencies.Add(Delegate)
```

<a id="sym-87297"></a>

## UPoseSearchDatabase::UnregisterOnSynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 715 · function

```
void UPoseSearchDatabase::UnregisterOnSynchronizeWithExternalDependencies(FDelegateUserObject Unregister)
```

Передаёт управление OnSynchronizeWithExternalDependencies.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 715–715

```
715 Вызывает OnSynchronizeWithExternalDependencies.RemoveAll(Unregister)
```

<a id="sym-87298"></a>

## UPoseSearchDatabase::NotifySynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 716 · function

```
void UPoseSearchDatabase::NotifySynchronizeWithExternalDependencies() const
```

Передаёт управление OnSynchronizeWithExternalDependencies.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 716–716

```
716 Вызывает OnSynchronizeWithExternalDependencies.Broadcast()
```

<a id="sym-87299"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 718 · prototype

```
UE_API void UPoseSearchDatabase::SynchronizeWithExternalDependencies()
```

[Разбор связанной реализации](symbols-0086.md#sym-85937)

<a id="sym-87300"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 719 · prototype

```
UE_API void UPoseSearchDatabase::SynchronizeWithExternalDependencies(TConstArrayView<UAnimSequenceBase * > SequencesBase)
```

[Разбор связанной реализации](symbols-0086.md#sym-85939)

<a id="sym-87301"></a>

## UPoseSearchDatabase::TestSynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 723 · prototype

```
UE_API void UPoseSearchDatabase::TestSynchronizeWithExternalDependencies()
```

[Разбор связанной реализации](symbols-0086.md#sym-85943)

<a id="sym-87302"></a>

## UPoseSearchDatabase::GetAssetIndexesForSourceAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 726 · prototype

```
UE_API TConstArrayView<int32> UPoseSearchDatabase::GetAssetIndexesForSourceAsset(const UObject * SourceAsset) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85916)

<a id="sym-87303"></a>

## UPoseSearchDatabase::CalculateDynamicWeightsSqrt

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 728 · prototype

```
UE_API TConstArrayView<float> UPoseSearchDatabase::CalculateDynamicWeightsSqrt(TArrayView<float> DynamicWeightsSqrtBuffer) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85917)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87304"></a>

## UPoseSearchDatabase::AppendToClassSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 731 · prototype

```
UE_API void UPoseSearchDatabase::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0086.md#sym-85919)

<a id="sym-87305"></a>

## UPoseSearchDatabase::SearchPCAKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 735 · prototype

```
void UPoseSearchDatabase::SearchPCAKDTree(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85960)

<a id="sym-87306"></a>

## UPoseSearchDatabase::SearchVPTree

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 736 · prototype

```
void UPoseSearchDatabase::SearchVPTree(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85963)

<a id="sym-87307"></a>

## UPoseSearchDatabase::SearchBruteForce

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 737 · prototype

```
void UPoseSearchDatabase::SearchBruteForce(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85964)

<a id="sym-87308"></a>

## UPoseSearchDatabase::SearchEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 738 · prototype

```
void UPoseSearchDatabase::SearchEvent(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85965)

<a id="sym-87309"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 742 · prototype

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,TConstArrayView<const UObject * > AssetsToConsider) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85951)

<a id="sym-87310"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 743 · prototype

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,const UE::PoseSearch::FStackAssetSet * AssetsToConsider) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85952)

<a id="sym-87311"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 744 · prototype

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,const UE::PoseSearch::FStackDatabaseToAssetIndexes * AssetIndexesToConsiderPerDatabase) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85953)

<a id="sym-87312"></a>

## UPoseSearchDatabase::PopulateNonSelectableIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 747 · prototype

```
void UPoseSearchDatabase::PopulateNonSelectableIdx(FNonSelectableIdx & NonSelectableIdx,UE::PoseSearch::FSearchContext & SearchContext,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend,TConstArrayView<float> DynamicWeightsSqrt) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85950)

<a id="sym-87313"></a>

## UPoseSearchDatabase::UpdateCachedProperties

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 753 · prototype

```
void UPoseSearchDatabase::UpdateCachedProperties()
```

[Разбор связанной реализации](symbols-0086.md#sym-85915)

<a id="sym-87314"></a>

## UPoseSearchDatabase::ExtractCostAddends

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 754 · prototype

```
void UPoseSearchDatabase::ExtractCostAddends(const UE::PoseSearch::FSearchContext & SearchContext,bool bIsContinuingPoseSearch,float & ContinuingPoseCostAddend,float & ContinuingInteractionCostAddend,float & ContinuingContextInteractionCostAddend) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85956)

<a id="sym-87315"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 758 · function

```
const TDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(int32 AnimationAssetIndex) const
```

AST · строки 758–768

```
760 Если (std::is_same<TDatabaseAnimationAsset, FPoseSearchDatabaseAnimationAsset>::value || std::is_same<TDatabaseAnimationAsset, FPoseSearchDatabaseAnimationAssetBase>::value)
764   Возвращает reinterpret_cast<const TDatabaseAnimationAsset*>(GetDatabaseAnimationAsset(AnimationAssetIndex))
767 Возвращает nullptr
```

<a id="sym-87316"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 771 · function

```
const TDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset) const
```

AST с фрагментами · строки 771–776

```
773 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetDatabaseAnimationAsset<TDatabaseAnimationAsset>(SearchIndexAsset.GetSourceAssetIdx());
775 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87317"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 779 · function

```
TDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(int32 AnimationAssetIndex)
```

AST · строки 779–789

```
781 Если (std::is_same<TDatabaseAnimationAsset, FPoseSearchDatabaseAnimationAsset>::value || std::is_same<TDatabaseAnimationAsset, FPoseSearchDatabaseAnimationAssetBase>::value)
785   Возвращает reinterpret_cast<TDatabaseAnimationAsset*>(GetMutableDatabaseAnimationAsset(AnimationAssetIndex))
788 Возвращает nullptr
```

<a id="sym-87318"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDatabase.h, строка 792 · function

```
TDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset)
```

AST с фрагментами · строки 792–797

```
794 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetMutableDatabaseAnimationAsset<TDatabaseAnimationAsset>(SearchIndexAsset.GetSourceAssetIdx());
796 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-87319"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDefines.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPoseSearch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-87320"></a>

## UE::PoseSearch::TMax

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDefines.h, строка 51 · function

```
int32 UE::PoseSearch::TMax(int32 A,int32 B)
```

AST · строки 51–51

```
51 Возвращает (A > B ? A : B)
```

<a id="sym-87321"></a>

## UE::PoseSearch::TAlignOf

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDefines.h, строка 52 · function

```
int32 UE::PoseSearch::TAlignOf()
```

AST · строки 52–52

```
52 Возвращает TMax(alignof(ElementType), 16)
```

<a id="sym-87322"></a>

## UE::PoseSearch::ENUM_CLASS_FLAGS

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 27 · prototype

```
UE::PoseSearch::ENUM_CLASS_FLAGS(ERequestAsyncBuildFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-87323"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 39 · prototype

```
UE_API EAsyncBuildIndexResult UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(const UPoseSearchDatabase * Database,ERequestAsyncBuildFlag Flag)
```

[Разбор связанной реализации](symbols-0087.md#sym-86065)

<a id="sym-87324"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Clear

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 41 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Clear()
```

[Разбор связанной реализации](symbols-0087.md#sym-86066)

<a id="sym-87325"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::FAsyncPoseSearchDatabasesManagement

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 44 · prototype

```
UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::FAsyncPoseSearchDatabasesManagement()
```

[Разбор связанной реализации](symbols-0087.md#sym-86045)

<a id="sym-87326"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::~FAsyncPoseSearchDatabasesManagement

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 45 · prototype

```
UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::~FAsyncPoseSearchDatabasesManagement()
```

[Разбор связанной реализации](symbols-0087.md#sym-86046)

<a id="sym-87327"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Get

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 47 · prototype

```
FAsyncPoseSearchDatabasesManagement & UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Get()
```

[Разбор связанной реализации](symbols-0087.md#sym-86044)

<a id="sym-87328"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndexInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 48 · prototype

```
EAsyncBuildIndexResult UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndexInternal(const UPoseSearchDatabase * Database,ERequestAsyncBuildFlag Flag)
```

[Разбор связанной реализации](symbols-0087.md#sym-86064)

<a id="sym-87329"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectModified

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 50 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86049)

<a id="sym-87330"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectTransacted

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 51 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86052)

<a id="sym-87331"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnPackageReloaded

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 52 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnPackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86053)

<a id="sym-87332"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnPreObjectPropertyChanged

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 53 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnPreObjectPropertyChanged(UObject * InObject,const FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0087.md#sym-86054)

<a id="sym-87333"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectPropertyChanged

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 54 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86055)

<a id="sym-87334"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Shutdown

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 56 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Shutdown()
```

[Разбор связанной реализации](symbols-0087.md#sym-86056)

<a id="sym-87335"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::StartQueuedTasks

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 57 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::StartQueuedTasks(int32 MaxActiveTasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-87336"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::PreModified

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 58 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::PreModified(UObject * Object,EObjectFlags ObjectFlagsToCheck)
```

[Разбор связанной реализации](symbols-0087.md#sym-86050)

<a id="sym-87337"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::PostModified

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 59 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::PostModified(UObject * Object,EObjectFlags ObjectFlagsToCheck)
```

[Разбор связанной реализации](symbols-0087.md#sym-86051)

<a id="sym-87338"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Tick

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 62 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86057)

Комментарий исходника

```
Begin FTickableGameObject
```

<a id="sym-87339"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetTickableTickType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 63 · function

```
ETickableTickType UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetTickableTickType() const
```

AST · строки 63–63

```
63 Возвращает ETickableTickType::Always
```

<a id="sym-87340"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetStatId

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 64 · prototype

```
TStatId UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetStatId() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86062)

<a id="sym-87341"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::IsTickableWhenPaused

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 65 · function

```
bool UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-87342"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::IsTickableInEditor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 66 · function

```
bool UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-87343"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::TickCook

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 70 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::TickCook(float DeltaTime,bool bCookCompete)
```

[Разбор связанной реализации](symbols-0087.md#sym-86061)

Комментарий исходника

```
Begin FTickableCookObject
```

<a id="sym-87344"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 74 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86063)

Комментарий исходника

```
Begin FGCObject
```

<a id="sym-87345"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetReferencerName

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 75 · function

```
FString UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAsyncPoseSearchDatabaseManagement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает TEXT("FAsyncPoseSearchDatabaseManagement")
```

<a id="sym-87346"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::CollectDatabasesToSynchronize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 78 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::CollectDatabasesToSynchronize(UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86047)

<a id="sym-87347"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::SynchronizeDatabases

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 79 · prototype

```
void UE::PoseSearch::FAsyncPoseSearchDatabasesManagement::SynchronizeDatabases()
```

[Разбор связанной реализации](symbols-0087.md#sym-86048)

<a id="sym-87348"></a>

## UE::PoseSearch::FAsyncPoseSearchDatabasesManagementCache::operator ()

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedData.h, строка 102 · prototype

```
UE_API EAsyncBuildIndexResult UE::PoseSearch::FAsyncPoseSearchDatabasesManagementCache::operator ()(const UPoseSearchDatabase * Database,ERequestAsyncBuildFlag RequestAsyncBuildFlag=ERequestAsyncBuildFlag::ContinueRequest)
```

[Разбор связанной реализации](symbols-0087.md#sym-86067)

<a id="sym-87349"></a>

## UE::PoseSearch::GetNonPackageOuter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 20 · function

```
UObject * UE::PoseSearch::GetNonPackageOuter(UObject * Object)
```

AST · строки 20–30

```
22 Если (UObject* Outer = Object->GetOuter())
24   Если (!Outer->IsA<UPackage>())
26     Возвращает Outer
29 Возвращает nullptr
```

<a id="sym-87350"></a>

## UE::PoseSearch::FPartialKeyHashes::FEntry::CheckDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 42 · function

```
bool UE::PoseSearch::FPartialKeyHashes::FEntry::CheckDependencies(TArrayView<UObject * > OtherDependencies) const
```

AST · строки 42–60

```
44 Ветка препроцессора — #if DO_CHECK
45   Если (Dependencies.Num() != OtherDependencies.Num())
47     Возвращает false
50   Цикл — for (int32 DependencyIndex = 0; DependencyIndex < Dependencies.Num(); ++DependencyIndex)
52     Если (Dependencies[DependencyIndex] != OtherDependencies[DependencyIndex])
54       Возвращает false
59 Возвращает true
```

<a id="sym-87351"></a>

## UE::PoseSearch::FPartialKeyHashes::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 67 · function

```
void UE::PoseSearch::FPartialKeyHashes::Reset()
```

Передаёт управление Entries.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Entries.Reset()
```

<a id="sym-87352"></a>

## UE::PoseSearch::FPartialKeyHashes::InvalidateKeysFor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 72 · function

```
void UE::PoseSearch::FPartialKeyHashes::InvalidateKeysFor(UObject * Object)
```

AST · строки 72–79

```
74 Если (UObject* NonPackageOuter = GetNonPackageOuter(Object))
76   Вызывает Entries.Remove(NonPackageOuter)
78 Вызывает Entries.Remove(Object)
```

<a id="sym-87353"></a>

## UE::PoseSearch::FPartialKeyHashes::Add

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 81 · function

```
const FEntry * UE::PoseSearch::FPartialKeyHashes::Add(FObjectKey & ObjectKey,const HashDigestType & Hash,TArrayView<UObject * > Dependencies)
```

AST · строки 81–96

```
83 Вызывает check(!Hash.IsZero())
85 Если (FEntry* OldEntry = Entries.Find(ObjectKey))
87   Вызывает check(OldEntry->Hash == Hash)
88   Вызывает check(OldEntry->CheckDependencies(Dependencies))
89   Возвращает OldEntry
92 Объявляет — FEntry& NewEntry = Entries.Add(ObjectKey);
93 Записывает в NewEntry.Hash значение Hash
94 Записывает в NewEntry.Dependencies значение Dependencies
95 Возвращает &NewEntry
```

<a id="sym-87354"></a>

## UE::PoseSearch::FPartialKeyHashes::FindAndRemoveResolved

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 98 · function

```
FEntry * UE::PoseSearch::FPartialKeyHashes::FindAndRemoveResolved(FObjectKey & ObjectKey)
```

AST · строки 98–122

```
100 Если (FPair* Pair = Entries.FindPair(ObjectKey))
103   Если (!Pair->Key.ResolveObjectPtr())
105     Вызывает Entries.Remove(ObjectKey)
106     Возвращает nullptr
109   Перебор — for (FObjectKey& Dependency : Pair->Value.Dependencies)
111     Если (!Dependency.ResolveObjectPtr())
113       Вызывает Entries.Remove(ObjectKey)
114       Возвращает nullptr
118   Возвращает &Pair->Value
121 Возвращает nullptr
```

<a id="sym-87355"></a>

## UE::PoseSearch::FPartialKeyHashes::Find

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 124 · function

```
const FEntry * UE::PoseSearch::FPartialKeyHashes::Find(const FObjectKey & ObjectKey) const
```

Возвращает результат Entries.Find с аргументами ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Entries.Find(ObjectKey)
```

<a id="sym-87356"></a>

## UE::PoseSearch::FPartialKeyHashes::FEntries::FindPair

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 131 · function

```
FPair * UE::PoseSearch::FPartialKeyHashes::FEntries::FindPair(const FObjectKey & ObjectKey)
```

Возвращает результат Pairs.Find с аргументами ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Pairs.Find(ObjectKey)
```

<a id="sym-87357"></a>

## UE::PoseSearch::FPartialKeyHashes::GetEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 137 · function

```
const FEntries & UE::PoseSearch::FPartialKeyHashes::GetEntries() const
```

Границы Ctags · строки 137–140

```
139 Возвращает Entries
```

<a id="sym-87358"></a>

## UE::PoseSearch::FKeyBuilder::UE_NONCOPYABLE

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 153 · prototype

```
UE::PoseSearch::FKeyBuilder::UE_NONCOPYABLE(FKeyBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-87359"></a>

## UE::PoseSearch::FKeyBuilder::FKeyBuilder

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 155 · prototype

```
UE::PoseSearch::FKeyBuilder::FKeyBuilder()
```

[Разбор связанной реализации](symbols-0087.md#sym-86068)

<a id="sym-87360"></a>

## UE::PoseSearch::FKeyBuilder::FKeyBuilder

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 158 · prototype

```
UE::PoseSearch::FKeyBuilder::FKeyBuilder(const UObject * Object,bool bUseDataVer,bool bPerformConditionalPostLoadIfRequired,FPartialKeyHashes * PartialKeyHashes=nullptr,bool bInPerformSequenceResidencyRequests=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86069)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87361"></a>

## UE::PoseSearch::FKeyBuilder::ValidateAgainst

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 161 · prototype

```
bool UE::PoseSearch::FKeyBuilder::ValidateAgainst(const FKeyBuilder & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86087)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87362"></a>

## UE::PoseSearch::FKeyBuilder::Seek

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 167 · prototype

```
void UE::PoseSearch::FKeyBuilder::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-0087.md#sym-86070)

Комментарий исходника

```
Begin FArchive Interface
```

<a id="sym-87363"></a>

## UE::PoseSearch::FKeyBuilder::ShouldSkipProperty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 168 · prototype

```
bool UE::PoseSearch::FKeyBuilder::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86071)

<a id="sym-87364"></a>

## UE::PoseSearch::FKeyBuilder::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 169 · prototype

```
void UE::PoseSearch::FKeyBuilder::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0087.md#sym-86072)

<a id="sym-87365"></a>

## UE::PoseSearch::FKeyBuilder::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 170 · prototype

```
FArchive & UE::PoseSearch::FKeyBuilder::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0087.md#sym-86074)

<a id="sym-87366"></a>

## UE::PoseSearch::FKeyBuilder::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 171 · prototype

```
FArchive & UE::PoseSearch::FKeyBuilder::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0087.md#sym-86075)

<a id="sym-87367"></a>

## UE::PoseSearch::FKeyBuilder::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 172 · prototype

```
FArchive & UE::PoseSearch::FKeyBuilder::operator <<(class UObject * & Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86077)

<a id="sym-87368"></a>

## UE::PoseSearch::FKeyBuilder::GetArchiveName

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 173 · prototype

```
FString UE::PoseSearch::FKeyBuilder::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86079)

<a id="sym-87369"></a>

## UE::PoseSearch::FKeyBuilder::AnyAssetNotFullyLoaded

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 176 · prototype

```
bool UE::PoseSearch::FKeyBuilder::AnyAssetNotFullyLoaded() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86080)

<a id="sym-87370"></a>

## UE::PoseSearch::FKeyBuilder::AnyAssetNotReady

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 177 · prototype

```
bool UE::PoseSearch::FKeyBuilder::AnyAssetNotReady() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86081)

<a id="sym-87371"></a>

## UE::PoseSearch::FKeyBuilder::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 178 · prototype

```
FIoHash UE::PoseSearch::FKeyBuilder::Finalize()
```

[Разбор связанной реализации](symbols-0087.md#sym-86082)

<a id="sym-87372"></a>

## UE::PoseSearch::FKeyBuilder::GetDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 179 · prototype

```
const TSet<const UObject * > & UE::PoseSearch::FKeyBuilder::GetDependencies() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86083)

<a id="sym-87373"></a>

## UE::PoseSearch::FKeyBuilder::ShouldInclude

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 186 · prototype

```
bool UE::PoseSearch::FKeyBuilder::ShouldInclude(const UObject * Object,EObjectFlags ObjectFlagsToCheck)
```

[Разбор связанной реализации](symbols-0087.md#sym-86085)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87374"></a>

## UE::PoseSearch::FKeyBuilder::IsExcludedType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 190 · prototype

```
bool UE::PoseSearch::FKeyBuilder::IsExcludedType(const UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86084)

Комментарий исходника

```
to keep the key generation lightweight, we don't hash these types
```

<a id="sym-87375"></a>

## UE::PoseSearch::FKeyBuilder::IsAddNameOnlyType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 193 · prototype

```
bool UE::PoseSearch::FKeyBuilder::IsAddNameOnlyType(const UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86086)

Комментарий исходника

```
to keep the key generation lightweight, we hash only the full names for these types. Object(s) will be added to Dependencies
```

<a id="sym-87376"></a>

## UE::PoseSearch::FKeyBuilder::SerializeObjectInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 212 · prototype

```
void UE::PoseSearch::FKeyBuilder::SerializeObjectInternal(UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86078)

<a id="sym-87377"></a>

## UE::PoseSearch::FKeyBuilder::TryAddDependency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 213 · prototype

```
FArchive & UE::PoseSearch::FKeyBuilder::TryAddDependency(UObject * Object)
```

[Разбор связанной реализации](symbols-0087.md#sym-86076)

<a id="sym-87378"></a>

## UE::PoseSearch::FKeyBuilder::GetPartialKeyHashes

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 215 · function

```
FPartialKeyHashes & UE::PoseSearch::FKeyBuilder::GetPartialKeyHashes()
```

Границы Ctags · строки 215–215

```
215 Возвращает ExternalPartialKeyHashes ? *ExternalPartialKeyHashes : InternalPartialKeyHashes
```

<a id="sym-87379"></a>

## UE::PoseSearch::FKeyBuilder::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchDerivedDataKey.h, строка 216 · prototype

```
FArchive & UE::PoseSearch::FKeyBuilder::operator <<(FStringBuilderBase & StringBuilderBase)
```

[Разбор связанной реализации](symbols-0087.md#sym-86073)

<a id="sym-87380"></a>

## FPoseSearchEvent::IsValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchEvent.h, строка 16 · prototype

```
bool FPoseSearchEvent::IsValid() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86089)

<a id="sym-87381"></a>

## FPoseSearchEvent::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchEvent.h, строка 17 · prototype

```
void FPoseSearchEvent::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86090)

<a id="sym-87382"></a>

## FPoseSearchEvent::GetPlayRateOverriddenEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchEvent.h, строка 18 · prototype

```
UE_INTERNAL UE_API FPoseSearchEvent FPoseSearchEvent::GetPlayRateOverriddenEvent(const FFloatInterval & PlayRateRangeBase) const
```

Реализация для этой записи пока не установлена.

<a id="sym-87383"></a>

## UPoseSearchEventLibrary::UpdatePoseSearchEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchEvent.h, строка 52 · prototype

```
void UPoseSearchEventLibrary::UpdatePoseSearchEvent(const FPoseSearchEvent & InNewEvent,bool bIsNewEventValid,float DeltaSeconds,FPoseSearchEvent & InOutCurrentEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86092)

<a id="sym-87384"></a>

## UPoseSearchFeatureChannel::GetChannelCardinality

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 84 · function

```
int32 UPoseSearchFeatureChannel::GetChannelCardinality() const
```

AST · строки 84–84

```
84 Вызывает checkSlow(ChannelCardinality >= 0)
84 Возвращает ChannelCardinality
```

<a id="sym-87385"></a>

## UPoseSearchFeatureChannel::GetChannelDataOffset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 85 · function

```
int32 UPoseSearchFeatureChannel::GetChannelDataOffset() const
```

AST · строки 85–85

```
85 Вызывает checkSlow(ChannelDataOffset >= 0)
85 Возвращает ChannelDataOffset
```

<a id="sym-87386"></a>

## UPoseSearchFeatureChannel::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 88 · prototype

```
bool UPoseSearchFeatureChannel::Finalize(UPoseSearchSchema * Schema)
```

Явное объявление · строки 88–88

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-87387"></a>

## UPoseSearchFeatureChannel::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 91 · prototype

```
void UPoseSearchFeatureChannel::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-87388"></a>

## UPoseSearchFeatureChannel::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 94 · function

```
TArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel::GetSubChannels()
```

AST · строки 94–94

```
94 Возвращает TArrayView<TObjectPtr<UPoseSearchFeatureChannel>>()
```

<a id="sym-87389"></a>

## UPoseSearchFeatureChannel::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 95 · function

```
TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel::GetSubChannels() const
```

AST · строки 95–95

```
95 Возвращает TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>>()
```

<a id="sym-87390"></a>

## UPoseSearchFeatureChannel::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 97 · function

```
void UPoseSearchFeatureChannel::AddDependentChannels(UPoseSearchSchema * Schema) const
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-87391"></a>

## UPoseSearchFeatureChannel::GetNumFilters

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 99 · function

```
int32 UPoseSearchFeatureChannel::GetNumFilters() const
```

Возвращает результат Filters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает Filters.Num()
```

<a id="sym-87392"></a>

## UPoseSearchFeatureChannel::GetFilter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 100 · function

```
const FPoseSearchFilter * UPoseSearchFeatureChannel::GetFilter(int32 FilterIndex) const
```

AST · строки 100–100

```
100 Возвращает Filters[FilterIndex].GetPtr<FPoseSearchFilter>()
```

<a id="sym-87393"></a>

## UPoseSearchFeatureChannel::GetPermutationTimeType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 102 · function

```
EPermutationTimeType UPoseSearchFeatureChannel::GetPermutationTimeType() const
```

AST · строки 102–102

```
102 Возвращает EPermutationTimeType::UseSampleTime
```

<a id="sym-87394"></a>

## UPoseSearchFeatureChannel::GetPermutationTimeOffsets

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 103 · prototype

```
UE_API void UPoseSearchFeatureChannel::GetPermutationTimeOffsets(EPermutationTimeType PermutationTimeType,float DesiredPermutationTimeOffset,float & OutPermutationSampleTimeOffset,float & OutPermutationOriginTimeOffset)
```

[Разбор связанной реализации](symbols-0087.md#sym-86093)

<a id="sym-87395"></a>

## UPoseSearchFeatureChannel::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 107 · prototype

```
UE_API void UPoseSearchFeatureChannel::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86094)

Комментарий исходника

```
Draw this channel's data for the given pose vector
```

<a id="sym-87396"></a>

## UPoseSearchFeatureChannel::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 114 · prototype

```
void UPoseSearchFeatureChannel::FillWeights(TArrayView<float> Weights) const
```

Явное объявление · строки 114–114

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-87397"></a>

## UPoseSearchFeatureChannel::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 117 · prototype

```
bool UPoseSearchFeatureChannel::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-87398"></a>

## UPoseSearchFeatureChannel::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 120 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86097)

Комментарий исходника

```
returns the TLabelBuilder used editor side to identify this UPoseSearchFeatureChannel (for instance in the pose search debugger)
```

<a id="sym-87399"></a>

## UPoseSearchFeatureChannel::CanBeNormalizedWith

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 123 · prototype

```
UE_API bool UPoseSearchFeatureChannel::CanBeNormalizedWith(const UPoseSearchFeatureChannel * Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86098)

Комментарий исходника

```
returns true if the data associated to this channel can be normalized toghether with the associated with Other
```

<a id="sym-87400"></a>

## UPoseSearchFeatureChannel::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 129 · function

```
FName UPoseSearchFeatureChannel::GetNormalizationGroup() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает FName()
```

<a id="sym-87401"></a>

## UPoseSearchFeatureChannel::GetSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 131 · prototype

```
UE_API const UPoseSearchSchema * UPoseSearchFeatureChannel::GetSchema() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86099)

<a id="sym-87402"></a>

## UPoseSearchFeatureChannel::GetDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 133 · prototype

```
UE_API const UE::PoseSearch::FRole UPoseSearchFeatureChannel::GetDefaultRole() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86100)

<a id="sym-87403"></a>

## UPoseSearchFeatureChannel::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 137 · function

```
FLinearColor UPoseSearchFeatureChannel::GetDebugColor() const
```

AST · строки 137–137

```
137 Возвращает FLinearColor::White
```

<a id="sym-87404"></a>

## UPoseSearchFeatureChannel::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 142 · prototype

```
UE_API USkeleton * UPoseSearchFeatureChannel::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0087.md#sym-86101)

Комментарий исходника

```
IBoneReferenceSkeletonProvider interface
Note this function is exclusively for FBoneReference details customization
```

<a id="sym-87405"></a>

## UPoseSearchFeatureChannel::GetOuterLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 146 · prototype

```
UE_API void UPoseSearchFeatureChannel::GetOuterLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86095)

<a id="sym-87406"></a>

## UPoseSearchFeatureChannel::AppendLabelSeparator

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel.h, строка 147 · prototype

```
UE_API void UPoseSearchFeatureChannel::AppendLabelSeparator(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat,bool bTryUsingSpace=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86096)

<a id="sym-87407"></a>

## UPoseSearchFeatureChannel_Curve::BP_GetCurveValue

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 54 · prototype

```
UE_API float UPoseSearchFeatureChannel_Curve::BP_GetCurveValue(const UAnimInstance * AnimInstance) const
```

Явное объявление · строки 54–54

```
54 Объявляет событие UPoseSearchFeatureChannel_Curve::BP_GetCurveValue для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87408"></a>

## UPoseSearchFeatureChannel_Curve::BP_GetCurveValueFromContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 57 · prototype

```
UE_API float UPoseSearchFeatureChannel_Curve::BP_GetCurveValueFromContext(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 57–57

```
57 Событие UPoseSearchFeatureChannel_Curve::BP_GetCurveValueFromContext допускает переопределение в Blueprint. Нативная точка реализации — BP_GetCurveValueFromContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0087.md#sym-86104)

<a id="sym-87409"></a>

## UPoseSearchFeatureChannel_Curve::UPoseSearchFeatureChannel_Curve

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 61 · prototype

```
UE_API UPoseSearchFeatureChannel_Curve::UPoseSearchFeatureChannel_Curve()
```

[Разбор связанной реализации](symbols-0087.md#sym-86102)

<a id="sym-87410"></a>

## UPoseSearchFeatureChannel_Curve::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 64 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Curve::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86103)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87411"></a>

## UPoseSearchFeatureChannel_Curve::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 65 · prototype

```
UE_API void UPoseSearchFeatureChannel_Curve::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86105)

<a id="sym-87412"></a>

## UPoseSearchFeatureChannel_Curve::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 68 · prototype

```
UE_API void UPoseSearchFeatureChannel_Curve::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86106)

<a id="sym-87413"></a>

## UPoseSearchFeatureChannel_Curve::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 69 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Curve::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86107)

<a id="sym-87414"></a>

## UPoseSearchFeatureChannel_Curve::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 70 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Curve::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86108)

<a id="sym-87415"></a>

## UPoseSearchFeatureChannel_Curve::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 71 · function

```
FName UPoseSearchFeatureChannel_Curve::GetNormalizationGroup() const
```

AST · строки 71–71

```
71 Возвращает NormalizationGroup
```

<a id="sym-87416"></a>

## UPoseSearchFeatureChannel_Curve::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Curve.h, строка 75 · function

```
FLinearColor UPoseSearchFeatureChannel_Curve::GetDebugColor() const
```

AST · строки 75–75

```
75 Возвращает DebugColor
```

<a id="sym-87417"></a>

## UPoseSearchFeatureChannel_Distance::BP_GetDistance

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 92 · prototype

```
UE_API float UPoseSearchFeatureChannel_Distance::BP_GetDistance(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 92–92

```
92 Объявляет событие UPoseSearchFeatureChannel_Distance::BP_GetDistance для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87418"></a>

## UPoseSearchFeatureChannel_Distance::UPoseSearchFeatureChannel_Distance

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 96 · prototype

```
UE_API UPoseSearchFeatureChannel_Distance::UPoseSearchFeatureChannel_Distance()
```

[Разбор связанной реализации](symbols-0087.md#sym-86109)

<a id="sym-87419"></a>

## UPoseSearchFeatureChannel_Distance::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 99 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Distance::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86110)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87420"></a>

## UPoseSearchFeatureChannel_Distance::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 100 · prototype

```
UE_API void UPoseSearchFeatureChannel_Distance::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86113)

<a id="sym-87421"></a>

## UPoseSearchFeatureChannel_Distance::GetPermutationTimeType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 102 · function

```
EPermutationTimeType UPoseSearchFeatureChannel_Distance::GetPermutationTimeType() const
```

AST · строки 102–102

```
102 Возвращает PermutationTimeType
```

<a id="sym-87422"></a>

## UPoseSearchFeatureChannel_Distance::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 103 · prototype

```
UE_API void UPoseSearchFeatureChannel_Distance::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86111)

<a id="sym-87423"></a>

## UPoseSearchFeatureChannel_Distance::IsFilterActive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 107 · function

```
bool UPoseSearchFeatureChannel_Distance::IsFilterActive() const
```

AST · строки 107–107

```
107 Возвращает MaxDistance > 0.f
```

<a id="sym-87424"></a>

## UPoseSearchFeatureChannel_Distance::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 109 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Distance::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86112)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87425"></a>

## UPoseSearchFeatureChannel_Distance::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 112 · prototype

```
UE_API void UPoseSearchFeatureChannel_Distance::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86114)

<a id="sym-87426"></a>

## UPoseSearchFeatureChannel_Distance::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 116 · prototype

```
UE_API void UPoseSearchFeatureChannel_Distance::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86115)

<a id="sym-87427"></a>

## UPoseSearchFeatureChannel_Distance::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 117 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Distance::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86116)

<a id="sym-87428"></a>

## UPoseSearchFeatureChannel_Distance::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 118 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Distance::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86117)

<a id="sym-87429"></a>

## UPoseSearchFeatureChannel_Distance::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 119 · function

```
FName UPoseSearchFeatureChannel_Distance::GetNormalizationGroup() const
```

AST · строки 119–119

```
119 Возвращает NormalizationGroup
```

<a id="sym-87430"></a>

## UPoseSearchFeatureChannel_Distance::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 122 · prototype

```
UE_API USkeleton * UPoseSearchFeatureChannel_Distance::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0087.md#sym-86118)

Комментарий исходника

```
IBoneReferenceSkeletonProvider interface
```

<a id="sym-87431"></a>

## UPoseSearchFeatureChannel_Distance::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Distance.h, строка 126 · function

```
FLinearColor UPoseSearchFeatureChannel_Distance::GetDebugColor() const
```

AST · строки 126–126

```
126 Возвращает DebugColor
```

<a id="sym-87432"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 62 · prototype

```
UE_API bool UPoseSearchFeatureChannel_FilterCrashingLegs::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86121)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87433"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 63 · prototype

```
UE_API void UPoseSearchFeatureChannel_FilterCrashingLegs::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86123)

<a id="sym-87434"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 65 · prototype

```
UE_API void UPoseSearchFeatureChannel_FilterCrashingLegs::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86122)

<a id="sym-87435"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 68 · prototype

```
UE_API void UPoseSearchFeatureChannel_FilterCrashingLegs::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86124)

<a id="sym-87436"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 72 · prototype

```
UE_API void UPoseSearchFeatureChannel_FilterCrashingLegs::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86128)

<a id="sym-87437"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 73 · prototype

```
UE_API bool UPoseSearchFeatureChannel_FilterCrashingLegs::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86129)

<a id="sym-87438"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::GetDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 74 · function

```
const UE::PoseSearch::FRole UPoseSearchFeatureChannel_FilterCrashingLegs::GetDefaultRole() const
```

AST · строки 74–74

```
74 Возвращает SampleRole
```

<a id="sym-87439"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::IsFilterActive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 79 · prototype

```
UE_API bool UPoseSearchFeatureChannel_FilterCrashingLegs::IsFilterActive() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86126)

Комментарий исходника

```
@todo: reimplement this using the new FPoseSearchFilter
IPoseSearchFilter interface
```

<a id="sym-87440"></a>

## UPoseSearchFeatureChannel_FilterCrashingLegs::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_FilterCrashingLegs.h, строка 80 · prototype

```
UE_API bool UPoseSearchFeatureChannel_FilterCrashingLegs::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86127)

<a id="sym-87441"></a>

## UPoseSearchFeatureChannel_GroupBase::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 28 · prototype

```
UE_API bool UPoseSearchFeatureChannel_GroupBase::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86130)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87442"></a>

## UPoseSearchFeatureChannel_GroupBase::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 29 · prototype

```
UE_API void UPoseSearchFeatureChannel_GroupBase::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86134)

<a id="sym-87443"></a>

## UPoseSearchFeatureChannel_GroupBase::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 30 · prototype

```
UE_API void UPoseSearchFeatureChannel_GroupBase::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86131)

<a id="sym-87444"></a>

## UPoseSearchFeatureChannel_GroupBase::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 33 · prototype

```
UE_API void UPoseSearchFeatureChannel_GroupBase::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86135)

<a id="sym-87445"></a>

## UPoseSearchFeatureChannel_GroupBase::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 37 · prototype

```
UE_API void UPoseSearchFeatureChannel_GroupBase::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86132)

<a id="sym-87446"></a>

## UPoseSearchFeatureChannel_GroupBase::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 38 · prototype

```
UE_API bool UPoseSearchFeatureChannel_GroupBase::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86133)

<a id="sym-87447"></a>

## UPoseSearchFeatureChannel_GroupBase::GetDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 39 · function

```
const UE::PoseSearch::FRole UPoseSearchFeatureChannel_GroupBase::GetDefaultRole() const
```

AST · строки 39–39

```
39 Возвращает SampleRole
```

<a id="sym-87448"></a>

## UPoseSearchFeatureChannel_GroupBase::IsFilterActive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 43 · prototype

```
UE_API bool UPoseSearchFeatureChannel_GroupBase::IsFilterActive() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86136)

Комментарий исходника

```
IPoseSearchFilter interface
```

<a id="sym-87449"></a>

## UPoseSearchFeatureChannel_GroupBase::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 44 · prototype

```
UE_API bool UPoseSearchFeatureChannel_GroupBase::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86137)

<a id="sym-87450"></a>

## UPoseSearchFeatureChannel_Group::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 52 · function

```
TArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Group::GetSubChannels()
```

AST · строки 52–52

```
52 Возвращает SubChannels
```

<a id="sym-87451"></a>

## UPoseSearchFeatureChannel_Group::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 53 · function

```
TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Group::GetSubChannels() const
```

AST · строки 53–53

```
53 Возвращает SubChannels
```

<a id="sym-87452"></a>

## UPoseSearchFeatureChannel_Group::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Group.h, строка 56 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Group::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86138)

<a id="sym-87453"></a>

## UPoseSearchFeatureChannel_Heading::BP_GetWorldRotation

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 101 · prototype

```
UE_API FQuat UPoseSearchFeatureChannel_Heading::BP_GetWorldRotation(const UAnimInstance * AnimInstance) const
```

Явное объявление · строки 101–101

```
101 Объявляет событие UPoseSearchFeatureChannel_Heading::BP_GetWorldRotation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87454"></a>

## UPoseSearchFeatureChannel_Heading::BP_GetWorldRotationFromContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 104 · prototype

```
UE_API FQuat UPoseSearchFeatureChannel_Heading::BP_GetWorldRotationFromContext(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 104–104

```
104 Событие UPoseSearchFeatureChannel_Heading::BP_GetWorldRotationFromContext допускает переопределение в Blueprint. Нативная точка реализации — BP_GetWorldRotationFromContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0087.md#sym-86145)

<a id="sym-87455"></a>

## UPoseSearchFeatureChannel_Heading::UPoseSearchFeatureChannel_Heading

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 108 · prototype

```
UE_API UPoseSearchFeatureChannel_Heading::UPoseSearchFeatureChannel_Heading()
```

[Разбор связанной реализации](symbols-0087.md#sym-86139)

<a id="sym-87456"></a>

## UPoseSearchFeatureChannel_Heading::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 111 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Heading::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86142)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87457"></a>

## UPoseSearchFeatureChannel_Heading::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 112 · prototype

```
UE_API void UPoseSearchFeatureChannel_Heading::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86146)

<a id="sym-87458"></a>

## UPoseSearchFeatureChannel_Heading::GetPermutationTimeType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 114 · function

```
EPermutationTimeType UPoseSearchFeatureChannel_Heading::GetPermutationTimeType() const
```

AST · строки 114–114

```
114 Возвращает PermutationTimeType
```

<a id="sym-87459"></a>

## UPoseSearchFeatureChannel_Heading::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 115 · prototype

```
UE_API void UPoseSearchFeatureChannel_Heading::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86143)

<a id="sym-87460"></a>

## UPoseSearchFeatureChannel_Heading::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 118 · prototype

```
UE_API void UPoseSearchFeatureChannel_Heading::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86147)

<a id="sym-87461"></a>

## UPoseSearchFeatureChannel_Heading::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 122 · prototype

```
UE_API void UPoseSearchFeatureChannel_Heading::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86148)

<a id="sym-87462"></a>

## UPoseSearchFeatureChannel_Heading::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 123 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Heading::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86149)

<a id="sym-87463"></a>

## UPoseSearchFeatureChannel_Heading::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 124 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Heading::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86150)

<a id="sym-87464"></a>

## UPoseSearchFeatureChannel_Heading::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 125 · function

```
FName UPoseSearchFeatureChannel_Heading::GetNormalizationGroup() const
```

AST · строки 125–125

```
125 Возвращает NormalizationGroup
```

<a id="sym-87465"></a>

## UPoseSearchFeatureChannel_Heading::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 128 · prototype

```
UE_API USkeleton * UPoseSearchFeatureChannel_Heading::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0087.md#sym-86151)

Комментарий исходника

```
IBoneReferenceSkeletonProvider interface
```

<a id="sym-87466"></a>

## UPoseSearchFeatureChannel_Heading::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 132 · function

```
FLinearColor UPoseSearchFeatureChannel_Heading::GetDebugColor() const
```

AST · строки 132–132

```
132 Возвращает DebugColor
```

<a id="sym-87467"></a>

## UPoseSearchFeatureChannel_Heading::GetAxis

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 135 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Heading::GetAxis(const FQuat & Rotation) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86144)

<a id="sym-87468"></a>

## UPoseSearchFeatureChannel_Heading::FindOrAddToSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Heading.h, строка 136 · prototype

```
UE_API void UPoseSearchFeatureChannel_Heading::FindOrAddToSchema(UPoseSearchSchema * Schema,float SampleTimeOffset,const FName & BoneName,const UE::PoseSearch::FRole & Role,EHeadingAxis HeadingAxis=EHeadingAxis::X,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,bool bDefaultWithRootBone=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86140)

<a id="sym-87469"></a>

## UPoseSearchFeatureChannel_Padding::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 20 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Padding::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86153)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87470"></a>

## UPoseSearchFeatureChannel_Padding::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 21 · prototype

```
UE_API void UPoseSearchFeatureChannel_Padding::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86154)

<a id="sym-87471"></a>

## UPoseSearchFeatureChannel_Padding::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 24 · prototype

```
UE_API void UPoseSearchFeatureChannel_Padding::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86155)

<a id="sym-87472"></a>

## UPoseSearchFeatureChannel_Padding::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 25 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Padding::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86156)

<a id="sym-87473"></a>

## UPoseSearchFeatureChannel_Padding::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 26 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Padding::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86157)

<a id="sym-87474"></a>

## UPoseSearchFeatureChannel_Padding::AddToSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Padding.h, строка 29 · prototype

```
UE_API void UPoseSearchFeatureChannel_Padding::AddToSchema(UPoseSearchSchema * Schema,int32 PaddingSize)
```

[Разбор связанной реализации](symbols-0087.md#sym-86152)

<a id="sym-87475"></a>

## UPoseSearchFeatureChannel_PermutationTime::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 22 · prototype

```
UE_API bool UPoseSearchFeatureChannel_PermutationTime::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86159)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87476"></a>

## UPoseSearchFeatureChannel_PermutationTime::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 23 · prototype

```
UE_API void UPoseSearchFeatureChannel_PermutationTime::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86160)

<a id="sym-87477"></a>

## UPoseSearchFeatureChannel_PermutationTime::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 26 · prototype

```
UE_API void UPoseSearchFeatureChannel_PermutationTime::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86162)

<a id="sym-87478"></a>

## UPoseSearchFeatureChannel_PermutationTime::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 27 · prototype

```
UE_API bool UPoseSearchFeatureChannel_PermutationTime::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86163)

<a id="sym-87479"></a>

## UPoseSearchFeatureChannel_PermutationTime::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 28 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_PermutationTime::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86164)

<a id="sym-87480"></a>

## UPoseSearchFeatureChannel_PermutationTime::GetPermutationTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 31 · prototype

```
UE_API float UPoseSearchFeatureChannel_PermutationTime::GetPermutationTime(TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86161)

<a id="sym-87481"></a>

## UPoseSearchFeatureChannel_PermutationTime::FindOrAddToSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_PermutationTime.h, строка 33 · prototype

```
UE_API void UPoseSearchFeatureChannel_PermutationTime::FindOrAddToSchema(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86158)

<a id="sym-87482"></a>

## UPoseSearchFeatureChannel_Phase::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 49 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Phase::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86174)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87483"></a>

## UPoseSearchFeatureChannel_Phase::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 50 · prototype

```
UE_API void UPoseSearchFeatureChannel_Phase::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86176)

<a id="sym-87484"></a>

## UPoseSearchFeatureChannel_Phase::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 52 · prototype

```
UE_API void UPoseSearchFeatureChannel_Phase::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86175)

<a id="sym-87485"></a>

## UPoseSearchFeatureChannel_Phase::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 55 · prototype

```
UE_API void UPoseSearchFeatureChannel_Phase::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86177)

<a id="sym-87486"></a>

## UPoseSearchFeatureChannel_Phase::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 59 · prototype

```
UE_API void UPoseSearchFeatureChannel_Phase::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86178)

<a id="sym-87487"></a>

## UPoseSearchFeatureChannel_Phase::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 60 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Phase::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86179)

<a id="sym-87488"></a>

## UPoseSearchFeatureChannel_Phase::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 61 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Phase::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86180)

<a id="sym-87489"></a>

## UPoseSearchFeatureChannel_Phase::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 62 · function

```
FName UPoseSearchFeatureChannel_Phase::GetNormalizationGroup() const
```

AST · строки 62–62

```
62 Возвращает NormalizationGroup
```

<a id="sym-87490"></a>

## UPoseSearchFeatureChannel_Phase::GetDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 63 · function

```
const UE::PoseSearch::FRole UPoseSearchFeatureChannel_Phase::GetDefaultRole() const
```

AST · строки 63–63

```
63 Возвращает SampleRole
```

<a id="sym-87491"></a>

## UPoseSearchFeatureChannel_Phase::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Phase.h, строка 67 · function

```
FLinearColor UPoseSearchFeatureChannel_Phase::GetDebugColor() const
```

AST · строки 67–67

```
67 Возвращает DebugColor
```

<a id="sym-87492"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 18 · prototype

```
ENUM_CLASS_FLAGS(EPoseSearchBoneFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-87493"></a>

## EnumHasAnyFlags

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 19 · function

```
bool EnumHasAnyFlags(int32 Flags,EPoseSearchBoneFlags Contains)
```

AST · строки 19–19

```
19 Возвращает (Flags & int32(Contains)) != 0
```

<a id="sym-87494"></a>

## operator |=

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 20 · function

```
int32 & operator |=(int32 & Lhs,EPoseSearchBoneFlags Rhs)
```

Границы Ctags · строки 20–20

```
20 Возвращает Lhs |= int32(Rhs)
```

<a id="sym-87495"></a>

## UPoseSearchFeatureChannel_Pose::UPoseSearchFeatureChannel_Pose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 81 · prototype

```
UE_API UPoseSearchFeatureChannel_Pose::UPoseSearchFeatureChannel_Pose()
```

[Разбор связанной реализации](symbols-0087.md#sym-86181)

<a id="sym-87496"></a>

## UPoseSearchFeatureChannel_Pose::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 84 · function

```
TArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Pose::GetSubChannels()
```

AST · строки 84–84

```
84 Возвращает SubChannels
```

<a id="sym-87497"></a>

## UPoseSearchFeatureChannel_Pose::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 85 · function

```
TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Pose::GetSubChannels() const
```

AST · строки 85–85

```
85 Возвращает SubChannels
```

<a id="sym-87498"></a>

## UPoseSearchFeatureChannel_Pose::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 88 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Pose::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86182)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87499"></a>

## UPoseSearchFeatureChannel_Pose::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Pose.h, строка 91 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Pose::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86183)

<a id="sym-87500"></a>

## UPoseSearchFeatureChannel_Position::BP_GetWorldPosition

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 96 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Position::BP_GetWorldPosition(const UAnimInstance * AnimInstance) const
```

Явное объявление · строки 96–96

```
96 Объявляет событие UPoseSearchFeatureChannel_Position::BP_GetWorldPosition для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87501"></a>

## UPoseSearchFeatureChannel_Position::BP_GetWorldPositionFromContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 99 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Position::BP_GetWorldPositionFromContext(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 99–99

```
99 Событие UPoseSearchFeatureChannel_Position::BP_GetWorldPositionFromContext допускает переопределение в Blueprint. Нативная точка реализации — BP_GetWorldPositionFromContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0087.md#sym-86189)

<a id="sym-87502"></a>

## UPoseSearchFeatureChannel_Position::UPoseSearchFeatureChannel_Position

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 103 · prototype

```
UE_API UPoseSearchFeatureChannel_Position::UPoseSearchFeatureChannel_Position()
```

[Разбор связанной реализации](symbols-0087.md#sym-86184)

<a id="sym-87503"></a>

## UPoseSearchFeatureChannel_Position::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 106 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Position::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86187)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87504"></a>

## UPoseSearchFeatureChannel_Position::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 107 · prototype

```
UE_API void UPoseSearchFeatureChannel_Position::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86190)

<a id="sym-87505"></a>

## UPoseSearchFeatureChannel_Position::GetPermutationTimeType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 109 · function

```
EPermutationTimeType UPoseSearchFeatureChannel_Position::GetPermutationTimeType() const
```

AST · строки 109–109

```
109 Возвращает PermutationTimeType
```

<a id="sym-87506"></a>

## UPoseSearchFeatureChannel_Position::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 110 · prototype

```
UE_API void UPoseSearchFeatureChannel_Position::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86188)

<a id="sym-87507"></a>

## UPoseSearchFeatureChannel_Position::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 113 · prototype

```
UE_API void UPoseSearchFeatureChannel_Position::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86191)

<a id="sym-87508"></a>

## UPoseSearchFeatureChannel_Position::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 117 · prototype

```
UE_API void UPoseSearchFeatureChannel_Position::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86192)

<a id="sym-87509"></a>

## UPoseSearchFeatureChannel_Position::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 118 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Position::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86193)

<a id="sym-87510"></a>

## UPoseSearchFeatureChannel_Position::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 119 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Position::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86194)

<a id="sym-87511"></a>

## UPoseSearchFeatureChannel_Position::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 120 · function

```
FName UPoseSearchFeatureChannel_Position::GetNormalizationGroup() const
```

AST · строки 120–120

```
120 Возвращает NormalizationGroup
```

<a id="sym-87512"></a>

## UPoseSearchFeatureChannel_Position::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 123 · prototype

```
UE_API USkeleton * UPoseSearchFeatureChannel_Position::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0087.md#sym-86195)

Комментарий исходника

```
IBoneReferenceSkeletonProvider interface
```

<a id="sym-87513"></a>

## UPoseSearchFeatureChannel_Position::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 127 · function

```
FLinearColor UPoseSearchFeatureChannel_Position::GetDebugColor() const
```

AST · строки 127–127

```
127 Возвращает DebugColor
```

<a id="sym-87514"></a>

## UPoseSearchFeatureChannel_Position::FindOrAddToSchema

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Position.h, строка 130 · prototype

```
UE_API void UPoseSearchFeatureChannel_Position::FindOrAddToSchema(UPoseSearchSchema * Schema,float SampleTimeOffset,const FName & BoneName,const UE::PoseSearch::FRole & Role,EPermutationTimeType PermutationTimeType=EPermutationTimeType::UseSampleTime,bool bDefaultWithRootBone=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86185)

<a id="sym-87515"></a>

## UPoseSearchFeatureChannel_SamplingTime::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_SamplingTime.h, строка 24 · prototype

```
UE_API bool UPoseSearchFeatureChannel_SamplingTime::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86196)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87516"></a>

## UPoseSearchFeatureChannel_SamplingTime::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_SamplingTime.h, строка 25 · prototype

```
UE_API void UPoseSearchFeatureChannel_SamplingTime::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86197)

<a id="sym-87517"></a>

## UPoseSearchFeatureChannel_SamplingTime::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_SamplingTime.h, строка 28 · prototype

```
UE_API void UPoseSearchFeatureChannel_SamplingTime::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86198)

<a id="sym-87518"></a>

## UPoseSearchFeatureChannel_SamplingTime::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_SamplingTime.h, строка 29 · prototype

```
UE_API bool UPoseSearchFeatureChannel_SamplingTime::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86199)

<a id="sym-87519"></a>

## UPoseSearchFeatureChannel_SamplingTime::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_SamplingTime.h, строка 30 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_SamplingTime::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86200)

<a id="sym-87520"></a>

## UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 24 · prototype

```
UE_API float UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEvent(const UAnimInstance * AnimInstance) const
```

Явное объявление · строки 24–24

```
24 Объявляет событие UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87521"></a>

## UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEventFromContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 27 · prototype

```
UE_API float UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEventFromContext(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 27–27

```
27 Событие UPoseSearchFeatureChannel_TimeToEvent::BP_GetTimeToEventFromContext допускает переопределение в Blueprint. Нативная точка реализации — BP_GetTimeToEventFromContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0087.md#sym-86203)

<a id="sym-87522"></a>

## UPoseSearchFeatureChannel_TimeToEvent::UPoseSearchFeatureChannel_TimeToEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 31 · prototype

```
UE_API UPoseSearchFeatureChannel_TimeToEvent::UPoseSearchFeatureChannel_TimeToEvent()
```

[Разбор связанной реализации](symbols-0087.md#sym-86201)

<a id="sym-87523"></a>

## UPoseSearchFeatureChannel_TimeToEvent::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 34 · prototype

```
UE_API bool UPoseSearchFeatureChannel_TimeToEvent::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86202)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87524"></a>

## UPoseSearchFeatureChannel_TimeToEvent::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 35 · prototype

```
UE_API void UPoseSearchFeatureChannel_TimeToEvent::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86204)

<a id="sym-87525"></a>

## UPoseSearchFeatureChannel_TimeToEvent::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 38 · prototype

```
UE_API void UPoseSearchFeatureChannel_TimeToEvent::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86205)

<a id="sym-87526"></a>

## UPoseSearchFeatureChannel_TimeToEvent::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 39 · prototype

```
UE_API bool UPoseSearchFeatureChannel_TimeToEvent::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86206)

<a id="sym-87527"></a>

## UPoseSearchFeatureChannel_TimeToEvent::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_TimeToEvent.h, строка 40 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_TimeToEvent::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86207)

<a id="sym-87528"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EPoseSearchTrajectoryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-87529"></a>

## EnumHasAnyFlags

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 24 · function

```
bool EnumHasAnyFlags(int32 Flags,EPoseSearchTrajectoryFlags Contains)
```

AST · строки 24–24

```
24 Возвращает (Flags & int32(Contains)) != 0
```

<a id="sym-87530"></a>

## operator |=

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 25 · function

```
int32 & operator |=(int32 & Lhs,EPoseSearchTrajectoryFlags Rhs)
```

Границы Ctags · строки 25–25

```
25 Возвращает Lhs |= int32(Rhs)
```

<a id="sym-87531"></a>

## UPoseSearchFeatureChannel_Trajectory::UPoseSearchFeatureChannel_Trajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 73 · prototype

```
UE_API UPoseSearchFeatureChannel_Trajectory::UPoseSearchFeatureChannel_Trajectory()
```

[Разбор связанной реализации](symbols-0087.md#sym-86208)

<a id="sym-87532"></a>

## UPoseSearchFeatureChannel_Trajectory::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 76 · function

```
TArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Trajectory::GetSubChannels()
```

AST · строки 76–76

```
76 Возвращает SubChannels
```

<a id="sym-87533"></a>

## UPoseSearchFeatureChannel_Trajectory::GetSubChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 77 · function

```
TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchFeatureChannel_Trajectory::GetSubChannels() const
```

AST · строки 77–77

```
77 Возвращает SubChannels
```

<a id="sym-87534"></a>

## UPoseSearchFeatureChannel_Trajectory::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 80 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Trajectory::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86209)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87535"></a>

## UPoseSearchFeatureChannel_Trajectory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 83 · prototype

```
UE_API void UPoseSearchFeatureChannel_Trajectory::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86210)

<a id="sym-87536"></a>

## UPoseSearchFeatureChannel_Trajectory::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 87 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Trajectory::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86212)

<a id="sym-87537"></a>

## UPoseSearchFeatureChannel_Trajectory::GetEstimatedSpeedRatio

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 90 · prototype

```
UE_API float UPoseSearchFeatureChannel_Trajectory::GetEstimatedSpeedRatio(TConstArrayView<float> QueryVector,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86213)

<a id="sym-87538"></a>

## UPoseSearchFeatureChannel_Trajectory::GetEstimatedFutureRootMotionVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Trajectory.h, строка 91 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Trajectory::GetEstimatedFutureRootMotionVelocity(TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86214)

<a id="sym-87539"></a>

## UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 96 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocity(const UAnimInstance * AnimInstance) const
```

Явное объявление · строки 96–96

```
96 Объявляет событие UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocity для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-87540"></a>

## UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocityFromContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 99 · prototype

```
UE_API FVector UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocityFromContext(FChooserEvaluationContext & Context) const
```

Явное объявление · строки 99–99

```
99 Событие UPoseSearchFeatureChannel_Velocity::BP_GetWorldVelocityFromContext допускает переопределение в Blueprint. Нативная точка реализации — BP_GetWorldVelocityFromContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0087.md#sym-86218)

<a id="sym-87541"></a>

## UPoseSearchFeatureChannel_Velocity::UPoseSearchFeatureChannel_Velocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 103 · prototype

```
UE_API UPoseSearchFeatureChannel_Velocity::UPoseSearchFeatureChannel_Velocity()
```

[Разбор связанной реализации](symbols-0087.md#sym-86215)

<a id="sym-87542"></a>

## UPoseSearchFeatureChannel_Velocity::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 106 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Velocity::Finalize(UPoseSearchSchema * Schema)
```

[Разбор связанной реализации](symbols-0087.md#sym-86216)

Комментарий исходника

```
UPoseSearchFeatureChannel interface
```

<a id="sym-87543"></a>

## UPoseSearchFeatureChannel_Velocity::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 107 · prototype

```
UE_API void UPoseSearchFeatureChannel_Velocity::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86219)

<a id="sym-87544"></a>

## UPoseSearchFeatureChannel_Velocity::GetPermutationTimeType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 109 · function

```
EPermutationTimeType UPoseSearchFeatureChannel_Velocity::GetPermutationTimeType() const
```

AST · строки 109–109

```
109 Возвращает PermutationTimeType
```

<a id="sym-87545"></a>

## UPoseSearchFeatureChannel_Velocity::AddDependentChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 110 · prototype

```
UE_API void UPoseSearchFeatureChannel_Velocity::AddDependentChannels(UPoseSearchSchema * Schema) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86217)

<a id="sym-87546"></a>

## UPoseSearchFeatureChannel_Velocity::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 113 · prototype

```
UE_API void UPoseSearchFeatureChannel_Velocity::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86220)

<a id="sym-87547"></a>

## UPoseSearchFeatureChannel_Velocity::FillWeights

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 117 · prototype

```
UE_API void UPoseSearchFeatureChannel_Velocity::FillWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86221)

<a id="sym-87548"></a>

## UPoseSearchFeatureChannel_Velocity::IndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 118 · prototype

```
UE_API bool UPoseSearchFeatureChannel_Velocity::IndexAsset(UE::PoseSearch::FAssetIndexer & Indexer) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86222)

<a id="sym-87549"></a>

## UPoseSearchFeatureChannel_Velocity::GetLabel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 119 · prototype

```
UE_API UE::PoseSearch::TLabelBuilder & UPoseSearchFeatureChannel_Velocity::GetLabel(UE::PoseSearch::TLabelBuilder & LabelBuilder,UE::PoseSearch::ELabelFormat LabelFormat=UE::PoseSearch::ELabelFormat::Full_Horizontal) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86223)

<a id="sym-87550"></a>

## UPoseSearchFeatureChannel_Velocity::GetNormalizationGroup

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 120 · function

```
FName UPoseSearchFeatureChannel_Velocity::GetNormalizationGroup() const
```

AST · строки 120–120

```
120 Возвращает NormalizationGroup
```

<a id="sym-87551"></a>

## UPoseSearchFeatureChannel_Velocity::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 123 · prototype

```
UE_API USkeleton * UPoseSearchFeatureChannel_Velocity::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0087.md#sym-86224)

Комментарий исходника

```
IBoneReferenceSkeletonProvider interface
```

<a id="sym-87552"></a>

## UPoseSearchFeatureChannel_Velocity::GetDebugColor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureChannel_Velocity.h, строка 127 · function

```
FLinearColor UPoseSearchFeatureChannel_Velocity::GetDebugColor() const
```

AST · строки 127–127

```
127 Возвращает DebugColor
```

<a id="sym-87553"></a>

## UE::PoseSearch::FFeatureVectorHelper::GetVectorCardinality

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 29 · prototype

```
UE_API int32 UE::PoseSearch::FFeatureVectorHelper::GetVectorCardinality(EComponentStrippingVector ComponentStrippingVector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86225)

<a id="sym-87554"></a>

## UE::PoseSearch::FFeatureVectorHelper::EncodeVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 30 · prototype

```
UE_API void UE::PoseSearch::FFeatureVectorHelper::EncodeVector(TArrayView<float> Values,int32 DataOffset,const FVector & Vector,EComponentStrippingVector ComponentStrippingVector,bool bNormalize)
```

[Разбор связанной реализации](symbols-0087.md#sym-86226)

<a id="sym-87555"></a>

## UE::PoseSearch::FFeatureVectorHelper::DecodeVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 31 · prototype

```
UE_API FVector UE::PoseSearch::FFeatureVectorHelper::DecodeVector(TConstArrayView<float> Values,int32 DataOffset,EComponentStrippingVector ComponentStrippingVector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86227)

<a id="sym-87556"></a>

## UE::PoseSearch::FFeatureVectorHelper::EncodeVector2D

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 33 · prototype

```
UE_API void UE::PoseSearch::FFeatureVectorHelper::EncodeVector2D(TArrayView<float> Values,int32 DataOffset,const FVector2D & Vector2D)
```

[Разбор связанной реализации](symbols-0087.md#sym-86228)

<a id="sym-87557"></a>

## UE::PoseSearch::FFeatureVectorHelper::DecodeVector2D

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 34 · prototype

```
UE_API FVector2D UE::PoseSearch::FFeatureVectorHelper::DecodeVector2D(TConstArrayView<float> Values,int32 DataOffset)
```

[Разбор связанной реализации](symbols-0087.md#sym-86229)

<a id="sym-87558"></a>

## UE::PoseSearch::FFeatureVectorHelper::EncodeFloat

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 36 · prototype

```
UE_API void UE::PoseSearch::FFeatureVectorHelper::EncodeFloat(TArrayView<float> Values,int32 DataOffset,const float Value)
```

[Разбор связанной реализации](symbols-0087.md#sym-86230)

<a id="sym-87559"></a>

## UE::PoseSearch::FFeatureVectorHelper::DecodeFloat

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 37 · prototype

```
UE_API float UE::PoseSearch::FFeatureVectorHelper::DecodeFloat(TConstArrayView<float> Values,int32 DataOffset)
```

[Разбор связанной реализации](symbols-0087.md#sym-86231)

<a id="sym-87560"></a>

## UE::PoseSearch::FFeatureVectorHelper::Copy

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFeatureVectorHelper.h, строка 39 · prototype

```
UE_API void UE::PoseSearch::FFeatureVectorHelper::Copy(TArrayView<float> Values,int32 DataOffset,int32 DataCardinality,TConstArrayView<float> OriginValues)
```

[Разбор связанной реализации](symbols-0087.md#sym-86232)

<a id="sym-87561"></a>

## IPoseSearchFilter::~IPoseSearchFilter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 26 · function

```
IPoseSearchFilter::~IPoseSearchFilter()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-87562"></a>

## IPoseSearchFilter::IsFilterActive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 30 · function

```
bool IPoseSearchFilter::IsFilterActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-87563"></a>

## IPoseSearchFilter::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 34 · function

```
bool IPoseSearchFilter::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-87564"></a>

## FPoseSearchFilter::~FPoseSearchFilter

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 45 · function

```
FPoseSearchFilter::~FPoseSearchFilter()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-87565"></a>

## FPoseSearchFilter::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 48 · function

```
int32 FPoseSearchFilter::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 48–48

```
48 Возвращает InvalidFilterDataSize
```

<a id="sym-87566"></a>

## FPoseSearchFilter::InitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 53 · function

```
bool FPoseSearchFilter::InitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,TConstArrayView<float> QueryValues,UE::PoseSearch::FSearchContext & SearchContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-87567"></a>

## FPoseSearchFilter::DeinitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 57 · function

```
void FPoseSearchFilter::DeinitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,UE::PoseSearch::FSearchContext & SearchContext) const
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-87568"></a>

## FPoseSearchFilter::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 60 · function

```
bool FPoseSearchFilter::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-87569"></a>

## FPoseSearchFilter::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 63 · function

```
void FPoseSearchFilter::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseVector,const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-87570"></a>

## FPoseSearchFilterPadding::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 73 · prototype

```
UE_API int32 FPoseSearchFilterPadding::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86233)

<a id="sym-87571"></a>

## FPoseSearchFilterMaxPosition::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 82 · prototype

```
UE_API int32 FPoseSearchFilterMaxPosition::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86234)

<a id="sym-87572"></a>

## FPoseSearchFilterMaxPosition::InitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 83 · prototype

```
UE_API bool FPoseSearchFilterMaxPosition::InitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,TConstArrayView<float> QueryValues,UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86235)

<a id="sym-87573"></a>

## FPoseSearchFilterMaxPosition::DeinitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 84 · prototype

```
UE_API void FPoseSearchFilterMaxPosition::DeinitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86236)

<a id="sym-87574"></a>

## FPoseSearchFilterMaxPosition::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 85 · prototype

```
UE_API bool FPoseSearchFilterMaxPosition::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86237)

<a id="sym-87575"></a>

## FPoseSearchFilterMaxPosition::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 88 · prototype

```
UE_API void FPoseSearchFilterMaxPosition::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseValues,const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86238)

<a id="sym-87576"></a>

## FPoseSearchFilterWedge::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 111 · prototype

```
UE_API int32 FPoseSearchFilterWedge::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86239)

<a id="sym-87577"></a>

## FPoseSearchFilterWedge::InitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 112 · prototype

```
UE_API bool FPoseSearchFilterWedge::InitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,TConstArrayView<float> QueryValues,UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86240)

<a id="sym-87578"></a>

## FPoseSearchFilterWedge::DeinitializeData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 113 · prototype

```
UE_API void FPoseSearchFilterWedge::DeinitializeData(TArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel,UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86241)

<a id="sym-87579"></a>

## FPoseSearchFilterWedge::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 114 · prototype

```
UE_API bool FPoseSearchFilterWedge::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86242)

<a id="sym-87580"></a>

## FPoseSearchFilterWedge::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 117 · prototype

```
UE_API void FPoseSearchFilterWedge::DebugDraw(const UE::PoseSearch::FDebugDrawParams & DrawParams,TConstArrayView<float> PoseValues,const UPoseSearchFeatureChannel * Channel) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86243)

<a id="sym-87581"></a>

## UE::PoseSearch::FSelectableAssetIdxFilter::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 143 · function

```
const FSelectableAssetIdxFilter & UE::PoseSearch::FSelectableAssetIdxFilter::Init(TConstArrayView<int32> InSelectableAssetIdxFilter)
```

Границы Ctags · строки 143–148

```
145 Вызывает check(Algo::IsSorted(InSelectableAssetIdxFilter))
146 Записывает в SelectableAssetIdxFilter значение InSelectableAssetIdxFilter
147 Возвращает *this
```

<a id="sym-87582"></a>

## UE::PoseSearch::FSelectableAssetIdxFilter::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 150 · function

```
int32 UE::PoseSearch::FSelectableAssetIdxFilter::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 150–153

```
152 Возвращает SelectableAssetIdxFilter.IsEmpty() ? InvalidFilterDataSize : 0
```

<a id="sym-87583"></a>

## UE::PoseSearch::FSelectableAssetIdxFilter::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 155 · function

```
bool UE::PoseSearch::FSelectableAssetIdxFilter::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 155–158

```
157 Возвращает Algo::BinarySearch(SelectableAssetIdxFilter, int32(Metadata.GetAssetIndex())) != INDEX_NONE
```

<a id="sym-87584"></a>

## UE::PoseSearch::FNonSelectableIdxFilter::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 166 · function

```
const FNonSelectableIdxFilter & UE::PoseSearch::FNonSelectableIdxFilter::Init(TConstArrayView<int32> InNonSelectableIdx)
```

Границы Ctags · строки 166–171

```
168 Вызывает check(Algo::IsSorted(InNonSelectableIdx))
169 Записывает в NonSelectableIdx значение InNonSelectableIdx
170 Возвращает *this
```

<a id="sym-87585"></a>

## UE::PoseSearch::FNonSelectableIdxFilter::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 173 · function

```
int32 UE::PoseSearch::FNonSelectableIdxFilter::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 173–176

```
175 Возвращает NonSelectableIdx.IsEmpty() ? InvalidFilterDataSize : 0
```

<a id="sym-87586"></a>

## UE::PoseSearch::FNonSelectableIdxFilter::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 177 · function

```
bool UE::PoseSearch::FNonSelectableIdxFilter::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 177–180

```
179 Возвращает Algo::BinarySearch(NonSelectableIdx, PoseIdx) == INDEX_NONE
```

<a id="sym-87587"></a>

## UE::PoseSearch::FBlockTransitionFilter::GetRequiredDataSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 188 · function

```
int32 UE::PoseSearch::FBlockTransitionFilter::GetRequiredDataSize(const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 188–191

```
190 Возвращает 0
```

<a id="sym-87588"></a>

## UE::PoseSearch::FBlockTransitionFilter::IsFilterValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 193 · function

```
bool UE::PoseSearch::FBlockTransitionFilter::IsFilterValid(TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,int32 PoseIdx,const UE::PoseSearch::FPoseMetadata & Metadata,TConstArrayView<uint8> Data,const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 193–196

```
195 Возвращает !Metadata.IsBlockTransition()
```

<a id="sym-87589"></a>

## UE::PoseSearch::FSearchFilters::FSearchFilters

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 202 · prototype

```
UE::PoseSearch::FSearchFilters::FSearchFilters(const UPoseSearchSchema * Schema,TConstArrayView<int32> NonSelectableIdx,TConstArrayView<int32> SelectableAssetIdx,bool bAddBlockTransitionFilter,TConstArrayView<float> QueryValues,FSearchContext & InSearchContext)
```

[Разбор связанной реализации](symbols-0087.md#sym-86244)

<a id="sym-87590"></a>

## UE::PoseSearch::FSearchFilters::~FSearchFilters

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 204 · prototype

```
UE::PoseSearch::FSearchFilters::~FSearchFilters()
```

[Разбор связанной реализации](symbols-0087.md#sym-86247)

<a id="sym-87591"></a>

## UE::PoseSearch::FSearchFilters::AreFiltersValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 207 · prototype

```
bool UE::PoseSearch::FSearchFilters::AreFiltersValid(const FSearchIndex & SearchIndex,TConstArrayView<float> PoseValues,TConstArrayView<float> QueryValues,TConstArrayView<float> DynamicWeightsSqrt,int32 PoseIdx,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend,const UPoseSearchDatabase * Database) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86248)

Комментарий исходника

```
@todo: template this with bAlignedAndPadded to be able to use faster ComparePoses
```

<a id="sym-87592"></a>

## UE::PoseSearch::FSearchFilters::GetSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 213 · function

```
FSearchContext & UE::PoseSearch::FSearchFilters::GetSearchContext() const
```

Границы Ctags · строки 213–213

```
213 Возвращает SearchContext
```

<a id="sym-87593"></a>

## UE::PoseSearch::FSearchFilters::FFilterContext::FFilterContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchFilter.h, строка 228 · function

```
UE::PoseSearch::FSearchFilters::FFilterContext::FFilterContext(const FPoseSearchFilter * InFilter,const UPoseSearchFeatureChannel * InChannel,TArrayView<uint8> InData)
```

AST · строки 228–233

```
229 Инициализирует — : Filter(InFilter) , Channel(InChannel) , Data(InData)
232 Пустое тело функции.
```

<a id="sym-87594"></a>

## UE::PoseSearch::FHistoricalPoseIndex::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 36 · function

```
bool UE::PoseSearch::FHistoricalPoseIndex::operator ==(const FHistoricalPoseIndex & Index) const
```

AST · строки 36–39

```
38 Возвращает PoseIndex == Index.PoseIndex && DatabaseKey == Index.DatabaseKey
```

<a id="sym-87595"></a>

## UE::PoseSearch::GetTypeHash

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 41 · function

```
uint32 UE::PoseSearch::GetTypeHash(const FHistoricalPoseIndex & Index)
```

AST · строки 41–44

```
43 Возвращает HashCombineFast(::GetTypeHash(Index.PoseIndex), GetTypeHash(Index.DatabaseKey))
```

<a id="sym-87596"></a>

## UE::PoseSearch::FPoseIndicesHistory::Update

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 52 · prototype

```
UE_INTERNAL UE_API void UE::PoseSearch::FPoseIndicesHistory::Update(const FSearchResult & SearchResult,float DeltaTime,float MaxTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-87597"></a>

## UE::PoseSearch::FPoseIndicesHistory::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 53 · function

```
void UE::PoseSearch::FPoseIndicesHistory::Reset()
```

Передаёт управление IndexToTime.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает IndexToTime.Reset()
```

<a id="sym-87598"></a>

## UE::PoseSearch::FPoseIndicesHistory::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 54 · prototype

```
bool UE::PoseSearch::FPoseIndicesHistory::operator ==(const FPoseIndicesHistory & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86323)

<a id="sym-87599"></a>

## UE::PoseSearch::IComponentSpacePoseProvider::~IComponentSpacePoseProvider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 61 · prototype

```
UE::PoseSearch::IComponentSpacePoseProvider::~IComponentSpacePoseProvider()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87600"></a>

## UE::PoseSearch::IComponentSpacePoseProvider::CalculateComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 62 · prototype

```
FTransform UE::PoseSearch::IComponentSpacePoseProvider::CalculateComponentSpaceTransform(const FSkeletonPoseBoneIndex SkeletonBoneIdx)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87601"></a>

## UE::PoseSearch::IComponentSpacePoseProvider::GetSkeletonAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 63 · prototype

```
const USkeleton * UE::PoseSearch::IComponentSpacePoseProvider::GetSkeletonAsset() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87602"></a>

## UE::PoseSearch::FComponentSpacePoseProvider::FComponentSpacePoseProvider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 68 · prototype

```
UE::PoseSearch::FComponentSpacePoseProvider::FComponentSpacePoseProvider(FCSPose<FCompactPose> & InComponentSpacePose)
```

[Разбор связанной реализации](symbols-0087.md#sym-86256)

<a id="sym-87603"></a>

## UE::PoseSearch::FComponentSpacePoseProvider::CalculateComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 70 · prototype

```
FTransform UE::PoseSearch::FComponentSpacePoseProvider::CalculateComponentSpaceTransform(const FSkeletonPoseBoneIndex SkeletonBoneIdx)
```

[Разбор связанной реализации](symbols-0087.md#sym-86257)

<a id="sym-87604"></a>

## UE::PoseSearch::FComponentSpacePoseProvider::GetSkeletonAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 71 · prototype

```
const USkeleton * UE::PoseSearch::FComponentSpacePoseProvider::GetSkeletonAsset() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86258)

<a id="sym-87605"></a>

## UE::PoseSearch::FAIPComponentSpacePoseProvider::FAIPComponentSpacePoseProvider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 79 · prototype

```
UE::PoseSearch::FAIPComponentSpacePoseProvider::FAIPComponentSpacePoseProvider(const FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-0087.md#sym-86259)

<a id="sym-87606"></a>

## UE::PoseSearch::FAIPComponentSpacePoseProvider::CalculateComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 81 · prototype

```
FTransform UE::PoseSearch::FAIPComponentSpacePoseProvider::CalculateComponentSpaceTransform(const FSkeletonPoseBoneIndex SkeletonBoneIdx)
```

[Разбор связанной реализации](symbols-0087.md#sym-86260)

<a id="sym-87607"></a>

## UE::PoseSearch::FAIPComponentSpacePoseProvider::GetSkeletonAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 82 · prototype

```
const USkeleton * UE::PoseSearch::FAIPComponentSpacePoseProvider::GetSkeletonAsset() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86261)

<a id="sym-87608"></a>

## UE::PoseSearch::FSKMCComponentSpacePoseProvider::FSKMCComponentSpacePoseProvider

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 91 · prototype

```
UE::PoseSearch::FSKMCComponentSpacePoseProvider::FSKMCComponentSpacePoseProvider(const USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86262)

<a id="sym-87609"></a>

## UE::PoseSearch::FSKMCComponentSpacePoseProvider::CalculateComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 93 · prototype

```
FTransform UE::PoseSearch::FSKMCComponentSpacePoseProvider::CalculateComponentSpaceTransform(const FSkeletonPoseBoneIndex SkeletonBoneIdx)
```

[Разбор связанной реализации](symbols-0087.md#sym-86263)

<a id="sym-87610"></a>

## UE::PoseSearch::FSKMCComponentSpacePoseProvider::GetSkeletonAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 94 · prototype

```
const USkeleton * UE::PoseSearch::FSKMCComponentSpacePoseProvider::GetSkeletonAsset() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86264)

<a id="sym-87611"></a>

## UE::PoseSearch::FPoseHistoryEntry::Update

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 115 · prototype

```
void UE::PoseSearch::FPoseHistoryEntry::Update(float Time,IComponentSpacePoseProvider & ComponentSpacePoseProvider,const FBoneToTransformMap & BoneToTransformMap,bool bStoreScales,const FBlendedCurve & Curves,const TConstArrayView<FName> & CollectedCurves,const FTransform & InDebugMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0087.md#sym-86265)

<a id="sym-87612"></a>

## UE::PoseSearch::FPoseHistoryEntry::SetNum

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 121 · prototype

```
void UE::PoseSearch::FPoseHistoryEntry::SetNum(int32 Num,bool bStoreScales)
```

[Разбор связанной реализации](symbols-0087.md#sym-86266)

<a id="sym-87613"></a>

## UE::PoseSearch::FPoseHistoryEntry::Num

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 122 · prototype

```
int32 UE::PoseSearch::FPoseHistoryEntry::Num() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86267)

<a id="sym-87614"></a>

## UE::PoseSearch::FPoseHistoryEntry::SetComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 124 · prototype

```
void UE::PoseSearch::FPoseHistoryEntry::SetComponentSpaceTransform(int32 Index,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0087.md#sym-86268)

<a id="sym-87615"></a>

## UE::PoseSearch::FPoseHistoryEntry::GetComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 125 · prototype

```
FTransform UE::PoseSearch::FPoseHistoryEntry::GetComponentSpaceTransform(int32 Index) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86269)

<a id="sym-87616"></a>

## UE::PoseSearch::FPoseHistoryEntry::GetCurveValue

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 126 · prototype

```
float UE::PoseSearch::FPoseHistoryEntry::GetCurveValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86270)

<a id="sym-87617"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 128 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FPoseHistoryEntry & Entry)
```

[Разбор связанной реализации](symbols-0087.md#sym-86271)

<a id="sym-87618"></a>

## FPoseSearchHistory::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 138 · prototype

```
UE_API void FPoseSearchHistory::Initialize(int32 InNumPoses,float InSamplingInterval)
```

[Разбор связанной реализации](symbols-0087.md#sym-86324)

<a id="sym-87619"></a>

## FPoseSearchHistory::EvaluateComponentSpace

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 139 · prototype

```
UE_API void FPoseSearchHistory::EvaluateComponentSpace(float DeltaTime,UE::PoseSearch::IComponentSpacePoseProvider & ComponentSpacePoseProvider,bool bStoreScales,float RootBoneRecoveryTime,float RootBoneTranslationRecoveryRatio,float RootBoneRotationRecoveryRatio,bool bNeedsReset,bool bCacheBones,const TArray<FBoneIndexType> & RequiredBones,const FBlendedCurve & Curves=FBlendedCurve (),const TConstArrayView<FName> & InCollectedCurves=TConstArrayView<FName> (),const FTransform & InDebugMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0087.md#sym-86330)

<a id="sym-87620"></a>

## FPoseSearchHistory::GetTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 148 · prototype

```
UE_API bool FPoseSearchHistory::GetTransformAtTime(float Time,FTransform & OutBoneTransform,const USkeleton * BoneIndexSkeleton=nullptr,FBoneIndexType BoneIndexType=UE::PoseSearch::RootBoneIndexType,FBoneIndexType ReferenceBoneIndexType=UE::PoseSearch::ComponentSpaceIndexType,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86325)

<a id="sym-87621"></a>

## FPoseSearchHistory::GetCurveValueAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 149 · prototype

```
UE_API bool FPoseSearchHistory::GetCurveValueAtTime(float Time,const FName & CurveName,float & outcurvevalue,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86327)

<a id="sym-87622"></a>

## FPoseSearchHistory::SetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 150 · prototype

```
UE_API void FPoseSearchHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0087.md#sym-86329)

<a id="sym-87623"></a>

## FPoseSearchHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 151 · prototype

```
UE_API void FPoseSearchHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-87624"></a>

## FPoseSearchHistory::GetTrajectorySpeedMultiplier

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 152 · function

```
UE_API float FPoseSearchHistory::GetTrajectorySpeedMultiplier() const
```

AST · строки 152–152

```
152 Возвращает TrajectorySpeedMultiplier
```

<a id="sym-87625"></a>

## FPoseSearchHistory::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 153 · function

```
UE_API bool FPoseSearchHistory::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Entries.IsEmpty()
```

<a id="sym-87626"></a>

## FPoseSearchHistory::GetBoneToTransformMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 154 · function

```
const UE::PoseSearch::FBoneToTransformMap & FPoseSearchHistory::GetBoneToTransformMap() const
```

Границы Ctags · строки 154–154

```
154 Возвращает BoneToTransformMap
```

<a id="sym-87627"></a>

## FPoseSearchHistory::GetCollectedCurves

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 155 · function

```
const TConstArrayView<FName> FPoseSearchHistory::GetCollectedCurves() const
```

Возвращает результат MakeConstArrayView с аргументами CollectedCurves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает MakeConstArrayView(CollectedCurves)
```

<a id="sym-87628"></a>

## FPoseSearchHistory::GetNumEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 157 · function

```
int32 FPoseSearchHistory::GetNumEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает Entries.Num()
```

<a id="sym-87629"></a>

## FPoseSearchHistory::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 158 · function

```
const UE::PoseSearch::FPoseHistoryEntry & FPoseSearchHistory::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 158–158

```
158 Возвращает Entries[EntryIndex]
```

<a id="sym-87630"></a>

## FPoseSearchHistory::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 159 · function

```
const UE::PoseSearch::FPoseIndicesHistory * FPoseSearchHistory::GetPoseIndicesHistory() const
```

Применяет унарный оператор & к PoseIndicesHistory и возвращает результат.

AST · строки 159–159

```
159 Возвращает &PoseIndicesHistory
```

<a id="sym-87631"></a>

## FPoseSearchHistory::GetMaxNumPoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 161 · function

```
int32 FPoseSearchHistory::GetMaxNumPoses() const
```

AST · строки 161–161

```
161 Возвращает MaxNumPoses
```

<a id="sym-87632"></a>

## FPoseSearchHistory::GetSamplingInterval

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 162 · function

```
float FPoseSearchHistory::GetSamplingInterval() const
```

AST · строки 162–162

```
162 Возвращает SamplingInterval
```

<a id="sym-87633"></a>

## FPoseSearchHistory::SetSamplingInterval

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 165 · function

```
UE_EXPERIMENTAL (5.8,"This API is experimental and might be removed without warning, not for production use.")void FPoseSearchHistory::SetSamplingInterval(float InSamplingInterval)
```

Выполняет присваивание SamplingInterval из InSamplingInterval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в SamplingInterval значение InSamplingInterval
```

<a id="sym-87634"></a>

## FPoseSearchHistory::GetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 167 · function

```
const FTransformTrajectory & FPoseSearchHistory::GetTrajectory() const
```

Границы Ctags · строки 167–167

```
167 Возвращает Trajectory
```

<a id="sym-87635"></a>

## FPoseSearchHistory::EditTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 168 · function

```
FTransformTrajectory & FPoseSearchHistory::EditTrajectory()
```

Границы Ctags · строки 168–168

```
168 Возвращает Trajectory
```

<a id="sym-87636"></a>

## UE::PoseSearch::IPoseHistory::~IPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 215 · prototype

```
UE::PoseSearch::IPoseHistory::~IPoseHistory()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87637"></a>

## UE::PoseSearch::IPoseHistory::GetTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 221 · prototype

```
bool UE::PoseSearch::IPoseHistory::GetTransformAtTime(float Time,FTransform & OutBoneTransform,const USkeleton * BoneIndexSkeleton=nullptr,FBoneIndexType BoneIndexType=RootBoneIndexType,FBoneIndexType ReferenceBoneIndexType=ComponentSpaceIndexType,bool bExtrapolate=false) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87638"></a>

## UE::PoseSearch::IPoseHistory::GetCurveValueAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 223 · prototype

```
bool UE::PoseSearch::IPoseHistory::GetCurveValueAtTime(float Time,const FName & CurveName,float & OutCurveValue,bool bExtrapolate=false) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87639"></a>

## UE::PoseSearch::IPoseHistory::GetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 228 · prototype

```
const FTransformTrajectory & UE::PoseSearch::IPoseHistory::GetTrajectory() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87640"></a>

## UE::PoseSearch::IPoseHistory::SetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 231 · prototype

```
void UE::PoseSearch::IPoseHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87641"></a>

## UE::PoseSearch::IPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 233 · prototype

```
void UE::PoseSearch::IPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87642"></a>

## UE::PoseSearch::IPoseHistory::GetTrajectorySpeedMultiplier

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 235 · prototype

```
float UE::PoseSearch::IPoseHistory::GetTrajectorySpeedMultiplier() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87643"></a>

## UE::PoseSearch::IPoseHistory::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 236 · prototype

```
bool UE::PoseSearch::IPoseHistory::IsEmpty() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87644"></a>

## UE::PoseSearch::IPoseHistory::GetBoneToTransformMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 238 · prototype

```
const FBoneToTransformMap & UE::PoseSearch::IPoseHistory::GetBoneToTransformMap() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87645"></a>

## UE::PoseSearch::IPoseHistory::GetCollectedCurves

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 239 · prototype

```
const TConstArrayView<FName> UE::PoseSearch::IPoseHistory::GetCollectedCurves() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87646"></a>

## UE::PoseSearch::IPoseHistory::GetNumEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 240 · prototype

```
int32 UE::PoseSearch::IPoseHistory::GetNumEntries() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87647"></a>

## UE::PoseSearch::IPoseHistory::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 241 · prototype

```
const FPoseHistoryEntry & UE::PoseSearch::IPoseHistory::GetEntry(int32 EntryIndex) const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87648"></a>

## UE::PoseSearch::IPoseHistory::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 242 · function

```
const FPoseIndicesHistory * UE::PoseSearch::IPoseHistory::GetPoseIndicesHistory() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-87649"></a>

## UE::PoseSearch::IPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 245 · prototype

```
void UE::PoseSearch::IPoseHistory::DebugDraw(const UWorld * World,FColor Color) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87650"></a>

## UE::PoseSearch::IPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 246 · prototype

```
void UE::PoseSearch::IPoseHistory::DebugDraw(FAnimInstanceProxy & AnimInstanceProxy,FColor Color) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87651"></a>

## UE::PoseSearch::IPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 247 · prototype

```
UE_API void UE::PoseSearch::IPoseHistory::DebugDraw(FAnimInstanceProxy & AnimInstanceProxy,FColor Color,float Time,float PointSize=6.f,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86272)

<a id="sym-87652"></a>

## UE::PoseSearch::FArchivedPoseHistory::InitFrom

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 253 · prototype

```
UE_API void UE::PoseSearch::FArchivedPoseHistory::InitFrom(const IPoseHistory * PoseHistory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86273)

<a id="sym-87653"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 256 · prototype

```
UE_API bool UE::PoseSearch::FArchivedPoseHistory::GetTransformAtTime(float Time,FTransform & OutBoneTransform,const USkeleton * BoneIndexSkeleton=nullptr,FBoneIndexType BoneIndexType=RootBoneIndexType,FBoneIndexType ReferenceBoneIndexType=ComponentSpaceIndexType,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86274)

Комментарий исходника

```
IPoseHistory interface
```

<a id="sym-87654"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetCurveValueAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 257 · prototype

```
UE_API bool UE::PoseSearch::FArchivedPoseHistory::GetCurveValueAtTime(float Time,const FName & CurveName,float & outcurvevalue,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86276)

<a id="sym-87655"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 258 · function

```
const FTransformTrajectory & UE::PoseSearch::FArchivedPoseHistory::GetTrajectory() const
```

Границы Ctags · строки 258–258

```
258 Возвращает Trajectory
```

<a id="sym-87656"></a>

## UE::PoseSearch::FArchivedPoseHistory::SetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 260 · function

```
void UE::PoseSearch::FArchivedPoseHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

Выполняет присваивание Trajectory из InTrajectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–260

```
260 Записывает в Trajectory значение InTrajectory
```

<a id="sym-87657"></a>

## UE::PoseSearch::FArchivedPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 262 · function

```
void UE::PoseSearch::FArchivedPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–262

```
262 Вызывает checkNoEntry()
```

<a id="sym-87658"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetTrajectorySpeedMultiplier

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 263 · function

```
float UE::PoseSearch::FArchivedPoseHistory::GetTrajectorySpeedMultiplier() const
```

AST · строки 263–263

```
263 Возвращает 1.f
```

<a id="sym-87659"></a>

## UE::PoseSearch::FArchivedPoseHistory::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 264 · function

```
bool UE::PoseSearch::FArchivedPoseHistory::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает Entries.IsEmpty()
```

<a id="sym-87660"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetBoneToTransformMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 265 · function

```
const FBoneToTransformMap & UE::PoseSearch::FArchivedPoseHistory::GetBoneToTransformMap() const
```

Границы Ctags · строки 265–265

```
265 Возвращает BoneToTransformMap
```

<a id="sym-87661"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetCollectedCurves

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 266 · function

```
const TConstArrayView<FName> UE::PoseSearch::FArchivedPoseHistory::GetCollectedCurves() const
```

AST · строки 266–266

```
266 Возвращает CollectedCurves
```

<a id="sym-87662"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetNumEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 267 · function

```
int32 UE::PoseSearch::FArchivedPoseHistory::GetNumEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает Entries.Num()
```

<a id="sym-87663"></a>

## UE::PoseSearch::FArchivedPoseHistory::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 268 · function

```
const FPoseHistoryEntry & UE::PoseSearch::FArchivedPoseHistory::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 268–268

```
268 Возвращает Entries[EntryIndex]
```

<a id="sym-87664"></a>

## UE::PoseSearch::FArchivedPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 271 · prototype

```
UE_API void UE::PoseSearch::FArchivedPoseHistory::DebugDraw(const UWorld * World,FColor Color) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86278)

<a id="sym-87665"></a>

## UE::PoseSearch::FArchivedPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 272 · function

```
void UE::PoseSearch::FArchivedPoseHistory::DebugDraw(FAnimInstanceProxy & AnimInstanceProxy,FColor Color) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает unimplemented()
```

<a id="sym-87666"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 283 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FArchivedPoseHistory & Entry)
```

[Разбор связанной реализации](symbols-0087.md#sym-86279)

<a id="sym-87667"></a>

## UE::PoseSearch::FPoseHistory::FPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 287 · prototype

```
UE::PoseSearch::FPoseHistory::FPoseHistory()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87668"></a>

## UE::PoseSearch::FPoseHistory::~FPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 288 · prototype

```
UE::PoseSearch::FPoseHistory::~FPoseHistory()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87669"></a>

## UE::PoseSearch::FPoseHistory::FPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 290 · prototype

```
UE::PoseSearch::FPoseHistory::FPoseHistory(const FPoseHistory & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86280)

<a id="sym-87670"></a>

## UE::PoseSearch::FPoseHistory::FPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 291 · prototype

```
UE_API UE::PoseSearch::FPoseHistory::FPoseHistory(FPoseHistory && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86281)

<a id="sym-87671"></a>

## UE::PoseSearch::FPoseHistory::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 292 · prototype

```
UE_API FPoseHistory & UE::PoseSearch::FPoseHistory::operator =(const FPoseHistory & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86282)

<a id="sym-87672"></a>

## UE::PoseSearch::FPoseHistory::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 293 · prototype

```
UE_API FPoseHistory & UE::PoseSearch::FPoseHistory::operator =(FPoseHistory && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86283)

<a id="sym-87673"></a>

## UE::PoseSearch::FPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 296 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime,const FPoseSearchTrajectoryData & TrajectoryData,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling)
```

[Разбор связанной реализации](symbols-0087.md#sym-86300)

Комментарий исходника

```
@todo: deprecate and delete this method in favor of providing the trajectory via SetTrajectory
```

<a id="sym-87674"></a>

## UE::PoseSearch::FPoseHistory::Initialize_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 298 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::Initialize_AnyThread(int32 InNumPoses,float InSamplingInterval)
```

[Разбор связанной реализации](symbols-0087.md#sym-86284)

<a id="sym-87675"></a>

## UE::PoseSearch::FPoseHistory::EvaluateComponentSpace_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 299 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::EvaluateComponentSpace_AnyThread(float DeltaTime,IComponentSpacePoseProvider & ComponentSpacePoseProvider,bool bStoreScales,float RootBoneRecoveryTime,float RootBoneTranslationRecoveryRatio,float RootBoneRotationRecoveryRatio,bool bNeedsReset,bool bCacheBones,const TArray<FBoneIndexType> & RequiredBones,const FBlendedCurve & Curves=FBlendedCurve (),const TConstArrayView<FName> & InCollectedCurves=TConstArrayView<FName> (),const FTransform & InDebugMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0087.md#sym-86303)

<a id="sym-87676"></a>

## UE::PoseSearch::FPoseHistory::GetTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 309 · prototype

```
UE_API bool UE::PoseSearch::FPoseHistory::GetTransformAtTime(float Time,FTransform & OutBoneTransform,const USkeleton * BoneIndexSkeleton=nullptr,FBoneIndexType BoneIndexType=RootBoneIndexType,FBoneIndexType ReferenceBoneIndexType=ComponentSpaceIndexType,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86285)

Комментарий исходника

```
IPoseHistory interface
```

<a id="sym-87677"></a>

## UE::PoseSearch::FPoseHistory::GetCurveValueAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 310 · prototype

```
UE_API bool UE::PoseSearch::FPoseHistory::GetCurveValueAtTime(float Time,const FName & CurveName,float & outcurvevalue,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86286)

<a id="sym-87678"></a>

## UE::PoseSearch::FPoseHistory::GetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 311 · prototype

```
UE_API const FTransformTrajectory & UE::PoseSearch::FPoseHistory::GetTrajectory() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86287)

<a id="sym-87679"></a>

## UE::PoseSearch::FPoseHistory::SetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 313 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0087.md#sym-86302)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87680"></a>

## UE::PoseSearch::FPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 315 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86301)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87681"></a>

## UE::PoseSearch::FPoseHistory::GetTrajectorySpeedMultiplier

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 316 · prototype

```
UE_API float UE::PoseSearch::FPoseHistory::GetTrajectorySpeedMultiplier() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86288)

<a id="sym-87682"></a>

## UE::PoseSearch::FPoseHistory::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 317 · prototype

```
UE_API bool UE::PoseSearch::FPoseHistory::IsEmpty() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86289)

<a id="sym-87683"></a>

## UE::PoseSearch::FPoseHistory::GetBoneToTransformMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 318 · prototype

```
UE_API const FBoneToTransformMap & UE::PoseSearch::FPoseHistory::GetBoneToTransformMap() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86290)

<a id="sym-87684"></a>

## UE::PoseSearch::FPoseHistory::GetCollectedCurves

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 319 · prototype

```
UE_API const TConstArrayView<FName> UE::PoseSearch::FPoseHistory::GetCollectedCurves() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86291)

<a id="sym-87685"></a>

## UE::PoseSearch::FPoseHistory::GetNumEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 321 · prototype

```
UE_API int32 UE::PoseSearch::FPoseHistory::GetNumEntries() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86292)

<a id="sym-87686"></a>

## UE::PoseSearch::FPoseHistory::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 322 · prototype

```
UE_API const FPoseHistoryEntry & UE::PoseSearch::FPoseHistory::GetEntry(int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86293)

<a id="sym-87687"></a>

## UE::PoseSearch::FPoseHistory::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 323 · prototype

```
UE_API const FPoseIndicesHistory * UE::PoseSearch::FPoseHistory::GetPoseIndicesHistory() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86294)

<a id="sym-87688"></a>

## UE::PoseSearch::FPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 326 · function

```
void UE::PoseSearch::FPoseHistory::DebugDraw(const UWorld * World,FColor Color) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 326–326

```
326 Вызывает unimplemented()
```

<a id="sym-87689"></a>

## UE::PoseSearch::FPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 327 · prototype

```
UE_API void UE::PoseSearch::FPoseHistory::DebugDraw(FAnimInstanceProxy & AnimInstanceProxy,FColor Color) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86304)

<a id="sym-87690"></a>

## UE::PoseSearch::FPoseHistory::GetMaxNumPoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 331 · prototype

```
UE_API int32 UE::PoseSearch::FPoseHistory::GetMaxNumPoses() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86295)

<a id="sym-87691"></a>

## UE::PoseSearch::FPoseHistory::GetSamplingInterval

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 332 · prototype

```
UE_API float UE::PoseSearch::FPoseHistory::GetSamplingInterval() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86296)

<a id="sym-87692"></a>

## UE::PoseSearch::FPoseHistory::SetSamplingInterval

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 335 · prototype

```
UE::PoseSearch::FPoseHistory::SetSamplingInterval(float InSamplingInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-87693"></a>

## UE::PoseSearch::FPoseHistory::GetPoseSearchHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 338 · prototype

```
UE_API const FPoseSearchHistory & UE::PoseSearch::FPoseHistory::GetPoseSearchHistory() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86298)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87694"></a>

## UE::PoseSearch::FPoseHistory::EditPoseSearchHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 340 · prototype

```
UE_API FPoseSearchHistory & UE::PoseSearch::FPoseHistory::EditPoseSearchHistory()
```

[Разбор связанной реализации](symbols-0087.md#sym-86299)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87695"></a>

## UE::PoseSearch::FPoseHistory::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 345 · prototype

```
UE::PoseSearch::FPoseHistory::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(PoseDataThreadSafeCounter)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-87696"></a>

## UE::PoseSearch::FGenerateTrajectoryPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 356 · prototype

```
UE_API void UE::PoseSearch::FGenerateTrajectoryPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86305)

<a id="sym-87697"></a>

## UE::PoseSearch::FMemStackPoseHistory::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 361 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::Init(const IPoseHistory * InPoseHistory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86306)

<a id="sym-87698"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 364 · prototype

```
UE_API bool UE::PoseSearch::FMemStackPoseHistory::GetTransformAtTime(float Time,FTransform & OutBoneTransform,const USkeleton * BoneIndexSkeleton=nullptr,FBoneIndexType BoneIndexType=RootBoneIndexType,FBoneIndexType ReferenceBoneIndexType=ComponentSpaceIndexType,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86309)

Комментарий исходника

```
IPoseHistory interface
```

<a id="sym-87699"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetCurveValueAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 365 · prototype

```
UE_API bool UE::PoseSearch::FMemStackPoseHistory::GetCurveValueAtTime(float Time,const FName & CurveName,float & outcurvevalue,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86311)

<a id="sym-87700"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 366 · function

```
const FTransformTrajectory & UE::PoseSearch::FMemStackPoseHistory::GetTrajectory() const
```

Границы Ctags · строки 366–366

```
366 Вызывает check(PoseHistory)
366 Возвращает PoseHistory->GetTrajectory()
```

<a id="sym-87701"></a>

## UE::PoseSearch::FMemStackPoseHistory::SetTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 368 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0087.md#sym-86307)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87702"></a>

## UE::PoseSearch::FMemStackPoseHistory::GenerateTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 370 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::GenerateTrajectory(const UObject * AnimContext,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86308)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87703"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetTrajectorySpeedMultiplier

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 371 · function

```
float UE::PoseSearch::FMemStackPoseHistory::GetTrajectorySpeedMultiplier() const
```

AST · строки 371–371

```
371 Вызывает check(PoseHistory)
371 Возвращает PoseHistory->GetTrajectorySpeedMultiplier()
```

<a id="sym-87704"></a>

## UE::PoseSearch::FMemStackPoseHistory::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 372 · function

```
bool UE::PoseSearch::FMemStackPoseHistory::IsEmpty() const
```

AST · строки 372–372

```
372 Вызывает check(PoseHistory)
372 Возвращает PoseHistory->IsEmpty() && FutureEntries.IsEmpty()
```

<a id="sym-87705"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetBoneToTransformMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 373 · function

```
const FBoneToTransformMap & UE::PoseSearch::FMemStackPoseHistory::GetBoneToTransformMap() const
```

Границы Ctags · строки 373–373

```
373 Вызывает check(PoseHistory)
373 Возвращает PoseHistory->GetBoneToTransformMap()
```

<a id="sym-87706"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetCollectedCurves

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 374 · function

```
const TConstArrayView<FName> UE::PoseSearch::FMemStackPoseHistory::GetCollectedCurves() const
```

AST · строки 374–374

```
374 Вызывает check(PoseHistory)
374 Возвращает PoseHistory->GetCollectedCurves()
```

<a id="sym-87707"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetNumEntries

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 376 · prototype

```
UE_API int32 UE::PoseSearch::FMemStackPoseHistory::GetNumEntries() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86318)

<a id="sym-87708"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 377 · prototype

```
UE_API const FPoseHistoryEntry & UE::PoseSearch::FMemStackPoseHistory::GetEntry(int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86319)

<a id="sym-87709"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 378 · prototype

```
UE_API const FPoseIndicesHistory * UE::PoseSearch::FMemStackPoseHistory::GetPoseIndicesHistory() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86320)

<a id="sym-87710"></a>

## UE::PoseSearch::FMemStackPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 381 · function

```
void UE::PoseSearch::FMemStackPoseHistory::DebugDraw(const UWorld * World,FColor Color) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 381–381

```
381 Вызывает unimplemented()
```

<a id="sym-87711"></a>

## UE::PoseSearch::FMemStackPoseHistory::DebugDraw

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 382 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::DebugDraw(FAnimInstanceProxy & AnimInstanceProxy,FColor Color) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86321)

<a id="sym-87712"></a>

## UE::PoseSearch::FMemStackPoseHistory::AddFutureRootBone

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 386 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::AddFutureRootBone(float Time,const FTransform & FutureRootBoneTransform,bool bStoreScales)
```

[Разбор связанной реализации](symbols-0087.md#sym-86313)

<a id="sym-87713"></a>

## UE::PoseSearch::FMemStackPoseHistory::AddFuturePose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 387 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::AddFuturePose(float Time,IComponentSpacePoseProvider & ComponentSpacePoseProvider,const FBlendedCurve & Curves=FBlendedCurve (),const FTransform & InDebugMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0087.md#sym-86315)

<a id="sym-87714"></a>

## UE::PoseSearch::FMemStackPoseHistory::ExtractAndAddFuturePoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 396 · prototype

```
UE_API void UE::PoseSearch::FMemStackPoseHistory::ExtractAndAddFuturePoses(const UAnimationAsset * AnimationAsset,float AnimationTime,float FiniteDeltaTime,const FVector & BlendParameters,float IntervalTime,const USkeleton * OverrideSkeleton=nullptr,bool bUseRefPoseRootBone=false,const FTransform & InDebugMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0087.md#sym-86317)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
extracting a pose from AnimationAsset at AnimationTime and  (using BlendParameters in case it's a blend space) and placing it in the FMemStackPoseHistory at IntervalTime seconds
if FiniteDeltaTime is > FiniteDeltaTime a second pose will be extracted at AnimationTime - FiniteDeltaTime and placed at IntervalTime - FiniteDeltaTime (for MM to be able to calculate velocities)
```

<a id="sym-87715"></a>

## UE::PoseSearch::FMemStackPoseHistory::GetThisOrPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistory.h, строка 402 · function

```
const IPoseHistory * UE::PoseSearch::FMemStackPoseHistory::GetThisOrPoseHistory() const
```

AST · строки 402–402

```
402 Возвращает FutureEntries.IsEmpty() ? PoseHistory : this
```

<a id="sym-87716"></a>

## FPoseHistoryAnimationAttribute::IsValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryAttribute.h, строка 24 · function

```
bool FPoseHistoryAnimationAttribute::IsValid() const
```

AST · строки 24–27

```
26 Возвращает ScopeObject.IsValid() && PoseHistory != nullptr
```

<a id="sym-87717"></a>

## GetTypeHash

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryAttribute.h, строка 30 · function

```
uint32 GetTypeHash(const FPoseHistoryAnimationAttribute & Key)
```

AST · строки 30–33

```
32 Возвращает HashCombine(GetTypeHash(Key.ScopeObject), GetTypeHash(Key.PoseHistory))
```

<a id="sym-87718"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::ConvertToPoseHistoryNode

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 37 · prototype

```
UE_API FPoseSearchHistoryCollectorAnimNodeReference UPoseSearchHistoryCollectorAnimNodeLibrary::ConvertToPoseHistoryNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86331)

Комментарий исходника

```
Get a Pose History node context from an anim node context
```

<a id="sym-87719"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::ConvertToPoseHistoryNodePure

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 41 · prototype

```
UE_API void UPoseSearchHistoryCollectorAnimNodeLibrary::ConvertToPoseHistoryNodePure(const FAnimNodeReference & Node,FPoseSearchHistoryCollectorAnimNodeReference & PoseSearchHistoryCollectorNode,bool & Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86332)

Комментарий исходника

```
Get a Pose History node context from an anim node context (pure)
```

<a id="sym-87720"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryNodeTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 44 · prototype

```
UE_API void UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryNodeTransformTrajectory(const FPoseSearchHistoryCollectorAnimNodeReference & PoseSearchHistoryCollectorNode,FTransformTrajectory & Trajectory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86334)

<a id="sym-87721"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::SetPoseHistoryNodeTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 47 · prototype

```
UE_API void UPoseSearchHistoryCollectorAnimNodeLibrary::SetPoseHistoryNodeTransformTrajectory(const FPoseSearchHistoryCollectorAnimNodeReference & PoseSearchHistoryCollectorNode,const FTransformTrajectory & Trajectory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86335)

<a id="sym-87722"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryReference

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 50 · prototype

```
UE_API FPoseHistoryReference UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryReference(const FPoseSearchHistoryCollectorAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0087.md#sym-86333)

<a id="sym-87723"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryBoneWorldTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 53 · prototype

```
UE_API bool UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryBoneWorldTransform(FTransform & OutTransform,const FPoseSearchHistoryCollectorAnimNodeReference & Node,const USkeleton * Skeleton,const FName BoneName,const float Time)
```

[Разбор связанной реализации](symbols-0087.md#sym-86336)

<a id="sym-87724"></a>

## UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryBoneWorldLinearVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchHistoryCollectorAnimNodeLibrary.h, строка 56 · prototype

```
UE_API bool UPoseSearchHistoryCollectorAnimNodeLibrary::GetPoseHistoryBoneWorldLinearVelocity(FVector & OutVelocity,const FPoseSearchHistoryCollectorAnimNodeReference & Node,const USkeleton * Skeleton,const FName BoneName,const float Time,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86337)

<a id="sym-87725"></a>

## UE::PoseSearch::CompareFeatureVectors

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 14 · prototype

```
void UE::PoseSearch::CompareFeatureVectors(TConstArrayView<float> A,TConstArrayView<float> B,TConstArrayView<float> WeightsSqrt,TArrayView<float> Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86338)

<a id="sym-87726"></a>

## UE::PoseSearch::CompareFeatureVectors

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 15 · prototype

```
float UE::PoseSearch::CompareFeatureVectors(TConstArrayView<float> A,TConstArrayView<float> B)
```

[Разбор связанной реализации](symbols-0087.md#sym-86339)

<a id="sym-87727"></a>

## UE::PoseSearch::FPoseMetadata::FPoseMetadata

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 33 · function

```
UE::PoseSearch::FPoseMetadata::FPoseMetadata(uint32 InValueOffset=0,uint32 InAssetIndex=0,bool bInBlockTransition=false,float InCostAddend=0.f)
```

AST · строки 33–42

```
34 Инициализирует — : ValueOffset(InValueOffset) , AssetIndex(InAssetIndex) , bBlockTransition(bInBlockTransition) , CostAddend(InCostAddend)
40 Вызывает check(InValueOffset < (1 << ValueOffsetNumBits))
41 Вызывает check(InAssetIndex < (1 << AssetIndexNumBits))
```

<a id="sym-87728"></a>

## UE::PoseSearch::FPoseMetadata::IsBlockTransition

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 44 · function

```
bool UE::PoseSearch::FPoseMetadata::IsBlockTransition() const
```

AST · строки 44–47

```
46 Возвращает bBlockTransition
```

<a id="sym-87729"></a>

## UE::PoseSearch::FPoseMetadata::GetAssetIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 49 · function

```
uint32 UE::PoseSearch::FPoseMetadata::GetAssetIndex() const
```

AST · строки 49–52

```
51 Возвращает AssetIndex
```

<a id="sym-87730"></a>

## UE::PoseSearch::FPoseMetadata::GetCostAddend

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 54 · function

```
float UE::PoseSearch::FPoseMetadata::GetCostAddend() const
```

AST · строки 54–57

```
56 Возвращает CostAddend
```

<a id="sym-87731"></a>

## UE::PoseSearch::FPoseMetadata::GetValueOffset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 59 · function

```
uint32 UE::PoseSearch::FPoseMetadata::GetValueOffset() const
```

AST · строки 59–62

```
61 Возвращает ValueOffset
```

<a id="sym-87732"></a>

## UE::PoseSearch::FPoseMetadata::SetValueOffset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 64 · function

```
void UE::PoseSearch::FPoseMetadata::SetValueOffset(uint32 Value)
```

AST · строки 64–68

```
66 Вызывает check(Value < (1 << ValueOffsetNumBits))
67 Записывает в ValueOffset значение Value
```

<a id="sym-87733"></a>

## UE::PoseSearch::FPoseMetadata::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 70 · function

```
bool UE::PoseSearch::FPoseMetadata::operator ==(const FPoseMetadata & Other) const
```

AST · строки 70–77

```
72 Возвращает ValueOffset == Other.ValueOffset && AssetIndex == Other.AssetIndex && bBlockTransition == Other.bBlockTransition && CostAddend == Other.CostAddend
```

<a id="sym-87734"></a>

## UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 88 · function

```
UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-87735"></a>

## UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 90 · function

```
UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset(int32 InSourceAssetIdx,bool bInMirrored,bool bInLooping,bool bInDisableReselection,int32 InPermutationIdx,const FVector & InBlendParameters,int32 InFirstPoseIdx,int32 InFirstSampleIdx,int32 InLastSampleIdx,float InToRealTimeFactor=1.f)
```

AST · строки 90–115

```
101 Инициализирует — : SourceAssetIdx(InSourceAssetIdx) , bMirrored(bInMirrored) , bLooping(bInLooping) , bDisableReselection(bInDisableReselection) , PermutationIdx(InPermutationIdx) , BlendParameterX(InBlendParameters.X) , BlendParameterY(InBlendParameters.Y) , FirstPoseIdx(InFirstPoseIdx) , FirstSampleIdx(InFirstSampleIdx) , LastSampleIdx(InLastSampleIdx) , ToRealTimeFactor(InToRealTimeFactor)
113 Вызывает check(FMath::IsNearlyZero(InBlendParameters.Z))
114 Вызывает check(ToRealTimeFactor > UE_KINDA_SMALL_NUMBER)
```

<a id="sym-87736"></a>

## UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 117 · function

```
UE::PoseSearch::FSearchIndexAsset::FSearchIndexAsset(int32 InSourceAssetIdx,int32 InFirstPoseIdx,bool bInMirrored,bool bInLooping,bool bInDisableReselection,const FFloatInterval & InSamplingInterval,int32 SchemaSampleRate,int32 InPermutationIdx,FVector InBlendParameters=FVector::Zero (),float InToRealTimeFactor=1.f)
```

AST · строки 117–141

```
128 Инициализирует — : FSearchIndexAsset( InSourceAssetIdx, bInMirrored, bInLooping, bInDisableReselection, InPermutationIdx, InBlendParameters, InFirstPoseIdx, FMath::CeilToInt(InSamplingInterval.Min * SchemaSampleRate), FMath::FloorToInt(InSamplingInterval.Max * SchemaSampleRate), InToRealTimeFactor)
140 Вызывает check(SchemaSampleRate > 0)
```

<a id="sym-87737"></a>

## UE::PoseSearch::FSearchIndexAsset::GetExtrapolationTimeInterval

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 143 · prototype

```
FFloatInterval UE::PoseSearch::FSearchIndexAsset::GetExtrapolationTimeInterval(int32 SchemaSampleRate,const FFloatInterval & AdditionalExtrapolationTime) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86344)

<a id="sym-87738"></a>

## UE::PoseSearch::FSearchIndexAsset::GetSourceAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 144 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetSourceAssetIdx() const
```

AST · строки 144–144

```
144 Возвращает SourceAssetIdx
```

<a id="sym-87739"></a>

## UE::PoseSearch::FSearchIndexAsset::IsMirrored

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 145 · function

```
bool UE::PoseSearch::FSearchIndexAsset::IsMirrored() const
```

AST · строки 145–145

```
145 Возвращает bMirrored
```

<a id="sym-87740"></a>

## UE::PoseSearch::FSearchIndexAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 146 · function

```
bool UE::PoseSearch::FSearchIndexAsset::IsLooping() const
```

AST · строки 146–146

```
146 Возвращает bLooping
```

<a id="sym-87741"></a>

## UE::PoseSearch::FSearchIndexAsset::IsDisableReselection

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 147 · function

```
bool UE::PoseSearch::FSearchIndexAsset::IsDisableReselection() const
```

AST · строки 147–147

```
147 Возвращает bDisableReselection
```

<a id="sym-87742"></a>

## UE::PoseSearch::FSearchIndexAsset::GetPermutationIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 148 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetPermutationIdx() const
```

AST · строки 148–148

```
148 Возвращает PermutationIdx
```

<a id="sym-87743"></a>

## UE::PoseSearch::FSearchIndexAsset::GetBlendParameters

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 149 · function

```
FVector UE::PoseSearch::FSearchIndexAsset::GetBlendParameters() const
```

Возвращает результат FVector с аргументами BlendParameterX, BlendParameterY, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает FVector(BlendParameterX, BlendParameterY, 0.f)
```

<a id="sym-87744"></a>

## UE::PoseSearch::FSearchIndexAsset::GetToRealTimeFactor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 150 · function

```
float UE::PoseSearch::FSearchIndexAsset::GetToRealTimeFactor() const
```

AST · строки 150–150

```
150 Возвращает ToRealTimeFactor
```

<a id="sym-87745"></a>

## UE::PoseSearch::FSearchIndexAsset::GetFirstPoseIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 151 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetFirstPoseIdx() const
```

AST · строки 151–151

```
151 Возвращает FirstPoseIdx
```

<a id="sym-87746"></a>

## UE::PoseSearch::FSearchIndexAsset::IsPoseInRange

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 153 · function

```
bool UE::PoseSearch::FSearchIndexAsset::IsPoseInRange(int32 PoseIdx) const
```

AST · строки 153–153

```
153 Возвращает (PoseIdx >= FirstPoseIdx) && (PoseIdx < FirstPoseIdx + GetNumPoses())
```

<a id="sym-87747"></a>

## UE::PoseSearch::FSearchIndexAsset::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 154 · prototype

```
bool UE::PoseSearch::FSearchIndexAsset::operator ==(const FSearchIndexAsset & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86345)

<a id="sym-87748"></a>

## UE::PoseSearch::FSearchIndexAsset::IsInitialized

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 157 · function

```
bool UE::PoseSearch::FSearchIndexAsset::IsInitialized() const
```

AST · строки 157–165

```
159 Возвращает SourceAssetIdx != INDEX_NONE && PermutationIdx != INDEX_NONE && FirstPoseIdx != INDEX_NONE && FirstSampleIdx != INDEX_NONE && LastSampleIdx != INDEX_NONE
```

<a id="sym-87749"></a>

## UE::PoseSearch::FSearchIndexAsset::GetBeginSampleIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 168 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetBeginSampleIdx() const
```

AST · строки 168–168

```
168 Возвращает FirstSampleIdx
```

<a id="sym-87750"></a>

## UE::PoseSearch::FSearchIndexAsset::GetEndSampleIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 169 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetEndSampleIdx() const
```

AST · строки 169–169

```
169 Возвращает LastSampleIdx + 1
```

<a id="sym-87751"></a>

## UE::PoseSearch::FSearchIndexAsset::GetNumPoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 170 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetNumPoses() const
```

AST · строки 170–170

```
170 Возвращает GetEndSampleIdx() - GetBeginSampleIdx()
```

<a id="sym-87752"></a>

## UE::PoseSearch::FSearchIndexAsset::GetFirstSampleTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 172 · function

```
float UE::PoseSearch::FSearchIndexAsset::GetFirstSampleTime(int32 SchemaSampleRate) const
```

AST · строки 172–172

```
172 Вызывает check(SchemaSampleRate > 0)
172 Возвращает FirstSampleIdx / float(SchemaSampleRate)
```

<a id="sym-87753"></a>

## UE::PoseSearch::FSearchIndexAsset::GetLastSampleTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 173 · function

```
float UE::PoseSearch::FSearchIndexAsset::GetLastSampleTime(int32 SchemaSampleRate) const
```

AST · строки 173–173

```
173 Вызывает check(SchemaSampleRate > 0)
173 Возвращает LastSampleIdx / float(SchemaSampleRate)
```

<a id="sym-87754"></a>

## UE::PoseSearch::FSearchIndexAsset::GetPoseIndexFromTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 175 · function

```
int32 UE::PoseSearch::FSearchIndexAsset::GetPoseIndexFromTime(float RealTimeInSeconds,int32 SchemaSampleRate) const
```

AST · строки 175–194

```
177 Ветка препроцессора — #if DO_CHECK
178   Вызывает check(IsInitialized())
180 Объявляет — const int32 NumPoses = GetNumPoses();
181 Объявляет — int32 PoseOffset = FMath::RoundToInt(SchemaSampleRate * RealTimeInSeconds) - FirstSampleIdx;
182 Если (bLooping)
184   Записывает в PoseOffset значение FMath::WrapExclusive(PoseOffset, 0, NumPoses)
185   Возвращает FirstPoseIdx + PoseOffset
188 Если (PoseOffset >= 0 && PoseOffset < NumPoses)
190   Возвращает FirstPoseIdx + PoseOffset
193 Возвращает INDEX_NONE
```

<a id="sym-87755"></a>

## UE::PoseSearch::FSearchIndexAsset::IteratePoseIndexesOverTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 197 · function

```
void UE::PoseSearch::FSearchIndexAsset::IteratePoseIndexesOverTime(float StartTime,float EndTime,int32 SchemaSampleRate,const TFunction<void (int32 PoseIdx)> & ProcessPoseIndex) const
```

AST · строки 197–240

```
199 Ветка препроцессора — #if DO_CHECK
200   Вызывает check(IsInitialized())
201   Вызывает check(StartTime <= EndTime)
203 Объявляет — const int32 NumPoses = GetNumPoses();
204 Объявляет — const int32 StartPoseOffset = FMath::RoundToInt(SchemaSampleRate * StartTime) - FirstSampleIdx;
205 Объявляет — const int32 EndPoseOffset = FMath::RoundToInt(SchemaSampleRate * EndTime) - FirstSampleIdx;
206 Если (bLooping)
208   Объявляет — const int32 EndWrappedPoseOffset = FMath::WrapExclusive(EndPoseOffset, 0, NumPoses);
209   Объявляет — const int32 StartWrappedPoseOffset = FMath::WrapExclusive(StartPoseOffset, 0, NumPoses);
211   Цикл — for (int32 CurrentWrappedPoseOffset = StartWrappedPoseOffset;;)
213     Вызывает ProcessPoseIndex(FirstPoseIdx + CurrentWrappedPoseOffset)
215     Если (CurrentWrappedPoseOffset == EndWrappedPoseOffset)
217       Выходит из ближайшего цикла или switch — break;
220     Записывает в CurrentWrappedPoseOffset значение (CurrentWrappedPoseOffset + 1) % NumPoses
223 Иначе
225   Вызывает check(StartPoseOffset <= EndPoseOffset)
226   Объявляет — const bool bOutOfStartRange = StartPoseOffset < 0 && EndPoseOffset < 0;
227   Объявляет — const bool bOutOfEndRange = StartPoseOffset >= NumPoses && EndPoseOffset >= NumPoses;
229   Если (!bOutOfStartRange && !bOutOfEndRange)
231     Объявляет — const int32 EndClampedPoseOffset = FMath::Clamp(EndPoseOffset, 0, NumPoses - 1);
232     Объявляет — const int32 StartClampedPoseOffset = FMath::Clamp(StartPoseOffset, 0, NumPoses - 1);
234     Цикл — for (int32 CurrentClampedPoseOffset = StartClampedPoseOffset; CurrentClampedPoseOffset <= EndClampedPoseOffset; ++CurrentClampedPoseOffset)
236       Вызывает ProcessPoseIndex(FirstPoseIdx + CurrentClampedPoseOffset)
```

<a id="sym-87756"></a>

## UE::PoseSearch::FSearchIndexAsset::GetTimeFromPoseIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 242 · function

```
float UE::PoseSearch::FSearchIndexAsset::GetTimeFromPoseIndex(int32 PoseIdx,int32 SchemaSampleRate) const
```

AST · строки 242–251

```
244 Вызывает check(SchemaSampleRate > 0)
246 Объявляет — const int32 PoseOffset = PoseIdx - FirstPoseIdx;
247 Вызывает check(PoseOffset >= 0 && PoseOffset < GetNumPoses())
249 Объявляет — const float Time = (FirstSampleIdx + PoseOffset) / float(SchemaSampleRate);
250 Возвращает Time
```

<a id="sym-87757"></a>

## UE::PoseSearch::FSearchIndexAsset::GetDeltaTimeBetweenPoseIndexes

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 254 · function

```
float UE::PoseSearch::FSearchIndexAsset::GetDeltaTimeBetweenPoseIndexes(int32 FromPoseIdx,int32 ToPoseIdx,int32 SchemaSampleRate) const
```

AST · строки 254–268

```
256 Вызывает check(SchemaSampleRate > 0)
258 Вызывает check(IsPoseInRange(FromPoseIdx) && IsPoseInRange(ToPoseIdx))
260 Объявляет — int32 PoseOffset = ToPoseIdx - FromPoseIdx;
261 Если (PoseOffset < 0 && bLooping)
263   Обновляет PoseOffset операцией += с GetNumPoses()
266 Объявляет — const float DeltaTime = PoseOffset / float(SchemaSampleRate);
267 Возвращает DeltaTime
```

<a id="sym-87758"></a>

## UE::PoseSearch::FSearchStats::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 301 · prototype

```
void UE::PoseSearch::FSearchStats::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86347)

<a id="sym-87759"></a>

## UE::PoseSearch::FSearchStats::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 302 · prototype

```
bool UE::PoseSearch::FSearchStats::operator ==(const FSearchStats & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86348)

<a id="sym-87760"></a>

## UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 311 · prototype

```
UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87761"></a>

## UE::PoseSearch::FSparsePoseMultiMap::~FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 312 · prototype

```
UE::PoseSearch::FSparsePoseMultiMap::~FSparsePoseMultiMap()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87762"></a>

## UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 313 · prototype

```
UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap(const FSparsePoseMultiMap & Other)
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87763"></a>

## UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 314 · prototype

```
UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap(FSparsePoseMultiMap && Other)
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87764"></a>

## UE::PoseSearch::FSparsePoseMultiMap::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 315 · prototype

```
FSparsePoseMultiMap & UE::PoseSearch::FSparsePoseMultiMap::operator =(const FSparsePoseMultiMap & Other)
```

Явное объявление · строки 315–315

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87765"></a>

## UE::PoseSearch::FSparsePoseMultiMap::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 316 · prototype

```
FSparsePoseMultiMap & UE::PoseSearch::FSparsePoseMultiMap::operator =(FSparsePoseMultiMap && Other)
```

Явное объявление · строки 316–316

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87766"></a>

## UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 318 · function

```
UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap(Type InMaxKey,Type InMaxValue)
```

Передаёт управление Init с аргументами InMaxKey, InMaxValue. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает Init(InMaxKey, InMaxValue)
```

<a id="sym-87767"></a>

## UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 323 · function

```
UE::PoseSearch::FSparsePoseMultiMap::FSparsePoseMultiMap(TConstArrayView<TPair<Type,TArray<Type>>> Pairs,Type InMaxValue)
```

Передаёт управление Init с аргументами Pairs, InMaxValue. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает Init(Pairs, InMaxValue)
```

<a id="sym-87768"></a>

## UE::PoseSearch::FSparsePoseMultiMap::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 328 · function

```
void UE::PoseSearch::FSparsePoseMultiMap::Init(Type InMaxKey,Type InMaxValue)
```

AST · строки 328–341

```
330 Записывает в MaxKey значение InMaxKey
331 Записывает в MaxValue значение InMaxValue
332 Записывает в DeltaKeyValue значение InMaxValue >= InMaxKey ? InMaxValue - InMaxKey + 1 : 0
334 Вызывает DataValues.Reset()
335 Вызывает DataValues.Reserve(InMaxKey * 2)
337 Цикл — for (Type Index = 0; Index < InMaxKey; ++Index)
339   Вызывает DataValues.Add(Type(INDEX_NONE))
```

<a id="sym-87769"></a>

## UE::PoseSearch::FSparsePoseMultiMap::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 343 · function

```
void UE::PoseSearch::FSparsePoseMultiMap::Init(TConstArrayView<TPair<Type,TArray<Type>>> Pairs,Type InMaxValue)
```

AST · строки 343–351

```
345 Вызывает Init(Pairs.Num(), InMaxValue)
347 Перебор — for (const TPair<Type, TArray<Type>>& Pair : Pairs)
349   Вызывает Insert(Pair.Key, Pair.Value)
```

<a id="sym-87770"></a>

## UE::PoseSearch::FSparsePoseMultiMap::Insert

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 353 · function

```
void UE::PoseSearch::FSparsePoseMultiMap::Insert(Type Key,TConstArrayView<Type> Values)
```

AST · строки 353–396

```
355 Ветка препроцессора — #if DO_CHECK
357   Вызывает check(Key != Type(INDEX_NONE))
360   Вызывает check(Key >= 0 && Key < MaxKey)
363   Вызывает check(DataValues[Key] == Type(INDEX_NONE))
366   Вызывает check(!Values.IsEmpty())
369   Перебор — for (Type Value : Values)
371     Вызывает check(Value <= MaxValue && Value != Type(INDEX_NONE))
376 Если (Values.Num() == 1)
378   Записывает в DataValues[Key] значение Values[0]
381 Иначе
384   Вызывает check((DataValues.Num() + 1 + Values.Num()) < (1 << (sizeof(Type) * 4 - 1)))
385   Вызывает check(int32(MaxKey) <= DataValues.Num())
388   Записывает в DataValues[Key] значение DataValues.Num() + DeltaKeyValue
389   Вызывает check(DataValues[Key] > MaxValue)
392   Вызывает DataValues.Add(Values.Num())
394   Вызывает DataValues.Append(Values)
```

<a id="sym-87771"></a>

## UE::PoseSearch::FSparsePoseMultiMap::operator []

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 398 · function

```
TConstArrayView<Type> UE::PoseSearch::FSparsePoseMultiMap::operator [](Type Key) const
```

AST · строки 398–416

```
400 Вызывает check(Key != Type(INDEX_NONE) && Key < MaxKey)
401 Объявляет — const Type Value = DataValues[Key];
402 Если (Value <= MaxValue)
404   Возвращает MakeArrayView(DataValues).Slice(Key, 1)
407 Вызывает check(Value >= DeltaKeyValue)
408 Объявляет — const Type DecodedArrayStartLocation = Value - DeltaKeyValue;
411 Объявляет — const Type Size = DataValues[DecodedArrayStartLocation];
413 Объявляет — const Type DataOffset = DecodedArrayStartLocation + 1;
414 Вызывает check(int32(DataOffset + Size) <= DataValues.Num())
415 Возвращает MakeArrayView(DataValues).Slice(DataOffset, Size)
```

<a id="sym-87772"></a>

## UE::PoseSearch::FSparsePoseMultiMap::Num

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 418 · function

```
Type UE::PoseSearch::FSparsePoseMultiMap::Num() const
```

AST · строки 418–421

```
420 Возвращает MaxKey
```

<a id="sym-87773"></a>

## UE::PoseSearch::FSparsePoseMultiMap::GetAllocatedSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 423 · function

```
SIZE_T UE::PoseSearch::FSparsePoseMultiMap::GetAllocatedSize() const
```

AST · строки 423–426

```
425 Возвращает sizeof(MaxKey) + sizeof(MaxValue) + sizeof(DeltaKeyValue) + DataValues.GetAllocatedSize()
```

<a id="sym-87774"></a>

## UE::PoseSearch::FSparsePoseMultiMap::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 428 · function

```
bool UE::PoseSearch::FSparsePoseMultiMap::operator ==(const FSparsePoseMultiMap & Other) const
```

AST · строки 428–435

```
430 Возвращает MaxKey == Other.MaxKey && MaxValue == Other.MaxValue && DeltaKeyValue == Other.DeltaKeyValue && DataValues == Other.DataValues
```

<a id="sym-87775"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 437 · function

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FSparsePoseMultiMap & SparsePoseMultiMap)
```

Границы Ctags · строки 437–444

```
439 Операция — Ar << SparsePoseMultiMap.MaxKey
440 Операция — Ar << SparsePoseMultiMap.MaxValue
441 Операция — Ar << SparsePoseMultiMap.DeltaKeyValue
442 Операция — Ar << SparsePoseMultiMap.DataValues
443 Возвращает Ar
```

<a id="sym-87776"></a>

## UE::PoseSearch::FSparsePoseMultiMap::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 446 · function

```
void UE::PoseSearch::FSparsePoseMultiMap::Reset()
```

AST · строки 446–452

```
448 Записывает в MaxKey значение Type(0)
449 Записывает в MaxValue значение Type(0)
450 Записывает в DeltaKeyValue значение Type(0)
451 Вызывает DataValues.Reset()
```

<a id="sym-87777"></a>

## UE::PoseSearch::FEventDataCollector::Emplace

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 468 · prototype

```
void UE::PoseSearch::FEventDataCollector::Emplace(const FGameplayTag & EventTag,int32 PoseIdx)
```

[Разбор связанной реализации](symbols-0087.md#sym-86350)

<a id="sym-87778"></a>

## UE::PoseSearch::FEventDataCollector::MergeWith

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 469 · prototype

```
void UE::PoseSearch::FEventDataCollector::MergeWith(const FEventDataCollector & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86351)

<a id="sym-87779"></a>

## UE::PoseSearch::FEventDataCollector::GetData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 470 · function

```
const FData & UE::PoseSearch::FEventDataCollector::GetData() const
```

Границы Ctags · строки 470–470

```
470 Возвращает Data
```

<a id="sym-87780"></a>

## UE::PoseSearch::FEventData::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 485 · prototype

```
bool UE::PoseSearch::FEventData::operator ==(const FEventData & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86353)

<a id="sym-87781"></a>

## UE::PoseSearch::FEventData::GetPosesWithEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 486 · prototype

```
const TConstArrayView<int32> UE::PoseSearch::FEventData::GetPosesWithEvent(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86354)

<a id="sym-87782"></a>

## UE::PoseSearch::FEventData::IsPoseFromEventTag

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 487 · prototype

```
bool UE::PoseSearch::FEventData::IsPoseFromEventTag(int32 EventPoseIdx,const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86355)

<a id="sym-87783"></a>

## UE::PoseSearch::FEventData::GetData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 488 · function

```
const FData & UE::PoseSearch::FEventData::GetData() const
```

Границы Ctags · строки 488–488

```
488 Возвращает Data
```

<a id="sym-87784"></a>

## UE::PoseSearch::FEventData::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 489 · prototype

```
void UE::PoseSearch::FEventData::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86356)

<a id="sym-87785"></a>

## UE::PoseSearch::FEventData::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 492 · prototype

```
void UE::PoseSearch::FEventData::Initialize(const FEventDataCollector & EventDataCollector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86357)

<a id="sym-87786"></a>

## UE::PoseSearch::FEventData::GetAllocatedSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 493 · prototype

```
SIZE_T UE::PoseSearch::FEventData::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86359)

<a id="sym-87787"></a>

## UE::PoseSearch::FEventData::ValidateEventData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 494 · prototype

```
void UE::PoseSearch::FEventData::ValidateEventData() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86360)

<a id="sym-87788"></a>

## UE::PoseSearch::FSearchIndexBase::FSearchIndexBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 522 · prototype

```
UE::PoseSearch::FSearchIndexBase::FSearchIndexBase()
```

[Разбор связанной реализации](symbols-0087.md#sym-86362)

Комментарий исходника

```
overriding ctor, copy, move to allow deprecations.
```

<a id="sym-87789"></a>

## UE::PoseSearch::FSearchIndexBase::~FSearchIndexBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 523 · prototype

```
UE::PoseSearch::FSearchIndexBase::~FSearchIndexBase()
```

[Разбор связанной реализации](symbols-0087.md#sym-86363)

<a id="sym-87790"></a>

## UE::PoseSearch::FSearchIndexBase::FSearchIndexBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 524 · prototype

```
UE::PoseSearch::FSearchIndexBase::FSearchIndexBase(const FSearchIndexBase & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86364)

<a id="sym-87791"></a>

## UE::PoseSearch::FSearchIndexBase::FSearchIndexBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 525 · prototype

```
UE::PoseSearch::FSearchIndexBase::FSearchIndexBase(FSearchIndexBase && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86365)

<a id="sym-87792"></a>

## UE::PoseSearch::FSearchIndexBase::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 526 · prototype

```
FSearchIndexBase & UE::PoseSearch::FSearchIndexBase::operator =(const FSearchIndexBase & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86366)

<a id="sym-87793"></a>

## UE::PoseSearch::FSearchIndexBase::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 527 · prototype

```
FSearchIndexBase & UE::PoseSearch::FSearchIndexBase::operator =(FSearchIndexBase && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86367)

<a id="sym-87794"></a>

## UE::PoseSearch::FSearchIndexBase::GetNumPoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 529 · function

```
int32 UE::PoseSearch::FSearchIndexBase::GetNumPoses() const
```

Возвращает результат PoseMetadata.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает PoseMetadata.Num()
```

<a id="sym-87795"></a>

## UE::PoseSearch::FSearchIndexBase::GetNumValuesVectors

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 530 · function

```
int32 UE::PoseSearch::FSearchIndexBase::GetNumValuesVectors(int32 DataCardinality) const
```

AST · строки 530–535

```
532 Вызывает check(DataCardinality > 0)
533 Вызывает check(Values.Num() % DataCardinality == 0)
534 Возвращает Values.Num() / DataCardinality
```

<a id="sym-87796"></a>

## UE::PoseSearch::FSearchIndexBase::IsValidPoseIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 537 · function

```
bool UE::PoseSearch::FSearchIndexBase::IsValidPoseIndex(int32 PoseIdx) const
```

AST · строки 537–537

```
537 Возвращает PoseIdx < GetNumPoses()
```

<a id="sym-87797"></a>

## UE::PoseSearch::FSearchIndexBase::IsEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 538 · prototype

```
bool UE::PoseSearch::FSearchIndexBase::IsEmpty() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86370)

<a id="sym-87798"></a>

## UE::PoseSearch::FSearchIndexBase::IsValuesEmpty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 539 · function

```
bool UE::PoseSearch::FSearchIndexBase::IsValuesEmpty() const
```

Возвращает результат Values.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает Values.IsEmpty()
```

<a id="sym-87799"></a>

## UE::PoseSearch::FSearchIndexBase::ResetValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 541 · function

```
void UE::PoseSearch::FSearchIndexBase::ResetValues()
```

Передаёт управление Values.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–541

```
541 Вызывает Values.Reset()
```

<a id="sym-87800"></a>

## UE::PoseSearch::FSearchIndexBase::AllocateData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 542 · prototype

```
void UE::PoseSearch::FSearchIndexBase::AllocateData(int32 DataCardinality,int32 NumPoses)
```

[Разбор связанной реализации](symbols-0087.md#sym-86376)

<a id="sym-87801"></a>

## UE::PoseSearch::FSearchIndexBase::GetAssetForPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 544 · prototype

```
const FSearchIndexAsset & UE::PoseSearch::FSearchIndexBase::GetAssetForPose(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86368)

<a id="sym-87802"></a>

## UE::PoseSearch::FSearchIndexBase::GetAssetForPoseSafe

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 545 · prototype

```
const FSearchIndexAsset * UE::PoseSearch::FSearchIndexBase::GetAssetForPoseSafe(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86369)

<a id="sym-87803"></a>

## UE::PoseSearch::FSearchIndexBase::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 547 · prototype

```
void UE::PoseSearch::FSearchIndexBase::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86371)

<a id="sym-87804"></a>

## UE::PoseSearch::FSearchIndexBase::PruneDuplicateValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 549 · prototype

```
void UE::PoseSearch::FSearchIndexBase::PruneDuplicateValues(float SimilarityThreshold,int32 DataCardinality,bool bDoNotGenerateValuesVectorToPoseIndexes)
```

[Разбор связанной реализации](symbols-0087.md#sym-86372)

<a id="sym-87805"></a>

## UE::PoseSearch::FSearchIndexBase::GetPoseValuesBase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 551 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchIndexBase::GetPoseValuesBase(int32 PoseIdx,int32 DataCardinality) const
```

AST · строки 551–557

```
553 Вызывает check(!IsValuesEmpty() && PoseIdx >= 0 && PoseIdx < GetNumPoses())
554 Вызывает check(Values.Num() % DataCardinality == 0)
555 Объявляет — const int32 ValueOffset = PoseMetadata[PoseIdx].GetValueOffset();
556 Возвращает MakeArrayView(&Values[ValueOffset], DataCardinality)
```

<a id="sym-87806"></a>

## UE::PoseSearch::FSearchIndexBase::GetValuesVector

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 559 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchIndexBase::GetValuesVector(int32 ValuesVectorIdx,int32 DataCardinality) const
```

AST · строки 559–564

```
561 Вызывает check(!IsValuesEmpty() && ValuesVectorIdx >= 0 && ValuesVectorIdx < GetNumValuesVectors(DataCardinality))
562 Объявляет — const int32 ValueOffset = ValuesVectorIdx * DataCardinality;
563 Возвращает MakeArrayView(&Values[ValueOffset], DataCardinality)
```

<a id="sym-87807"></a>

## UE::PoseSearch::FSearchIndexBase::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 566 · prototype

```
bool UE::PoseSearch::FSearchIndexBase::operator ==(const FSearchIndexBase & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86377)

<a id="sym-87808"></a>

## UE::PoseSearch::FSearchIndex::FSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 601 · prototype

```
UE::PoseSearch::FSearchIndex::FSearchIndex()
```

Явное объявление · строки 601–601

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87809"></a>

## UE::PoseSearch::FSearchIndex::~FSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 602 · prototype

```
UE::PoseSearch::FSearchIndex::~FSearchIndex()
```

Явное объявление · строки 602–602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87810"></a>

## UE::PoseSearch::FSearchIndex::FSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 603 · prototype

```
UE::PoseSearch::FSearchIndex::FSearchIndex(const FSearchIndex & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86379)

<a id="sym-87811"></a>

## UE::PoseSearch::FSearchIndex::FSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 604 · prototype

```
UE::PoseSearch::FSearchIndex::FSearchIndex(FSearchIndex && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86380)

<a id="sym-87812"></a>

## UE::PoseSearch::FSearchIndex::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 605 · prototype

```
FSearchIndex & UE::PoseSearch::FSearchIndex::operator =(const FSearchIndex & Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86381)

<a id="sym-87813"></a>

## UE::PoseSearch::FSearchIndex::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 606 · prototype

```
FSearchIndex & UE::PoseSearch::FSearchIndex::operator =(FSearchIndex && Other)
```

[Разбор связанной реализации](symbols-0087.md#sym-86382)

<a id="sym-87814"></a>

## UE::PoseSearch::FSearchIndex::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 608 · prototype

```
void UE::PoseSearch::FSearchIndex::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86383)

<a id="sym-87815"></a>

## UE::PoseSearch::FSearchIndex::GetPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 609 · prototype

```
TConstArrayView<float> UE::PoseSearch::FSearchIndex::GetPoseValues(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86384)

<a id="sym-87816"></a>

## UE::PoseSearch::FSearchIndex::GetReconstructedPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 610 · prototype

```
TConstArrayView<float> UE::PoseSearch::FSearchIndex::GetReconstructedPoseValues(int32 PoseIdx,TArrayView<float> BufferUsedForReconstruction) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86385)

<a id="sym-87817"></a>

## UE::PoseSearch::FSearchIndex::GetNumDimensions

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 611 · prototype

```
int32 UE::PoseSearch::FSearchIndex::GetNumDimensions() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86386)

<a id="sym-87818"></a>

## UE::PoseSearch::FSearchIndex::GetNumberOfPrincipalComponents

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 612 · prototype

```
int32 UE::PoseSearch::FSearchIndex::GetNumberOfPrincipalComponents() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86387)

<a id="sym-87819"></a>

## UE::PoseSearch::FSearchIndex::PCAProject

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 613 · prototype

```
TConstArrayView<float> UE::PoseSearch::FSearchIndex::PCAProject(TConstArrayView<float> PoseValues,TArrayView<float> BufferUsedForProjection) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86388)

<a id="sym-87820"></a>

## UE::PoseSearch::FSearchIndex::GetPoseValuesSafe

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 615 · prototype

```
TConstArrayView<float> UE::PoseSearch::FSearchIndex::GetPoseValuesSafe(int32 PoseIdx,TArray<float> & BufferUsedForReconstruction) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86394)

<a id="sym-87821"></a>

## UE::PoseSearch::FSearchIndex::GetPCAPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 620 · prototype

```
TConstArrayView<float> UE::PoseSearch::FSearchIndex::GetPCAPoseValues(int32 PCAValuesVectorIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86395)

Комментарий исходника

```
since PCAValues (as well as Values can be pruned out from duplicate data, we lose the 1:1 mapping between PoseIdx and PCAValuesVectorIdx
that in the case of GetPoseValuesSafe it's stored in PoseMetadata[PoseIdx].GetValueOffset(), but missing for the PCAValues, so this API input is NOT a PoseIdx
mapping between PoseIdx to PCAValuesVectorIdx can be reconstructed by inverting the PCAValuesVectorToPoseIndexes via GetPoseToPCAValuesVectorIndexes
```

<a id="sym-87822"></a>

## UE::PoseSearch::FSearchIndex::GetNumPCAValuesVectors

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 622 · function

```
int32 UE::PoseSearch::FSearchIndex::GetNumPCAValuesVectors(int32 DataCardinality) const
```

AST · строки 622–627

```
624 Вызывает check(DataCardinality > 0)
625 Вызывает check(PCAValues.Num() % DataCardinality == 0)
626 Возвращает PCAValues.Num() / DataCardinality
```

<a id="sym-87823"></a>

## UE::PoseSearch::FSearchIndex::PruneDuplicatePCAValues

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 629 · prototype

```
void UE::PoseSearch::FSearchIndex::PruneDuplicatePCAValues(float SimilarityThreshold,int32 NumberOfPrincipalComponents)
```

[Разбор связанной реализации](symbols-0087.md#sym-86390)

<a id="sym-87824"></a>

## UE::PoseSearch::FSearchIndex::PrunePCAValuesFromBlockTransitionPoses

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 630 · prototype

```
void UE::PoseSearch::FSearchIndex::PrunePCAValuesFromBlockTransitionPoses(int32 NumberOfPrincipalComponents)
```

[Разбор связанной реализации](symbols-0087.md#sym-86389)

<a id="sym-87825"></a>

## UE::PoseSearch::FSearchIndex::GetPoseToPCAValuesVectorIndexes

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 633 · prototype

```
void UE::PoseSearch::FSearchIndex::GetPoseToPCAValuesVectorIndexes(TArray<uint32> & PoseToPCAValuesVectorIndexes) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86396)

Комментарий исходника

```
returns the inverse mapping of PCAValuesVectorToPoseIndexes
```

<a id="sym-87826"></a>

## UE::PoseSearch::FSearchIndex::GetPCAValueIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 636 · prototype

```
int32 UE::PoseSearch::FSearchIndex::GetPCAValueIndex(int32 PoseIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86397)

Комментарий исходника

```
returns the PCAValueIndex from the pose index. the method is very slow. consider calling GetPoseToPCAValuesVectorIndexes to cache ALL the PCAValueIndex from the pose index mapping
```

<a id="sym-87827"></a>

## UE::PoseSearch::FSearchIndex::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 638 · prototype

```
bool UE::PoseSearch::FSearchIndex::operator ==(const FSearchIndex & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86398)

<a id="sym-87828"></a>

## UE::PoseSearch::FVPTreeDataSource::FVPTreeDataSource

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 644 · function

```
UE::PoseSearch::FVPTreeDataSource::FVPTreeDataSource(const FSearchIndex & InSearchIndex)
```

AST · строки 644–647

```
645 Инициализирует — : SearchIndex(InSearchIndex)
646 Пустое тело функции.
```

<a id="sym-87829"></a>

## UE::PoseSearch::FVPTreeDataSource::operator []

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 649 · function

```
const TConstArrayView<float> UE::PoseSearch::FVPTreeDataSource::operator [](int32 Index) const
```

AST · строки 649–653

```
651 Объявляет — const int32 DataCardinality = SearchIndex.GetNumDimensions();
652 Возвращает SearchIndex.GetValuesVector(Index, DataCardinality)
```

<a id="sym-87830"></a>

## UE::PoseSearch::FVPTreeDataSource::Num

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 655 · function

```
int32 UE::PoseSearch::FVPTreeDataSource::Num() const
```

AST · строки 655–659

```
657 Объявляет — const int32 DataCardinality = SearchIndex.GetNumDimensions();
658 Возвращает SearchIndex.GetNumValuesVectors(DataCardinality)
```

<a id="sym-87831"></a>

## UE::PoseSearch::FVPTreeDataSource::GetDistance

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchIndex.h, строка 661 · prototype

```
float UE::PoseSearch::FVPTreeDataSource::GetDistance(const TConstArrayView<float> A,const TConstArrayView<float> B)
```

[Разбор связанной реализации](symbols-0087.md#sym-86400)

<a id="sym-87832"></a>

## UPoseSearchInteractionAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 84 · prototype

```
UE_API bool UPoseSearchInteractionAsset::IsLooping() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86406)

<a id="sym-87833"></a>

## UPoseSearchInteractionAsset::HasRootMotion

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 85 · prototype

```
UE_API bool UPoseSearchInteractionAsset::HasRootMotion() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86407)

<a id="sym-87834"></a>

## UPoseSearchInteractionAsset::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 86 · prototype

```
UE_API float UPoseSearchInteractionAsset::GetPlayLength(const FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86409)

<a id="sym-87835"></a>

## UPoseSearchInteractionAsset::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 88 · function

```
int32 UPoseSearchInteractionAsset::GetNumRoles() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает Items.Num()
```

<a id="sym-87836"></a>

## UPoseSearchInteractionAsset::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 89 · function

```
UE::PoseSearch::FRole UPoseSearchInteractionAsset::GetRole(int32 RoleIndex) const
```

AST · строки 89–89

```
89 Возвращает Items[RoleIndex].Role
```

<a id="sym-87837"></a>

## UPoseSearchInteractionAsset::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 91 · prototype

```
UE_API UAnimationAsset * UPoseSearchInteractionAsset::GetAnimationAsset(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86410)

<a id="sym-87838"></a>

## UPoseSearchInteractionAsset::GetOrigin

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 93 · prototype

```
UE_API FTransform UPoseSearchInteractionAsset::GetOrigin(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86411)

<a id="sym-87839"></a>

## UPoseSearchInteractionAsset::GetDebugWarpOrigin

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 96 · prototype

```
UE_API FTransform UPoseSearchInteractionAsset::GetDebugWarpOrigin(const UE::PoseSearch::FRole & Role,bool bComposeWithDebugWarpOffset) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86412)

<a id="sym-87840"></a>

## UPoseSearchInteractionAsset::GetPreviewMesh

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 97 · prototype

```
UE_API USkeletalMesh * UPoseSearchInteractionAsset::GetPreviewMesh(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86413)

<a id="sym-87841"></a>

## UPoseSearchInteractionAsset::CalculateWarpTransforms

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAsset.h, строка 100 · prototype

```
UE_API void UPoseSearchInteractionAsset::CalculateWarpTransforms(float Time,float TimeOffset,const TConstArrayView<const FTransform> ActorRootBoneTransforms,TArrayView<FTransform> FullAlignedActorRootBoneTransforms,const TConstArrayView<const UMirrorDataTable * > MirrorDataTables=TConstArrayView<const UMirrorDataTable * > (),const TConstArrayView<TObjectPtr<const UObject>> DebugAnimContexts=TConstArrayView<TObjectPtr<const UObject>> ()) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86414)

<a id="sym-87842"></a>

## FPoseSearchInteractionAvailability::IsTagValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAvailability.h, строка 57 · function

```
bool FPoseSearchInteractionAvailability::IsTagValid() const
```

AST · строки 57–57

```
57 Возвращает !Tag.IsNone()
```

<a id="sym-87843"></a>

## FPoseSearchInteractionAvailability::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAvailability.h, строка 59 · prototype

```
bool FPoseSearchInteractionAvailability::operator ==(const FPoseSearchInteractionAvailability & Other) const
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87844"></a>

## UE::PoseSearch::FInteractionAvailability::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAvailability.h, строка 67 · function

```
void UE::PoseSearch::FInteractionAvailability::Init(const FPoseSearchInteractionAvailability & InAvailability,FName InPoseHistoryName,const IPoseHistory * InPoseHistory)
```

AST · строки 67–74

```
69 Вызывает check(!InPoseHistory || InPoseHistory->AsWeak().IsValid())
71 Записывает в static_cast<FPoseSearchInteractionAvailability&>(*this) значение InAvailability
72 Записывает в PoseHistoryName значение InPoseHistoryName
73 Записывает в PoseHistory значение InPoseHistory
```

<a id="sym-87845"></a>

## UE::PoseSearch::FInteractionAvailability::GetPoseHistoryName

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAvailability.h, строка 76 · prototype

```
FString UE::PoseSearch::FInteractionAvailability::GetPoseHistoryName() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86510)

<a id="sym-87846"></a>

## UE::PoseSearch::FInteractionAvailability::GetPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionAvailability.h, строка 77 · prototype

```
const IPoseHistory * UE::PoseSearch::FInteractionAvailability::GetPoseHistory(const UObject * AnimContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-87847"></a>

## UE::PoseSearch::FInteractionSearchContextBase::Num

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 31 · function

```
int32 UE::PoseSearch::FInteractionSearchContextBase::Num() const
```

Возвращает результат AnimContexts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает AnimContexts.Num()
```

<a id="sym-87848"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetAnimContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 32 · function

```
const UObject * UE::PoseSearch::FInteractionSearchContextBase::GetAnimContext(int32 Index) const
```

Возвращает результат индексирования AnimContexts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа AnimContexts.

AST · строки 32–32

```
32 Возвращает AnimContexts[Index]
```

<a id="sym-87849"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 33 · prototype

```
const IPoseHistory * UE::PoseSearch::FInteractionSearchContextBase::GetPoseHistory(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-87850"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 34 · function

```
const FRole UE::PoseSearch::FInteractionSearchContextBase::GetRole(int32 Index) const
```

Возвращает результат индексирования Roles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Roles.

AST · строки 34–34

```
34 Возвращает Roles[Index]
```

<a id="sym-87851"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 35 · function

```
const UPoseSearchDatabase * UE::PoseSearch::FInteractionSearchContextBase::GetDatabase() const
```

AST · строки 35–35

```
35 Возвращает Database
```

<a id="sym-87852"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetRoles

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 36 · function

```
const TConstArrayView<FRole> UE::PoseSearch::FInteractionSearchContextBase::GetRoles() const
```

AST · строки 36–36

```
36 Возвращает Roles
```

<a id="sym-87853"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetAnimContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 37 · function

```
const TConstArrayView<TObjectPtr<const UObject>> UE::PoseSearch::FInteractionSearchContextBase::GetAnimContexts() const
```

AST · строки 37–37

```
37 Возвращает AnimContexts
```

<a id="sym-87854"></a>

## UE::PoseSearch::FInteractionSearchContextBase::IsDisableCollisions

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 39 · function

```
bool UE::PoseSearch::FInteractionSearchContextBase::IsDisableCollisions() const
```

AST · строки 39–39

```
39 Возвращает bDisableCollisions
```

<a id="sym-87855"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetHashForEquivalence

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 41 · prototype

```
uint32 UE::PoseSearch::FInteractionSearchContextBase::GetHashForEquivalence() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86430)

<a id="sym-87856"></a>

## UE::PoseSearch::FInteractionSearchContextBase::GetContextHashForEquivalence

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 42 · prototype

```
uint32 UE::PoseSearch::FInteractionSearchContextBase::GetContextHashForEquivalence() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86431)

<a id="sym-87857"></a>

## UE::PoseSearch::FInteractionSearchContextBase::CacheHashesForEquivalence

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 43 · prototype

```
void UE::PoseSearch::FInteractionSearchContextBase::CacheHashesForEquivalence()
```

[Разбор связанной реализации](symbols-0087.md#sym-86428)

<a id="sym-87858"></a>

## UE::PoseSearch::FInteractionSearchContextBase::SetDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 45 · function

```
void UE::PoseSearch::FInteractionSearchContextBase::SetDatabase(const UPoseSearchDatabase * InDatabase)
```

Выполняет присваивание Database из InDatabase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в Database значение InDatabase
```

<a id="sym-87859"></a>

## UE::PoseSearch::FInteractionSearchContextBase::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 46 · prototype

```
void UE::PoseSearch::FInteractionSearchContextBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86432)

<a id="sym-87860"></a>

## UE::PoseSearch::FInteractionSearchContextBase::Add

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 47 · prototype

```
void UE::PoseSearch::FInteractionSearchContextBase::Add(const UObject * AnimContext,const IPoseHistory * PoseHistory,const FRole Role,bool bWantsDisableCollisions)
```

[Разбор связанной реализации](symbols-0087.md#sym-86433)

<a id="sym-87861"></a>

## UE::PoseSearch::FInteractionSearchContextBase::CheckForConsistency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 50 · prototype

```
bool UE::PoseSearch::FInteractionSearchContextBase::CheckForConsistency() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86434)

<a id="sym-87862"></a>

## UE::PoseSearch::FInteractionSearchContextBase::CalculateHashesForEquivalence

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 54 · prototype

```
void UE::PoseSearch::FInteractionSearchContextBase::CalculateHashesForEquivalence(uint32 & OutCachedHashForEquivalence,uint32 & OutCachedContextHashForEquivalence) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86429)

<a id="sym-87863"></a>

## UE::PoseSearch::FInteractionSearchResult::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 88 · prototype

```
bool UE::PoseSearch::FInteractionSearchResult::operator ==(const FInteractionSearchResult & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86453)

<a id="sym-87864"></a>

## UE::PoseSearch::FValidInteractionSearch::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 94 · prototype

```
FValidInteractionSearch & UE::PoseSearch::FValidInteractionSearch::Init(const FInteractionSearchContextBase & SearchContextBase)
```

[Разбор связанной реализации](symbols-0087.md#sym-86435)

<a id="sym-87865"></a>

## UE::PoseSearch::FValidInteractionSearch::Update

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 95 · prototype

```
void UE::PoseSearch::FValidInteractionSearch::Update(const FInteractionSearchResult & InSearchResult)
```

[Разбор связанной реализации](symbols-0087.md#sym-86436)

<a id="sym-87866"></a>

## UE::PoseSearch::FValidInteractionSearch::DoDisableCollisions

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 96 · prototype

```
void UE::PoseSearch::FValidInteractionSearch::DoDisableCollisions()
```

[Разбор связанной реализации](symbols-0087.md#sym-86437)

<a id="sym-87867"></a>

## UE::PoseSearch::FValidInteractionSearch::UndoDisableCollisions

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 97 · prototype

```
void UE::PoseSearch::FValidInteractionSearch::UndoDisableCollisions()
```

[Разбор связанной реализации](symbols-0087.md#sym-86438)

<a id="sym-87868"></a>

## UE::PoseSearch::FValidInteractionSearch::VLogContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 100 · prototype

```
void UE::PoseSearch::FValidInteractionSearch::VLogContext(const FColor & Color) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86439)

<a id="sym-87869"></a>

## UE::PoseSearch::FValidInteractionSearch::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 103 · prototype

```
void UE::PoseSearch::FValidInteractionSearch::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86440)

<a id="sym-87870"></a>

## UE::PoseSearch::FValidInteractionSearch::GetSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 104 · function

```
const FInteractionSearchResult & UE::PoseSearch::FValidInteractionSearch::GetSearchResult() const
```

Границы Ctags · строки 104–104

```
104 Возвращает SearchResult
```

<a id="sym-87871"></a>

## UE::PoseSearch::FValidInteractionSearch::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 111 · prototype

```
UE::PoseSearch::FValidInteractionSearch::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(ThreadSafeCounter)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-87872"></a>

## UE::PoseSearch::FValidInteractionSearches::Update

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 117 · prototype

```
void UE::PoseSearch::FValidInteractionSearches::Update(const UPoseSearchInteractionSubsystem * InteractionSubsystem)
```

[Разбор связанной реализации](symbols-0087.md#sym-86441)

<a id="sym-87873"></a>

## UE::PoseSearch::FValidInteractionSearches::Get

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 118 · prototype

```
const FValidInteractionSearch * UE::PoseSearch::FValidInteractionSearches::Get(const FInteractionSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86445)

<a id="sym-87874"></a>

## UE::PoseSearch::FValidInteractionSearches::IsThereAnyValidSearchWithTheSameContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 120 · prototype

```
bool UE::PoseSearch::FValidInteractionSearches::IsThereAnyValidSearchWithTheSameContexts(const FInteractionSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86446)

Комментарий исходника

```
returns true if the tuple of AnimContexts (e.g. pair of AnimInstance(s) ~ Characters) from the SearchContext is used in any FValidInteractionSearch with any assigned roles
```

<a id="sym-87875"></a>

## UE::PoseSearch::FValidInteractionSearches::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 121 · prototype

```
void UE::PoseSearch::FValidInteractionSearches::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86447)

<a id="sym-87876"></a>

## UE::PoseSearch::FValidInteractionSearches::OnInteractionStart

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 124 · prototype

```
void UE::PoseSearch::FValidInteractionSearches::OnInteractionStart(FValidInteractionSearch & ValidInteractionSearch,const UPoseSearchInteractionSubsystem * InteractionSubsystem)
```

[Разбор связанной реализации](symbols-0087.md#sym-86442)

<a id="sym-87877"></a>

## UE::PoseSearch::FValidInteractionSearches::OnInteractionContinuing

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 125 · prototype

```
void UE::PoseSearch::FValidInteractionSearches::OnInteractionContinuing(FValidInteractionSearch & ValidInteractionSearch,const UPoseSearchInteractionSubsystem * InteractionSubsystem)
```

[Разбор связанной реализации](symbols-0087.md#sym-86443)

<a id="sym-87878"></a>

## UE::PoseSearch::FValidInteractionSearches::OnInteractionEnd

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 126 · prototype

```
void UE::PoseSearch::FValidInteractionSearches::OnInteractionEnd(FValidInteractionSearch & ValidInteractionSearch,const UPoseSearchInteractionSubsystem * InteractionSubsystem)
```

[Разбор связанной реализации](symbols-0087.md#sym-86444)

<a id="sym-87879"></a>

## UE::PoseSearch::FValidInteractionSearches::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 138 · prototype

```
UE::PoseSearch::FValidInteractionSearches::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(ThreadSafeCounter)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-87880"></a>

## UE::PoseSearch::FInteractionSearchContext::Add

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 148 · prototype

```
void UE::PoseSearch::FInteractionSearchContext::Add(const UObject * AnimContext,const IPoseHistory * PoseHistory,const FRole Role,bool bWantsDisableCollisions,int32 TickPriority,float InBroadPhaseRadius,float InBroadPhaseRadiusIncrementOnInteraction)
```

[Разбор связанной реализации](symbols-0087.md#sym-86448)

<a id="sym-87881"></a>

## UE::PoseSearch::FInteractionSearchContext::GetTickPriority

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 155 · function

```
int32 UE::PoseSearch::FInteractionSearchContext::GetTickPriority(int32 Index) const
```

Возвращает результат индексирования TickPriorities значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TickPriorities.

AST · строки 155–155

```
155 Возвращает TickPriorities[Index]
```

<a id="sym-87882"></a>

## UE::PoseSearch::FInteractionSearchContext::GetContinuingProperties

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 157 · prototype

```
FPoseSearchContinuingProperties UE::PoseSearch::FInteractionSearchContext::GetContinuingProperties() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86449)

<a id="sym-87883"></a>

## UE::PoseSearch::FInteractionSearchContext::IsContinuingInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 159 · function

```
bool UE::PoseSearch::FInteractionSearchContext::IsContinuingInteraction() const
```

AST · строки 159–159

```
159 Возвращает bIsContinuingInteraction
```

<a id="sym-87884"></a>

## UE::PoseSearch::FInteractionSearchContext::IsContinuingContextInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 160 · function

```
bool UE::PoseSearch::FInteractionSearchContext::IsContinuingContextInteraction() const
```

AST · строки 160–160

```
160 Возвращает bIsContinuingContextInteraction
```

<a id="sym-87885"></a>

## UE::PoseSearch::FInteractionSearchContext::GetDebugBroadPhaseRadius

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 162 · prototype

```
float UE::PoseSearch::FInteractionSearchContext::GetDebugBroadPhaseRadius(int32 Index) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86450)

<a id="sym-87886"></a>

## UE::PoseSearch::FInteractionSearchContext::SetContinuingInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 164 · function

```
void UE::PoseSearch::FInteractionSearchContext::SetContinuingInteraction(bool bInIsContinuingInteraction)
```

Выполняет присваивание bIsContinuingInteraction из bInIsContinuingInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в bIsContinuingInteraction значение bInIsContinuingInteraction
```

<a id="sym-87887"></a>

## UE::PoseSearch::FInteractionSearchContext::SetContinuingContextInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 165 · function

```
void UE::PoseSearch::FInteractionSearchContext::SetContinuingContextInteraction(bool bInIsContinuingContextInteraction)
```

Выполняет присваивание bIsContinuingContextInteraction из bInIsContinuingContextInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в bIsContinuingContextInteraction значение bInIsContinuingContextInteraction
```

<a id="sym-87888"></a>

## UE::PoseSearch::FInteractionSearchContext::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 166 · prototype

```
void UE::PoseSearch::FInteractionSearchContext::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86452)

<a id="sym-87889"></a>

## UE::PoseSearch::FInteractionSearchContext::SetContinuingProperties

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 167 · prototype

```
void UE::PoseSearch::FInteractionSearchContext::SetContinuingProperties(float InPlayingAssetAccumulatedTime,const UObject * InPlayingAsset,bool bInIsPlayingAssetMirrored,const FVector & InPlayingAssetBlendParameters,EPoseSearchInterruptMode InInterruptMode)
```

[Разбор связанной реализации](symbols-0087.md#sym-86451)

<a id="sym-87890"></a>

## UE::PoseSearch::FInteractionIsland::UE_NONCOPYABLE

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 196 · prototype

```
UE::PoseSearch::FInteractionIsland::UE_NONCOPYABLE(FInteractionIsland)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-87891"></a>

## UE::PoseSearch::FInteractionIsland::FInteractionIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 198 · prototype

```
UE::PoseSearch::FInteractionIsland::FInteractionIsland(ULevel * Level,UPoseSearchInteractionSubsystem * Subsystem)
```

[Разбор связанной реализации](symbols-0087.md#sym-86457)

<a id="sym-87892"></a>

## UE::PoseSearch::FInteractionIsland::~FInteractionIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 199 · prototype

```
UE::PoseSearch::FInteractionIsland::~FInteractionIsland()
```

[Разбор связанной реализации](symbols-0087.md#sym-86458)

<a id="sym-87893"></a>

## UE::PoseSearch::FInteractionIsland::DoSearch_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 201 · prototype

```
bool UE::PoseSearch::FInteractionIsland::DoSearch_AnyThread(const UObject * AnimContext,FPoseSearchBlueprintResult & Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86476)

<a id="sym-87894"></a>

## UE::PoseSearch::FInteractionIsland::GetResult_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 202 · prototype

```
bool UE::PoseSearch::FInteractionIsland::GetResult_AnyThread(const UObject * AnimContext,FPoseSearchBlueprintResult & Result,bool bCompareOwningActors=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86478)

<a id="sym-87895"></a>

## UE::PoseSearch::FInteractionIsland::GetTickActorComponents

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 204 · function

```
const TArray<UActorComponent * > & UE::PoseSearch::FInteractionIsland::GetTickActorComponents() const
```

Границы Ctags · строки 204–204

```
204 Возвращает TickActorComponents
```

<a id="sym-87896"></a>

## UE::PoseSearch::FInteractionIsland::GetIslandAnimContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 205 · function

```
const TArray<const UObject * > & UE::PoseSearch::FInteractionIsland::GetIslandAnimContexts() const
```

Границы Ctags · строки 205–205

```
205 Возвращает IslandAnimContexts
```

<a id="sym-87897"></a>

## UE::PoseSearch::FInteractionIsland::GetSearchContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 206 · function

```
const TArray<FInteractionSearchContext> & UE::PoseSearch::FInteractionIsland::GetSearchContexts() const
```

Границы Ctags · строки 206–206

```
206 Возвращает SearchContexts
```

<a id="sym-87898"></a>

## UE::PoseSearch::FInteractionIsland::GetSearchResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 207 · function

```
const TArray<FInteractionSearchResult> & UE::PoseSearch::FInteractionIsland::GetSearchResults() const
```

Границы Ctags · строки 207–207

```
207 Возвращает SearchResults
```

<a id="sym-87899"></a>

## UE::PoseSearch::FInteractionIsland::IsInitialized

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 209 · prototype

```
bool UE::PoseSearch::FInteractionIsland::IsInitialized() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86469)

<a id="sym-87900"></a>

## UE::PoseSearch::FInteractionIsland::AddSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 210 · prototype

```
void UE::PoseSearch::FInteractionIsland::AddSearchContext(const FInteractionSearchContext & SearchContext)
```

[Разбор связанной реализации](symbols-0087.md#sym-86466)

<a id="sym-87901"></a>

## UE::PoseSearch::FInteractionIsland::Uninitialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 211 · prototype

```
void UE::PoseSearch::FInteractionIsland::Uninitialize(bool bValidateTickDependencies)
```

[Разбор связанной реализации](symbols-0087.md#sym-86467)

<a id="sym-87902"></a>

## UE::PoseSearch::FInteractionIsland::HasTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 213 · prototype

```
bool UE::PoseSearch::FInteractionIsland::HasTickDependencies() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86468)

<a id="sym-87903"></a>

## UE::PoseSearch::FInteractionIsland::InjectToActor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 214 · prototype

```
void UE::PoseSearch::FInteractionIsland::InjectToActor(const UObject * AnimContext,bool bAddTickDependencies)
```

[Разбор связанной реализации](symbols-0087.md#sym-86465)

<a id="sym-87904"></a>

## UE::PoseSearch::FInteractionIsland::LogTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 217 · prototype

```
void UE::PoseSearch::FInteractionIsland::LogTickDependencies() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86473)

<a id="sym-87905"></a>

## UE::PoseSearch::FInteractionIsland::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 220 · prototype

```
void UE::PoseSearch::FInteractionIsland::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86475)

<a id="sym-87906"></a>

## UE::PoseSearch::FInteractionIsland::UpdateConstraints

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 221 · prototype

```
void UE::PoseSearch::FInteractionIsland::UpdateConstraints(float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86479)

<a id="sym-87907"></a>

## UE::PoseSearch::FInteractionIsland::GetConstraint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 222 · prototype

```
bool UE::PoseSearch::FInteractionIsland::GetConstraint(const UObject * AnimContext,FName SocketName,float & OutDesiredReach,FTransform & OutTransform,bool bCompareOwningActors=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86480)

<a id="sym-87908"></a>

## UE::PoseSearch::FInteractionIsland::LogTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 226 · prototype

```
void UE::PoseSearch::FInteractionIsland::LogTickDependencies(const TConstArrayView<UActorComponent * > TickActorComponents,int32 InteractionIslandIndex)
```

[Разбор связанной реализации](symbols-0087.md#sym-86472)

<a id="sym-87909"></a>

## UE::PoseSearch::FInteractionIsland::ValidateTickDependenciesLeaks

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 227 · prototype

```
void UE::PoseSearch::FInteractionIsland::ValidateTickDependenciesLeaks() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86463)

<a id="sym-87910"></a>

## UE::PoseSearch::FInteractionIsland::AddTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 230 · prototype

```
void UE::PoseSearch::FInteractionIsland::AddTickDependencies(UActorComponent * TickActorComponent,bool bInIsMainActor)
```

[Разбор связанной реализации](symbols-0087.md#sym-86460)

<a id="sym-87911"></a>

## UE::PoseSearch::FInteractionIsland::RemoveTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 231 · prototype

```
void UE::PoseSearch::FInteractionIsland::RemoveTickDependencies(bool bValidateTickDependencies)
```

[Разбор связанной реализации](symbols-0087.md#sym-86464)

<a id="sym-87912"></a>

## UE::PoseSearch::FInteractionIsland::FindCustomDependency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 232 · prototype

```
IInteractionIslandDependency * UE::PoseSearch::FInteractionIsland::FindCustomDependency(UActorComponent * InTickComponent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86459)

<a id="sym-87913"></a>

## UE::PoseSearch::FInteractionIsland::GetInteractionSearchResult_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 234 · prototype

```
const FInteractionSearchResult * UE::PoseSearch::FInteractionIsland::GetInteractionSearchResult_AnyThread(const UObject * AnimContext,bool bCompareOwningActors,FRole & OutRole) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86477)

<a id="sym-87914"></a>

## UE::PoseSearch::FInteractionIsland::GetMainAnimContext

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 236 · prototype

```
const UObject * UE::PoseSearch::FInteractionIsland::GetMainAnimContext() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86470)

<a id="sym-87915"></a>

## UE::PoseSearch::FInteractionIsland::GetMainActor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 237 · prototype

```
const AActor * UE::PoseSearch::FInteractionIsland::GetMainActor() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86471)

<a id="sym-87916"></a>

## UE::PoseSearch::FInteractionIsland::FPreTickFunction::ExecuteTick

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 242 · prototype

```
void UE::PoseSearch::FInteractionIsland::FPreTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86454)

<a id="sym-87917"></a>

## UE::PoseSearch::FInteractionIsland::FPreTickFunction::DiagnosticMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 243 · function

```
FString UE::PoseSearch::FInteractionIsland::FPreTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "UE::PoseSearch::FInteractionIsland::FPreTickFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает TEXT("UE::PoseSearch::FInteractionIsland::FPreTickFunction")
```

<a id="sym-87918"></a>

## UE::PoseSearch::FInteractionIsland::FPostTickFunction::ExecuteTick

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 251 · prototype

```
void UE::PoseSearch::FInteractionIsland::FPostTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86455)

<a id="sym-87919"></a>

## UE::PoseSearch::FInteractionIsland::FPostTickFunction::DiagnosticMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 252 · function

```
FString UE::PoseSearch::FInteractionIsland::FPostTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "UE::PoseSearch::FInteractionIsland::FPostTickFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает TEXT("UE::PoseSearch::FInteractionIsland::FPostTickFunction")
```

<a id="sym-87920"></a>

## UE::PoseSearch::FInteractionIsland::FClosingTickFunction::ExecuteTick

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 260 · prototype

```
void UE::PoseSearch::FInteractionIsland::FClosingTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86456)

<a id="sym-87921"></a>

## UE::PoseSearch::FInteractionIsland::FClosingTickFunction::DiagnosticMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 261 · function

```
FString UE::PoseSearch::FInteractionIsland::FClosingTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "UE::PoseSearch::FInteractionIsland::FClosingTickFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает TEXT("UE::PoseSearch::FInteractionIsland::FClosingTickFunction")
```

<a id="sym-87922"></a>

## UE::PoseSearch::IInteractionIslandDependency::~IInteractionIslandDependency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 303 · prototype

```
UE::PoseSearch::IInteractionIslandDependency::~IInteractionIslandDependency()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87923"></a>

## UE::PoseSearch::IInteractionIslandDependency::CanMakeDependency

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 305 · prototype

```
bool UE::PoseSearch::IInteractionIslandDependency::CanMakeDependency(const UObject * InIslandObject,const UObject * InObject) const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87924"></a>

## UE::PoseSearch::IInteractionIslandDependency::FindTickFunction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 306 · prototype

```
const FTickFunction * UE::PoseSearch::IInteractionIslandDependency::FindTickFunction(UObject * InObject) const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87925"></a>

## UE::PoseSearch::IInteractionIslandDependency::AddPrerequisite

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 308 · prototype

```
void UE::PoseSearch::IInteractionIslandDependency::AddPrerequisite(UObject * InIslandObject,FTickFunction & InIslandTickFunction,UObject * InObject) const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87926"></a>

## UE::PoseSearch::IInteractionIslandDependency::AddSubsequent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 309 · prototype

```
void UE::PoseSearch::IInteractionIslandDependency::AddSubsequent(UObject * InIslandObject,FTickFunction & InIslandTickFunction,UObject * InObject) const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87927"></a>

## UE::PoseSearch::IInteractionIslandDependency::RemovePrerequisite

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 310 · prototype

```
void UE::PoseSearch::IInteractionIslandDependency::RemovePrerequisite(UObject * InIslandObject,FTickFunction & InIslandTickFunction,UObject * InObject) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87928"></a>

## UE::PoseSearch::IInteractionIslandDependency::RemoveSubsequent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionIsland.h, строка 311 · prototype

```
void UE::PoseSearch::IInteractionIslandDependency::RemoveSubsequent(UObject * InIslandObject,FTickFunction & InIslandTickFunction,UObject * InObject) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-87929"></a>

## UPoseSearchInteractionLibrary::MotionMatchInteraction_Pure

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 60 · prototype

```
UE_API FPoseSearchBlueprintResult UPoseSearchInteractionLibrary::MotionMatchInteraction_Pure(TArray<FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FName PoseHistoryName,bool bValidateResultAgainstAvailabilities=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86481)

Комментарий исходника

```
function publishing this character (via its AnimInstance) FPoseSearchInteractionAvailability to the UPoseSearchInteractionSubsystem,
FPoseSearchInteractionAvailability represents the character availability to partecipate in an interaction with other characters for the next frame.
that means there will always be one frame delay between publiching availabilities and getting a result back from MotionMatchInteraction_Pure!

if FPoseSearchBlueprintResult has a valid SelectedAnimation, this will be the animation assigned to this character to partecipate in this interaction.
additional interaction properties, like assigned role, SelectedAnimation time, SearchCost, etc can be found within the result
ContinuingProperties are used to figure out the continuing pose and bias it accordingly. ContinuingProperties can reference directly the UMultiAnimAsset
or any of the roled UMultiAnimAsset::GetAnimationAsset, and the UPoseSearchInteractionSubsystem will figure out the related UMultiAnimAsset
PoseHistoryName is the name of the pose history node used for the associated motion matching search
if bValidateResultAgainstAvailabilities is true, the result will be invalidated if doesn't respect the new availabilities
```

<a id="sym-87930"></a>

## UPoseSearchInteractionLibrary::MotionMatchInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 64 · prototype

```
UE_API FPoseSearchBlueprintResult UPoseSearchInteractionLibrary::MotionMatchInteraction(TArray<FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FName PoseHistoryName,bool bValidateResultAgainstAvailabilities=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86482)

Комментарий исходника

```
BlueprintCallable version of MotionMatchInteraction_Pure
```

<a id="sym-87931"></a>

## UPoseSearchInteractionLibrary::CalculateFullAlignedTransforms

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 71 · prototype

```
UE_API void UPoseSearchInteractionLibrary::CalculateFullAlignedTransforms(const FPoseSearchBlueprintResult & CurrentResult,float TimeOffset,bool bWarpUsingRootBone,TArray<FTransform> & OutFullAlignedTransforms)
```

[Разбор связанной реализации](symbols-0087.md#sym-86485)

Комментарий исходника

```
this function calculates the mesh space transforms (OutFullAlignedTransforms) the AnimContext(s) should reach within a time of TimeOffset
to be consistently aligned to the selected UMultiAnimAsset (CurrentResult.SelectedAnim) at the selected time (CurrentResult.SelectedTime),
given the interacting AnimContext(s) transforms (CurrentResult.ActorRootBoneTransforms, CurrentResult.ActorRootTransforms)
if bWarpUsingRootBone is true the function will use the AnimContext root bone transforms, otherwise the mesh space transforms
```

<a id="sym-87932"></a>

## UPoseSearchInteractionLibrary::CalculateFullAlignedTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 75 · prototype

```
UE_API void UPoseSearchInteractionLibrary::CalculateFullAlignedTransform(const FPoseSearchBlueprintResult & CurrentResult,float TimeOffset,bool bWarpUsingRootBone,FTransform & OutFullAlignedTransform)
```

[Разбор связанной реализации](symbols-0087.md#sym-86486)

Комментарий исходника

```
this function calculates the mesh space transform for the AnimContext assigned the role CurrentResult.Role as CalculateFullAlignedTransforms does for all the AnimContext(s)
```

<a id="sym-87933"></a>

## UPoseSearchInteractionLibrary::CalculateNoAlignedTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 80 · prototype

```
UE_API void UPoseSearchInteractionLibrary::CalculateNoAlignedTransform(const FPoseSearchBlueprintResult & CurrentResult,float TimeOffset,bool bWarpUsingRootBone,FTransform & OutNoAlignedTransform)
```

[Разбор связанной реализации](symbols-0087.md#sym-86487)

Комментарий исходника

```
this function calculates the mesh space transform (OutNoAlignedTransform), or root bone transform if bWarpUsingRootBone is true,
the AnimContext will reach within a time of TimeOffset, if it continues playing the CurrentResult.SelectedAnim from CurrentResult.SelectedTime forward
```

<a id="sym-87934"></a>

## UPoseSearchInteractionLibrary::MotionMatchInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 83 · prototype

```
UPoseSearchInteractionLibrary::MotionMatchInteraction(FPoseSearchBlueprintResult & Result,const TArrayView<const FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FName PoseHistoryName,const UE::PoseSearch::IPoseHistory * PoseHistory,bool bValidateResultAgainstAvailabilities=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-0086.md#sym-85547) · [строка 22](symbols-0087.md#sym-86481)

<a id="sym-87935"></a>

## UPoseSearchInteractionLibrary::MotionMatchInteraction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 85 · prototype

```
UPoseSearchInteractionLibrary::MotionMatchInteraction(FPoseSearchBlueprintResult & InOutResult,const TArrayView<const FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FName PoseHistoryName,const UE::PoseSearch::IPoseHistory * PoseHistory,bool bValidateResultAgainstAvailabilities,bool bKeepInteractionAlive,float BlendTime,float DeltaTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-0086.md#sym-85547) · [строка 22](symbols-0087.md#sym-86481)

<a id="sym-87936"></a>

## UPoseSearchInteractionLibrary::GetMontageContinuingProperties

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 88 · prototype

```
UE_API FPoseSearchContinuingProperties UPoseSearchInteractionLibrary::GetMontageContinuingProperties(UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0087.md#sym-86488)

<a id="sym-87937"></a>

## UPoseSearchInteractionLibrary::GetMotionMatchInteractionConstraint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 91 · prototype

```
UE_API void UPoseSearchInteractionLibrary::GetMotionMatchInteractionConstraint(const UObject * AnimContext,FName SocketName,float & OutDesiredReach,FTransform & OutTransform,bool & IsValid,bool bCompareOwningActors=true)
```

[Разбор связанной реализации](symbols-0087.md#sym-86489)

<a id="sym-87938"></a>

## UPoseSearchInteractionLibrary::MotionMatchMulti

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 98 · prototype

```
UE_API void UPoseSearchInteractionLibrary::MotionMatchMulti(TArray<FPoseSearchMotionMatchMultiQuery> MotionMatchMultiQueries,const FName PoseHistoryName,const FPoseSearchContinuingProperties ContinuingProperties,TArray<FPoseSearchBlueprintResult> & Results)
```

[Разбор связанной реализации](symbols-0087.md#sym-86490)

Комментарий исходника

```
function performing all the possible MotionMatching searches between the AnimContexts (eg AnimInstance(s)) defined in MotionMatchMultiQueries and
compiled from the valid combination of the AnimContexts allowed Roles.
Results will output the best mathing options for all those AnimContexts willing to partecipate in interactions.
Users can iterate over Results, and assign the Results[i].SelectedAnim playback to the corresponding GetActor(Results[i])
```

<a id="sym-87939"></a>

## UPoseSearchInteractionLibrary::UpdateConstraints

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 105 · prototype

```
UPoseSearchInteractionLibrary::UpdateConstraints(TArray<FPoseSearchConstraint> & InOutConstraints,const UMultiAnimAsset * MultiAnimAsset,float DeltaTime,float AssetTime,bool bIsMirrored,const FVector & BlendParameters,const TConstArrayView<TObjectPtr<const UObject>> AnimContexts,const TConstArrayView<UE::PoseSearch::FRole> Roles)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1940](symbols-0087.md#sym-86479)

<a id="sym-87940"></a>

## UPoseSearchInteractionLibrary::UpdateConstraints

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 108 · prototype

```
UE_API void UPoseSearchInteractionLibrary::UpdateConstraints(TArray<FPoseSearchConstraint> & InOutConstraints,float DeltaTime,const UMultiAnimAsset * MultiAnimAsset,const TArray<UObject * > AnimContexts,float SelectedTime,bool bIsMirrored,FVector BlendParameters)
```

[Разбор связанной реализации](symbols-0087.md#sym-86495)

<a id="sym-87941"></a>

## UPoseSearchInteractionLibrary::GetConstraint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionLibrary.h, строка 111 · prototype

```
UE_API void UPoseSearchInteractionLibrary::GetConstraint(const TArray<FPoseSearchConstraint> & Constraints,FName AnimContextRole,FName SocketName,float & OutDesiredReach,FTransform & OutTransform,bool & IsValid)
```

[Разбор связанной реализации](symbols-0087.md#sym-86496)

<a id="sym-87942"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPoseSearchInteractionEvent,const UE::PoseSearch::FValidInteractionSearch &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPoseSearchInteractionEvent,const UE::PoseSearch::FValidInteractionSearch &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-87943"></a>

## UPoseSearchInteractionSubsystem::GetSubsystem_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 83 · prototype

```
UE_API UPoseSearchInteractionSubsystem * UPoseSearchInteractionSubsystem::GetSubsystem_AnyThread(const UObject * AnimInstance)
```

[Разбор связанной реализации](symbols-0087.md#sym-86531)

<a id="sym-87944"></a>

## UPoseSearchInteractionSubsystem::GetSubsystem_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 84 · prototype

```
UE_API UPoseSearchInteractionSubsystem * UPoseSearchInteractionSubsystem::GetSubsystem_AnyThread(const UWorld * World)
```

[Разбор связанной реализации](symbols-0087.md#sym-86532)

<a id="sym-87945"></a>

## UPoseSearchInteractionSubsystem::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 86 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0087.md#sym-86533)

<a id="sym-87946"></a>

## UPoseSearchInteractionSubsystem::Deinitialize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 87 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0087.md#sym-86534)

<a id="sym-87947"></a>

## UPoseSearchInteractionSubsystem::Tick

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 90 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0087.md#sym-86558)

Комментарий исходника

```
it processes FPoseSearchInteractionAvailability(s) and creates/updates FInteractionIsland
```

<a id="sym-87948"></a>

## UPoseSearchInteractionSubsystem::GetStatId

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 92 · prototype

```
UE_API TStatId UPoseSearchInteractionSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86560)

<a id="sym-87949"></a>

## UPoseSearchInteractionSubsystem::Query_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 100 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::Query_AnyThread(const TArrayView<const FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FPoseSearchBlueprintResult & Result,FName PoseHistoryName,const UE::PoseSearch::IPoseHistory * PoseHistory,bool bValidateResultAgainstAvailabilities)
```

[Разбор связанной реализации](symbols-0087.md#sym-86561)

Комментарий исходника

```
publishing FPoseSearchInteractionAvailability(s) for the requesting character (via AnimContext as UAnimInstance or UAnimNextComponent)
and getting the FPoseSearchBlueprintResult from the PREVIOUS Tick update
containing the animation to play at what time, and the assigned role to partecipate in the selected interaction.
Either a PoseHistoryName or a PoseHistory are required to perform the associated motion matching searches
if bValidateResultAgainstAvailabilities is true, the result will be validated against the currently published availabilities,
that could differ from the previous frame one for this AnimContext, and discarded if not valid within the context of the new availabilities
```

<a id="sym-87950"></a>

## UPoseSearchInteractionSubsystem::GetResult_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 105 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::GetResult_AnyThread(const UObject * AnimContext,FPoseSearchBlueprintResult & Result,bool bCompareOwningActors=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86562)

Комментарий исходника

```
use bCompareOwningActors = true in case you're querying the UPoseSearchInteractionSubsystem from a different AnimContext,
for example when using this API from a different ABP from a different skeletal mesh component
```

<a id="sym-87951"></a>

## UPoseSearchInteractionSubsystem::GetInteractionIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 107 · function

```
TConstArrayView<UE::PoseSearch::FInteractionIsland * > UPoseSearchInteractionSubsystem::GetInteractionIslands() const
```

AST · строки 107–107

```
107 Возвращает Islands
```

<a id="sym-87952"></a>

## UPoseSearchInteractionSubsystem::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 110 · prototype

```
UE_API void UPoseSearchInteractionSubsystem::AddReferencedObjects(UObject * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0087.md#sym-86565)

Комментарий исходника

```
garbage collection handling
```

<a id="sym-87953"></a>

## UPoseSearchInteractionSubsystem::GetConstraints

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 112 · prototype

```
const TConstArrayView<FPoseSearchConstraint> UPoseSearchInteractionSubsystem::GetConstraints(const UE::PoseSearch::FInteractionSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86563)

<a id="sym-87954"></a>

## UPoseSearchInteractionSubsystem::GetConstraint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 116 · prototype

```
bool UPoseSearchInteractionSubsystem::GetConstraint(const UObject * AnimContext,FName SocketName,float & OutDesiredReach,FTransform & OutTransform,bool bCompareOwningActors=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86564)

Комментарий исходника

```
use bCompareOwningActors = true in case you're querying the UPoseSearchInteractionSubsystem from a different AnimContext,
for example when using this API from a different ABP from a different skeletal mesh component
```

<a id="sym-87955"></a>

## UPoseSearchInteractionSubsystem::GetIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 118 · function

```
TConstArrayView<UE::PoseSearch::FInteractionIsland * > UPoseSearchInteractionSubsystem::GetIslands() const
```

AST · строки 118–118

```
118 Возвращает Islands
```

<a id="sym-87956"></a>

## UPoseSearchInteractionSubsystem::CreateIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 129 · prototype

```
UE::PoseSearch::FInteractionIsland & UPoseSearchInteractionSubsystem::CreateIsland()
```

[Разбор связанной реализации](symbols-0087.md#sym-86512)

<a id="sym-87957"></a>

## UPoseSearchInteractionSubsystem::GetAvailableIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 130 · prototype

```
UE::PoseSearch::FInteractionIsland & UPoseSearchInteractionSubsystem::GetAvailableIsland()
```

[Разбор связанной реализации](symbols-0087.md#sym-86514)

<a id="sym-87958"></a>

## UPoseSearchInteractionSubsystem::DestroyIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 132 · prototype

```
void UPoseSearchInteractionSubsystem::DestroyIsland(int32 Index)
```

[Разбор связанной реализации](symbols-0087.md#sym-86513)

<a id="sym-87959"></a>

## UPoseSearchInteractionSubsystem::DestroyAllIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 133 · prototype

```
void UPoseSearchInteractionSubsystem::DestroyAllIslands()
```

[Разбор связанной реализации](symbols-0087.md#sym-86515)

<a id="sym-87960"></a>

## UPoseSearchInteractionSubsystem::RegenerateAllIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 134 · prototype

```
void UPoseSearchInteractionSubsystem::RegenerateAllIslands(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0087.md#sym-86516)

<a id="sym-87961"></a>

## UPoseSearchInteractionSubsystem::ShouldRegenerateAllIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 135 · prototype

```
bool UPoseSearchInteractionSubsystem::ShouldRegenerateAllIslands()
```

[Разбор связанной реализации](symbols-0087.md#sym-86557)

<a id="sym-87962"></a>

## UPoseSearchInteractionSubsystem::ValidateAllIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 138 · prototype

```
bool UPoseSearchInteractionSubsystem::ValidateAllIslands() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86529)

<a id="sym-87963"></a>

## UPoseSearchInteractionSubsystem::FindIsland

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 141 · prototype

```
UE::PoseSearch::FInteractionIsland * UPoseSearchInteractionSubsystem::FindIsland(const UObject * AnimContext,bool bCompareOwningActors=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86530)

<a id="sym-87964"></a>

## UPoseSearchInteractionSubsystem::DebugDrawIslands

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 144 · prototype

```
void UPoseSearchInteractionSubsystem::DebugDrawIslands() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86566)

<a id="sym-87965"></a>

## UPoseSearchInteractionSubsystem::DebugLogTickDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 145 · prototype

```
void UPoseSearchInteractionSubsystem::DebugLogTickDependencies() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86567)

<a id="sym-87966"></a>

## UPoseSearchInteractionSubsystem::AddAvailabilities

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 148 · prototype

```
void UPoseSearchInteractionSubsystem::AddAvailabilities(const TArrayView<const FPoseSearchInteractionAvailability> Availabilities,const UObject * AnimContext,FName PoseHistoryName,const UE::PoseSearch::IPoseHistory * PoseHistory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86535)

<a id="sym-87967"></a>

## UPoseSearchInteractionSubsystem::GenerateAnimContextInfosAndTagToDatabases

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 149 · prototype

```
void UPoseSearchInteractionSubsystem::GenerateAnimContextInfosAndTagToDatabases(UE::PoseSearch::FAnimContextInfos & AnimContextInfos,UE::PoseSearch::FTagToDatabases & TagToDatabases) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86536)

<a id="sym-87968"></a>

## UPoseSearchInteractionSubsystem::GenerateSearchContexts

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionSubsystem.h, строка 150 · prototype

```
void UPoseSearchInteractionSubsystem::GenerateSearchContexts(float DeltaSeconds,UE::PoseSearch::FInteractionSearchContexts & SearchContexts) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86539)

<a id="sym-87969"></a>

## UE::PoseSearch::GetRoleIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 14 · prototype

```
int32 UE::PoseSearch::GetRoleIndex(const UMultiAnimAsset * MultiAnimAsset,const FRole & Role)
```

[Разбор связанной реализации](symbols-0087.md#sym-86568)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87970"></a>

## UE::PoseSearch::MakeRoleToIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 17 · prototype

```
FRoleToIndex UE::PoseSearch::MakeRoleToIndex(const UMultiAnimAsset * MultiAnimAsset)
```

[Разбор связанной реализации](symbols-0087.md#sym-86569)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87971"></a>

## UE::PoseSearch::CalculateFullAlignedTransforms

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 20 · prototype

```
void UE::PoseSearch::CalculateFullAlignedTransforms(const FPoseSearchBlueprintResult & Result,float Time,float TimeOffset,bool bWarpUsingRootBone,TArrayView<FTransform> OutFullAlignedTransforms)
```

[Разбор связанной реализации](symbols-0087.md#sym-86570)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87972"></a>

## UE::PoseSearch::CalculateDeltaAlignment

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 23 · prototype

```
FTransform UE::PoseSearch::CalculateDeltaAlignment(const FTransform & MeshWithoutOffset,const FTransform & MeshWithOffset,const FTransform & FullAlignedTransform,float WarpingRotationRatio,float WarpingTranslationRatio)
```

[Разбор связанной реализации](symbols-0087.md#sym-86571)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87973"></a>

## UE::PoseSearch::GenerateCombinationsRecursive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 27 · function

```
void UE::PoseSearch::GenerateCombinationsRecursive(int32 DataCardinality,int32 DataIndex,TArray<int32,TInlineAllocator<PreallocatedRolesNum>> & Combination,int32 CombinationIndex,EvaluateCombinationType EvaluateCombination)
```

AST · строки 27–39

```
29 Если (CombinationIndex == Combination.Num())
31   Вызывает EvaluateCombination(Combination)
33 Иначе
33   Если (DataIndex < DataCardinality)
35     Записывает в Combination[CombinationIndex] значение DataIndex
36     Вызывает GenerateCombinationsRecursive(DataCardinality, DataIndex + 1, Combination, CombinationIndex + 1, EvaluateCombination)
37     Вызывает GenerateCombinationsRecursive(DataCardinality, DataIndex + 1, Combination, CombinationIndex, EvaluateCombination)
```

<a id="sym-87974"></a>

## UE::PoseSearch::GenerateCombinations

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionUtils.h, строка 53 · function

```
void UE::PoseSearch::GenerateCombinations(int32 DataCardinality,int32 CombinationCardinality,EvaluateCombinationType EvaluateCombination)
```

AST · строки 53–58

```
55 Объявляет — TArray<int32, TInlineAllocator<PreallocatedRolesNum>> Combination;
56 Вызывает Combination.SetNum(CombinationCardinality)
57 Вызывает GenerateCombinationsRecursive(DataCardinality, 0, Combination, 0, EvaluateCombination)
```

<a id="sym-87975"></a>

## UE::PoseSearch::FInteractionValidator::FInteractionValidator

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionValidator.h, строка 17 · prototype

```
UE_API UE::PoseSearch::FInteractionValidator::FInteractionValidator(const UObject * AnimContext)
```

[Разбор связанной реализации](symbols-0087.md#sym-86572)

<a id="sym-87976"></a>

## UE::PoseSearch::FInteractionValidator::FInteractionValidator

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionValidator.h, строка 18 · prototype

```
UE_API UE::PoseSearch::FInteractionValidator::FInteractionValidator(FInteractionIsland * InValidatingIsland)
```

[Разбор связанной реализации](symbols-0087.md#sym-86573)

<a id="sym-87977"></a>

## UE::PoseSearch::FInteractionValidator::~FInteractionValidator

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchInteractionValidator.h, строка 19 · prototype

```
UE_API UE::PoseSearch::FInteractionValidator::~FInteractionValidator()
```

[Разбор связанной реализации](symbols-0087.md#sym-86574)

<a id="sym-87978"></a>

## UE::PoseSearch::GetCommonDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 28 · prototype

```
UE_API FRole UE::PoseSearch::GetCommonDefaultRole(const TConstArrayView<TObjectPtr<const UPoseSearchDatabase>> Databases)
```

[Разбор связанной реализации](symbols-0087.md#sym-86591)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87979"></a>

## UE::PoseSearch::CalculateWantedPlayRate

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 30 · prototype

```
UE_API float UE::PoseSearch::CalculateWantedPlayRate(const FSearchResult & SearchResult,const FSearchContext & SearchContext,const FFloatInterval & PlayRate,float TrajectorySpeedMultiplier,const FPoseSearchEvent & EventToSearch)
```

[Разбор связанной реализации](symbols-0087.md#sym-86592)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87980"></a>

## FMotionMatchingState::FMotionMatchingState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 61 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMotionMatchingState::FMotionMatchingState()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87981"></a>

## FMotionMatchingState::FMotionMatchingState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 62 · prototype

```
FMotionMatchingState::FMotionMatchingState(const FMotionMatchingState & Other)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87982"></a>

## FMotionMatchingState::FMotionMatchingState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 63 · prototype

```
FMotionMatchingState::FMotionMatchingState(FMotionMatchingState && Other)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87983"></a>

## FMotionMatchingState::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 64 · prototype

```
FMotionMatchingState & FMotionMatchingState::operator =(const FMotionMatchingState & Other)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87984"></a>

## FMotionMatchingState::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 65 · prototype

```
FMotionMatchingState & FMotionMatchingState::operator =(FMotionMatchingState && Other)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-87985"></a>

## FMotionMatchingState::~FMotionMatchingState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 66 · prototype

```
FMotionMatchingState::~FMotionMatchingState()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-87986"></a>

## FMotionMatchingState::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 70 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMotionMatchingState::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86593)

Комментарий исходника

```
Reset the state to a default state using the current Database
```

<a id="sym-87987"></a>

## FMotionMatchingState::GetEstimatedFutureRootMotionVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 72 · prototype

```
FVector FMotionMatchingState::GetEstimatedFutureRootMotionVelocity() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86594)

<a id="sym-87988"></a>

## FPoseSearchContinuingProperties::InitFrom

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 137 · prototype

```
UE_API void FPoseSearchContinuingProperties::InitFrom(const FPoseSearchBlueprintResult & SearchResult,EPoseSearchInterruptMode InInterruptMode)
```

[Разбор связанной реализации](symbols-0087.md#sym-86595)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87989"></a>

## UPoseSearchLibrary::TraceMotionMatching

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 148 · prototype

```
void UPoseSearchLibrary::TraceMotionMatching(UE::PoseSearch::FSearchContext & SearchContext,const UE::PoseSearch::FSearchResult & SearchResult,float ElapsedPoseSearchTime,float DeltaTime,bool bSearch,float WantedPlayRate,EPoseSearchInterruptMode InterruptMode)
```

[Разбор связанной реализации](symbols-0087.md#sym-86596)

Комментарий исходника

```
deprecate in favor of TraceMotionMatching using FSearchResults once we settle on FSearchResults API signatures
```

<a id="sym-87990"></a>

## UPoseSearchLibrary::TraceMotionMatching

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 158 · prototype

```
void UPoseSearchLibrary::TraceMotionMatching(UE::PoseSearch::FSearchContext & SearchContext,const UE::PoseSearch::FSearchResults & SearchResults,float ElapsedPoseSearchTime,float WantedPlayRate,EPoseSearchInterruptMode InterruptMode)
```

[Разбор связанной реализации](symbols-0087.md#sym-86597)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-87991"></a>

## UPoseSearchLibrary::UpdateMotionMatchingState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 185 · prototype

```
UE_API void UPoseSearchLibrary::UpdateMotionMatchingState(FChooserEvaluationContext * AnimContext,const UE::PoseSearch::IPoseHistory * PoseHistory,const TConstArrayView<TObjectPtr<const UPoseSearchDatabase>> Databases,float DeltaTime,const FFloatInterval & PoseJumpThresholdTime,float PoseReselectHistory,float SearchThrottleTime,const FFloatInterval & PlayRate,FMotionMatchingState & InOutMotionMatchingState,EPoseSearchInterruptMode InterruptMode,bool bShouldUseCachedChannelData,bool bDebugDrawQuery=false,bool bDebugDrawCurResult=false,const FPoseSearchEvent & EventToSearch=FPoseSearchEvent ())
```

[Разбор связанной реализации](symbols-0087.md#sym-86600)

Комментарий исходника

```
Implementation of the core motion matching algorithm

@param AnimContext					Input animation context, either UAnimInstance or UAnimNextComponent
@param PoseHistory					Input IPoseHistory, used to gather historical information about trajectory and bone transforms
@param Databases						Input array of databases to search
@param DeltaTime						Input DeltaTime
@param PoseJumpThresholdTime			Input don't jump to poses of the same segment that are within the interval this many seconds away from the continuing pose.
@param PoseReselectHistory			Input prevent re-selection of poses that have been selected previously within this much time (in seconds) in the past. This is across all animation segments that have been selected within this time range.
@param SearchThrottleTime				Input minimum amount of time to wait between searching for a new pose segment. It allows users to define how often the system searches, default for locomotion is searching every update, but you may only want to search once for other situations, like jump.
@param PlayRate						Input effective range of play rate that can be applied to the animations to account for discrepancies in estimated velocity between the movement modeland the animation.
@param InOutMotionMatchingState		Input/Output encapsulated motion matching algorithm and state
@param InterruptMode					Input continuing pose search interrupt mode
@param bShouldUseCachedChannelData	Input if true, motion matching will try to reuse the continuing pose channels features across multiple schemas without querying the pose history
@param bDebugDrawQuery				Input draw the composed query if valid
@param bDebugDrawCurResult			Input draw the current result if valid
```

<a id="sym-87992"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 213 · prototype

```
UE_API void UPoseSearchLibrary::MotionMatch(UAnimInstance * AnimInstance,TArray<UObject * > AssetsToSearch,const FName PoseHistoryName,const FPoseSearchContinuingProperties ContinuingProperties,const FPoseSearchFutureProperties Future,FPoseSearchBlueprintResult & Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86604)

Комментарий исходника

```
Implementation of the core motion matching algorithm

@param AnimInstance					Input animation instance
@param AssetsToSearch					Input assets to search (UPoseSearchDatabase or any animation asset containing UAnimNotifyState_PoseSearchBranchIn)
@param PoseHistoryName				Input tag of the associated PoseSearchHistoryCollector node in the anim graph
@param ContinuingProperties			Input struct specyfying the currently playing animation to be able to bias the search in selecting the continuing pose
@param Future							Input future properties to match (animation / start time / time offset)
@param SelectedAnimation				Output selected animation from the Database asset
@param Result							Output FPoseSearchBlueprintResult with the search result
```

<a id="sym-87993"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 222 · prototype

```
UE_API UE::PoseSearch::FSearchResult UPoseSearchLibrary::MotionMatch(const TArrayView<const UObject * > AnimContexts,const TArrayView<const UE::PoseSearch::FRole> Roles,const TArrayView<const UE::PoseSearch::IPoseHistory * > PoseHistories,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,const FPoseSearchFutureProperties & Future,const FPoseSearchEvent & EventToSearch)
```

[Разбор связанной реализации](symbols-0087.md#sym-86606)

Комментарий исходника

```
deprecate in favor of MotionMatch with the FSearchResults parameter once we settle on FSearchResults API signatures
```

<a id="sym-87994"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 232 · prototype

```
UPoseSearchLibrary::MotionMatch(const TArrayView<const UObject * > AnimContexts,const TArrayView<const UE::PoseSearch::FRole> Roles,const TArrayView<const UE::PoseSearch::IPoseHistory * > PoseHistories,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,const FPoseSearchFutureProperties & Future,const FPoseSearchEvent & EventToSearch,UE::PoseSearch::FSearchResults & SearchResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-0086.md#sym-85547) · [строка 802](symbols-0086.md#sym-85618) · [строка 953](symbols-0086.md#sym-85621) · [строка 1768](symbols-0087.md#sym-86476)

<a id="sym-87995"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 243 · prototype

```
UPoseSearchLibrary::MotionMatch(const TArrayView<FChooserEvaluationContext> Contexts,const TArrayView<const UE::PoseSearch::FRole> Roles,const TArrayView<const UE::PoseSearch::IPoseHistory * > PoseHistories,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,const FPoseSearchFutureProperties & Future,const FPoseSearchEvent & EventToSearch,UE::PoseSearch::FSearchResults & SearchResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-0086.md#sym-85547) · [строка 802](symbols-0086.md#sym-85618) · [строка 953](symbols-0086.md#sym-85621) · [строка 1768](symbols-0087.md#sym-86476)

<a id="sym-87996"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 254 · prototype

```
UPoseSearchLibrary::MotionMatch(const TArrayView<FChooserEvaluationContext> Contexts,const TArrayView<const UE::PoseSearch::FRole> Roles,const TArrayView<const UE::PoseSearch::IPoseHistory * > PoseHistories,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,const float DesiredPermutationTimeOffset,const FPoseSearchEvent & EventToSearch,UE::PoseSearch::FSearchResults & SearchResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-0086.md#sym-85547) · [строка 802](symbols-0086.md#sym-85618) · [строка 953](symbols-0086.md#sym-85621) · [строка 1768](symbols-0087.md#sym-86476)

<a id="sym-87997"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 265 · prototype

```
UPoseSearchLibrary::MotionMatch(const TArrayView<const UObject * > AnimContexts,const TArrayView<const UE::PoseSearch::FRole> Roles,const TArrayView<const UE::PoseSearch::IPoseHistory * > PoseHistories,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,const float DesiredPermutationTimeOffset,const FPoseSearchEvent & EventToSearch,UE::PoseSearch::FSearchResults & SearchResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-0086.md#sym-85547) · [строка 802](symbols-0086.md#sym-85618) · [строка 953](symbols-0086.md#sym-85621) · [строка 1768](symbols-0087.md#sym-86476)

<a id="sym-87998"></a>

## UPoseSearchLibrary::MotionMatch

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 276 · prototype

```
UPoseSearchLibrary::MotionMatch(UE::PoseSearch::FSearchContext & SearchContext,const TArrayView<const UObject * > AssetsToSearch,const FPoseSearchContinuingProperties & ContinuingProperties,UE::PoseSearch::FSearchResults & SearchResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-0086.md#sym-85547) · [строка 802](symbols-0086.md#sym-85618) · [строка 953](symbols-0086.md#sym-85621) · [строка 1768](symbols-0087.md#sym-86476)

<a id="sym-87999"></a>

## UPoseSearchLibrary::FindPoseHistoryNode

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 282 · prototype

```
UE_API const FAnimNode_PoseSearchHistoryCollector_Base * UPoseSearchLibrary::FindPoseHistoryNode(const FName PoseHistoryName,const UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0087.md#sym-86612)

<a id="sym-88000"></a>

## UPoseSearchLibrary::OverridePoseHistoryFromOwningMesh

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 287 · prototype

```
UE_API void UPoseSearchLibrary::OverridePoseHistoryFromOwningMesh(UAnimInstance * AnimInstance,const FName PoseHistoryName)
```

[Разбор связанной реализации](symbols-0087.md#sym-86603)

