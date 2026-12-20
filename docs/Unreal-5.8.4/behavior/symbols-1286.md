# Записи 1285001–1286000

[По модулям](README.md) · [Предыдущий том](symbols-1285.md) · [Следующий том](symbols-1287.md)

<a id="sym-1285001"></a>

## FTimeStretchCurveInstance::Get_T_Target

Source/Runtime/Engine/Classes/Animation/TimeStretchCurve.h, строка 300 · function

```
float FTimeStretchCurveInstance::Get_T_Target() const
```

AST · строки 300–300

```
300 Возвращает T_Target
```

<a id="sym-1285002"></a>

## UVariableFrameStrippingSettings::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/VariableFrameStrippingSettings.h, строка 37 · prototype

```
void UVariableFrameStrippingSettings::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316563)

Комментарий исходника

```
Generates a DDC key that takes into account the current settings, selected codec, input anim sequence and TargetPlatform
```

<a id="sym-1285003"></a>

## UE::Anim::TWrappedAttribute::TWrappedAttribute

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 17 · function

```
UE::Anim::TWrappedAttribute::TWrappedAttribute()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1285004"></a>

## UE::Anim::TWrappedAttribute::TWrappedAttribute

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 20 · function

```
UE::Anim::TWrappedAttribute::TWrappedAttribute(const UScriptStruct * InStruct)
```

Передаёт управление Allocate с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Allocate(InStruct)
```

<a id="sym-1285005"></a>

## UE::Anim::TWrappedAttribute::GetPtr

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 27 · function

```
TEnableIf<TIsFundamentalType<Type>::Value,Type * >::Type UE::Anim::TWrappedAttribute::GetPtr()
```

AST · строки 27–30

```
29 Возвращает (Type*)StructMemory.GetData()
```

<a id="sym-1285006"></a>

## UE::Anim::TWrappedAttribute::GetPtr

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 33 · function

```
TEnableIf<!TIsFundamentalType<Type>::Value,Type * >::Type UE::Anim::TWrappedAttribute::GetPtr()
```

AST · строки 33–38

```
35 Объявляет — const UScriptStruct* ScriptStruct = Type::StaticStruct();
36 Вызывает check(ScriptStruct && ScriptStruct->GetStructureSize() == StructMemory.Num())
37 Возвращает (Type*)StructMemory.GetData()
```

<a id="sym-1285007"></a>

## UE::Anim::TWrappedAttribute::GetRef

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 41 · function

```
Type & UE::Anim::TWrappedAttribute::GetRef()
```

Границы Ctags · строки 41–41

```
41 Возвращает *GetPtr<Type>()
```

<a id="sym-1285008"></a>

## UE::Anim::TWrappedAttribute::GetPtr

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 45 · function

```
TEnableIf<TIsFundamentalType<Type>::Value,const Type * >::Type UE::Anim::TWrappedAttribute::GetPtr() const
```

AST · строки 45–48

```
47 Возвращает (const Type*)StructMemory.GetData()
```

<a id="sym-1285009"></a>

## UE::Anim::TWrappedAttribute::GetPtr

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 51 · function

```
TEnableIf<!TIsFundamentalType<Type>::Value,const Type * >::Type UE::Anim::TWrappedAttribute::GetPtr() const
```

AST · строки 51–56

```
53 Объявляет — const UScriptStruct* ScriptStruct = Type::StaticStruct();
54 Вызывает check(ScriptStruct && ScriptStruct->GetStructureSize() == StructMemory.Num())
55 Возвращает (const Type*)StructMemory.GetData()
```

<a id="sym-1285010"></a>

## UE::Anim::TWrappedAttribute::GetRef

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 60 · function

```
const Type & UE::Anim::TWrappedAttribute::GetRef() const
```

Границы Ctags · строки 60–60

```
60 Возвращает *GetPtr<Type>()
```

<a id="sym-1285011"></a>

## UE::Anim::TWrappedAttribute::Allocate

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 64 · function

```
void UE::Anim::TWrappedAttribute::Allocate()
```

AST · строки 64–67

```
66 Вызывает Allocate(AttributeType::StaticStruct())
```

<a id="sym-1285012"></a>

## UE::Anim::TWrappedAttribute::Allocate

Source/Runtime/Engine/Classes/Animation/WrappedAttribute.h, строка 70 · function

```
void UE::Anim::TWrappedAttribute::Allocate(const UScriptStruct * InStruct)
```

AST · строки 70–81

```
72 Вызывает check(InStruct)
73 Если (InStruct)
75   Объявляет — const int32 StructureSize = InStruct->GetStructureSize();
76   Вызывает ensure(StructureSize > 0)
78   Вызывает StructMemory.SetNum(StructureSize)
79   Вызывает InStruct->InitializeStruct(GetPtr<void>())
```

<a id="sym-1285013"></a>

## AAtmosphericFog::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFog.h, строка 22 · function

```
bool AAtmosphericFog::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1285014"></a>

## AAtmosphericFog::GetAtmosphericFogComponent

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFog.h, строка 37 · function

```
class:UAtmosphericFogComponent * AAtmosphericFog::GetAtmosphericFogComponent()
```

AST · строки 37–37

```
37 Возвращает AtmosphericFogComponent
```

<a id="sym-1285015"></a>

## AAtmosphericFog::GetArrowComponent

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFog.h, строка 41 · function

```
class:UArrowComponent * AAtmosphericFog::GetArrowComponent()
```

AST · строки 41–41

```
41 Возвращает ArrowComponent
```

<a id="sym-1285016"></a>

## UAtmosphericFogComponent::~UAtmosphericFogComponent

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 25 · prototype

```
UAtmosphericFogComponent::~UAtmosphericFogComponent()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316978)

<a id="sym-1285017"></a>

## UAtmosphericFogComponent::SetDefaultBrightness

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 29 · function

```
void UAtmosphericFogComponent::SetDefaultBrightness(float NewBrightness)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1285018"></a>

## UAtmosphericFogComponent::SetDefaultLightColor

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 33 · function

```
void UAtmosphericFogComponent::SetDefaultLightColor(FLinearColor NewLightColor)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1285019"></a>

## UAtmosphericFogComponent::SetSunMultiplier

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 37 · function

```
void UAtmosphericFogComponent::SetSunMultiplier(float NewSunMultiplier)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1285020"></a>

## UAtmosphericFogComponent::SetFogMultiplier

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 41 · function

```
void UAtmosphericFogComponent::SetFogMultiplier(float NewFogMultiplier)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1285021"></a>

## UAtmosphericFogComponent::SetDensityMultiplier

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 45 · function

```
void UAtmosphericFogComponent::SetDensityMultiplier(float NewDensityMultiplier)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1285022"></a>

## UAtmosphericFogComponent::SetDensityOffset

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 49 · function

```
void UAtmosphericFogComponent::SetDensityOffset(float NewDensityOffset)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1285023"></a>

## UAtmosphericFogComponent::SetDistanceScale

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 53 · function

```
void UAtmosphericFogComponent::SetDistanceScale(float NewDistanceScale)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1285024"></a>

## UAtmosphericFogComponent::SetAltitudeScale

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 57 · function

```
void UAtmosphericFogComponent::SetAltitudeScale(float NewAltitudeScale)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1285025"></a>

## UAtmosphericFogComponent::SetStartDistance

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 61 · function

```
void UAtmosphericFogComponent::SetStartDistance(float NewStartDistance)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1285026"></a>

## UAtmosphericFogComponent::SetDistanceOffset

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 65 · function

```
void UAtmosphericFogComponent::SetDistanceOffset(float NewDistanceOffset)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1285027"></a>

## UAtmosphericFogComponent::DisableSunDisk

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 69 · function

```
void UAtmosphericFogComponent::DisableSunDisk(bool NewSunDisk)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1285028"></a>

## UAtmosphericFogComponent::DisableGroundScattering

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 73 · function

```
void UAtmosphericFogComponent::DisableGroundScattering(bool NewGroundScattering)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1285029"></a>

## UAtmosphericFogComponent::SetPrecomputeParams

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 77 · function

```
void UAtmosphericFogComponent::SetPrecomputeParams(float DensityHeight,int32 MaxScatteringOrder,int32 InscatterAltitudeSampleNum)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1285030"></a>

## UAtmosphericFogComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 88 · prototype

```
bool UAtmosphericFogComponent::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316977)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1285031"></a>

## UAtmosphericFogComponent::Serialize

Source/Runtime/Engine/Classes/Atmosphere/AtmosphericFogComponent.h, строка 89 · prototype

```
void UAtmosphericFogComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316979)

<a id="sym-1285032"></a>

## IActorSoundParameterInterface::GetActorSoundParams

Source/Runtime/Engine/Classes/Audio/ActorSoundParameterInterface.h, строка 24 · prototype

```
void IActorSoundParameterInterface::GetActorSoundParams(TArray<FAudioParameter> & Params) const
```

Явное объявление · строки 24–24

```
24 Событие IActorSoundParameterInterface::GetActorSoundParams допускает переопределение в Blueprint. Нативная точка реализации — GetActorSoundParams_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1285033"></a>

## IActorSoundParameterInterface::GetActorSoundParams_Implementation

Source/Runtime/Engine/Classes/Audio/ActorSoundParameterInterface.h, строка 25 · prototype

```
void IActorSoundParameterInterface::GetActorSoundParams_Implementation(TArray<FAudioParameter> & Params) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285034"></a>

## UActorSoundParameterInterface::Fill

Source/Runtime/Engine/Classes/Audio/ActorSoundParameterInterface.h, строка 35 · prototype

```
void UActorSoundParameterInterface::Fill(const AActor * OwningActor,TArray<FAudioParameter> & OutParams)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317099)

<a id="sym-1285035"></a>

## UActorSoundParameterInterface::GetImplementers

Source/Runtime/Engine/Classes/Audio/ActorSoundParameterInterface.h, строка 39 · prototype

```
void UActorSoundParameterInterface::GetImplementers(const AActor * InActor,TArray<const AActor * > & OutActors,TArray<const UActorComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317100)

<a id="sym-1285036"></a>

## ACameraActor::GetAutoActivatePlayerIndex

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 38 · prototype

```
int32 ACameraActor::GetAutoActivatePlayerIndex() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318646)

Комментарий исходника

```
Returns index of the player for whom we auto-activate, or INDEX_NONE (-1) if disabled.
```

<a id="sym-1285037"></a>

## ACameraActor::Serialize

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 59 · prototype

```
void ACameraActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318643)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1285038"></a>

## ACameraActor::PostLoadSubobjects

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 62 · prototype

```
void ACameraActor::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318644)

<a id="sym-1285039"></a>

## ACameraActor::GetDefaultAttachComponent

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 65 · prototype

```
class:USceneComponent * ACameraActor::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318645)

<a id="sym-1285040"></a>

## ACameraActor::BeginPlay

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 70 · prototype

```
void ACameraActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318647)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1285041"></a>

## ACameraActor::GetCameraComponent

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 75 · function

```
class:UCameraComponent * ACameraActor::GetCameraComponent() const
```

AST · строки 75–75

```
75 Возвращает CameraComponent
```

<a id="sym-1285042"></a>

## ACameraActor::NotifyCameraCut

Source/Runtime/Engine/Classes/Camera/CameraActor.h, строка 81 · function

```
void ACameraActor::NotifyCameraCut()
```

Границы Ctags · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1285043"></a>

## FCameraAnimationHelper::ApplyOffset

Source/Runtime/Engine/Classes/Camera/CameraAnimationHelper.h, строка 32 · prototype

```
void FCameraAnimationHelper::ApplyOffset(const FMinimalViewInfo & InPOV,const FCameraAnimationHelperOffset & InOffset,FVector & OutLocation,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318648)

Комментарий исходника

```
Apply an offset to a camera transform in camera space and get the resulting world-space info.

@param InPOV		The current camera transform
@param InOffset	The offset to apply
@param OutResult	The world-space transform of the offset camera
```

<a id="sym-1285044"></a>

## FCameraAnimationHelper::ApplyOffset

Source/Runtime/Engine/Classes/Camera/CameraAnimationHelper.h, строка 42 · prototype

```
void FCameraAnimationHelper::ApplyOffset(const FMatrix & UserPlaySpaceMatrix,const FMinimalViewInfo & InPOV,const FCameraAnimationHelperOffset & InOffset,FVector & OutLocation,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318649)

Комментарий исходника

```
Apply an offset to a camera transform in the given space, and get the resulting world-space info.

@param UserPlaySpaceMatrix The coordinate system in which to apply the offset
@param InPOV		The current camera transform
@param InOffset	The offset to apply
@param OutResult	The world-space transform of the offset camera
```

<a id="sym-1285045"></a>

## UCameraProxyMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 24 · prototype

```
FPrimitiveSceneProxy * UCameraProxyMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318650)

<a id="sym-1285046"></a>

## UCameraComponent::SetFieldOfView

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 46 · function

```
void UCameraComponent::SetFieldOfView(float InFieldOfView)
```

Выполняет присваивание FieldOfView из InFieldOfView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в FieldOfView значение InFieldOfView
```

<a id="sym-1285047"></a>

## UCameraComponent::SetFirstPersonFieldOfView

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 54 · function

```
void UCameraComponent::SetFirstPersonFieldOfView(float InFirstPersonFieldOfView)
```

Выполняет присваивание FirstPersonFieldOfView из InFirstPersonFieldOfView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в FirstPersonFieldOfView значение InFirstPersonFieldOfView
```

<a id="sym-1285048"></a>

## UCameraComponent::SetFirstPersonScale

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 62 · function

```
void UCameraComponent::SetFirstPersonScale(float InFirstPersonScale)
```

Выполняет присваивание FirstPersonScale из InFirstPersonScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в FirstPersonScale значение InFirstPersonScale
```

<a id="sym-1285049"></a>

## UCameraComponent::SetOrthoWidth

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 68 · function

```
void UCameraComponent::SetOrthoWidth(float InOrthoWidth)
```

Выполняет присваивание OrthoWidth из InOrthoWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в OrthoWidth значение InOrthoWidth
```

<a id="sym-1285050"></a>

## UCameraComponent::SetAutoCalculateOrthoPlanes

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 74 · function

```
void UCameraComponent::SetAutoCalculateOrthoPlanes(bool bAutoCalculate)
```

Выполняет присваивание bAutoCalculateOrthoPlanes из bAutoCalculate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в bAutoCalculateOrthoPlanes значение bAutoCalculate
```

<a id="sym-1285051"></a>

## UCameraComponent::SetAutoPlaneShift

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 80 · function

```
void UCameraComponent::SetAutoPlaneShift(float InAutoPlaneShift)
```

Выполняет присваивание AutoPlaneShift из InAutoPlaneShift. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в AutoPlaneShift значение InAutoPlaneShift
```

<a id="sym-1285052"></a>

## UCameraComponent::SetOrthoNearClipPlane

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 86 · function

```
void UCameraComponent::SetOrthoNearClipPlane(float InOrthoNearClipPlane)
```

Выполняет присваивание OrthoNearClipPlane из InOrthoNearClipPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в OrthoNearClipPlane значение InOrthoNearClipPlane
```

<a id="sym-1285053"></a>

## UCameraComponent::SetOrthoFarClipPlane

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 92 · function

```
void UCameraComponent::SetOrthoFarClipPlane(float InOrthoFarClipPlane)
```

Выполняет присваивание OrthoFarClipPlane из InOrthoFarClipPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в OrthoFarClipPlane значение InOrthoFarClipPlane
```

<a id="sym-1285054"></a>

## UCameraComponent::SetUpdateOrthoPlanes

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 98 · function

```
void UCameraComponent::SetUpdateOrthoPlanes(bool bInUpdateOrthoPlanes)
```

Выполняет присваивание bUpdateOrthoPlanes из bInUpdateOrthoPlanes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в bUpdateOrthoPlanes значение bInUpdateOrthoPlanes
```

<a id="sym-1285055"></a>

## UCameraComponent::SetUseCameraHeightAsViewTarget

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 104 · function

```
void UCameraComponent::SetUseCameraHeightAsViewTarget(bool bInUseCameraHeightAsViewTarget)
```

Выполняет присваивание bUseCameraHeightAsViewTarget из bInUseCameraHeightAsViewTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в bUseCameraHeightAsViewTarget значение bInUseCameraHeightAsViewTarget
```

<a id="sym-1285056"></a>

## UCameraComponent::SetAspectRatio

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 110 · function

```
void UCameraComponent::SetAspectRatio(float InAspectRatio)
```

Выполняет присваивание AspectRatio из InAspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в AspectRatio значение InAspectRatio
```

<a id="sym-1285057"></a>

## UCameraComponent::SetAspectRatioAxisConstraint

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 116 · function

```
void UCameraComponent::SetAspectRatioAxisConstraint(EAspectRatioAxisConstraint InAspectRatioAxisConstraint)
```

Выполняет присваивание AspectRatioAxisConstraint из InAspectRatioAxisConstraint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в AspectRatioAxisConstraint значение InAspectRatioAxisConstraint
```

<a id="sym-1285058"></a>

## UCameraComponent::SetConstraintAspectRatio

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 122 · function

```
void UCameraComponent::SetConstraintAspectRatio(bool bInConstrainAspectRatio)
```

Выполняет присваивание bConstrainAspectRatio из bInConstrainAspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в bConstrainAspectRatio значение bInConstrainAspectRatio
```

<a id="sym-1285059"></a>

## UCameraComponent::SetUseFieldOfViewForLOD

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 132 · function

```
void UCameraComponent::SetUseFieldOfViewForLOD(bool bInUseFieldOfViewForLOD)
```

Выполняет присваивание bUseFieldOfViewForLOD из bInUseFieldOfViewForLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в bUseFieldOfViewForLOD значение bInUseFieldOfViewForLOD
```

<a id="sym-1285060"></a>

## UCameraComponent::SetOverscan

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 138 · function

```
void UCameraComponent::SetOverscan(float InOverscan)
```

Выполняет присваивание Overscan из InOverscan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в Overscan значение InOverscan
```

<a id="sym-1285061"></a>

## UCameraComponent::SetAsymmetricOverscan

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 148 · function

```
void UCameraComponent::SetAsymmetricOverscan(const FVector4f & InAsymmetricOverscan)
```

Выполняет присваивание AsymmetricOverscan из InAsymmetricOverscan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в AsymmetricOverscan значение InAsymmetricOverscan
```

<a id="sym-1285062"></a>

## UCameraComponent::SetScaleResolutionWithOverscan

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 162 · function

```
void UCameraComponent::SetScaleResolutionWithOverscan(bool bInScaleResolutionWithOverscan)
```

Выполняет присваивание bScaleResolutionWithOverscan из bInScaleResolutionWithOverscan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в bScaleResolutionWithOverscan значение bInScaleResolutionWithOverscan
```

<a id="sym-1285063"></a>

## UCameraComponent::SetCropOverscan

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 178 · function

```
void UCameraComponent::SetCropOverscan(bool bInCropOverscan)
```

Выполняет присваивание bCropOverscan из bInCropOverscan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в bCropOverscan значение bInCropOverscan
```

<a id="sym-1285064"></a>

## UCameraComponent::GetFilmbackText

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 183 · prototype

```
FText UCameraComponent::GetFilmbackText() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318658)

Комментарий исходника

```
Returns the filmback text used for burnins on preview viewports
```

<a id="sym-1285065"></a>

## UCameraComponent::SetEnableFirstPersonFieldOfView

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 211 · function

```
void UCameraComponent::SetEnableFirstPersonFieldOfView(bool bInEnableFirstPersonFieldOfView)
```

Выполняет присваивание bEnableFirstPersonFieldOfView из bInEnableFirstPersonFieldOfView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в bEnableFirstPersonFieldOfView значение bInEnableFirstPersonFieldOfView
```

<a id="sym-1285066"></a>

## UCameraComponent::SetEnableFirstPersonScale

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 217 · function

```
void UCameraComponent::SetEnableFirstPersonScale(bool bInEnableFirstPersonScale)
```

Выполняет присваивание bEnableFirstPersonScale из bInEnableFirstPersonScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в bEnableFirstPersonScale значение bInEnableFirstPersonScale
```

<a id="sym-1285067"></a>

## UCameraComponent::SetProjectionMode

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 228 · function

```
void UCameraComponent::SetProjectionMode(ECameraProjectionMode::Type InProjectionMode)
```

Выполняет присваивание ProjectionMode из InProjectionMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в ProjectionMode значение InProjectionMode
```

<a id="sym-1285068"></a>

## UCameraComponent::SetPostProcessBlendWeight

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 231 · function

```
void UCameraComponent::SetPostProcessBlendWeight(float InPostProcessBlendWeight)
```

Выполняет присваивание PostProcessBlendWeight из InPostProcessBlendWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в PostProcessBlendWeight значение InPostProcessBlendWeight
```

<a id="sym-1285069"></a>

## UCameraComponent::OnRegister

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 234 · prototype

```
void UCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318659)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-1285070"></a>

## UCameraComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 235 · prototype

```
void UCameraComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318654)

<a id="sym-1285071"></a>

## UCameraComponent::TickComponent

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 237 · prototype

```
void UCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318660)

<a id="sym-1285072"></a>

## UCameraComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 238 · prototype

```
void UCameraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318657)

<a id="sym-1285073"></a>

## UCameraComponent::CheckForErrors

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 239 · prototype

```
void UCameraComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318674)

<a id="sym-1285074"></a>

## UCameraComponent::GetEditorPreviewInfo

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 245 · prototype

```
bool UCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318675)

<a id="sym-1285075"></a>

## UCameraComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 251 · prototype

```
void UCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318655)

<a id="sym-1285076"></a>

## UCameraComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 252 · prototype

```
void UCameraComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318656)

<a id="sym-1285077"></a>

## UCameraComponent::PostLoad

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 253 · prototype

```
void UCameraComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318661)

<a id="sym-1285078"></a>

## UCameraComponent::Serialize

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 254 · prototype

```
void UCameraComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318669)

<a id="sym-1285079"></a>

## UCameraComponent::IsXRHeadTrackedCamera

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 259 · prototype

```
bool UCameraComponent::IsXRHeadTrackedCamera() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318671)

<a id="sym-1285080"></a>

## UCameraComponent::HandleXRCamera

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 260 · prototype

```
void UCameraComponent::HandleXRCamera(float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318672)

<a id="sym-1285081"></a>

## UCameraComponent::GetCameraView

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 268 · prototype

```
void UCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318673)

Комментарий исходника

```
Returns camera's Point of View.
Called by Camera class. Subclass and postprocess to add any effects.
```

<a id="sym-1285082"></a>

## UCameraComponent::AddOrUpdateBlendable

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 272 · function

```
void UCameraComponent::AddOrUpdateBlendable(TScriptInterface<IBlendableInterface> InBlendableObject,float InWeight=1.0f)
```

Передаёт управление PostProcessSettings.AddBlendable с аргументами InBlendableObject, InWeight. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает PostProcessSettings.AddBlendable(InBlendableObject, InWeight)
```

<a id="sym-1285083"></a>

## UCameraComponent::RemoveBlendable

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 276 · function

```
void UCameraComponent::RemoveBlendable(TScriptInterface<IBlendableInterface> InBlendableObject)
```

Передаёт управление PostProcessSettings.RemoveBlendable с аргументами InBlendableObject. Сам вызов записан как отдельная инструкция.

AST · строки 276–276

```
276 Вызывает PostProcessSettings.RemoveBlendable(InBlendableObject)
```

<a id="sym-1285084"></a>

## UCameraComponent::SetCameraMesh

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 279 · prototype

```
void UCameraComponent::SetCameraMesh(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318662)

<a id="sym-1285085"></a>

## UCameraComponent::ResetProxyMeshTransform

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 294 · prototype

```
void UCameraComponent::ResetProxyMeshTransform()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318663)

<a id="sym-1285086"></a>

## UCameraComponent::UpdateProxyMeshTransform

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 297 · prototype

```
void UCameraComponent::UpdateProxyMeshTransform()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318666)

Комментарий исходника

```
Ensure the proxy mesh is in the correct place
```

<a id="sym-1285087"></a>

## UCameraComponent::UpdateDrawFrustum

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 300 · prototype

```
void UCameraComponent::UpdateDrawFrustum()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318664)

Комментарий исходника

```
Update draw frustum values
```

<a id="sym-1285088"></a>

## UCameraComponent::OnCameraMeshHiddenChanged

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 308 · prototype

```
void UCameraComponent::OnCameraMeshHiddenChanged()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318670)

Комментарий исходника

```
Internal function for updating the camera mesh visibility in PIE
```

<a id="sym-1285089"></a>

## UCameraComponent::AddAdditiveOffset

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 330 · prototype

```
void UCameraComponent::AddAdditiveOffset(FTransform const & Transform,float FOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318677)

Комментарий исходника

```
Applies the given additive offset, preserving any existing offset
```

<a id="sym-1285090"></a>

## UCameraComponent::ClearAdditiveOffset

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 332 · prototype

```
void UCameraComponent::ClearAdditiveOffset()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318678)

Комментарий исходника

```
Removes any additive offset.
```

<a id="sym-1285091"></a>

## UCameraComponent::GetAdditiveOffset

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 334 · prototype

```
void UCameraComponent::GetAdditiveOffset(FTransform & OutAdditiveOffset,float & OutAdditiveFOVOffset) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318679)

Комментарий исходника

```
Get the additive offset
```

<a id="sym-1285092"></a>

## UCameraComponent::AddExtraPostProcessBlend

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 337 · prototype

```
void UCameraComponent::AddExtraPostProcessBlend(FPostProcessSettings const & PPSettings,float PPBlendWeight)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318680)

Комментарий исходника

```
Stores a given PP and weight to be later applied when the final PP is computed. Used for things like in-editor camera animation preview.
```

<a id="sym-1285093"></a>

## UCameraComponent::ClearExtraPostProcessBlends

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 339 · prototype

```
void UCameraComponent::ClearExtraPostProcessBlends()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318681)

Комментарий исходника

```
Removes any extra PP blends.
```

<a id="sym-1285094"></a>

## UCameraComponent::GetExtraPostProcessBlends

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 341 · prototype

```
void UCameraComponent::GetExtraPostProcessBlends(TArray<FPostProcessSettings> & OutSettings,TArray<float> & OutWeights) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318682)

Комментарий исходника

```
Returns any extra PP blends that were stored.
```

<a id="sym-1285095"></a>

## UCameraComponent::NotifyCameraCut

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 347 · prototype

```
void UCameraComponent::NotifyCameraCut()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318676)

Комментарий исходника

```
Can be called from external code to notify that this camera was cut to, so it can update 
things like interpolation if necessary.
```

<a id="sym-1285096"></a>

## UCameraComponent::RefreshVisualRepresentation

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 357 · prototype

```
void UCameraComponent::RefreshVisualRepresentation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318665)

Комментарий исходника

```
Refreshes the visual components to match the component state
```

<a id="sym-1285097"></a>

## UCameraComponent::OverrideFrustumColor

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 359 · prototype

```
void UCameraComponent::OverrideFrustumColor(FColor OverrideColor)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318667)

<a id="sym-1285098"></a>

## UCameraComponent::RestoreFrustumColor

Source/Runtime/Engine/Classes/Camera/CameraComponent.h, строка 360 · prototype

```
void UCameraComponent::RestoreFrustumColor()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318668)

<a id="sym-1285099"></a>

## ICameraLensEffectInterface::GetParticleComponents

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 28 · prototype

```
TArray<UFXSystemComponent * > ICameraLensEffectInterface::GetParticleComponents() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318683)

<a id="sym-1285100"></a>

## ICameraLensEffectInterface::GetPrimaryParticleComponent

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 31 · prototype

```
UFXSystemComponent * ICameraLensEffectInterface::GetPrimaryParticleComponent() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318684)

<a id="sym-1285101"></a>

## ICameraLensEffectInterface::GetRelativeTransform

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 33 · prototype

```
const FTransform & ICameraLensEffectInterface::GetRelativeTransform() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285102"></a>

## ICameraLensEffectInterface::GetBaseFOV

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 34 · prototype

```
float ICameraLensEffectInterface::GetBaseFOV() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285103"></a>

## ICameraLensEffectInterface::ShouldAllowMultipleInstances

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 35 · prototype

```
bool ICameraLensEffectInterface::ShouldAllowMultipleInstances() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285104"></a>

## ICameraLensEffectInterface::ResetWhenTriggered

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 36 · prototype

```
bool ICameraLensEffectInterface::ResetWhenTriggered() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285105"></a>

## ICameraLensEffectInterface::NotifyWillBePooled

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 39 · function

```
void ICameraLensEffectInterface::NotifyWillBePooled()
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1285106"></a>

## ICameraLensEffectInterface::ShouldTreatEmitterAsSame

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 42 · prototype

```
bool ICameraLensEffectInterface::ShouldTreatEmitterAsSame(TSubclassOf<AActor> OtherEmitter) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285107"></a>

## ICameraLensEffectInterface::RegisterCamera

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 45 · prototype

```
void ICameraLensEffectInterface::RegisterCamera(APlayerCameraManager * CameraManager)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285108"></a>

## ICameraLensEffectInterface::NotifyRetriggered

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 48 · prototype

```
void ICameraLensEffectInterface::NotifyRetriggered()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285109"></a>

## ICameraLensEffectInterface::ActivateLensEffect

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 51 · prototype

```
void ICameraLensEffectInterface::ActivateLensEffect()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285110"></a>

## ICameraLensEffectInterface::DeactivateLensEffect

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 54 · prototype

```
void ICameraLensEffectInterface::DeactivateLensEffect()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285111"></a>

## ICameraLensEffectInterface::UpdateLocation

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 57 · prototype

```
void ICameraLensEffectInterface::UpdateLocation(const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318685)

Комментарий исходника

```
Given updated camera information, adjust this effect to display appropriately.
```

<a id="sym-1285112"></a>

## ICameraLensEffectInterface::AdjustBaseFOV

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 59 · prototype

```
void ICameraLensEffectInterface::AdjustBaseFOV(float NewFOV)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285113"></a>

## ICameraLensEffectInterface::GetAttachedEmitterTransform

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 61 · prototype

```
FTransform ICameraLensEffectInterface::GetAttachedEmitterTransform(const AActor * Emitter,const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318686)

<a id="sym-1285114"></a>

## ICameraLensEffectInterface::IsLooping

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 64 · prototype

```
bool ICameraLensEffectInterface::IsLooping() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285115"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::GetInterfaceClass

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 98 · prototype

```
TSubclassOf<AActor> UCameraLensEffectInterfaceClassSupportLibrary::GetInterfaceClass(const FCameraLensInterfaceClassSupport & CameraLens)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318687)

Комментарий исходника

```
Returns the class represented by this lens effect wrapper...
```

<a id="sym-1285116"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceClassValid

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 102 · prototype

```
void UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceClassValid(const FCameraLensInterfaceClassSupport & CameraLens,EInterfaceValidResult & Result)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318688)

Комментарий исходника

```
Check whether or not the interface class is valid
```

<a id="sym-1285117"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceValid

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 106 · prototype

```
void UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceValid(const TScriptInterface<ICameraLensEffectInterface> & CameraLens,EInterfaceValidResult & Result)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318689)

Комментарий исходника

```
Evaluate the live interface to see if it is a valid reference.
```

<a id="sym-1285118"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::SetInterfaceClass

Source/Runtime/Engine/Classes/Camera/CameraLensEffectInterface.h, строка 116 · prototype

```
void UCameraLensEffectInterfaceClassSupportLibrary::SetInterfaceClass(TSubclassOf<AActor> Class,FCameraLensInterfaceClassSupport & Var,EInterfaceValidResult & Result)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318690)

Комментарий исходника

```
Set the represented class of the passed in variable. Note: Check the tooltips on the individual pins.
You cannot bypass the validation by connecting a wires to this node!!

@param Class MUST implement CameraLensEffectInterface - when connecting variables to the input, take care that the input class does in fact implement the interface.
@param Var The wrapper (for validation purposes) of the lens effect class.
```

<a id="sym-1285119"></a>

## UCameraModifier::OnCameraOwnerDestroyed

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 66 · prototype

```
void UCameraModifier::OnCameraOwnerDestroyed(AActor * InOwner)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318700)

<a id="sym-1285120"></a>

## UCameraModifier::GetTargetAlpha

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 70 · prototype

```
float UCameraModifier::GetTargetAlpha()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318694)

Комментарий исходника

```
@return Returns the ideal blend alpha for this modifier. Interpolation will seek this value.
```

<a id="sym-1285121"></a>

## UCameraModifier::DisplayDebug

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 81 · prototype

```
void UCameraModifier::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318708)

Комментарий исходника

```
Allows camera modifiers to output debug text during "showdebug camera"
@param Canvas - The canvas to write debug info on.
@param DebugDisplay - Meta data about the current debug display.
@param YL - Vertical spacing.
@param YPos - Current vertical space to start writing.
```

<a id="sym-1285122"></a>

## UCameraModifier::AddedToCamera

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 87 · prototype

```
void UCameraModifier::AddedToCamera(APlayerCameraManager * Camera)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318699)

Комментарий исходника

```
Allows any custom initialization. Called immediately after creation.
@param Camera - The camera this modifier should be associated with.
```

<a id="sym-1285123"></a>

## UCameraModifier::ModifyCamera

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 95 · prototype

```
bool UCameraModifier::ModifyCamera(float DeltaTime,struct FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318693)

Комментарий исходника

```
Directly modifies variables in the owning camera
@param	DeltaTime	Change in time since last update
@param	InOutPOV	Current Point of View, to be updated.
@return	bool		True if should STOP looping the chain, false otherwise
```

<a id="sym-1285124"></a>

## UCameraModifier::BlueprintModifyCamera

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 109 · prototype

```
void UCameraModifier::BlueprintModifyCamera(float DeltaTime,FVector ViewLocation,FRotator ViewRotation,float FOV,FVector & NewViewLocation,FRotator & NewViewRotation,float & NewFOV)
```

Явное объявление · строки 109–109

```
109 Объявляет событие UCameraModifier::BlueprintModifyCamera для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285125"></a>

## UCameraModifier::BlueprintModifyPostProcess

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 119 · prototype

```
void UCameraModifier::BlueprintModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

Явное объявление · строки 119–119

```
119 Объявляет событие UCameraModifier::BlueprintModifyPostProcess для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285126"></a>

## UCameraModifier::IsDisabled

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 123 · prototype

```
bool UCameraModifier::IsDisabled() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318696)

Комментарий исходника

```
@return Returns true if modifier is disabled, false otherwise.
```

<a id="sym-1285127"></a>

## UCameraModifier::IsPendingDisable

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 127 · prototype

```
bool UCameraModifier::IsPendingDisable() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318697)

Комментарий исходника

```
@return Returns true if modifier is pending disable, false otherwise.
```

<a id="sym-1285128"></a>

## UCameraModifier::GetViewTarget

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 131 · prototype

```
AActor * UCameraModifier::GetViewTarget() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318698)

Комментарий исходника

```
@return Returns the actor the camera is currently viewing.
```

<a id="sym-1285129"></a>

## UCameraModifier::DisableModifier

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 138 · prototype

```
void UCameraModifier::DisableModifier(bool bImmediate=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318702)

Комментарий исходника

```
Disables this modifier.
 @param  bImmediate  - true to disable with no blend out, false (default) to allow blend out
```

<a id="sym-1285130"></a>

## UCameraModifier::EnableModifier

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 142 · prototype

```
void UCameraModifier::EnableModifier()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318703)

Комментарий исходника

```
Enables this modifier.
```

<a id="sym-1285131"></a>

## UCameraModifier::ToggleModifier

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 145 · prototype

```
void UCameraModifier::ToggleModifier()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318704)

Комментарий исходника

```
Toggled disabled/enabled state of this modifier.
```

<a id="sym-1285132"></a>

## UCameraModifier::ProcessViewRotation

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 157 · prototype

```
bool UCameraModifier::ProcessViewRotation(class AActor * ViewTarget,float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318705)

Комментарий исходника

```
Called to give modifiers a chance to adjust view rotation updates before they are applied.

Default just returns ViewRotation unchanged
@param ViewTarget - Current view target.
@param DeltaTime - Frame time in seconds.
@param OutViewRotation - In/out. The view rotation to modify.
@param OutDeltaRot - In/out. How much the rotation changed this frame.
@return Return true to prevent subsequent (lower priority) modifiers to further adjust rotation, false otherwise.
```

<a id="sym-1285133"></a>

## UCameraModifier::UpdateAlpha

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 165 · prototype

```
void UCameraModifier::UpdateAlpha(float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318695)

Комментарий исходника

```
Responsible for updating alpha blend value.

@param	Camera		- Camera that is being updated
@param	DeltaTime	- Amount of time since last update
```

<a id="sym-1285134"></a>

## UCameraModifier::GetWorld

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 168 · prototype

```
UWorld * UCameraModifier::GetWorld() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318701)

Комментарий исходника

```
@return Returns the appropriate world context for this object.
```

<a id="sym-1285135"></a>

## UCameraModifier::ModifyCamera

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 172 · prototype

```
void UCameraModifier::ModifyCamera(float DeltaTime,FVector ViewLocation,FRotator ViewRotation,float FOV,FVector & NewViewLocation,FRotator & NewViewRotation,float & NewFOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318706)

Комментарий исходника

```
Allows modifying the camera in native code.
```

<a id="sym-1285136"></a>

## UCameraModifier::ModifyPostProcess

Source/Runtime/Engine/Classes/Camera/CameraModifier.h, строка 175 · prototype

```
void UCameraModifier::ModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318707)

Комментарий исходника

```
Allows modifying the post process in native code.
```

<a id="sym-1285137"></a>

## FActiveCameraShakeInfo::FActiveCameraShakeInfo

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 39 · function

```
FActiveCameraShakeInfo::FActiveCameraShakeInfo()
```

AST · строки 39–43

```
40 Инициализирует — : ShakeInstance(nullptr) , ShakeSource(nullptr) , bIsCustomInitialized(false)
43 Пустое тело функции.
```

<a id="sym-1285138"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 101 · prototype

```
DECLARE_DELEGATE_OneParam(FOnInitializeCameraShake,UCameraShakeBase *)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInitializeCameraShake,UCameraShakeBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1285139"></a>

## FAddCameraShakeParams::FAddCameraShakeParams

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 129 · function

```
FAddCameraShakeParams::FAddCameraShakeParams()
```

AST · строки 129–131

```
130 Инициализирует — : Scale(1.f), PlaySpace(ECameraShakePlaySpace::CameraLocal), UserPlaySpaceRot(FRotator::ZeroRotator), SourceComponent(nullptr)
131 Пустое тело функции.
```

<a id="sym-1285140"></a>

## FAddCameraShakeParams::FAddCameraShakeParams

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 132 · function

```
FAddCameraShakeParams::FAddCameraShakeParams(float InScale,ECameraShakePlaySpace InPlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator InUserPlaySpaceRot=FRotator::ZeroRotator,const UCameraShakeSourceComponent * InSourceComponent=nullptr)
```

AST · строки 132–134

```
133 Инициализирует — : Scale(InScale), PlaySpace(InPlaySpace), UserPlaySpaceRot(InUserPlaySpaceRot), SourceComponent(InSourceComponent)
134 Пустое тело функции.
```

<a id="sym-1285141"></a>

## UCameraModifier_CameraShake::UCameraModifier_CameraShake

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 148 · prototype

```
UCameraModifier_CameraShake::UCameraModifier_CameraShake(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318710)

<a id="sym-1285142"></a>

## UCameraModifier_CameraShake::BeginDestroy

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 150 · prototype

```
void UCameraModifier_CameraShake::BeginDestroy()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318711)

<a id="sym-1285143"></a>

## UCameraModifier_CameraShake::AddCameraShake

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 157 · prototype

```
UCameraShakeBase * UCameraModifier_CameraShake::AddCameraShake(TSubclassOf<UCameraShakeBase> NewShake,const FAddCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318714)

Комментарий исходника

```
Adds a new active screen shake to be applied. 
@param NewShake - The class of camera shake to instantiate.
@param Params - The parameters for the new camera shake.
```

<a id="sym-1285144"></a>

## UCameraModifier_CameraShake::GetActiveCameraShakes

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 163 · prototype

```
void UCameraModifier_CameraShake::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318719)

Комментарий исходника

```
Returns a list of currently active camera shakes.
@param ActiveCameraShakes - The array to fill up with shake information.
```

<a id="sym-1285145"></a>

## UCameraModifier_CameraShake::RemoveCameraShake

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 170 · prototype

```
void UCameraModifier_CameraShake::RemoveCameraShake(UCameraShakeBase * ShakeInst,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318720)

Комментарий исходника

```
Stops and removes the camera shake of the given class from the camera.
@param Shake - the camera shake class to remove.
@param bImmediately		If true, shake stops right away regardless of blend out settings. If false, shake may blend out according to its settings.
```

<a id="sym-1285146"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesOfClass

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 176 · prototype

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesOfClass(TSubclassOf<UCameraShakeBase> ShakeClass,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318721)

Комментарий исходника

```
Stops and removes all camera shakes of the given class from the camera. 
@param bImmediately		If true, shake stops right away regardless of blend out settings. If false, shake may blend out according to its settings.
```

<a id="sym-1285147"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesFromSource

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 183 · prototype

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318722)

Комментарий исходника

```
Stops and removes all camera shakes originating from the given source.
@param SourceComponent   The shake source.
@param bImmediately      If true, shake stops right away regardless of blend out settings. If false, shake may blend out according to its settings.
```

<a id="sym-1285148"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesOfClassFromSource

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 191 · prototype

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesOfClassFromSource(TSubclassOf<UCameraShakeBase> ShakeClass,const UCameraShakeSourceComponent * SourceComponent,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318723)

Комментарий исходника

```
Stops and removes all camera shakes of the given class originating from the given source.
@param ShakeClasss       The camera shake class to remove.
@param SourceComponent   The shake source.
@param bImmediately      If true, shake stops right away regardless of blend out settings. If false, shake may blend out according to its settings.
```

<a id="sym-1285149"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakes

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 197 · prototype

```
void UCameraModifier_CameraShake::RemoveAllCameraShakes(bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318724)

Комментарий исходника

```
Stops and removes all camera shakes from the camera. 
@param bImmediately		If true, shake stops right away regardless of blend out settings. If false, shake may blend out according to its settings.
```

<a id="sym-1285150"></a>

## UCameraModifier_CameraShake::ModifyCamera

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 200 · prototype

```
bool UCameraModifier_CameraShake::ModifyCamera(float DeltaTime,struct FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318713)

Комментарий исходника

```
~ Begin UCameraModifer Interface
```

<a id="sym-1285151"></a>

## UCameraModifier_CameraShake::DisplayDebug

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 201 · prototype

```
void UCameraModifier_CameraShake::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318725)

<a id="sym-1285152"></a>

## UCameraModifier_CameraShake::SaveShakeInExpiredPoolIfPossible

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 213 · prototype

```
void UCameraModifier_CameraShake::SaveShakeInExpiredPoolIfPossible(const FActiveCameraShakeInfo & ShakeInfo)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318716)

<a id="sym-1285153"></a>

## UCameraModifier_CameraShake::SaveShakeInExpiredPool

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 214 · prototype

```
void UCameraModifier_CameraShake::SaveShakeInExpiredPool(UCameraShakeBase * ShakeInst)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318715)

<a id="sym-1285154"></a>

## UCameraModifier_CameraShake::ReclaimShakeFromExpiredPool

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 215 · prototype

```
UCameraShakeBase * UCameraModifier_CameraShake::ReclaimShakeFromExpiredPool(TSubclassOf<UCameraShakeBase> CameraShakeClass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318717)

<a id="sym-1285155"></a>

## UCameraModifier_CameraShake::AddCameraShakeDebugData

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 222 · prototype

```
void UCameraModifier_CameraShake::AddCameraShakeDebugData(FActiveCameraShakeInfo & ShakeInfo)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318726)

<a id="sym-1285156"></a>

## UCameraModifier_CameraShake::RemoveCameraShakeDebugData

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 223 · prototype

```
void UCameraModifier_CameraShake::RemoveCameraShakeDebugData(const FActiveCameraShakeInfo & ShakeInfo)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318727)

<a id="sym-1285157"></a>

## UCameraModifier_CameraShake::DisplayDebugGraphs

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 224 · prototype

```
void UCameraModifier_CameraShake::DisplayDebugGraphs(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318728)

<a id="sym-1285158"></a>

## UCameraModifier_CameraShake::OnPreGarbageCollect

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 233 · prototype

```
void UCameraModifier_CameraShake::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318712)

<a id="sym-1285159"></a>

## UCameraModifier_CameraShake::RemoveInvalidObjectsFromExpiredPool

Source/Runtime/Engine/Classes/Camera/CameraModifier_CameraShake.h, строка 234 · prototype

```
void UCameraModifier_CameraShake::RemoveInvalidObjectsFromExpiredPool()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318718)

<a id="sym-1285160"></a>

## ICameraModularFeature::GetModularFeatureName

Source/Runtime/Engine/Classes/Camera/CameraModularFeature.h, строка 21 · prototype

```
FName ICameraModularFeature::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318729)

Комментарий исходника

```
Gets the name of the camera module
```

<a id="sym-1285161"></a>

## ICameraModularFeature::GetDefaultModifiers

Source/Runtime/Engine/Classes/Camera/CameraModularFeature.h, строка 31 · prototype

```
void ICameraModularFeature::GetDefaultModifiers(TArray<TSubclassOf<UCameraModifier>> & ModifierClasses) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1285162"></a>

## FCameraPhotographyManager::Get

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 22 · prototype

```
FCameraPhotographyManager & FCameraPhotographyManager::Get()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318734)

Комментарий исходника

```
Get (& possibly create) singleton FCameraPhotography
```

<a id="sym-1285163"></a>

## FCameraPhotographyManager::Destroy

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 24 · prototype

```
void FCameraPhotographyManager::Destroy()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318735)

Комментарий исходника

```
Destroy current FCameraPhotography (if any); recreated by next Get()
```

<a id="sym-1285164"></a>

## FCameraPhotographyManager::IsSupported

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 26 · prototype

```
bool FCameraPhotographyManager::IsSupported(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318733)

Комментарий исходника

```
@return Returns false if definitely unavailable at compile-time or run-time
```

<a id="sym-1285165"></a>

## FCameraPhotographyManager::UpdateCamera

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 34 · prototype

```
bool FCameraPhotographyManager::UpdateCamera(FMinimalViewInfo & InOutPOV,APlayerCameraManager * PCMgr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318736)

Комментарий исходника

```
Modify input camera according to cumulative free-camera transforms (if any).
Safe to call this even if IsSupported()==false, in which case it will leave camera
unchanged and return false.
@param InOutPOV - camera info to modify
@param PCMgr - player camera manager (non-NULL)
@return Returns whether camera was cut/non-contiguous/teleported
```

<a id="sym-1285166"></a>

## FCameraPhotographyManager::UpdatePostProcessing

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 39 · prototype

```
void FCameraPhotographyManager::UpdatePostProcessing(FPostProcessSettings & InOutPostProcessingSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318737)

Комментарий исходника

```
Modify input postprocessing settings according to Photography requirements.
Safe to call this even if IsSupported()==false, in which case it will do nothing.
@param InOutPostProcessingSettings - the FPostProcessSettings to modify
```

<a id="sym-1285167"></a>

## FCameraPhotographyManager::StartSession

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 42 · prototype

```
void FCameraPhotographyManager::StartSession()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318738)

Комментарий исходника

```
Starts a photography session
```

<a id="sym-1285168"></a>

## FCameraPhotographyManager::StopSession

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 45 · prototype

```
void FCameraPhotographyManager::StopSession()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318739)

Комментарий исходника

```
Stops a photography session
```

<a id="sym-1285169"></a>

## FCameraPhotographyManager::SetUIControlVisibility

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 48 · prototype

```
void FCameraPhotographyManager::SetUIControlVisibility(uint8 UIControlTarget,bool bIsVisible)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318740)

Комментарий исходника

```
Show or hide controls in the photography UI; see documentation for UAnselFunctionLibrary::SetUIControlVisibility
```

<a id="sym-1285170"></a>

## FCameraPhotographyManager::DefaultConstrainCamera

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 50 · prototype

```
void FCameraPhotographyManager::DefaultConstrainCamera(const FVector NewCameraLocation,const FVector PreviousCameraLocation,const FVector OriginalCameraLocation,FVector & OutCameraLocation,APlayerCameraManager * PCMgr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318741)

<a id="sym-1285171"></a>

## FCameraPhotographyManager::FCameraPhotographyManager

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 53 · prototype

```
FCameraPhotographyManager::FCameraPhotographyManager()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318731)

<a id="sym-1285172"></a>

## FCameraPhotographyManager::~FCameraPhotographyManager

Source/Runtime/Engine/Classes/Camera/CameraPhotography.h, строка 54 · prototype

```
FCameraPhotographyManager::~FCameraPhotographyManager()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318732)

<a id="sym-1285173"></a>

## FCameraShakePatternUpdateParams::FCameraShakePatternUpdateParams

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 47 · function

```
FCameraShakePatternUpdateParams::FCameraShakePatternUpdateParams()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1285174"></a>

## FCameraShakePatternUpdateParams::FCameraShakePatternUpdateParams

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 50 · function

```
FCameraShakePatternUpdateParams::FCameraShakePatternUpdateParams(const FMinimalViewInfo & InPOV)
```

AST · строки 50–52

```
51 Инициализирует — : POV(InPOV)
52 Пустое тело функции.
```

<a id="sym-1285175"></a>

## FCameraShakePatternUpdateParams::GetTotalScale

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 70 · function

```
float FCameraShakePatternUpdateParams::GetTotalScale() const
```

Возвращает результат FMath::Max с аргументами ShakeScale * DynamicScale, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FMath::Max(ShakeScale * DynamicScale, 0.f)
```

<a id="sym-1285176"></a>

## FCameraShakePatternScrubParams::FCameraShakePatternScrubParams

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 84 · function

```
FCameraShakePatternScrubParams::FCameraShakePatternScrubParams()
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-1285177"></a>

## FCameraShakePatternScrubParams::FCameraShakePatternScrubParams

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 87 · function

```
FCameraShakePatternScrubParams::FCameraShakePatternScrubParams(const FMinimalViewInfo & InPOV)
```

AST · строки 87–89

```
88 Инициализирует — : POV(InPOV)
89 Пустое тело функции.
```

<a id="sym-1285178"></a>

## FCameraShakePatternScrubParams::ToUpdateParams

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 92 · prototype

```
FCameraShakePatternUpdateParams FCameraShakePatternScrubParams::ToUpdateParams() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318753)

Комментарий исходника

```
Convert this to an update parameter struct where the delta time is from 0 to the AbsoluteTime.
```

<a id="sym-1285179"></a>

## FCameraShakePatternScrubParams::GetTotalScale

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 110 · function

```
float FCameraShakePatternScrubParams::GetTotalScale() const
```

Возвращает результат FMath::Max с аргументами ShakeScale * DynamicScale, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FMath::Max(ShakeScale * DynamicScale, 0.f)
```

<a id="sym-1285180"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 132 · prototype

```
ENUM_CLASS_FLAGS(ECameraShakePatternUpdateResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1285181"></a>

## FCameraShakePatternUpdateResult::FCameraShakePatternUpdateResult

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 142 · function

```
FCameraShakePatternUpdateResult::FCameraShakePatternUpdateResult()
```

AST · строки 142–148

```
143 Инициализирует — : Location(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , FOV(0.f) , PostProcessBlendWeight(0.f) , Flags(ECameraShakePatternUpdateResultFlags::Default)
148 Пустое тело функции.
```

<a id="sym-1285182"></a>

## FCameraShakePatternUpdateResult::ApplyScale

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 166 · prototype

```
void FCameraShakePatternUpdateResult::ApplyScale(float InScale)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318754)

Комментарий исходника

```
Apply the given scale to the result (only if it is "relative")
```

<a id="sym-1285183"></a>

## FCameraShakeDuration::Infinite

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 218 · function

```
FCameraShakeDuration FCameraShakeDuration::Infinite()
```

AST · строки 218–218

```
218 Возвращает FCameraShakeDuration { 0.f, ECameraShakeDurationType::Infinite }
```

<a id="sym-1285184"></a>

## FCameraShakeDuration::Custom

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 220 · function

```
FCameraShakeDuration FCameraShakeDuration::Custom()
```

AST · строки 220–220

```
220 Возвращает FCameraShakeDuration { 0.f, ECameraShakeDurationType::Custom }
```

<a id="sym-1285185"></a>

## FCameraShakeDuration::Custom

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 222 · function

```
FCameraShakeDuration FCameraShakeDuration::Custom(float DurationHint)
```

AST · строки 222–222

```
222 Возвращает FCameraShakeDuration{ DurationHint, ECameraShakeDurationType::Custom }
```

<a id="sym-1285186"></a>

## FCameraShakeDuration::FCameraShakeDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 225 · function

```
FCameraShakeDuration::FCameraShakeDuration()
```

AST · строки 225–225

```
225 Инициализирует — : Duration(0.f), Type(ECameraShakeDurationType::Fixed)
225 Пустое тело функции.
```

<a id="sym-1285187"></a>

## FCameraShakeDuration::FCameraShakeDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 227 · function

```
FCameraShakeDuration::FCameraShakeDuration(float InDuration,ECameraShakeDurationType InType=ECameraShakeDurationType::Fixed)
```

AST · строки 227–227

```
227 Инициализирует — : Duration(InDuration), Type(InType)
227 Пустое тело функции.
```

<a id="sym-1285188"></a>

## FCameraShakeDuration::GetDurationType

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 230 · function

```
ECameraShakeDurationType FCameraShakeDuration::GetDurationType() const
```

AST · строки 230–230

```
230 Возвращает Type
```

<a id="sym-1285189"></a>

## FCameraShakeDuration::IsFixed

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 232 · function

```
bool FCameraShakeDuration::IsFixed() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ECameraShakeDurationType::Fixed.

AST · строки 232–232

```
232 Возвращает Type == ECameraShakeDurationType::Fixed
```

<a id="sym-1285190"></a>

## FCameraShakeDuration::IsInfinite

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 234 · function

```
bool FCameraShakeDuration::IsInfinite() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ECameraShakeDurationType::Infinite.

AST · строки 234–234

```
234 Возвращает Type == ECameraShakeDurationType::Infinite
```

<a id="sym-1285191"></a>

## FCameraShakeDuration::IsCustom

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 236 · function

```
bool FCameraShakeDuration::IsCustom() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ECameraShakeDurationType::Custom.

AST · строки 236–236

```
236 Возвращает Type == ECameraShakeDurationType::Custom
```

<a id="sym-1285192"></a>

## FCameraShakeDuration::IsCustomWithHint

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 238 · function

```
bool FCameraShakeDuration::IsCustomWithHint() const
```

AST · строки 238–238

```
238 Возвращает IsCustom() && Duration > 0.f
```

<a id="sym-1285193"></a>

## FCameraShakeDuration::Get

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 241 · function

```
float FCameraShakeDuration::Get() const
```

AST · строки 241–241

```
241 Вызывает check(Type == ECameraShakeDurationType::Fixed || Type == ECameraShakeDurationType::Custom)
241 Возвращает Duration
```

<a id="sym-1285194"></a>

## FCameraShakeState::FCameraShakeState

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 296 · prototype

```
FCameraShakeState::FCameraShakeState()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318744)

Комментарий исходника

```
Create a new camera shake state
```

<a id="sym-1285195"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 301 · prototype

```
void FCameraShakeState::Start(const FCameraShakeInfo & InShakeInfo)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318745)

Комментарий исходника

```
Initialize the state with a shake's info and start playing.
```

<a id="sym-1285196"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 306 · prototype

```
void FCameraShakeState::Start(const FCameraShakeInfo & InShakeInfo,TOptional<float> InDurationOverride)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318746)

Комментарий исходника

```
Initialize the state with a shake's info and start playing.
```

<a id="sym-1285197"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 311 · prototype

```
void FCameraShakeState::Start(const UCameraShakePattern * InShakePattern)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318747)

Комментарий исходника

```
Initialize the state with a shake's info and start playing.
```

<a id="sym-1285198"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 316 · prototype

```
void FCameraShakeState::Start(const UCameraShakePattern * InShakePattern,const FCameraShakePatternStartParams & InParams)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318748)

Комментарий исходника

```
Initialize the state with a shake's info and start playing.
```

<a id="sym-1285199"></a>

## FCameraShakeState::Update

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 330 · prototype

```
float FCameraShakeState::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318750)

Комментарий исходника

```
Updates the state with a delta time.

If the state isn't managed (i.e. it doesn't have any fixed duration information), this doesn't
do anything and returns 1.

If the state is managed, this updates the internal state of this class and auto-computes when
the shake has ended, along with a blending weight if there is any blending in/out.

@param DeltaTime The elapsed time since last update
@return The evaluated blending weight (if any) for the new time
```

<a id="sym-1285200"></a>

## FCameraShakeState::Scrub

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 344 · prototype

```
float FCameraShakeState::Scrub(float AbsoluteTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318751)

Комментарий исходника

```
Scrub the state to the given absolute time.

If the state isn't managed (i.e. it doesn't have any fixed duration information), this doesn't
do anything and returns 1.

If the state is managed, this updates the internal state of this class and auto-computes when
the shake has ended, along with a blending weight if there is any blending in/out.

@param AbsoluteTime The time to scrub to
@return The evaluated blending weight (if any) for the scrub time
```

<a id="sym-1285201"></a>

## FCameraShakeState::Stop

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 354 · prototype

```
void FCameraShakeState::Stop(bool bImmediately)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318752)

Комментарий исходника

```
Marks the shake has having been stopped.

This renders the shake inactive (if we need to stop immediately), or starts the shake's blend-out,
if any (if we don't stop immediately). If no duration or blending information is available (i.e. if
the shake duration is "Custom"), stopping non-immediately does nothing: the sub-class is expected
to handle it.
```

<a id="sym-1285202"></a>

## FCameraShakeState::IsPlaying

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 357 · function

```
bool FCameraShakeState::IsPlaying() const
```

AST · строки 357–357

```
357 Возвращает bIsPlaying
```

<a id="sym-1285203"></a>

## FCameraShakeState::IsBlendingIn

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 360 · function

```
bool FCameraShakeState::IsBlendingIn() const
```

AST · строки 360–360

```
360 Возвращает bIsBlendingIn
```

<a id="sym-1285204"></a>

## FCameraShakeState::IsBlendingOut

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 363 · function

```
bool FCameraShakeState::IsBlendingOut() const
```

AST · строки 363–363

```
363 Возвращает bIsBlendingOut
```

<a id="sym-1285205"></a>

## FCameraShakeState::GetElapsedTime

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 366 · function

```
float FCameraShakeState::GetElapsedTime() const
```

AST · строки 366–366

```
366 Возвращает ElapsedTime
```

<a id="sym-1285206"></a>

## FCameraShakeState::GetCurrentBlendInTime

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 369 · function

```
float FCameraShakeState::GetCurrentBlendInTime() const
```

AST · строки 369–369

```
369 Возвращает CurrentBlendInTime
```

<a id="sym-1285207"></a>

## FCameraShakeState::GetCurrentBlendOutTime

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 372 · function

```
float FCameraShakeState::GetCurrentBlendOutTime() const
```

AST · строки 372–372

```
372 Возвращает CurrentBlendOutTime
```

<a id="sym-1285208"></a>

## FCameraShakeState::GetShakeInfo

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 375 · function

```
const FCameraShakeInfo & FCameraShakeState::GetShakeInfo() const
```

Границы Ctags · строки 375–375

```
375 Возвращает ShakeInfo
```

<a id="sym-1285209"></a>

## FCameraShakeState::HasDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 378 · function

```
bool FCameraShakeState::HasDuration() const
```

Возвращает результат ShakeInfo.Duration.IsFixed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает ShakeInfo.Duration.IsFixed()
```

<a id="sym-1285210"></a>

## FCameraShakeState::GetDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 381 · function

```
float FCameraShakeState::GetDuration() const
```

Возвращает результат ShakeInfo.Duration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает ShakeInfo.Duration.Get()
```

<a id="sym-1285211"></a>

## FCameraShakeState::IsInfinite

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 384 · function

```
bool FCameraShakeState::IsInfinite() const
```

Возвращает результат ShakeInfo.Duration.IsInfinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает ShakeInfo.Duration.IsInfinite()
```

<a id="sym-1285212"></a>

## FCameraShakeState::InitializePlaying

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 388 · prototype

```
void FCameraShakeState::InitializePlaying()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318749)

<a id="sym-1285213"></a>

## UCameraShakeBase::UCameraShakeBase

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 446 · prototype

```
UCameraShakeBase::UCameraShakeBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318742)

Комментарий исходника

```
Create a new instance of a camera shake
```

<a id="sym-1285214"></a>

## UCameraShakeBase::GetCameraShakeDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 456 · prototype

```
FCameraShakeDuration UCameraShakeBase::GetCameraShakeDuration() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318743)

Комментарий исходника

```
Gets the duration of this camera shake in seconds.

The value could be 0 or negative if the shake uses the oscillator, meaning, respectively,
no oscillation, or indefinite oscillation.
```

<a id="sym-1285215"></a>

## UCameraShakeBase::GetCameraShakeBlendTimes

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 463 · prototype

```
void UCameraShakeBase::GetCameraShakeBlendTimes(float & OutBlendIn,float & OutBlendOut) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318755)

Комментарий исходника

```
Gets the duration of this camera shake's blend in and out.

The values could be 0 or negative if there's no blend in and/or out.
```

<a id="sym-1285216"></a>

## UCameraShakeBase::GetCameraShakeDuration

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 472 · function

```
bool UCameraShakeBase::GetCameraShakeDuration(TSubclassOf<UCameraShakeBase> CameraShakeClass,FCameraShakeDuration & OutDuration)
```

AST · строки 472–483

```
474 Если (CameraShakeClass)
476   Если (const UCameraShakeBase* CDO = CameraShakeClass->GetDefaultObject<UCameraShakeBase>())
478     Записывает в OutDuration значение CDO->GetCameraShakeDuration()
479     Возвращает true
482 Возвращает false
```

<a id="sym-1285217"></a>

## UCameraShakeBase::GetCameraShakeBlendTimes

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 493 · function

```
bool UCameraShakeBase::GetCameraShakeBlendTimes(TSubclassOf<UCameraShakeBase> CameraShakeClass,float & OutBlendIn,float & OutBlendOut)
```

AST · строки 493–504

```
495 Если (CameraShakeClass)
497   Если (const UCameraShakeBase* CDO = CameraShakeClass->GetDefaultObject<UCameraShakeBase>())
499     Вызывает CDO->GetCameraShakeBlendTimes(OutBlendIn, OutBlendOut)
500     Возвращает true
503 Возвращает false
```

<a id="sym-1285218"></a>

## UCameraShakeBase::ApplyResult

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 507 · prototype

```
void UCameraShakeBase::ApplyResult(const FCameraShakeApplyResultParams & ApplyParams,const FCameraShakePatternUpdateResult & InResult,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318765)

Комментарий исходника

```
Uses the given result parameters to apply the given result to the given input view info
```

<a id="sym-1285219"></a>

## UCameraShakeBase::ApplyScale

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 510 · prototype

```
void UCameraShakeBase::ApplyScale(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & InOutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318766)

Комментарий исходника

```
Applies all the appropriate auto-scaling to the current shake offset (only if the result is "relative")
```

<a id="sym-1285220"></a>

## UCameraShakeBase::ApplyScale

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 513 · prototype

```
void UCameraShakeBase::ApplyScale(float Scale,FCameraShakePatternUpdateResult & InOutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318767)

Комментарий исходника

```
Applies the given scale to the current shake offset (only if the result is "relative")
```

<a id="sym-1285221"></a>

## UCameraShakeBase::ApplyLimits

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 516 · prototype

```
void UCameraShakeBase::ApplyLimits(const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & InOutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318768)

Комментарий исходника

```
Applies any appropriate system-wide limits
```

<a id="sym-1285222"></a>

## UCameraShakeBase::ApplyPlaySpace

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 523 · prototype

```
void UCameraShakeBase::ApplyPlaySpace(ECameraShakePlaySpace PlaySpace,FMatrix UserPlaySpaceMatrix,const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & InOutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318770)

Комментарий исходника

```
Modifies the current shake offset to be oriented in the current shake's play space (only if the result is "relative")

Note that this modifies the result and makes it "absolute".
```

<a id="sym-1285223"></a>

## UCameraShakeBase::GetRootShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 540 · function

```
UCameraShakePattern * UCameraShakeBase::GetRootShakePattern() const
```

AST · строки 540–540

```
540 Возвращает RootShakePattern
```

<a id="sym-1285224"></a>

## UCameraShakeBase::SetRootShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 544 · prototype

```
void UCameraShakeBase::SetRootShakePattern(UCameraShakePattern * InPattern)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318756)

Комментарий исходника

```
Sets the root pattern of this camera shake
```

<a id="sym-1285225"></a>

## UCameraShakeBase::ChangeRootShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 548 · function

```
ShakePatternType * UCameraShakeBase::ChangeRootShakePattern()
```

AST · строки 548–553

```
550 Объявляет — ShakePatternType* ShakePattern = NewObject<ShakePatternType>(this);
551 Вызывает SetRootShakePattern(ShakePattern)
552 Возвращает ShakePattern
```

<a id="sym-1285226"></a>

## UCameraShakeBase::GetShakeInfo

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 558 · prototype

```
void UCameraShakeBase::GetShakeInfo(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318757)

Комментарий исходника

```
Gets some infromation about this specific camera shake
```

<a id="sym-1285227"></a>

## UCameraShakeBase::IsActive

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 565 · function

```
bool UCameraShakeBase::IsActive() const
```

AST · строки 565–565

```
565 Возвращает bIsActive
```

<a id="sym-1285228"></a>

## UCameraShakeBase::StartShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 568 · prototype

```
void UCameraShakeBase::StartShake(APlayerCameraManager * Camera,float Scale,ECameraShakePlaySpace InPlaySpace,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318758)

Комментарий исходника

```
Starts this camera shake with the given parameters
```

<a id="sym-1285229"></a>

## UCameraShakeBase::StartShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 571 · prototype

```
void UCameraShakeBase::StartShake(const FCameraShakeBaseStartParams & Params)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318759)

Комментарий исходника

```
Starts this camera shake with the given parameters
```

<a id="sym-1285230"></a>

## UCameraShakeBase::IsFinished

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 574 · prototype

```
bool UCameraShakeBase::IsFinished() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318762)

Комментарий исходника

```
Returns whether this camera shake is finished
```

<a id="sym-1285231"></a>

## UCameraShakeBase::UpdateAndApplyCameraShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 577 · prototype

```
void UCameraShakeBase::UpdateAndApplyCameraShake(float DeltaTime,float Alpha,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318760)

Комментарий исходника

```
Updates this camera shake and applies its effect to the given view
```

<a id="sym-1285232"></a>

## UCameraShakeBase::ScrubAndApplyCameraShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 580 · prototype

```
void UCameraShakeBase::ScrubAndApplyCameraShake(float AbsoluteTime,float Alpha,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318761)

Комментарий исходника

```
Scrubs this camera shake to the given time and applies its effect to the given view
```

<a id="sym-1285233"></a>

## UCameraShakeBase::StopShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 583 · prototype

```
void UCameraShakeBase::StopShake(bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318763)

Комментарий исходника

```
Stops this camera shake
```

<a id="sym-1285234"></a>

## UCameraShakeBase::TeardownShake

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 586 · prototype

```
void UCameraShakeBase::TeardownShake()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318764)

Комментарий исходника

```
Tears down this camera shake before destruction or recycling
```

<a id="sym-1285235"></a>

## UCameraShakeBase::GetCameraManager

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 591 · function

```
APlayerCameraManager * UCameraShakeBase::GetCameraManager() const
```

AST · строки 591–591

```
591 Возвращает CameraManager
```

<a id="sym-1285236"></a>

## UCameraShakeBase::GetPlaySpace

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 594 · function

```
ECameraShakePlaySpace UCameraShakeBase::GetPlaySpace() const
```

AST · строки 594–594

```
594 Возвращает PlaySpace
```

<a id="sym-1285237"></a>

## UCameraShakeBase::GetUserPlaySpaceMatrix

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 596 · function

```
const FMatrix & UCameraShakeBase::GetUserPlaySpaceMatrix() const
```

Границы Ctags · строки 596–596

```
596 Возвращает UserPlaySpaceMatrix
```

<a id="sym-1285238"></a>

## UCameraShakeBase::SetUserPlaySpaceMatrix

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 598 · function

```
void UCameraShakeBase::SetUserPlaySpaceMatrix(const FMatrix & InMatrix)
```

Выполняет присваивание UserPlaySpaceMatrix из InMatrix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 598–598

```
598 Записывает в UserPlaySpaceMatrix значение InMatrix
```

<a id="sym-1285239"></a>

## UCameraShakeBase::ApplyPlaySpace

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 607 · prototype

```
void UCameraShakeBase::ApplyPlaySpace(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & InOutResult) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318769)

Комментарий исходника

```
Modifies the current shake offset to be oriented in the current shake's play space (only if the result is "relative")

Note that this modifies the result and makes it "absolute".
```

<a id="sym-1285240"></a>

## UCameraShakePattern::UCameraShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 642 · prototype

```
UCameraShakePattern::UCameraShakePattern(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318771)

Комментарий исходника

```
Constructor for a shake pattern
```

<a id="sym-1285241"></a>

## UCameraShakePattern::GetShakePatternInfo

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 645 · prototype

```
void UCameraShakePattern::GetShakePatternInfo(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318773)

Комментарий исходника

```
Gets information about this shake pattern
```

<a id="sym-1285242"></a>

## UCameraShakePattern::StartShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 647 · prototype

```
void UCameraShakePattern::StartShakePattern(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318774)

Комментарий исходника

```
Called when the shake pattern starts
```

<a id="sym-1285243"></a>

## UCameraShakePattern::UpdateShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 649 · prototype

```
void UCameraShakePattern::UpdateShakePattern(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318775)

Комментарий исходника

```
Updates the shake pattern, which should add its generated offset to the given result
```

<a id="sym-1285244"></a>

## UCameraShakePattern::ScrubShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 651 · prototype

```
void UCameraShakePattern::ScrubShakePattern(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318776)

Комментарий исходника

```
Scrubs the shake pattern to the given time, and apply the generated offset to the given result
```

<a id="sym-1285245"></a>

## UCameraShakePattern::IsFinished

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 653 · prototype

```
bool UCameraShakePattern::IsFinished() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318777)

Комментарий исходника

```
Returns whether this shake pattern is finished
```

<a id="sym-1285246"></a>

## UCameraShakePattern::StopShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 655 · prototype

```
void UCameraShakePattern::StopShakePattern(const FCameraShakePatternStopParams & Params)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318778)

Комментарий исходника

```
Called when the shake pattern is manually stopped
```

<a id="sym-1285247"></a>

## UCameraShakePattern::TeardownShakePattern

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 657 · prototype

```
void UCameraShakePattern::TeardownShakePattern()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318779)

Комментарий исходника

```
Call when the shake pattern is discard, either after naturally finishing or being stopped manually
```

<a id="sym-1285248"></a>

## UCameraShakePattern::GetShakeInstance

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 662 · prototype

```
UCameraShakeBase * UCameraShakePattern::GetShakeInstance() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318772)

Комментарий исходника

```
Gets the shake pattern's parent shake
```

<a id="sym-1285249"></a>

## UCameraShakePattern::GetShakeInstance

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 666 · function

```
InstanceType * UCameraShakePattern::GetShakeInstance() const
```

AST · строки 666–666

```
666 Возвращает Cast<InstanceType>(GetShakeInstance())
```

<a id="sym-1285250"></a>

## UCameraShakePattern::GetShakePatternInfoImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 671 · function

```
void UCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

AST · строки 671–671

```
671 Пустое тело функции.
```

<a id="sym-1285251"></a>

## UCameraShakePattern::StartShakePatternImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 672 · function

```
void UCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 672–672

```
672 Пустое тело функции.
```

<a id="sym-1285252"></a>

## UCameraShakePattern::UpdateShakePatternImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 673 · function

```
void UCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 673–673

```
673 Пустое тело функции.
```

<a id="sym-1285253"></a>

## UCameraShakePattern::ScrubShakePatternImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 674 · function

```
void UCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 674–674

```
674 Пустое тело функции.
```

<a id="sym-1285254"></a>

## UCameraShakePattern::IsFinishedImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 675 · function

```
bool UCameraShakePattern::IsFinishedImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 675–675

```
675 Возвращает true
```

<a id="sym-1285255"></a>

## UCameraShakePattern::StopShakePatternImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 676 · function

```
void UCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

AST · строки 676–676

```
676 Пустое тело функции.
```

<a id="sym-1285256"></a>

## UCameraShakePattern::TeardownShakePatternImpl

Source/Runtime/Engine/Classes/Camera/CameraShakeBase.h, строка 677 · function

```
void UCameraShakePattern::TeardownShakePatternImpl()
```

AST · строки 677–677

```
677 Пустое тело функции.
```

<a id="sym-1285257"></a>

## ACameraShakeSourceActor::ACameraShakeSourceActor

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceActor.h, строка 23 · prototype

```
ACameraShakeSourceActor::ACameraShakeSourceActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318780)

<a id="sym-1285258"></a>

## ACameraShakeSourceActor::GetCameraShakeSourceComponent

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceActor.h, строка 25 · function

```
UCameraShakeSourceComponent * ACameraShakeSourceActor::GetCameraShakeSourceComponent() const
```

AST · строки 25–25

```
25 Возвращает CameraShakeSourceComponent
```

<a id="sym-1285259"></a>

## UCameraShakeSourceComponent::UCameraShakeSourceComponent

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 45 · prototype

```
UCameraShakeSourceComponent::UCameraShakeSourceComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318782)

<a id="sym-1285260"></a>

## UCameraShakeSourceComponent::BeginPlay

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 47 · prototype

```
void UCameraShakeSourceComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318785)

<a id="sym-1285261"></a>

## UCameraShakeSourceComponent::EndPlay

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 48 · prototype

```
void UCameraShakeSourceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318786)

<a id="sym-1285262"></a>

## UCameraShakeSourceComponent::OnRegister

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 50 · prototype

```
void UCameraShakeSourceComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318783)

<a id="sym-1285263"></a>

## UCameraShakeSourceComponent::PreEditChange

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 53 · prototype

```
void UCameraShakeSourceComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318793)

<a id="sym-1285264"></a>

## UCameraShakeSourceComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 54 · prototype

```
void UCameraShakeSourceComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318794)

<a id="sym-1285265"></a>

## UCameraShakeSourceComponent::UpdateEditorSpriteTexture

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 58 · prototype

```
void UCameraShakeSourceComponent::UpdateEditorSpriteTexture()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318784)

<a id="sym-1285266"></a>

## UCameraShakeSourceComponent::StartCameraShake

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 66 · prototype

```
void UCameraShakeSourceComponent::StartCameraShake(const FCameraShakeSourceComponentStartParams & Params)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318789)

Комментарий исходника

```
Starts a new camera shake originating from this source, and apply it on all player controllers
```

<a id="sym-1285267"></a>

## UCameraShakeSourceComponent::Start

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 101 · prototype

```
void UCameraShakeSourceComponent::Start()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318787)

<a id="sym-1285268"></a>

## UCameraShakeSourceComponent::StartCameraShake

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 105 · prototype

```
void UCameraShakeSourceComponent::StartCameraShake(TSubclassOf<UCameraShakeBase> InCameraShake,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318788)

Комментарий исходника

```
Starts a new camera shake originating from this source, and apply it on all player controllers
```

<a id="sym-1285269"></a>

## UCameraShakeSourceComponent::StopAllCameraShakesOfType

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 109 · prototype

```
void UCameraShakeSourceComponent::StopAllCameraShakesOfType(TSubclassOf<UCameraShakeBase> InCameraShake,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318790)

Комментарий исходника

```
Stops a camera shake originating from this source
```

<a id="sym-1285270"></a>

## UCameraShakeSourceComponent::StopAllCameraShakes

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 113 · prototype

```
void UCameraShakeSourceComponent::StopAllCameraShakes(bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318791)

Комментарий исходника

```
Stops all currently active camera shakes that are originating from this source from all player controllers
```

<a id="sym-1285271"></a>

## UCameraShakeSourceComponent::GetAttenuationFactor

Source/Runtime/Engine/Classes/Camera/CameraShakeSourceComponent.h, строка 117 · prototype

```
float UCameraShakeSourceComponent::GetAttenuationFactor(const FVector & Location) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318792)

Комментарий исходника

```
Computes an attenuation factor from this source
```

<a id="sym-1285272"></a>

## FCameraUpdateContext::FCameraUpdateContext

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 42 · function

```
FCameraUpdateContext::FCameraUpdateContext(APlayerCameraManager * InCamera,float InDeltaTime)
```

AST · строки 42–48

```
43 Инициализирует — : TrueCurrentWeight(1.0f) , NonDebugCurrentWeight(1.0f) , DeltaTime(InDeltaTime) , Camera(InCamera)
47 Пустое тело функции.
```

<a id="sym-1285273"></a>

## FCameraUpdateContext::FractionalWeight

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 50 · function

```
FCameraUpdateContext FCameraUpdateContext::FractionalWeight(float Multiplier,bool bFromDebugNode) const
```

AST · строки 50–57

```
52 Объявляет — FCameraUpdateContext Result(Camera, DeltaTime);
53 Записывает в Result.TrueCurrentWeight значение TrueCurrentWeight * Multiplier
54 Записывает в Result.NonDebugCurrentWeight значение NonDebugCurrentWeight * (bFromDebugNode ? 1.0f : Multiplier)
56 Возвращает Result
```

<a id="sym-1285274"></a>

## FCameraUpdateContext::GetTrueWeight

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 60 · function

```
float FCameraUpdateContext::GetTrueWeight() const
```

AST · строки 60–60

```
60 Возвращает TrueCurrentWeight
```

<a id="sym-1285275"></a>

## FCameraUpdateContext::GetNonDebugWeight

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 63 · function

```
float FCameraUpdateContext::GetNonDebugWeight() const
```

AST · строки 63–63

```
63 Возвращает NonDebugCurrentWeight
```

<a id="sym-1285276"></a>

## FCameraUpdateContext::GetDeltaTime

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 66 · function

```
float FCameraUpdateContext::GetDeltaTime() const
```

AST · строки 66–66

```
66 Возвращает DeltaTime
```

<a id="sym-1285277"></a>

## FCameraUpdateContext::GetCameraManager

Source/Runtime/Engine/Classes/Camera/CameraStackTypes.h, строка 70 · function

```
APlayerCameraManager * FCameraUpdateContext::GetCameraManager() const
```

AST · строки 70–70

```
70 Возвращает Camera
```

<a id="sym-1285278"></a>

## FMinimalViewInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 38 · prototype

```
FMinimalViewInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1285279"></a>

## FMinimalViewInfo::FMinimalViewInfo

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 164 · function

```
FMinimalViewInfo::FMinimalViewInfo()
```

AST · строки 164–193

```
165 Инициализирует — : Location(ForceInit) , Rotation(ForceInit) , FOV(90.0f) , DesiredFOV(90.0f) , FirstPersonFOV(90.0f) , FirstPersonScale(1.0f) , OrthoWidth(512.0f) , bAutoCalculateOrthoPlanes(true) , AutoPlaneShift(0.0f) , bUpdateOrthoPlanes(false) , bUseCameraHeightAsViewTarget(false) , OrthoNearClipPlane(0.0f) , OrthoFarClipPlane(UE_OLD_WORLD_MAX) , PerspectiveNearClipPlane(-1.0f) , AspectRatio(1.33333333f) , bConstrainAspectRatio(false) , bUseFirstPersonParameters(false) , bUseFieldOfViewForLOD(true) , ProjectionMode(ECameraProjectionMode::Perspective) , PostProcessBlendWeight(0.0f) , OffCenterProjectionOffset(ForceInitToZero) , OverscanResolutionFraction(1.0f) , CropFraction(1.0f) , AsymmetricCropFraction(FVector4f::One()) , Overscan(0.0f) , AsymmetricOverscan(FVector4f::Zero()) , CameraToViewTarget(FVector::ZeroVector)
192 Пустое тело функции.
```

<a id="sym-1285280"></a>

## FMinimalViewInfo::Equals

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 196 · prototype

```
bool FMinimalViewInfo::Equals(const FMinimalViewInfo & OtherInfo) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318795)

Комментарий исходника

```
Is this equivalent to the other one?
```

<a id="sym-1285281"></a>

## FMinimalViewInfo::BlendViewInfo

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 200 · prototype

```
void FMinimalViewInfo::BlendViewInfo(FMinimalViewInfo & OtherInfo,float OtherWeight)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318796)

Комментарий исходника

```
Blends view information
Note: booleans are orred together, instead of blending
```

<a id="sym-1285282"></a>

## FMinimalViewInfo::ApplyBlendWeight

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 203 · prototype

```
void FMinimalViewInfo::ApplyBlendWeight(const float & Weight)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318797)

Комментарий исходника

```
Applies weighting to this view, in order to be blended with another one. Equals to this *= Weight.
```

<a id="sym-1285283"></a>

## FMinimalViewInfo::AddWeightedViewInfo

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 206 · prototype

```
void FMinimalViewInfo::AddWeightedViewInfo(const FMinimalViewInfo & OtherView,const float & Weight)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318798)

Комментарий исходника

```
Combines this view with another one which will be weighted. Equals to this += OtherView * Weight.
```

<a id="sym-1285284"></a>

## FMinimalViewInfo::CalculateProjectionMatrix

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 209 · prototype

```
FMatrix FMinimalViewInfo::CalculateProjectionMatrix() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318799)

Комментарий исходника

```
Calculates the projection matrix using this view info's aspect ratio (regardless of bConstrainAspectRatio)
```

<a id="sym-1285285"></a>

## FMinimalViewInfo::CalculateProjectionMatrixGivenView

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 212 · prototype

```
void FMinimalViewInfo::CalculateProjectionMatrixGivenView(FMinimalViewInfo & ViewInfo,TEnumAsByte<enum EAspectRatioAxisConstraint> AspectRatioAxisConstraint,class FViewport * Viewport,struct FSceneViewProjectionData & InOutProjectionData)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318801)

Комментарий исходника

```
Calculates the projection matrix (and potentially a constrained view rectangle) given a FMinimalViewInfo and partially configured projection data (must have the view rect already set)
```

<a id="sym-1285286"></a>

## FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 214 · prototype

```
void FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle(FMinimalViewInfo & ViewInfo,TEnumAsByte<enum EAspectRatioAxisConstraint> AspectRatioAxisConstraint,const FIntRect & ConstrainedViewRectangle,FSceneViewProjectionData & InOutProjectionData)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318800)

Комментарий исходника

```
Calculates the projection matrix (and potentially a constrained view rectangle) given a FMinimalViewInfo and partially configured projection data (must have the view rect already set). ConstrainedViewRectangle is only used if the ViewInfo.bConstrainAspectRatio is set.
```

<a id="sym-1285287"></a>

## FMinimalViewInfo::GetFinalPerspectiveNearClipPlane

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 217 · function

```
float FMinimalViewInfo::GetFinalPerspectiveNearClipPlane() const
```

AST · строки 217–220

```
219 Возвращает PerspectiveNearClipPlane > 0.0f ? PerspectiveNearClipPlane : GNearClippingPlane
```

<a id="sym-1285288"></a>

## FMinimalViewInfo::AutoCalculateOrthoPlanes

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 223 · prototype

```
bool FMinimalViewInfo::AutoCalculateOrthoPlanes(FSceneViewProjectionData & InOutProjectionData)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318802)

Комментарий исходника

```
Automatically calculates the Near/Far plane values for an Ortho camera
```

<a id="sym-1285289"></a>

## FMinimalViewInfo::SetCameraToViewTarget

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 226 · function

```
void FMinimalViewInfo::SetCameraToViewTarget(const FVector ActorLocation)
```

AST · строки 226–229

```
228 Записывает в CameraToViewTarget значение ActorLocation - Location
```

<a id="sym-1285290"></a>

## FMinimalViewInfo::TransformWorldToFirstPerson

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 239 · prototype

```
FVector FMinimalViewInfo::TransformWorldToFirstPerson(const FVector & WorldPosition,bool bIgnoreFirstPersonScale) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318803)

Комментарий исходника

```
Transforms a world space location into "first person space". This function mirrors the morphing that is applied to first person primitives
when they are rendered on the GPU, so it can be used for spawning objects (e.g. projectiles or ejected shell casings) relative to the morphed
first person geometry on screen.
Setting bIgnoreFirstPersonScale to true only applies the field of view morphing and is useful for cases where a full size projectile is spawned in front
of the first person weapon. By ignoring the first person scale for the spawn location, the spawned full-size projectile will be spawned a bit further away from the camera,
but its on-screen size will look correct.
```

<a id="sym-1285291"></a>

## FMinimalViewInfo::TransformFirstPersonToWorld

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 245 · prototype

```
FVector FMinimalViewInfo::TransformFirstPersonToWorld(const FVector & FirstPersonPosition,bool bScaleWasIgnoredOnInput) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318804)

Комментарий исходника

```
Transforms a first person space location back into world space.
bScaleWasIgnoredOnInput should be set to true if the first person position was calculated with TransformWorldToFirstPerson() and bIgnoreFirstPersonScale set to true.
```

<a id="sym-1285292"></a>

## FMinimalViewInfo::CalculateFirstPersonFOVCorrectionFactor

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 251 · prototype

```
float FMinimalViewInfo::CalculateFirstPersonFOVCorrectionFactor() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318805)

Комментарий исходника

```
Correction factor to apply to the first person transform used on primitives tagged as "IsFirstPerson" to achieve a first person specific field of view.
It is computed as tan(SceneFOVRadians * 0.5) / tan(FirstPersonFOVRadians * 0.5).
```

<a id="sym-1285293"></a>

## FMinimalViewInfo::ApplyOverscan

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 260 · prototype

```
void FMinimalViewInfo::ApplyOverscan(float InOverscan,bool bScaleResolutionWithOverscan=false,bool bCropOverscan=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318806)

Комментарий исходника

```
Apply overscan to the view info, which scales the field of view and ortho width to simulate expanding the view frustum.

@param InOverscan - The amount of overscan to apply, from 0.0 meaning no overscan to 1.0 meaning 100% overscan
@param bScaleResolutionWithOverscan - Indicates that the view's resolution should be scaled with the amount of overscan, so that the original frustum remains the same resolution
@param bCropOverscan - Indicates that the view should be cropped during the final post process pass to remove the overscanned pixels
```

<a id="sym-1285294"></a>

## FMinimalViewInfo::ApplyAsymmetricOverscan

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 271 · prototype

```
void FMinimalViewInfo::ApplyAsymmetricOverscan(const FVector4f & InAsymmetricOverscan,bool bScaleResolutionWithOverscan=false,bool bCropOverscan=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318807)

Комментарий исходника

```
Experimental: Apply asymmetric overscan to the view info, which scales the field of view, ortho width, aspect ratio, and off-center projection to
simulate expanding the view frustum asymmetrically.

@param InAsymmetricOverscan - The amount of asymmetric overscan to apply, from 0.0 meaning no overscan to 1.0 meaning 100% overscan. By convention,
							 X is the left overscan, Y is the right overscan, Z is the top overscan, and W is the bottom overscan.
@param bScaleResolutionWithOverscan - Indicates that the view's resolution should be scaled with the amount of overscan, so that the original frustum remains the same resolution
@param bCropOverscan - Indicates that the view should be cropped during the final post process pass to remove the overscanned pixels
```

<a id="sym-1285295"></a>

## FMinimalViewInfo::GetOverscan

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 274 · function

```
float FMinimalViewInfo::GetOverscan() const
```

AST · строки 274–274

```
274 Возвращает Overscan
```

<a id="sym-1285296"></a>

## FMinimalViewInfo::ClearOverscan

Source/Runtime/Engine/Classes/Camera/CameraTypes.h, строка 279 · prototype

```
void FMinimalViewInfo::ClearOverscan()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318808)

Комментарий исходника

```
Removes all overscan (uniform and asymmetric) from the view info.
```

<a id="sym-1285297"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAudioFadeChangeSignature,bool,bFadeOut,float,FadeTime)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioFadeChangeSignature,bool,bFadeOut,float,FadeTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1285298"></a>

## FCameraCacheEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 60 · prototype

```
FCameraCacheEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1285299"></a>

## FCameraCacheEntry::FCameraCacheEntry

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 71 · function

```
FCameraCacheEntry::FCameraCacheEntry()
```

AST · строки 71–73

```
72 Инициализирует — : TimeStamp(0.f)
73 Пустое тело функции.
```

<a id="sym-1285300"></a>

## FTViewTarget::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 80 · prototype

```
FTViewTarget::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1285301"></a>

## FTViewTarget::GetPlayerState

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 97 · function

```
class:APlayerState * FTViewTarget::GetPlayerState() const
```

AST · строки 97–97

```
97 Возвращает PlayerState
```

<a id="sym-1285302"></a>

## FTViewTarget::SetNewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 99 · prototype

```
void FTViewTarget::SetNewTarget(AActor * NewTarget)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346344)

<a id="sym-1285303"></a>

## FTViewTarget::GetTargetPawn

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 101 · prototype

```
class:APawn * FTViewTarget::GetTargetPawn() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346345)

<a id="sym-1285304"></a>

## FTViewTarget::Equal

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 103 · prototype

```
bool FTViewTarget::Equal(const FTViewTarget & OtherTarget) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346346)

<a id="sym-1285305"></a>

## FTViewTarget::FTViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 105 · function

```
FTViewTarget::FTViewTarget()
```

AST · строки 105–108

```
106 Инициализирует — : Target(nullptr) , PlayerState(nullptr)
108 Пустое тело функции.
```

<a id="sym-1285306"></a>

## FTViewTarget::CheckViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 111 · prototype

```
void FTViewTarget::CheckViewTarget(APlayerController * OwningController)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346347)

Комментарий исходника

```
Make sure ViewTarget is valid
```

<a id="sym-1285307"></a>

## FViewTargetTransitionParams::FViewTargetTransitionParams

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 140 · function

```
FViewTargetTransitionParams::FViewTargetTransitionParams()
```

AST · строки 140–145

```
141 Инициализирует — : BlendTime(0.f) , BlendFunction(VTBlend_Cubic) , BlendExp(2.f) , bLockOutgoing(false)
145 Пустое тело функции.
```

<a id="sym-1285308"></a>

## FViewTargetTransitionParams::GetBlendAlpha

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 148 · function

```
float FViewTargetTransitionParams::GetBlendAlpha(const float & TimePct) const
```

AST · строки 148–164

```
150 Выбор ветви — switch (BlendFunction)
152   Ветка VTBlend_Linear
152     Возвращает FMath::Lerp(0.f, 1.f, TimePct)
153   Ветка VTBlend_Cubic
153     Возвращает FMath::CubicInterp(0.f, 0.f, 1.f, 0.f, TimePct)
154   Ветка VTBlend_EaseInOut
154     Возвращает FMath::InterpEaseInOut(0.f, 1.f, TimePct, BlendExp)
155   Ветка VTBlend_EaseIn
155     Возвращает FMath::Lerp(0.f, 1.f, FMath::Pow(TimePct, BlendExp))
156   Ветка VTBlend_EaseOut
156     Возвращает FMath::Lerp(0.f, 1.f, FMath::Pow(TimePct, (FMath::IsNearlyZero(BlendExp) ? 1.f : (1.f / BlendExp))))
157   Ветка VTBlend_PreBlended
158   Ветка VTBlend_MAX
159   Ветка default
160     Выходит из ближайшего цикла или switch — break;
163 Возвращает 1.f
```

<a id="sym-1285309"></a>

## APlayerCameraManager::GetLockedFOV

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 209 · function

```
float APlayerCameraManager::GetLockedFOV() const
```

AST · строки 209–209

```
209 Возвращает LockedFOV
```

<a id="sym-1285310"></a>

## APlayerCameraManager::DECLARE_EVENT

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 266 · function

```
APlayerCameraManager::DECLARE_EVENT(APlayerCameraManager,FOnBlendComplete)
```

Границы Ctags · строки 266–267

```
267 Возвращает OnBlendCompleteEvent
```

<a id="sym-1285311"></a>

## APlayerCameraManager::ForEachCameraModifier

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 293 · prototype

```
void APlayerCameraManager::ForEachCameraModifier(TFunctionRef<bool (UCameraModifier *)> Fn)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346337)

Комментарий исходника

```
Runs the given function on a local copy of the ModifierList of UCameraModifier, with the possibility of early exit
Most easily used with a lambda as follows:
ForEachCameraModifier([](UCameraModifier* Proxy) -> bool
{
    return continueLoop ? true : false;
});
```

<a id="sym-1285312"></a>

## APlayerCameraManager::SetCameraCachePOV

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 325 · prototype

```
void APlayerCameraManager::SetCameraCachePOV(const FMinimalViewInfo & InPOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346338)

Комментарий исходника

```
Sets value of CameraCachePrivate.POV
```

<a id="sym-1285313"></a>

## APlayerCameraManager::SetLastFrameCameraCachePOV

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 328 · prototype

```
void APlayerCameraManager::SetLastFrameCameraCachePOV(const FMinimalViewInfo & InPOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346339)

Комментарий исходника

```
Sets value of LastFrameCameraCachePrivate.POV
```

<a id="sym-1285314"></a>

## APlayerCameraManager::GetCameraCacheView

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 331 · prototype

```
const FMinimalViewInfo & APlayerCameraManager::GetCameraCacheView() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346340)

Комментарий исходника

```
Gets value of CameraCachePrivate.POV
```

<a id="sym-1285315"></a>

## APlayerCameraManager::GetLastFrameCameraCacheView

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 334 · prototype

```
const FMinimalViewInfo & APlayerCameraManager::GetLastFrameCameraCacheView() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346341)

Комментарий исходника

```
Gets value of LastFrameCameraCachePrivate.POV
```

<a id="sym-1285316"></a>

## APlayerCameraManager::GetCameraCacheTime

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 337 · function

```
float APlayerCameraManager::GetCameraCacheTime() const
```

AST · строки 337–337

```
337 Возвращает CameraCachePrivate.TimeStamp
```

<a id="sym-1285317"></a>

## APlayerCameraManager::GetLastFrameCameraCacheTime

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 340 · function

```
float APlayerCameraManager::GetLastFrameCameraCacheTime() const
```

AST · строки 340–340

```
340 Возвращает LastFrameCameraCachePrivate.TimeStamp
```

<a id="sym-1285318"></a>

## APlayerCameraManager::SetCameraCacheTime

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 344 · function

```
void APlayerCameraManager::SetCameraCacheTime(float InTime)
```

Выполняет присваивание CameraCachePrivate.TimeStamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–344

```
344 Записывает в CameraCachePrivate.TimeStamp значение InTime
```

<a id="sym-1285319"></a>

## APlayerCameraManager::SetLastFrameCameraCacheTime

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 347 · function

```
void APlayerCameraManager::SetLastFrameCameraCacheTime(float InTime)
```

Выполняет присваивание LastFrameCameraCachePrivate.TimeStamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в LastFrameCameraCachePrivate.TimeStamp значение InTime
```

<a id="sym-1285320"></a>

## APlayerCameraManager::GetCameraCacheLocationAndRotationForServer

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 350 · prototype

```
void APlayerCameraManager::GetCameraCacheLocationAndRotationForServer(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346342)

Комментарий исходника

```
Gets cached camera location and rotation, possibly modified to assist replication
```

<a id="sym-1285321"></a>

## APlayerCameraManager::GetLastFrameCameraCacheLocationAndRotationForServer

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 353 · prototype

```
void APlayerCameraManager::GetLastFrameCameraCacheLocationAndRotationForServer(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346343)

Комментарий исходника

```
Gets last frame's cached camera location and rotation, possibly modified to assist replication
```

<a id="sym-1285322"></a>

## APlayerCameraManager::AddCachedPPBlend

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 381 · prototype

```
void APlayerCameraManager::AddCachedPPBlend(struct FPostProcessSettings & PPSettings,float BlendWeight,EViewTargetBlendOrder BlendOrder=VTBlendOrder_Base)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346276)

Комментарий исходника

```
Adds a postprocess effect at the given weight.
```

<a id="sym-1285323"></a>

## APlayerCameraManager::GetCachedPostProcessBlends

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 384 · prototype

```
void APlayerCameraManager::GetCachedPostProcessBlends(TArray<struct FPostProcessSettings> const * & OutPPSettings,TArray<float> const * & OutBlendWeights) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346278)

Комментарий исходника

```
Returns active post process info.
```

<a id="sym-1285324"></a>

## APlayerCameraManager::GetCachedPostProcessBlends

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 387 · prototype

```
void APlayerCameraManager::GetCachedPostProcessBlends(TArray<struct FPostProcessSettings> const * & OutPPSettings,TArray<float> const * & OutBlendWeights,TArray<EViewTargetBlendOrder> const * & OutBlendOrders) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346279)

Комментарий исходника

```
Returns active post process info.
```

<a id="sym-1285325"></a>

## APlayerCameraManager::ClearCachedPPBlends

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 391 · prototype

```
void APlayerCameraManager::ClearCachedPPBlends()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346277)

Комментарий исходника

```
Removes all postprocess effects.
```

<a id="sym-1285326"></a>

## APlayerCameraManager::PhotographyCameraModify

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 507 · prototype

```
void APlayerCameraManager::PhotographyCameraModify(const FVector NewCameraLocation,const FVector PreviousCameraLocation,const FVector OriginalCameraLocation,FVector & ResultCameraLocation)
```

Явное объявление · строки 507–507

```
507 Событие APlayerCameraManager::PhotographyCameraModify допускает переопределение в Blueprint. Нативная точка реализации — PhotographyCameraModify_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1347.md#sym-1346262)

<a id="sym-1285327"></a>

## APlayerCameraManager::OnPhotographySessionStart

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 514 · prototype

```
void APlayerCameraManager::OnPhotographySessionStart()
```

Явное объявление · строки 514–514

```
514 Событие APlayerCameraManager::OnPhotographySessionStart допускает переопределение в Blueprint. Нативная точка реализации — OnPhotographySessionStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1347.md#sym-1346263)

<a id="sym-1285328"></a>

## APlayerCameraManager::OnPhotographySessionEnd

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 521 · prototype

```
void APlayerCameraManager::OnPhotographySessionEnd()
```

Явное объявление · строки 521–521

```
521 Событие APlayerCameraManager::OnPhotographySessionEnd допускает переопределение в Blueprint. Нативная точка реализации — OnPhotographySessionEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1347.md#sym-1346264)

<a id="sym-1285329"></a>

## APlayerCameraManager::OnPhotographyMultiPartCaptureStart

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 531 · prototype

```
void APlayerCameraManager::OnPhotographyMultiPartCaptureStart()
```

Явное объявление · строки 531–531

```
531 Событие APlayerCameraManager::OnPhotographyMultiPartCaptureStart допускает переопределение в Blueprint. Нативная точка реализации — OnPhotographyMultiPartCaptureStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1347.md#sym-1346265)

<a id="sym-1285330"></a>

## APlayerCameraManager::OnPhotographyMultiPartCaptureEnd

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 540 · prototype

```
void APlayerCameraManager::OnPhotographyMultiPartCaptureEnd()
```

Явное объявление · строки 540–540

```
540 Событие APlayerCameraManager::OnPhotographyMultiPartCaptureEnd допускает переопределение в Blueprint. Нативная точка реализации — OnPhotographyMultiPartCaptureEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1347.md#sym-1346266)

<a id="sym-1285331"></a>

## APlayerCameraManager::BlueprintUpdateCamera

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 548 · prototype

```
bool APlayerCameraManager::BlueprintUpdateCamera(AActor * CameraTarget,FVector & NewCameraLocation,FRotator & NewCameraRotation,float & NewCameraFOV)
```

Явное объявление · строки 548–548

```
548 Объявляет событие APlayerCameraManager::BlueprintUpdateCamera для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285332"></a>

## APlayerCameraManager::GetOwningPlayerController

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 552 · prototype

```
APlayerController * APlayerCameraManager::GetOwningPlayerController() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346267)

Комментарий исходника

```
Returns the PlayerController that owns this camera.
```

<a id="sym-1285333"></a>

## APlayerCameraManager::AssignViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 554 · prototype

```
void APlayerCameraManager::AssignViewTarget(AActor * NewTarget,FTViewTarget & VT,struct FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346270)

<a id="sym-1285334"></a>

## APlayerCameraManager::GetViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 559 · prototype

```
AActor * APlayerCameraManager::GetViewTarget() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346271)

Комментарий исходника

```
Returns the current ViewTarget.
```

<a id="sym-1285335"></a>

## APlayerCameraManager::GetViewTargetPawn

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 562 · prototype

```
class:APawn * APlayerCameraManager::GetViewTargetPawn() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346272)

Комментарий исходника

```
Returns the ViewTarget if it is an APawn, or nullptr otherwise
```

<a id="sym-1285336"></a>

## APlayerCameraManager::ShouldTickIfViewportsOnly

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 565 · prototype

```
bool APlayerCameraManager::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346273)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1285337"></a>

## APlayerCameraManager::PostInitializeComponents

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 566 · prototype

```
void APlayerCameraManager::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346290)

<a id="sym-1285338"></a>

## APlayerCameraManager::EndPlay

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 567 · prototype

```
void APlayerCameraManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346291)

<a id="sym-1285339"></a>

## APlayerCameraManager::Destroyed

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 568 · prototype

```
void APlayerCameraManager::Destroyed()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346292)

<a id="sym-1285340"></a>

## APlayerCameraManager::DisplayDebug

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 569 · prototype

```
void APlayerCameraManager::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346318)

<a id="sym-1285341"></a>

## APlayerCameraManager::ApplyWorldOffset

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 570 · prototype

```
void APlayerCameraManager::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346319)

<a id="sym-1285342"></a>

## APlayerCameraManager::GetPreferredRemoteServer

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 572 · prototype

```
FRemoteServerId APlayerCameraManager::GetPreferredRemoteServer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346293)

<a id="sym-1285343"></a>

## APlayerCameraManager::PlayWorldCameraShake

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 585 · prototype

```
void APlayerCameraManager::PlayWorldCameraShake(UWorld * InWorld,TSubclassOf<UCameraShakeBase> Shake,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff,bool bOrientShakeTowardsEpicenter=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346333)

Комментарий исходника

```
Static.  Plays an in-world camera shake that affects all nearby players, with radial distance-based attenuation.
@param InWorld - World context.
@param Shake - Camera shake asset to use.
@param Epicenter - Location to place the effect in world space
@param InnerRadius - Cameras inside this radius get the full intensity shake.
@param OuterRadius - Cameras outside this radius are not affected.
@param Falloff - Exponent that describes the shake intensity falloff curve between InnerRadius and OuterRadius. 1.0 is linear.
@param bOrientShakeTowardsEpicenter - Changes the rotation of shake to point towards epicenter instead of forward. Useful for things like directional hits.
```

<a id="sym-1285344"></a>

## APlayerCameraManager::CalcRadialShakeScale

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 592 · prototype

```
float APlayerCameraManager::CalcRadialShakeScale(class APlayerCameraManager * Cam,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346332)

Комментарий исходника

```
Internal. Calculates shake scale for a particular camera.
@return Returns the intensity scalar in the range [0..1] for a shake originating at Epicenter.
```

<a id="sym-1285345"></a>

## APlayerCameraManager::UpdateCamera

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 612 · prototype

```
void APlayerCameraManager::UpdateCamera(float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346306)

Комментарий исходника

```
Performs per-tick camera update. Called once per tick after all other actors have been ticked.
Non-local players replicate the POV if bUseClientSideCameraUpdates is true.
```

<a id="sym-1285346"></a>

## APlayerCameraManager::UpdateCameraPhotographyOnly

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 617 · prototype

```
void APlayerCameraManager::UpdateCameraPhotographyOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346309)

Комментарий исходника

```
Performs a photography camera tick even when the camera wouldn't normally be ticking.
```

<a id="sym-1285347"></a>

## APlayerCameraManager::AddNewCameraModifier

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 625 · prototype

```
UCameraModifier * APlayerCameraManager::AddNewCameraModifier(TSubclassOf<UCameraModifier> ModifierClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346285)

Комментарий исходника

```
Creates and initializes a new camera modifier of the specified class. 
@param ModifierClass - The class of camera modifier to create.
@return Returns the newly created camera modifier.
```

<a id="sym-1285348"></a>

## APlayerCameraManager::FindCameraModifierByClass

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 632 · prototype

```
UCameraModifier * APlayerCameraManager::FindCameraModifierByClass(TSubclassOf<UCameraModifier> ModifierClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346286)

Комментарий исходника

```
Returns camera modifier for this camera of the given class, if it exists. 
Exact class match only. If there are multiple modifiers of the same class, the first one is returned.
```

<a id="sym-1285349"></a>

## APlayerCameraManager::RemoveCameraModifier

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 639 · prototype

```
bool APlayerCameraManager::RemoveCameraModifier(UCameraModifier * ModifierToRemove)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346289)

Комментарий исходника

```
Removes the given camera modifier from this camera (if it's on the camera in the first place) and discards it. 
@return True if successfully removed, false otherwise.
```

<a id="sym-1285350"></a>

## APlayerCameraManager::AddCameraModifierToList

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 643 · prototype

```
bool APlayerCameraManager::AddCameraModifierToList(UCameraModifier * NewModifier)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346287)

Комментарий исходника

```
Internal. Places the given modifier in the ModifierList at the appropriate priority.
```

<a id="sym-1285351"></a>

## APlayerCameraManager::CleanUpAnimCamera

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 645 · prototype

```
void APlayerCameraManager::CleanUpAnimCamera(const bool bDestroy)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346288)

<a id="sym-1285352"></a>

## APlayerCameraManager::ApplyCameraModifiers

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 653 · prototype

```
void APlayerCameraManager::ApplyCameraModifiers(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346274)

Комментарий исходника

```
Applies the current set of camera modifiers to the given camera POV.
@param	DeltaTime	Time in seconds since last update
@param	InOutPOV	Point of View
```

<a id="sym-1285353"></a>

## APlayerCameraManager::InitializeFor

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 659 · prototype

```
void APlayerCameraManager::InitializeFor(class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346294)

Комментарий исходника

```
Initialize this PlayerCameraManager for the given associated PlayerController.
@param PC	PlayerController associated with this Camera.
```

<a id="sym-1285354"></a>

## APlayerCameraManager::GetFOVAngle

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 663 · prototype

```
float APlayerCameraManager::GetFOVAngle() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346295)

Комментарий исходника

```
Returns the camera's current full FOV angle, in degrees.
```

<a id="sym-1285355"></a>

## APlayerCameraManager::SetFOV

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 669 · prototype

```
void APlayerCameraManager::SetFOV(float NewFOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346296)

Комментарий исходника

```
Locks the FOV to the given value.  Unlock with UnlockFOV.
@param NewFOV - New full FOV angle to use, in degrees.
```

<a id="sym-1285356"></a>

## APlayerCameraManager::UnlockFOV

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 672 · prototype

```
void APlayerCameraManager::UnlockFOV()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346297)

Комментарий исходника

```
Unlocks the FOV.
```

<a id="sym-1285357"></a>

## APlayerCameraManager::IsOrthographic

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 675 · prototype

```
bool APlayerCameraManager::IsOrthographic() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346298)

Комментарий исходника

```
Returns true if this camera is using an orthographic perspective.
```

<a id="sym-1285358"></a>

## APlayerCameraManager::GetOrthoWidth

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 678 · prototype

```
float APlayerCameraManager::GetOrthoWidth() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346299)

Комментарий исходника

```
Returns the current orthographic width for the camera.
```

<a id="sym-1285359"></a>

## APlayerCameraManager::SetOrthoWidth

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 685 · prototype

```
void APlayerCameraManager::SetOrthoWidth(float OrthoWidth)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346300)

Комментарий исходника

```
Sets and locks the current orthographic width for the camera. Unlock with UnlockOrthoWidth. 
Only used if IsOrthographic returns true.
@param OrthoWidth - New orthographic width.
```

<a id="sym-1285360"></a>

## APlayerCameraManager::UnlockOrthoWidth

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 688 · prototype

```
void APlayerCameraManager::UnlockOrthoWidth()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346301)

Комментарий исходника

```
Unlocks OrthoWidth value
```

<a id="sym-1285361"></a>

## APlayerCameraManager::GetCameraViewPoint

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 697 · prototype

```
void APlayerCameraManager::GetCameraViewPoint(FVector & OutCamLoc,FRotator & OutCamRot) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346302)

Комментарий исходника

```
Primary function to retrieve Camera's actual view point.
Consider calling PlayerController::GetPlayerViewPoint() instead.

@param	OutCamLoc	Returned camera location
@param	OutCamRot	Returned camera rotation
```

<a id="sym-1285362"></a>

## APlayerCameraManager::GetCameraRotation

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 701 · prototype

```
FRotator APlayerCameraManager::GetCameraRotation() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346303)

Комментарий исходника

```
Returns camera's current rotation.
```

<a id="sym-1285363"></a>

## APlayerCameraManager::GetCameraLocation

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 705 · prototype

```
FVector APlayerCameraManager::GetCameraLocation() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346304)

Комментарий исходника

```
Returns camera's current location.
```

<a id="sym-1285364"></a>

## APlayerCameraManager::SetDesiredColorScale

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 712 · prototype

```
void APlayerCameraManager::SetDesiredColorScale(FVector NewColorScale,float InterpTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346305)

Комментарий исходника

```
Sets the new desired color scale, enables color scaling, and enables color scale interpolation. 
@param NewColorScale - new color scale to use
@param InterpTime - duration of the interpolation from old to new, in seconds.
```

<a id="sym-1285365"></a>

## APlayerCameraManager::DoUpdateCamera

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 716 · prototype

```
void APlayerCameraManager::DoUpdateCamera(float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346308)

Комментарий исходника

```
Internal function conditionally called from UpdateCamera to do the actual work of updating the camera.
```

<a id="sym-1285366"></a>

## APlayerCameraManager::UpdatePhotographyCamera

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 719 · prototype

```
bool APlayerCameraManager::UpdatePhotographyCamera(FMinimalViewInfo & NewPOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346311)

Комментарий исходника

```
Updates the photography camera. Return true if a cut occurred
```

<a id="sym-1285367"></a>

## APlayerCameraManager::UpdatePhotographyPostProcessing

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 723 · prototype

```
void APlayerCameraManager::UpdatePhotographyPostProcessing(FPostProcessSettings & InOutPostProcessing)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346310)

Комментарий исходника

```
Allows the photography system to override postprocessing
```

<a id="sym-1285368"></a>

## APlayerCameraManager::AllowPhotographyMode

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 727 · prototype

```
bool APlayerCameraManager::AllowPhotographyMode() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346307)

Комментарий исходника

```
Whether or not we allow photography mode
```

<a id="sym-1285369"></a>

## APlayerCameraManager::ApplyAudioFade

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 729 · prototype

```
void APlayerCameraManager::ApplyAudioFade()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346283)

Комментарий исходника

```
Internal. Applies appropriate audio fading to the audio system.
```

<a id="sym-1285370"></a>

## APlayerCameraManager::StopAudioFade

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 730 · prototype

```
void APlayerCameraManager::StopAudioFade()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346284)

<a id="sym-1285371"></a>

## APlayerCameraManager::BlendViewTargets

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 739 · prototype

```
FPOV APlayerCameraManager::BlendViewTargets(const FTViewTarget & A,const FTViewTarget & B,float Alpha)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346312)

Комментарий исходника

```
Internal helper to blend two viewtargets.

@param	A		Source view target
@param	B		destination view target
@param	Alpha	% of blend from A to B.
```

<a id="sym-1285372"></a>

## APlayerCameraManager::FillCameraCache

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 743 · prototype

```
void APlayerCameraManager::FillCameraCache(const FMinimalViewInfo & NewInfo)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346313)

Комментарий исходника

```
Caches given final POV info for efficient access from other game code.
```

<a id="sym-1285373"></a>

## APlayerCameraManager::UpdateViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 751 · prototype

```
void APlayerCameraManager::UpdateViewTarget(FTViewTarget & OutVT,float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346281)

Комментарий исходника

```
Calculates an updated POV for the given viewtarget.
@param	OutVT		ViewTarget to update.
@param	DeltaTime	Delta Time since last camera update (in seconds).
```

<a id="sym-1285374"></a>

## APlayerCameraManager::UpdateCameraLensEffects

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 754 · prototype

```
void APlayerCameraManager::UpdateCameraLensEffects(const FTViewTarget & OutVT)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346282)

Комментарий исходника

```
Update any attached camera lens effects *
```

<a id="sym-1285375"></a>

## APlayerCameraManager::SetViewTarget

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 762 · prototype

```
void APlayerCameraManager::SetViewTarget(class AActor * NewViewTarget,FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346269)

Комментарий исходника

```
Sets a new ViewTarget.
@param NewViewTarget - New viewtarget actor.
@param TransitionParams - Optional parameters to define the interpolation from the old viewtarget to the new. Transition will be instant by default.
```

<a id="sym-1285376"></a>

## APlayerCameraManager::ProcessViewRotation

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 771 · prototype

```
void APlayerCameraManager::ProcessViewRotation(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346314)

Комментарий исходника

```
Called to give PlayerCameraManager a chance to adjust view rotation updates before they are applied. 
e.g. The base implementation enforces view rotation limits using LimitViewPitch, et al. 
@param DeltaTime - Frame time in seconds.
@param OutViewRotation - In/out. The view rotation to modify.
@param OutDeltaRot - In/out. How much the rotation changed this frame.
```

<a id="sym-1285377"></a>

## APlayerCameraManager::FindGenericCameraLensEffect

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 778 · prototype

```
TScriptInterface<class ICameraLensEffectInterface> APlayerCameraManager::FindGenericCameraLensEffect(TSubclassOf<AActor> LensEffectEmitterClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346320)

Комментарий исходника

```
Returns first instance of a lens effect of the given class.
```

<a id="sym-1285378"></a>

## APlayerCameraManager::AddGenericCameraLensEffect

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 786 · prototype

```
TScriptInterface<class ICameraLensEffectInterface> APlayerCameraManager::AddGenericCameraLensEffect(TSubclassOf<AActor> LensEffectEmitterClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346321)

Комментарий исходника

```
Creates a camera lens effect of the given class on this camera. 
@param LensEffectEmitterClass - Class of lens effect emitter to create.
@return Returns the new emitter actor.
```

<a id="sym-1285379"></a>

## APlayerCameraManager::RemoveGenericCameraLensEffect

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 793 · prototype

```
void APlayerCameraManager::RemoveGenericCameraLensEffect(TScriptInterface<class ICameraLensEffectInterface> Emitter)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346322)

Комментарий исходника

```
Removes the given lens effect from the camera. 
@param Emitter - the emitter actor to remove from the camera
```

<a id="sym-1285380"></a>

## APlayerCameraManager::ClearCameraLensEffects

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 797 · prototype

```
void APlayerCameraManager::ClearCameraLensEffects()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346323)

Комментарий исходника

```
Removes all camera lens effects.
```

<a id="sym-1285381"></a>

## APlayerCameraManager::StartCameraShake

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 811 · prototype

```
UCameraShakeBase * APlayerCameraManager::StartCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346324)

Комментарий исходника

```
Plays a camera shake on this camera.
@param Shake - The class of camera shake to play.
@param Scale - Scalar defining how "intense" to play the shake. 1.0 is normal (as authored).
@param PlaySpace - Which coordinate system to play the shake in (affects oscillations and camera anims)
@param UserPlaySpaceRot - Coordinate system to play shake when PlaySpace == CAPS_UserDefined.
```

<a id="sym-1285382"></a>

## APlayerCameraManager::StartCameraShakeFromSource

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 822 · prototype

```
UCameraShakeBase * APlayerCameraManager::StartCameraShakeFromSource(TSubclassOf<UCameraShakeBase> ShakeClass,UCameraShakeSourceComponent * SourceComponent,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346325)

Комментарий исходника

```
Plays a camera shake on this camera.
@param Shake - The class of camera shake to play.
@param SourceComponent - The source from which the camera shake originates.
@param Scale - Applies an additional constant scale on top of the dynamic scale computed with the distance to the source
@param PlaySpace - Which coordinate system to play the shake in (affects oscillations and camera anims)
@param UserPlaySpaceRot - Coordinate system to play shake when PlaySpace == CAPS_UserDefined.
```

<a id="sym-1285383"></a>

## APlayerCameraManager::StopCameraShake

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 826 · prototype

```
void APlayerCameraManager::StopCameraShake(UCameraShakeBase * ShakeInstance,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346327)

Комментарий исходника

```
Immediately stops the given shake instance and invalidates it.
```

<a id="sym-1285384"></a>

## APlayerCameraManager::StopAllInstancesOfCameraShake

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 830 · prototype

```
void APlayerCameraManager::StopAllInstancesOfCameraShake(TSubclassOf<UCameraShakeBase> Shake,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346328)

Комментарий исходника

```
Stops playing all shakes of the given class.
```

<a id="sym-1285385"></a>

## APlayerCameraManager::StopAllCameraShakes

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 834 · prototype

```
void APlayerCameraManager::StopAllCameraShakes(bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346329)

Комментарий исходника

```
Stops all active camera shakes on this camera.
```

<a id="sym-1285386"></a>

## APlayerCameraManager::StopAllInstancesOfCameraShakeFromSource

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 838 · prototype

```
void APlayerCameraManager::StopAllInstancesOfCameraShakeFromSource(TSubclassOf<UCameraShakeBase> Shake,UCameraShakeSourceComponent * SourceComponent,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346330)

Комментарий исходника

```
Stops playing all shakes of the given class originating from the given source.
```

<a id="sym-1285387"></a>

## APlayerCameraManager::StopAllCameraShakesFromSource

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 842 · prototype

```
void APlayerCameraManager::StopAllCameraShakesFromSource(UCameraShakeSourceComponent * SourceComponent,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346331)

Комментарий исходника

```
Stops playing all shakes originating from the given source.
```

<a id="sym-1285388"></a>

## APlayerCameraManager::StartCameraShake

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 849 · prototype

```
UCameraShakeBase * APlayerCameraManager::StartCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,const FAddCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346326)

Комментарий исходника

```
Plays a camera shake on this camera.
@param Shake - The class of camera shake to play.
@param Params - The parameters to pass to the camera shake camera modifier.
```

<a id="sym-1285389"></a>

## APlayerCameraManager::StartCameraFade

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 865 · prototype

```
void APlayerCameraManager::StartCameraFade(float FromAlpha,float ToAlpha,float Duration,FLinearColor Color,bool bShouldFadeAudio=false,bool bHoldWhenFinished=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346334)

Комментарий исходника

```
Does a camera fade to/from a solid color.  Animates automatically.
@param FromAlpha - Alpha at which to begin the fade. Range [0..1], where 0 is fully transparent and 1 is fully opaque solid color.
@param ToAlpha - Alpha at which to finish the fade.
@param Duration - How long the fade should take, in seconds.
@param Color - Color to fade to/from.
@param bShouldFadeAudio - True to fade audio volume along with the alpha of the solid color.
@param bHoldWhenFinished - True for fade to hold at the ToAlpha until explicitly stopped (e.g. with StopCameraFade)
```

<a id="sym-1285390"></a>

## APlayerCameraManager::StopCameraFade

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 871 · prototype

```
void APlayerCameraManager::StopCameraFade()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346335)

Комментарий исходника

```
Stops camera fading.
```

<a id="sym-1285391"></a>

## APlayerCameraManager::SetManualCameraFade

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 878 · prototype

```
void APlayerCameraManager::SetManualCameraFade(float InFadeAmount,FLinearColor Color,bool bInFadeAudio)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346336)

Комментарий исходника

```
Turns on camera fading at the given opacity. Does not auto-animate, allowing user to animate themselves.
Call StopCameraFade to turn fading back off.
```

<a id="sym-1285392"></a>

## APlayerCameraManager::SetGameCameraCutThisFrame

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 883 · function

```
void APlayerCameraManager::SetGameCameraCutThisFrame()
```

Выполняет присваивание bGameCameraCutThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 883–883

```
883 Записывает в bGameCameraCutThisFrame значение true
```

<a id="sym-1285393"></a>

## APlayerCameraManager::LimitViewPitch

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 892 · prototype

```
void APlayerCameraManager::LimitViewPitch(FRotator & ViewRotation,float InViewPitchMin,float InViewPitchMax)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346315)

Комментарий исходника

```
Limit the player's view pitch. 
@param ViewRotation - ViewRotation to modify. Both input and output.
@param InViewPitchMin - Minimum view pitch, in degrees.
@param InViewPitchMax - Maximum view pitch, in degrees.
```

<a id="sym-1285394"></a>

## APlayerCameraManager::LimitViewRoll

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 900 · prototype

```
void APlayerCameraManager::LimitViewRoll(FRotator & ViewRotation,float InViewRollMin,float InViewRollMax)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346316)

Комментарий исходника

```
Limit the player's view roll. 
@param ViewRotation - ViewRotation to modify. Both input and output.
@param InViewRollMin - Minimum view roll, in degrees.
@param InViewRollMax - Maximum view roll, in degrees.
```

<a id="sym-1285395"></a>

## APlayerCameraManager::LimitViewYaw

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 908 · prototype

```
void APlayerCameraManager::LimitViewYaw(FRotator & ViewRotation,float InViewYawMin,float InViewYawMax)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346317)

Комментарий исходника

```
Limit the player's view yaw. 
@param ViewRotation - ViewRotation to modify. Both input and output.
@param InViewYawMin - Minimum view yaw, in degrees.
@param InViewYawMax - Maximum view yaw, in degrees.
```

<a id="sym-1285396"></a>

## APlayerCameraManager::UpdateViewTargetInternal

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 919 · prototype

```
void APlayerCameraManager::UpdateViewTargetInternal(FTViewTarget & OutVT,float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346280)

Комментарий исходника

```
Does the actual work to UpdateViewTarget. This is called from UpdateViewTarget under normal 
circumstances (target is not a camera actor and no debug cameras are active)
Provides a way for subclasses to override behavior without copy-pasting the special case code.

@param	OutVT		ViewTarget to use.
@param	DeltaTime	Delta Time since last camera update (in seconds).
```

<a id="sym-1285397"></a>

## APlayerCameraManager::SwapPendingViewTargetWhenUsingClientSideCameraUpdates

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 923 · prototype

```
void APlayerCameraManager::SwapPendingViewTargetWhenUsingClientSideCameraUpdates()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346268)

Комментарий исходника

```
ClientSide camera updates prevents DoUpdateCamera from swapping PendingViewTarget in when the blend is complete, just use a timer to swap
```

<a id="sym-1285398"></a>

## APlayerCameraManager::GetActorRotation

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 929 · function

```
FRotator APlayerCameraManager::GetActorRotation() const
```

Возвращает результат Super::GetActorRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–929

```
929 Возвращает Super::GetActorRotation()
```

<a id="sym-1285399"></a>

## APlayerCameraManager::GetActorLocation

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 932 · function

```
FVector APlayerCameraManager::GetActorLocation() const
```

Возвращает результат Super::GetActorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–932

```
932 Возвращает Super::GetActorLocation()
```

<a id="sym-1285400"></a>

## APlayerCameraManager::GetTransformComponent

Source/Runtime/Engine/Classes/Camera/PlayerCameraManager.h, строка 936 · function

```
class:USceneComponent * APlayerCameraManager::GetTransformComponent() const
```

AST · строки 936–936

```
936 Возвращает TransformComponent
```

<a id="sym-1285401"></a>

## UCommandlet::Main

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 103 · function

```
int32 UCommandlet::Main(const FString & Params)
```

AST · строки 103–103

```
103 Возвращает 0
```

<a id="sym-1285402"></a>

## UCommandlet::ParseCommandLine

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 115 · function

```
void UCommandlet::ParseCommandLine(const TCHAR * CmdLine,TArray<FString> & Tokens,TArray<FString> & Switches)
```

AST · строки 115–129

```
117 Объявляет — FString NextToken;
118 Цикл с условием — while ( FParse::Token(CmdLine, NextToken, false) )
120   Если ( **NextToken == TCHAR('-') )
122     Вызывает Switches.Add(NextToken.Mid(1))
124   Иначе
126     Вызывает Tokens.Add(MoveTemp(NextToken))
```

<a id="sym-1285403"></a>

## UCommandlet::ParseCommandLine

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 142 · function

```
void UCommandlet::ParseCommandLine(const TCHAR * CmdLine,TArray<FString> & Tokens,TArray<FString> & Switches,TMap<FString,FString> & Params)
```

AST · строки 142–161

```
145 Вызывает ParseCommandLine(CmdLine, Tokens, Switches)
147 Цикл — for (int32 SwitchIdx = Switches.Num() - 1; SwitchIdx >= 0; --SwitchIdx)
149   Объявляет — FString& Switch = Switches[SwitchIdx];
150   Объявляет — TArray<FString> SplitSwitch;
154   Объявляет — int32 AssignmentIndex = 0;
155   Если (Switch.FindChar(TEXT('='), AssignmentIndex))
157     Вызывает Params.Add(Switch.Left(AssignmentIndex), Switch.RightChop(AssignmentIndex+1).TrimQuotes())
158     Вызывает Switches.RemoveAt(SwitchIdx)
```

<a id="sym-1285404"></a>

## UCommandlet::ApplyCommandLineSwitches

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 171 · prototype

```
bool UCommandlet::ApplyCommandLineSwitches(UObject * Object,const TArray<FString> & Switches)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319707)

Комментарий исходника

```
Apply the switched to internal values if they exists.

@param	Switches	The switches to apply to internal properties.

@return	True if all values were properly applied.
```

<a id="sym-1285405"></a>

## UCommandlet::CreateCustomEngine

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 179 · function

```
void UCommandlet::CreateCustomEngine(const FString & Params)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1285406"></a>

## CommandletHelpers::TickEngine

Source/Runtime/Engine/Classes/Commandlets/Commandlet.h, строка 189 · prototype

```
void CommandletHelpers::TickEngine(class UWorld * InWorld=nullptr,double InDeltaTime=0.0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319709)

Комментарий исходника

```
Simulate an engine frame tick.
Can be used by commandlets to tick various subsystems. If running with -AllowCommandletRendering, this will
also tick rendering for the provided world scene(s).
```

<a id="sym-1285407"></a>

## UPluginCommandlet::Main

Source/Runtime/Engine/Classes/Commandlets/PluginCommandlet.h, строка 22 · prototype

```
int32 UPluginCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319717)

<a id="sym-1285408"></a>

## USmokeTestCommandlet::Main

Source/Runtime/Engine/Classes/Commandlets/SmokeTestCommandlet.h, строка 17 · prototype

```
int32 USmokeTestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319720)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1285409"></a>

## FRegisterComponentContext::FRegisterComponentContext

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 50 · prototype

```
FRegisterComponentContext::FRegisterComponentContext(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319783)

<a id="sym-1285410"></a>

## FRegisterComponentContext::~FRegisterComponentContext

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 51 · prototype

```
FRegisterComponentContext::~FRegisterComponentContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319784)

<a id="sym-1285411"></a>

## FRegisterComponentContext::IsInitialized

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 53 · function

```
bool FRegisterComponentContext::IsInitialized() const
```

Результат определяет оператор != для левого операнда World и правого операнда nullptr.

AST · строки 53–56

```
55 Возвращает World != nullptr
```

<a id="sym-1285412"></a>

## FRegisterComponentContext::Initialize

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 57 · function

```
void FRegisterComponentContext::Initialize(UWorld * InWorld)
```

AST · строки 57–61

```
59 Вызывает checkf(!IsInitialized(), TEXT("Context is already initialized"))
60 Записывает в World значение InWorld
```

<a id="sym-1285413"></a>

## FRegisterComponentContext::SetIncrementalUpdateTimeout

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 63 · prototype

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateTimeout(const UE::FTimeout & InTimeout)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319788)

<a id="sym-1285414"></a>

## FRegisterComponentContext::SetIncrementalUpdateAddPrimitiveBatchSize

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 64 · prototype

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateAddPrimitiveBatchSize(int32 Value)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319789)

<a id="sym-1285415"></a>

## FRegisterComponentContext::SetIncrementalUpdateNumComponentsToUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 65 · prototype

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateNumComponentsToUpdate(int32 Value)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319790)

<a id="sym-1285416"></a>

## FRegisterComponentContext::GetIncrementalUpdateTimeout

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 67 · function

```
const UE::FTimeout & FRegisterComponentContext::GetIncrementalUpdateTimeout() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Timeout
```

<a id="sym-1285417"></a>

## FRegisterComponentContext::GetIncrementalUpdateAddPrimitiveBatchSize

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 68 · function

```
int32 FRegisterComponentContext::GetIncrementalUpdateAddPrimitiveBatchSize() const
```

AST · строки 68–68

```
68 Возвращает IncrementalUpdateAddPrimitiveBatchSize
```

<a id="sym-1285418"></a>

## FRegisterComponentContext::GetIncrementalUpdateNumComponentsToUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 69 · function

```
int32 FRegisterComponentContext::GetIncrementalUpdateNumComponentsToUpdate() const
```

AST · строки 69–69

```
69 Возвращает IncrementalUpdateNumComponentsToUpdate
```

<a id="sym-1285419"></a>

## FRegisterComponentContext::AddPrimitive

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 71 · prototype

```
void FRegisterComponentContext::AddPrimitive(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319785)

<a id="sym-1285420"></a>

## FRegisterComponentContext::AddSendRenderDynamicData

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 72 · prototype

```
void FRegisterComponentContext::AddSendRenderDynamicData(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319786)

<a id="sym-1285421"></a>

## FRegisterComponentContext::SendRenderDynamicData

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 74 · prototype

```
void FRegisterComponentContext::SendRenderDynamicData(FRegisterComponentContext * Context,UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319787)

<a id="sym-1285422"></a>

## FRegisterComponentContext::Count

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 77 · function

```
int32 FRegisterComponentContext::Count() const
```

Возвращает результат AddPrimitiveBatches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает AddPrimitiveBatches.Num()
```

<a id="sym-1285423"></a>

## FRegisterComponentContext::SetAsyncRegisterLevelContext

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 80 · prototype

```
FRegisterComponentContext & FRegisterComponentContext::SetAsyncRegisterLevelContext(struct FAsyncRegisterLevelContext * Value)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319791)

<a id="sym-1285424"></a>

## FRegisterComponentContext::Process

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 82 · prototype

```
void FRegisterComponentContext::Process()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319793)

<a id="sym-1285425"></a>

## FRegisterComponentContext::OnIncrementalRegisterComponentsDone

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 85 · prototype

```
bool FRegisterComponentContext::OnIncrementalRegisterComponentsDone()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319792)

<a id="sym-1285426"></a>

## operator |

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 115 · function

```
EUpdateTransformFlags operator |(EUpdateTransformFlags Left,EUpdateTransformFlags Right)
```

AST · строки 115–118

```
117 Возвращает static_cast<EUpdateTransformFlags> ( static_cast<int32> (Left) | static_cast<int32> (Right) )
```

<a id="sym-1285427"></a>

## operator &

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 120 · function

```
EUpdateTransformFlags operator &(EUpdateTransformFlags Left,EUpdateTransformFlags Right)
```

AST · строки 120–123

```
122 Возвращает static_cast<EUpdateTransformFlags> (static_cast<int32> (Left) & static_cast<int32> (Right))
```

<a id="sym-1285428"></a>

## operator !

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 125 · function

```
bool operator !(EUpdateTransformFlags Value)
```

Результат определяет оператор == для левого операнда Value и правого операнда EUpdateTransformFlags::None.

AST · строки 125–128

```
127 Возвращает Value == EUpdateTransformFlags::None
```

<a id="sym-1285429"></a>

## operator ~

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 130 · function

```
EUpdateTransformFlags operator ~(EUpdateTransformFlags Value)
```

AST · строки 130–133

```
132 Возвращает static_cast<EUpdateTransformFlags>(~static_cast<int32>(Value))
```

<a id="sym-1285430"></a>

## SkipPhysicsToEnum

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 136 · function

```
EUpdateTransformFlags SkipPhysicsToEnum(bool bSkipPhysics)
```

Выбирает возвращаемое выражение по условию bSkipPhysics. При истинном условии вычисляется EUpdateTransformFlags::SkipPhysicsUpdate, при ложном — EUpdateTransformFlags::None.

AST · строки 136–136

```
136 Возвращает bSkipPhysics ? EUpdateTransformFlags::SkipPhysicsUpdate : EUpdateTransformFlags::None
```

<a id="sym-1285431"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 139 · prototype

```
void UpdateAllPrimitiveSceneInfosForSingleComponent(UActorComponent * InComponent,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfosForBatching=nullptr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319795)

<a id="sym-1285432"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponentInterface

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 140 · prototype

```
void UpdateAllPrimitiveSceneInfosForSingleComponentInterface(IPrimitiveComponent * InComponent,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfosForBatching=nullptr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319797)

<a id="sym-1285433"></a>

## UpdateAllPrimitiveSceneInfosForScenes

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 141 · prototype

```
void UpdateAllPrimitiveSceneInfosForScenes(TSet<FSceneInterface * > ScenesToUpdateAllPrimitiveSceneInfos)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319799)

<a id="sym-1285434"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 145 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorComponentActivatedSignature,UActorComponent,OnComponentActivated,UActorComponent *,Component,bool,bReset)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1285435"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 146 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FActorComponentDeactivateSignature,UActorComponent,OnComponentDeactivated,UActorComponent *,Component)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1285436"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 148 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FActorComponentGlobalCreatePhysicsSignature,UActorComponent *)
```

Явное объявление · строки 148–148

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorComponentGlobalCreatePhysicsSignature,UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1285437"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 149 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FActorComponentGlobalDestroyPhysicsSignature,UActorComponent *)
```

Явное объявление · строки 149–149

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorComponentGlobalDestroyPhysicsSignature,UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1285438"></a>

## UActorComponent::UActorComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 173 · prototype

```
UActorComponent::UActorComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1320.md#sym-1319810)

Комментарий исходника

```
Default UObject constructor that takes an optional ObjectInitializer.
```

<a id="sym-1285439"></a>

## UActorComponent::GetUCSSerializationIndex

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 435 · function

```
int32 UActorComponent::GetUCSSerializationIndex() const
```

AST · строки 435–445

```
437 Ветка препроцессора — #if WITH_EDITORONLY_DATA
438   Если (bNeedsUCSSerializationIndexEvaluted)
440     Вызывает const_cast<UActorComponent*>(this)->DetermineUCSSerializationIndexForLegacyComponent()
444 Возвращает UCSSerializationIndex
```

<a id="sym-1285440"></a>

## UActorComponent::DetermineUCSSerializationIndexForLegacyComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 449 · prototype

```
void UActorComponent::DetermineUCSSerializationIndexForLegacyComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319819)

Комментарий исходника

```
Calculate the UCS serialization index for a component that was saved before we started saving this data
```

<a id="sym-1285441"></a>

## UActorComponent::CreateClassComponentDesc

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 455 · prototype

```
TUniquePtr<class FWorldPartitionComponentDesc> UActorComponent::CreateClassComponentDesc() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319820)

Комментарий исходника

```
Creates an uninitialized component descriptor from this component. Meant to be called on the class CDO.
```

<a id="sym-1285442"></a>

## UActorComponent::CreateComponentDesc

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 461 · prototype

```
TUniquePtr<class FWorldPartitionComponentDesc> UActorComponent::CreateComponentDesc() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319821)

Комментарий исходника

```
Creates an initialized component descriptor from this component.
```

<a id="sym-1285443"></a>

## UActorComponent::StaticCreateClassComponentDesc

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 466 · prototype

```
TUniquePtr<class FWorldPartitionComponentDesc> UActorComponent::StaticCreateClassComponentDesc(const TSubclassOf<UActorComponent> & ComponentClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319822)

Комментарий исходника

```
Creates an uninitialized component descriptor from a specific class.
```

<a id="sym-1285444"></a>

## UActorComponent::IsAsyncCreatePhysicsStateRunning

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 472 · function

```
bool UActorComponent::IsAsyncCreatePhysicsStateRunning() const
```

AST · строки 472–475

```
474 Возвращает PhysicsStateAsyncCreationScene && (PhysicsStateAsyncCreationState == EPhysicsStateAsyncCreationState::Creating)
```

<a id="sym-1285445"></a>

## UActorComponent::IsAsyncDestroyPhysicsStateRunning

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 478 · function

```
bool UActorComponent::IsAsyncDestroyPhysicsStateRunning() const
```

AST · строки 478–481

```
480 Возвращает PhysicsStateAsyncCreationScene && (PhysicsStateAsyncCreationState == EPhysicsStateAsyncCreationState::Destroying)
```

<a id="sym-1285446"></a>

## UActorComponent::GetMarkedForEndOfFrameUpdateState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 484 · function

```
uint32 UActorComponent::GetMarkedForEndOfFrameUpdateState() const
```

AST · строки 484–484

```
484 Возвращает MarkedForEndOfFrameUpdateState
```

<a id="sym-1285447"></a>

## UActorComponent::GetMarkedForPreEndOfFrameSync

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 487 · function

```
uint32 UActorComponent::GetMarkedForPreEndOfFrameSync() const
```

AST · строки 487–487

```
487 Возвращает bMarkedForPreEndOfFrameSync
```

<a id="sym-1285448"></a>

## UActorComponent::DetermineUCSModifiedProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 490 · prototype

```
void UActorComponent::DetermineUCSModifiedProperties()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319960)

Комментарий исходника

```
Initializes the list of properties that are modified by the UserConstructionScript
```

<a id="sym-1285449"></a>

## UActorComponent::GetUCSModifiedProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 493 · prototype

```
void UActorComponent::GetUCSModifiedProperties(TSet<const FProperty * > & ModifiedProperties) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319963)

Комментарий исходника

```
Returns the list of properties that are modified by the UserConstructionScript
```

<a id="sym-1285450"></a>

## UActorComponent::RemoveUCSModifiedProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 496 · prototype

```
void UActorComponent::RemoveUCSModifiedProperties(const TArray<FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319964)

Комментарий исходника

```
Removes specified properties from the list of UCS-modified properties
```

<a id="sym-1285451"></a>

## UActorComponent::ClearUCSModifiedProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 499 · prototype

```
void UActorComponent::ClearUCSModifiedProperties()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319965)

Комментарий исходника

```
Clears the component's UCS modified properties
```

<a id="sym-1285452"></a>

## UActorComponent::IsEditableWhenInherited

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 502 · prototype

```
bool UActorComponent::IsEditableWhenInherited() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319959)

Комментарий исходника

```
True if this component can be modified when it was inherited from a parent actor class
```

<a id="sym-1285453"></a>

## UActorComponent::HasBeenCreated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 505 · function

```
bool UActorComponent::HasBeenCreated() const
```

AST · строки 505–505

```
505 Возвращает bHasBeenCreated
```

<a id="sym-1285454"></a>

## UActorComponent::HasBeenInitialized

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 508 · function

```
bool UActorComponent::HasBeenInitialized() const
```

AST · строки 508–508

```
508 Возвращает bHasBeenInitialized
```

<a id="sym-1285455"></a>

## UActorComponent::IsReadyForReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 511 · function

```
bool UActorComponent::IsReadyForReplication() const
```

AST · строки 511–511

```
511 Возвращает bIsReadyForReplication
```

<a id="sym-1285456"></a>

## UActorComponent::HasBegunPlay

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 514 · function

```
bool UActorComponent::HasBegunPlay() const
```

AST · строки 514–514

```
514 Возвращает bHasBegunPlay
```

<a id="sym-1285457"></a>

## UActorComponent::IsBeingDestroyed

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 520 · function

```
bool UActorComponent::IsBeingDestroyed() const
```

AST · строки 520–523

```
522 Возвращает bIsBeingDestroyed
```

<a id="sym-1285458"></a>

## UActorComponent::IsCreatedByConstructionScript

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 526 · prototype

```
bool UActorComponent::IsCreatedByConstructionScript() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319818)

Комментарий исходника

```
Returns true if instances of this component are created by either the user or simple construction script
```

<a id="sym-1285459"></a>

## UActorComponent::OnRep_IsActive

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 530 · prototype

```
void UActorComponent::OnRep_IsActive()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319954)

Комментарий исходника

```
Handles replication of active state, handles ticking by default but should be overridden as needed
```

<a id="sym-1285460"></a>

## UActorComponent::GetActorOwnerNoninline

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 533 · prototype

```
AActor * UActorComponent::GetActorOwnerNoninline() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319971)

<a id="sym-1285461"></a>

## UActorComponent::GetOwner

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 538 · prototype

```
AActor * UActorComponent::GetOwner() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285685)

Комментарий исходника

```
Follow the Outer chain to get the  AActor  that 'Owns' this component
```

<a id="sym-1285462"></a>

## UActorComponent::GetOwner

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 542 · function

```
T * UActorComponent::GetOwner() const
```

AST · строки 542–545

```
544 Возвращает Cast<T>(GetOwner())
```

<a id="sym-1285463"></a>

## UActorComponent::GetWorld

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 548 · function

```
UWorld * UActorComponent::GetWorld() const
```

AST · строки 548–548

```
548 Возвращает (WorldPrivate ? WorldPrivate : GetWorld_Uncached())
```

<a id="sym-1285464"></a>

## UActorComponent::ComponentHasTag

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 552 · prototype

```
bool UActorComponent::ComponentHasTag(FName Tag) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319826)

Комментарий исходника

```
See if this component contains the supplied tag
```

<a id="sym-1285465"></a>

## UActorComponent::Activate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 580 · prototype

```
void UActorComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319927)

Комментарий исходника

```
Activates the SceneComponent, should be overridden by native child classes.
@param bReset - Whether the activation should happen even if ShouldActivate returns false.
```

<a id="sym-1285466"></a>

## UActorComponent::Deactivate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 586 · prototype

```
void UActorComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319928)

Комментарий исходника

```
Deactivates the SceneComponent.
```

<a id="sym-1285467"></a>

## UActorComponent::SetActive

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 594 · prototype

```
void UActorComponent::SetActive(bool bNewActive,bool bReset=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319930)

Комментарий исходника

```
Sets whether the component is active or not
@param bNewActive - The new active state of the component
@param bReset - Whether the activation should happen even if ShouldActivate returns false.
```

<a id="sym-1285468"></a>

## UActorComponent::ToggleActive

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 600 · prototype

```
void UActorComponent::ToggleActive()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319932)

Комментарий исходника

```
Toggles the active state of the component
```

<a id="sym-1285469"></a>

## UActorComponent::IsActive

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 607 · function

```
bool UActorComponent::IsActive() const
```

AST · строки 607–607

```
607 Возвращает bIsActive
```

<a id="sym-1285470"></a>

## UActorComponent::SetAutoActivate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 614 · prototype

```
void UActorComponent::SetAutoActivate(bool bNewAutoActivate)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319931)

Комментарий исходника

```
Sets whether the component should be auto activate or not. Only safe during construction scripts.
@param bNewAutoActivate - The new auto activate state of the component
```

<a id="sym-1285471"></a>

## UActorComponent::SetTickableWhenPaused

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 618 · prototype

```
void UActorComponent::SetTickableWhenPaused(bool bTickableWhenPaused)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319933)

Комментарий исходника

```
Sets whether this component can tick when paused.
```

<a id="sym-1285472"></a>

## UActorComponent::CreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 621 · prototype

```
void UActorComponent::CreatePhysicsState(bool bAllowDeferral=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319904)

Комментарий исходника

```
Create any physics engine information for this component
```

<a id="sym-1285473"></a>

## UActorComponent::DestroyPhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 624 · prototype

```
void UActorComponent::DestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319905)

Комментарий исходника

```
Shut down any physics engine structure for this component
```

<a id="sym-1285474"></a>

## UActorComponent::SetNetAddressable

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 630 · prototype

```
void UActorComponent::SetNetAddressable()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319941)

Комментарий исходника

```
This signifies the component can be ID'd by name over the network. This only needs to be called by engine code when constructing blueprint components.
```

<a id="sym-1285475"></a>

## UActorComponent::SetIsReplicated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 634 · prototype

```
void UActorComponent::SetIsReplicated(bool ShouldReplicate)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319944)

Комментарий исходника

```
Enable or disable replication. This is the equivalent of RemoteRole for actors (only a bool is required for components)
```

<a id="sym-1285476"></a>

## UActorComponent::GetIsReplicated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 637 · function

```
bool UActorComponent::GetIsReplicated() const
```

AST · строки 637–640

```
639 Возвращает bReplicates
```

<a id="sym-1285477"></a>

## UActorComponent::ReplicateSubobjects

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 648 · prototype

```
bool UActorComponent::ReplicateSubobjects(class UActorChannel * Channel,class FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319950)

Комментарий исходника

```
Allows a component to replicate other subobject on the actor.
Must return true if any data gets serialized into the bunch.
This method is used only when bReplicateUsingRegisteredSubObjectList is false.
Otherwise this function is not called and only the ReplicatedSubObjects list is used.
```

<a id="sym-1285478"></a>

## UActorComponent::IsUsingRegisteredSubObjectList

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 654 · function

```
bool UActorComponent::IsUsingRegisteredSubObjectList() const
```

AST · строки 654–654

```
654 Возвращает bReplicateUsingRegisteredSubObjectList
```

<a id="sym-1285479"></a>

## UActorComponent::GetReplicationCondition

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 657 · function

```
ELifetimeCondition UActorComponent::GetReplicationCondition() const
```

AST · строки 657–657

```
657 Возвращает GetIsReplicated() ? COND_None : COND_Never
```

<a id="sym-1285480"></a>

## UActorComponent::PreReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 660 · function

```
void UActorComponent::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

AST · строки 660–660

```
660 Пустое тело функции.
```

<a id="sym-1285481"></a>

## UActorComponent::GetComponentClassCanReplicate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 663 · prototype

```
bool UActorComponent::GetComponentClassCanReplicate() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319951)

Комментарий исходника

```
Returns true if this type of component can ever replicate, override to disable the default behavior
```

<a id="sym-1285482"></a>

## UActorComponent::AddReplicatedSubObject

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 671 · prototype

```
void UActorComponent::AddReplicatedSubObject(UObject * SubObject,ELifetimeCondition NetCondition=COND_None)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319945)

Комментарий исходника

```
Register a SubObject that will get replicated along with the actor component.
The subobject needs to be manually removed from the list before it gets deleted.
@param SubObject The subobject to replicate
@param NetCondition Optional condition to select which type of connection we will replicate the object to.
```

<a id="sym-1285483"></a>

## UActorComponent::RemoveReplicatedSubObject

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 680 · prototype

```
void UActorComponent::RemoveReplicatedSubObject(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319946)

Комментарий исходника

```
Unregister a SubObject to stop replicating it's properties to clients.
This does not remove or delete it from connections where it was already replicated.
By default a replicated subobject gets deleted on clients when the original pointer on the authority gets invalidated.
If you want to immediately remove it from client use the DestroyReplicatedSubObjectOnRemotePeers or TearOffReplicatedSubObject functions instead of this one.
@param SubObject The SubObject to remove
```

<a id="sym-1285484"></a>

## UActorComponent::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 689 · prototype

```
void UActorComponent::DestroyReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319947)

Комментарий исходника

```
Stop replicating a subobject and tell actor channels to delete the replica of this subobject next time the Actor gets replicated
Note it is up to the caller to delete the local object on the authority.
If you are using the legacy subobject replication method (ReplicateSubObjects() aka bReplicateUsingRegisteredSubObjectList=false) make sure the
subobject doesn't get replicated there either.
@param SubObject THe SubObject to delete
```

<a id="sym-1285485"></a>

## UActorComponent::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 699 · prototype

```
void UActorComponent::TearOffReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319948)

Комментарий исходника

```
Stop replicating a subobject and tell actor channels who spawned a replica of this subobject to release ownership over it.
This means that on the remote connection the network engine will stop holding a reference to the subobject and it's up to other systems
to keep that reference active or the subobject will get garbage collected.
If you are using the legacy subobject replication method (ReplicateSubObjects() aka bReplicateUsingRegisteredSubObjectList=false) make sure the
subobject doesn't get replicated there either.
@param SubObject The SubObject to tear off
```

<a id="sym-1285486"></a>

## UActorComponent::IsReplicatedSubObjectRegistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 704 · prototype

```
bool UActorComponent::IsReplicatedSubObjectRegistered(const UObject * SubObject) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319949)

Комментарий исходника

```
Tells if the object is registered to be replicated by this actor component.
```

<a id="sym-1285487"></a>

## UActorComponent::IsEditorOnly

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 708 · function

```
bool UActorComponent::IsEditorOnly() const
```

AST · строки 708–708

```
708 Возвращает bIsEditorOnly
```

<a id="sym-1285488"></a>

## UActorComponent::MarkAsEditorOnlySubobject

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 711 · function

```
void UActorComponent::MarkAsEditorOnlySubobject()
```

AST · строки 711–717

```
713 Записывает в bIsEditorOnly значение true
716 Записывает в bIsVisualizationComponent значение true
```

<a id="sym-1285489"></a>

## UActorComponent::IsVisualizationComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 720 · function

```
bool UActorComponent::IsVisualizationComponent() const
```

AST · строки 720–720

```
720 Возвращает bIsVisualizationComponent
```

<a id="sym-1285490"></a>

## UActorComponent::SetIsVisualizationComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 723 · function

```
void UActorComponent::SetIsVisualizationComponent(const bool bInIsVisualizationComponent)
```

AST · строки 723–730

```
725 Записывает в bIsVisualizationComponent значение bInIsVisualizationComponent
726 Если (bIsVisualizationComponent)
728   Записывает в bIsEditorOnly значение true
```

<a id="sym-1285491"></a>

## UActorComponent::IsNetSimulating

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 734 · prototype

```
bool UActorComponent::IsNetSimulating() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285681)

Комментарий исходника

```
Returns true if we are replicating and this client is not authoritative
```

<a id="sym-1285492"></a>

## UActorComponent::GetOwnerRole

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 737 · prototype

```
ENetRole UActorComponent::GetOwnerRole() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319952)

Комментарий исходника

```
Get the network role of the Owner, or ROLE_None if there is no owner.
```

<a id="sym-1285493"></a>

## UActorComponent::GetNetMode

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 743 · prototype

```
ENetMode UActorComponent::GetNetMode() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285682)

Комментарий исходника

```
Get the network mode (dedicated server, client, standalone, etc) for this component.
@see IsNetMode()
```

<a id="sym-1285494"></a>

## UActorComponent::IsNetMode

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 750 · prototype

```
bool UActorComponent::IsNetMode(ENetMode Mode) const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285683)

Комментарий исходника

```
Test whether net mode is the given mode.
In optimized non-editor builds this can be more efficient than GetNetMode()
because it can check the static build flags without considering PIE.
```

<a id="sym-1285495"></a>

## UActorComponent::IsNetStartupComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 753 · function

```
bool UActorComponent::IsNetStartupComponent() const
```

AST · строки 753–753

```
753 Возвращает bIsNetStartupComponent
```

<a id="sym-1285496"></a>

## UActorComponent::SetIsNetStartupComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 756 · function

```
void UActorComponent::SetIsNetStartupComponent(const bool bInIsNetStartupComponent)
```

Выполняет присваивание bIsNetStartupComponent из bInIsNetStartupComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 756–756

```
756 Записывает в bIsNetStartupComponent значение bInIsNetStartupComponent
```

<a id="sym-1285497"></a>

## UActorComponent::OnEndOfFrameUpdateDuringTick

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 759 · function

```
void UActorComponent::OnEndOfFrameUpdateDuringTick()
```

AST · строки 759–759

```
759 Пустое тело функции.
```

<a id="sym-1285498"></a>

## UActorComponent::OnPreEndOfFrameSync

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 762 · function

```
void UActorComponent::OnPreEndOfFrameSync()
```

AST · строки 762–762

```
762 Пустое тело функции.
```

<a id="sym-1285499"></a>

## UActorComponent::RegisterReplicationFragments

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 765 · prototype

```
void UActorComponent::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319956)

Комментарий исходника

```
Register all replication fragments
```

<a id="sym-1285500"></a>

## UActorComponent::OnReplicationStartedForIris

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 772 · prototype

```
void UActorComponent::OnReplicationStartedForIris(const FOnReplicationStartedParams &)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319957)

Комментарий исходника

```
Called when we start replicating this component with iris, Do not be call explicitly.
```

<a id="sym-1285501"></a>

## UActorComponent::OnStopReplicationForIris

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 778 · prototype

```
void UActorComponent::OnStopReplicationForIris(const FOnStopReplicationParams &)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319958)

Комментарий исходника

```
Called before we end replicating this component with ris, Do not be call explicitly.
```

<a id="sym-1285502"></a>

## UActorComponent::BeginReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 782 · function

```
void UActorComponent::BeginReplication()
```

AST · строки 782–782

```
782 Пустое тело функции.
```

<a id="sym-1285503"></a>

## UActorComponent::EndReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 786 · function

```
void UActorComponent::EndReplication()
```

AST · строки 786–786

```
786 Пустое тело функции.
```

<a id="sym-1285504"></a>

## UActorComponent::GetWorld_Uncached

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 791 · prototype

```
UWorld * UActorComponent::GetWorld_Uncached() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319825)

Комментарий исходника

```
If WorldPrivate isn't set this will determine the world from outers
```

<a id="sym-1285505"></a>

## UActorComponent::InternalGetNetMode

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 794 · prototype

```
ENetMode UActorComponent::InternalGetNetMode() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319827)

Комментарий исходника

```
Private version without inlining that does *not* check Dedicated server build flags (which should already have been done).
```

<a id="sym-1285506"></a>

## UActorComponent::ExecuteUnregisterEvents

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 797 · prototype

```
void UActorComponent::ExecuteUnregisterEvents()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319907)

Комментарий исходника

```
Calls OnUnregister, DestroyRenderState_Concurrent and OnDestroyPhysicsState.
```

<a id="sym-1285507"></a>

## UActorComponent::ExecuteRegisterEvents

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 800 · prototype

```
void UActorComponent::ExecuteRegisterEvents(FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319906)

Комментарий исходника

```
Calls OnRegister, CreateRenderState_Concurrent and OnCreatePhysicsState.
```

<a id="sym-1285508"></a>

## UActorComponent::ConsolidatedPostEditChange

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 803 · prototype

```
void UActorComponent::ConsolidatedPostEditChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319845)

Комментарий исходника

```
Utility function for each of the PostEditChange variations to call for the same behavior
```

<a id="sym-1285509"></a>

## UActorComponent::ShouldActivate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 807 · prototype

```
bool UActorComponent::ShouldActivate() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319929)

Комментарий исходника

```
Return true if this component is in a state where it can be activated normally.
```

<a id="sym-1285510"></a>

## UActorComponent::ShouldAsyncCreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 810 · prototype

```
bool UActorComponent::ShouldAsyncCreatePhysicsState(UWorld * WorldContext) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319848)

Комментарий исходника

```
Returns whether this component should create its physics state asynchronously.
```

<a id="sym-1285511"></a>

## UActorComponent::ShouldAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 813 · prototype

```
bool UActorComponent::ShouldAsyncDestroyPhysicsState() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319849)

Комментарий исходника

```
Returns whether this component should destroy its physics state asynchronously.
```

<a id="sym-1285512"></a>

## UActorComponent::OnPreRegister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 816 · prototype

```
void UActorComponent::OnPreRegister()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319852)

Комментарий исходника

```
Called by PreRegisterComponentWithWorld when the component is being pre-registered.
```

<a id="sym-1285513"></a>

## UActorComponent::OnPreRegistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 819 · prototype

```
void UActorComponent::OnPreRegistered()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319853)

Комментарий исходника

```
Called once the component is pre-registered.
```

<a id="sym-1285514"></a>

## UActorComponent::OnPreUnregister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 822 · prototype

```
void UActorComponent::OnPreUnregister()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319884)

Комментарий исходника

```
Called by PreUnregisterComponentFromWorld when the component is being pre-unregistered.
```

<a id="sym-1285515"></a>

## UActorComponent::OnPreUnregistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 825 · prototype

```
void UActorComponent::OnPreUnregistered()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319902)

Комментарий исходника

```
Called once the component is pre-unregistered.
```

<a id="sym-1285516"></a>

## UActorComponent::OnRegister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 830 · prototype

```
void UActorComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319854)

Комментарий исходника

```
Called when a component is registered, after Scene is set, but before CreateRenderState_Concurrent or OnCreatePhysicsState are called.
```

<a id="sym-1285517"></a>

## UActorComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 835 · prototype

```
void UActorComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319855)

Комментарий исходника

```
Called when a component is unregistered. Called after DestroyRenderState_Concurrent and OnDestroyPhysicsState are called.
```

<a id="sym-1285518"></a>

## UActorComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 838 · function

```
void UActorComponent::PrecachePSOs()
```

AST · строки 838–838

```
838 Пустое тело функции.
```

<a id="sym-1285519"></a>

## UActorComponent::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 841 · function

```
bool UActorComponent::ShouldCreateRenderState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 841–844

```
843 Возвращает false
```

<a id="sym-1285520"></a>

## UActorComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 850 · prototype

```
void UActorComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319890)

Комментарий исходника

```
Used to create any rendering thread information for this component
@warning This is called concurrently on multiple threads (but never the same component concurrently)
```

<a id="sym-1285521"></a>

## UActorComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 856 · prototype

```
void UActorComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319891)

Комментарий исходника

```
Called to send a transform update for this component to the rendering thread
@warning This is called concurrently on multiple threads (but never the same component concurrently)
```

<a id="sym-1285522"></a>

## UActorComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 859 · prototype

```
void UActorComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319892)

Комментарий исходника

```
Called to send dynamic data for this component to the rendering thread
```

<a id="sym-1285523"></a>

## UActorComponent::SendRenderInstanceData_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 862 · prototype

```
void UActorComponent::SendRenderInstanceData_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319893)

Комментарий исходника

```
Called to send instance data for this component to the rendering thread
```

<a id="sym-1285524"></a>

## UActorComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 868 · prototype

```
void UActorComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319894)

Комментарий исходника

```
Used to shut down any rendering thread structure for this component
@warning This is called concurrently on multiple threads (but never the same component concurrently)
```

<a id="sym-1285525"></a>

## UActorComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 871 · prototype

```
void UActorComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319895)

Комментарий исходника

```
Used to create any physics engine information for this component
```

<a id="sym-1285526"></a>

## UActorComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 874 · prototype

```
void UActorComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319903)

Комментарий исходника

```
Used to shut down and physics engine structure for this component
```

<a id="sym-1285527"></a>

## UActorComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 878 · function

```
bool UActorComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 878–878

```
878 Возвращает false
```

<a id="sym-1285528"></a>

## UActorComponent::HasValidPhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 881 · function

```
bool UActorComponent::HasValidPhysicsState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 881–881

```
881 Возвращает false
```

<a id="sym-1285529"></a>

## UActorComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 887 · prototype

```
void UActorComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319873)

Комментарий исходника

```
Virtual call chain to register all tick functions
@param bRegister - true to register, false, to unregister
```

<a id="sym-1285530"></a>

## UActorComponent::ShouldIncrementalPreRegister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 892 · prototype

```
bool UActorComponent::ShouldIncrementalPreRegister(UWorld * WorldContext) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319850)

Комментарий исходника

```
Returns whether PreRegisterComponentWithWorld should be called for this component when its Level is being added to the world.
```

<a id="sym-1285531"></a>

## UActorComponent::ShouldIncrementalPreUnregister

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 895 · prototype

```
bool UActorComponent::ShouldIncrementalPreUnregister() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319851)

Комментарий исходника

```
Returns whether PreUnregisterComponentFromWorld should be called for this component when its Level is being removed from the world.
```

<a id="sym-1285532"></a>

## UActorComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 898 · function

```
bool UActorComponent::AllowsAsyncPhysicsStateCreation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 898–901

```
900 Возвращает false
```

<a id="sym-1285533"></a>

## UActorComponent::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 902 · function

```
bool UActorComponent::AllowsAsyncPhysicsStateDestruction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 902–905

```
904 Возвращает false
```

<a id="sym-1285534"></a>

## UActorComponent::IsAsyncPhysicsStateCreated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 906 · prototype

```
bool UActorComponent::IsAsyncPhysicsStateCreated() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319896)

<a id="sym-1285535"></a>

## UActorComponent::GetAsyncPhysicsStateObject

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 907 · prototype

```
UObject * UActorComponent::GetAsyncPhysicsStateObject() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319897)

<a id="sym-1285536"></a>

## UActorComponent::OnAsyncCreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 908 · prototype

```
bool UActorComponent::OnAsyncCreatePhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319898)

<a id="sym-1285537"></a>

## UActorComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 909 · prototype

```
void UActorComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319899)

<a id="sym-1285538"></a>

## UActorComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 910 · function

```
bool UActorComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 910–910

```
910 Возвращает true
```

<a id="sym-1285539"></a>

## UActorComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 911 · prototype

```
void UActorComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319900)

<a id="sym-1285540"></a>

## UActorComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 912 · prototype

```
void UActorComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319901)

<a id="sym-1285541"></a>

## UActorComponent::InitializeComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 919 · prototype

```
void UActorComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319856)

Комментарий исходника

```
Initializes the component.  Occurs at level startup or actor spawn. This is before BeginPlay (Actor or Component).  
All Components in the level will be Initialized on load before any Actor/Component gets BeginPlay
Requires component to be registered, and bWantsInitializeComponent to be true.
```

<a id="sym-1285542"></a>

## UActorComponent::ReadyForReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 928 · prototype

```
void UActorComponent::ReadyForReplication()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319858)

Комментарий исходника

```
ReadyForReplication gets called on replicated components when their owning actor is officially ready for replication.
Called after InitializeComponent but before BeginPlay. From there it will only be set false when the component is destroyed.
This is where you want to register your replicated subobjects if you already possess some. 
A component can get replicated before HasBegunPlay() is true if inside a tick or in BeginPlay() an RPC is called on it.
Requires component to be registered, initialized and set to replicate.
```

<a id="sym-1285543"></a>

## UActorComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 936 · prototype

```
void UActorComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319859)

Комментарий исходника

```
Begins Play for the component. 
Called when the owning Actor begins play or when the component is created if the Actor has already begun play.
Actor BeginPlay normally happens right after PostInitializeComponents but can be delayed for networked or child actors.
Requires component to be registered and initialized.
```

<a id="sym-1285544"></a>

## UActorComponent::ReceiveBeginPlay

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 943 · prototype

```
void UActorComponent::ReceiveBeginPlay()
```

Явное объявление · строки 943–943

```
943 Объявляет событие UActorComponent::ReceiveBeginPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285545"></a>

## UActorComponent::EndPlay

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 949 · prototype

```
void UActorComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319860)

Комментарий исходника

```
Ends gameplay for this component.
Called from AActor::EndPlay only if bHasBegunPlay is true
```

<a id="sym-1285546"></a>

## UActorComponent::UninitializeComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 955 · prototype

```
void UActorComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319857)

Комментарий исходника

```
Handle this component being Uninitialized.
Called from AActor::EndPlay only if bHasBeenInitialized is true
```

<a id="sym-1285547"></a>

## UActorComponent::ReceiveEndPlay

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 959 · prototype

```
void UActorComponent::ReceiveEndPlay(EEndPlayReason::Type EndPlayReason)
```

Явное объявление · строки 959–959

```
959 Объявляет событие UActorComponent::ReceiveEndPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285548"></a>

## UActorComponent::RegisterAllComponentTickFunctions

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 966 · prototype

```
void UActorComponent::RegisterAllComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319874)

Комментарий исходника

```
When called, will call the virtual call chain to register all of the tick functions
Do not override this function or make it virtual
@param bRegister - true to register, false, to unregister
```

<a id="sym-1285549"></a>

## UActorComponent::TickComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 976 · prototype

```
void UActorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319879)

Комментарий исходника

```
Function called every frame on this ActorComponent. Override this function to implement custom logic to be executed every frame.
Only executes if the component is registered, and also PrimaryComponentTick.bCanEverTick must be set to true.

@param DeltaTime - The time since the last tick.
@param TickType - The kind of tick this is, for example, are we paused, or 'simulating' in the editor
@param ThisTickFunction - Internal tick function struct that caused this to run
```

<a id="sym-1285550"></a>

## UActorComponent::AsyncPhysicsTickComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 985 · function

```
void UActorComponent::AsyncPhysicsTickComponent(float DeltaTime,float SimTime)
```

Передаёт управление ReceiveAsyncPhysicsTick с аргументами DeltaTime, SimTime. Сам вызов записан как отдельная инструкция.

AST · строки 985–985

```
985 Вызывает ReceiveAsyncPhysicsTick(DeltaTime, SimTime)
```

<a id="sym-1285551"></a>

## UActorComponent::SetupActorComponentTickFunction

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 994 · prototype

```
bool UActorComponent::SetupActorComponentTickFunction(struct FTickFunction * TickFunction)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319866)

Комментарий исходника

```
Set up a tick function for a component in the standard way. 
Tick after the actor. Don't tick if the actor is static, or if the actor is a template or if this is a "NeverTick" component.
I tick while paused if only if my owner does.
@param	TickFunction - structure holding the specific tick function
@return  true if this component met the criteria for actually being ticked.
```

<a id="sym-1285552"></a>

## UActorComponent::SetComponentTickEnabled

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1002 · prototype

```
void UActorComponent::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319867)

Комментарий исходника

```
Set this component's tick functions to be enabled or disabled. Only has an effect if the function is registered

@param	bEnabled - Whether it should be enabled or not
```

<a id="sym-1285553"></a>

## UActorComponent::SetComponentTickEnabledAsync

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1008 · prototype

```
void UActorComponent::SetComponentTickEnabledAsync(bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319868)

Комментарий исходника

```
Spawns a task on GameThread that will call SetComponentTickEnabled
@param	bEnabled - Whether it should be enabled or not
```

<a id="sym-1285554"></a>

## UActorComponent::IsComponentTickEnabled

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1014 · prototype

```
bool UActorComponent::IsComponentTickEnabled() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319869)

Комментарий исходника

```
Returns whether this component has tick enabled or not
```

<a id="sym-1285555"></a>

## UActorComponent::SetComponentTickInterval

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1021 · prototype

```
void UActorComponent::SetComponentTickInterval(float TickInterval)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319870)

Комментарий исходника

```
Sets the tick interval for this component's primary tick function. Does not enable the tick interval. Takes effect on next tick.
@param TickInterval	The duration between ticks for this component's primary tick function
```

<a id="sym-1285556"></a>

## UActorComponent::SetComponentTickIntervalAndCooldown

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1028 · prototype

```
void UActorComponent::SetComponentTickIntervalAndCooldown(float TickInterval)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319871)

Комментарий исходника

```
Sets the tick interval for this component's primary tick function. Does not enable the tick interval. Takes effect imediately.
@param TickInterval	The duration between ticks for this component's primary tick function
```

<a id="sym-1285557"></a>

## UActorComponent::GetComponentTickInterval

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1032 · prototype

```
float UActorComponent::GetComponentTickInterval() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319872)

Комментарий исходника

```
Returns the tick interval for this component's primary tick function, which is the frequency in seconds at which it will be executed
```

<a id="sym-1285558"></a>

## UActorComponent::PreRegisterComponentWithWorld

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1039 · prototype

```
void UActorComponent::PreRegisterComponentWithWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319880)

Комментарий исходника

```
Pre-registers a component with a specific world. Only called on components that return ShouldIncrementalPreRegister().
Will initialize the necessary before calling OnPreRegister().
@param InWorld - The world to pre-register the component with.
```

<a id="sym-1285559"></a>

## UActorComponent::PreUnregisterComponentFromWorld

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1044 · prototype

```
void UActorComponent::PreUnregisterComponentFromWorld()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319883)

Комментарий исходника

```
Pre-unregisters a component from a specific world. Only called on components that return ShouldIncrementalPreUnregister().
```

<a id="sym-1285560"></a>

## UActorComponent::RegisterComponentWithWorld

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1050 · prototype

```
void UActorComponent::RegisterComponentWithWorld(UWorld * InWorld,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319881)

Комментарий исходника

```
Registers a component with a specific world, which creates any visual/physical state
@param InWorld - The world to register the component with.
```

<a id="sym-1285561"></a>

## UActorComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1053 · function

```
bool UActorComponent::IsReadyForOwnerToAutoDestroy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1053–1053

```
1053 Возвращает true
```

<a id="sym-1285562"></a>

## UActorComponent::IsOwnerSelected

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1056 · prototype

```
bool UActorComponent::IsOwnerSelected() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319824)

Комментарий исходника

```
Returns whether the component's owner is selected in the editor
```

<a id="sym-1285563"></a>

## UActorComponent::IsRenderTransformDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1059 · function

```
bool UActorComponent::IsRenderTransformDirty() const
```

AST · строки 1059–1059

```
1059 Возвращает bRenderTransformDirty
```

<a id="sym-1285564"></a>

## UActorComponent::IsRenderInstancesDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1062 · function

```
bool UActorComponent::IsRenderInstancesDirty() const
```

AST · строки 1062–1062

```
1062 Возвращает bRenderInstancesDirty
```

<a id="sym-1285565"></a>

## UActorComponent::IsRenderStateDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1065 · function

```
bool UActorComponent::IsRenderStateDirty() const
```

AST · строки 1065–1065

```
1065 Возвращает bRenderStateDirty
```

<a id="sym-1285566"></a>

## UActorComponent::InvalidateLightingCache

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1068 · function

```
void UActorComponent::InvalidateLightingCache()
```

Передаёт управление InvalidateLightingCacheDetailed с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 1068–1071

```
1070 Вызывает InvalidateLightingCacheDetailed(true, false)
```

<a id="sym-1285567"></a>

## UActorComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1076 · function

```
void UActorComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 1076–1076

```
1076 Пустое тело функции.
```

<a id="sym-1285568"></a>

## UActorComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1084 · prototype

```
void UActorComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319823)

Комментарий исходника

```
Function that gets called from within Map_Check to allow this actor component to check itself
for any potential errors and register them with map check dialog.
@note Derived class implementations should call up to their parents.
```

<a id="sym-1285569"></a>

## UActorComponent::GetEditorPreviewInfo

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1091 · function

```
bool UActorComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1091–1091

```
1091 Возвращает false
```

<a id="sym-1285570"></a>

## UActorComponent::GetCustomEditorPreviewWidget

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1099 · function

```
TSharedPtr<SWidget> UActorComponent::GetCustomEditorPreviewWidget()
```

AST · строки 1099–1099

```
1099 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1285571"></a>

## UActorComponent::GetCustomHLODBuilderClass

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1108 · function

```
TSubclassOf<class UHLODBuilder> UActorComponent::GetCustomHLODBuilderClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1108–1108

```
1108 Возвращает nullptr
```

<a id="sym-1285572"></a>

## UActorComponent::GetActorDescProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1113 · function

```
void UActorComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 1113–1113

```
1113 Пустое тело функции.
```

<a id="sym-1285573"></a>

## UActorComponent::DoDeferredRenderUpdates_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1122 · prototype

```
void UActorComponent::DoDeferredRenderUpdates_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319916)

Комментарий исходника

```
Uses the bRenderStateDirty/bRenderTransformDirty/bRenderInstancesDirty to perform any necessary work on this component.
Do not call this directly, call MarkRenderStateDirty, MarkRenderDynamicDataDirty,  MarkRenderInstancesDataDirty,

@warning This is called concurrently on multiple threads (but never the same component concurrently)
```

<a id="sym-1285574"></a>

## UActorComponent::UpdateComponentToWorld

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1125 · function

```
void UActorComponent::UpdateComponentToWorld(EUpdateTransformFlags UpdateTransformFlags=EUpdateTransformFlags::None,ETeleportType Teleport=ETeleportType::None)
```

AST · строки 1125–1125

```
1125 Пустое тело функции.
```

<a id="sym-1285575"></a>

## UActorComponent::MarkRenderStateDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1128 · prototype

```
void UActorComponent::MarkRenderStateDirty()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319917)

Комментарий исходника

```
Mark the render state as dirty - will be sent to the render thread at the end of the frame.
```

<a id="sym-1285576"></a>

## UActorComponent::MarkRenderDynamicDataDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1131 · prototype

```
void UActorComponent::MarkRenderDynamicDataDirty()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319920)

Комментарий исходника

```
Indicate that dynamic data for this component needs to be sent at the end of the frame.
```

<a id="sym-1285577"></a>

## UActorComponent::MarkRenderTransformDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1134 · prototype

```
void UActorComponent::MarkRenderTransformDirty()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319918)

Комментарий исходника

```
Marks the transform as dirty - will be sent to the render thread at the end of the frame
```

<a id="sym-1285578"></a>

## UActorComponent::MarkRenderInstancesDirty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1137 · prototype

```
void UActorComponent::MarkRenderInstancesDirty()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319919)

Комментарий исходника

```
Marks the instances as dirty - changes to instance transforms/custom data will be sent to the render thread at the end of the frame
```

<a id="sym-1285579"></a>

## UActorComponent::MarkForNeededEndOfFrameUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1140 · prototype

```
void UActorComponent::MarkForNeededEndOfFrameUpdate(bool bReadyForEarlyUpdate=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319921)

Комментарий исходника

```
If we belong to a world, mark this for a deferred update, otherwise do it now. If bReadyForEarlyUpdate is true we may launch an async update ASAP.
```

<a id="sym-1285580"></a>

## UActorComponent::MarkForNeededEndOfFrameRecreate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1143 · prototype

```
void UActorComponent::MarkForNeededEndOfFrameRecreate()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319923)

Комментарий исходника

```
If we belong to a world, mark this for a deferred update, otherwise do it now.
```

<a id="sym-1285581"></a>

## UActorComponent::IsReadyForEarlyEndOfFrameUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1145 · function

```
bool UActorComponent::IsReadyForEarlyEndOfFrameUpdate() const
```

AST · строки 1145–1148

```
1147 Возвращает bReadyForEarlyEndOfFrameUpdate
```

<a id="sym-1285582"></a>

## UActorComponent::ClearNeedEndOfFrameUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1151 · prototype

```
void UActorComponent::ClearNeedEndOfFrameUpdate()
```

[Разбор связанной реализации](symbols-1286.md#sym-1285684)

Комментарий исходника

```
If we belong to a world, clear the request to do a deferred update.
```

<a id="sym-1285583"></a>

## UActorComponent::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1154 · prototype

```
bool UActorComponent::RequiresGameThreadEndOfFrameUpdates() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319924)

Комментарий исходника

```
return true if this component requires end of frame updates to happen from the game thread.
```

<a id="sym-1285584"></a>

## UActorComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1157 · prototype

```
bool UActorComponent::RequiresGameThreadEndOfFrameRecreate() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319925)

Комментарий исходника

```
return true if this component requires end of frame recreates to happen from the game thread.
```

<a id="sym-1285585"></a>

## UActorComponent::RequiresPreEndOfFrameSync

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1160 · prototype

```
bool UActorComponent::RequiresPreEndOfFrameSync() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319926)

Комментарий исходника

```
return true if this component needs to sync to tasks before end of frame updates are executed
```

<a id="sym-1285586"></a>

## UActorComponent::RecreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1166 · prototype

```
void UActorComponent::RecreateRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319909)

Комментарий исходника

```
Recreate the render state right away. Generally you always want to call MarkRenderStateDirty instead. 
@warning This is called concurrently on multiple threads (but never the same component concurrently)
```

<a id="sym-1285587"></a>

## UActorComponent::RecreatePhysicsState

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1169 · prototype

```
void UActorComponent::RecreatePhysicsState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319910)

Комментарий исходника

```
Recreate the physics state right way.
```

<a id="sym-1285588"></a>

## UActorComponent::IsRenderStateCreated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1172 · function

```
bool UActorComponent::IsRenderStateCreated() const
```

AST · строки 1172–1175

```
1174 Возвращает bRenderStateCreated
```

<a id="sym-1285589"></a>

## UActorComponent::IsRenderStateRecreating

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1178 · function

```
bool UActorComponent::IsRenderStateRecreating() const
```

AST · строки 1178–1181

```
1180 Возвращает bRenderStateRecreating
```

<a id="sym-1285590"></a>

## UActorComponent::IsPhysicsStateCreated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1184 · function

```
bool UActorComponent::IsPhysicsStateCreated() const
```

AST · строки 1184–1187

```
1186 Возвращает bPhysicsStateCreated
```

<a id="sym-1285591"></a>

## UActorComponent::IsRenderStateUpdating

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1189 · function

```
bool UActorComponent::IsRenderStateUpdating() const
```

AST · строки 1189–1192

```
1191 Возвращает bRenderStateUpdating
```

<a id="sym-1285592"></a>

## UActorComponent::GetScene

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1195 · prototype

```
class:FSceneInterface * UActorComponent::GetScene() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319828)

Комментарий исходника

```
Returns the rendering scene associated with this component
```

<a id="sym-1285593"></a>

## UActorComponent::GetPhysicsScene

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1198 · prototype

```
FPhysScene * UActorComponent::GetPhysicsScene() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319829)

Комментарий исходника

```
Returns the physics scene associated with this component
```

<a id="sym-1285594"></a>

## UActorComponent::GetComponentLevel

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1201 · prototype

```
ULevel * UActorComponent::GetComponentLevel() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319830)

Комментарий исходника

```
Return the ULevel that this Component is part of.
```

<a id="sym-1285595"></a>

## UActorComponent::ComponentIsInLevel

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1204 · prototype

```
bool UActorComponent::ComponentIsInLevel(const class ULevel * TestLevel) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319831)

Комментарий исходника

```
Returns true if this actor is contained by TestLevel.
```

<a id="sym-1285596"></a>

## UActorComponent::ComponentIsInPersistentLevel

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1207 · prototype

```
bool UActorComponent::ComponentIsInPersistentLevel(bool bIncludeLevelStreamingPersistent) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319832)

Комментарий исходника

```
See if this component is in the persistent level
```

<a id="sym-1285597"></a>

## UActorComponent::OnActorVisibilityChanged

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1210 · function

```
void UActorComponent::OnActorVisibilityChanged()
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1210–1210

```
1210 Вызывает MarkRenderStateDirty()
```

<a id="sym-1285598"></a>

## UActorComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1213 · function

```
void UActorComponent::OnActorEnableCollisionChanged()
```

AST · строки 1213–1213

```
1213 Пустое тело функции.
```

<a id="sym-1285599"></a>

## UActorComponent::GetReadableName

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1219 · prototype

```
FString UActorComponent::GetReadableName() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319833)

Комментарий исходника

```
Returns a readable name for this component, including the asset name if applicable 
By default this appends a space plus AdditionalStatObject()
```

<a id="sym-1285600"></a>

## UActorComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1222 · function

```
UObject const * UActorComponent::AdditionalStatObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1222–1225

```
1224 Возвращает nullptr
```

<a id="sym-1285601"></a>

## UActorComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1228 · prototype

```
TStructOnScope<FActorComponentInstanceData> UActorComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319861)

Комментарий исходника

```
Called before we throw away components during RerunConstructionScripts, to cache any data we wish to persist across that operation
```

<a id="sym-1285602"></a>

## UActorComponent::PostApplyToComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1231 · prototype

```
void UActorComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319970)

Комментарий исходника

```
Called after ApplyToComponent has run.
```

<a id="sym-1285603"></a>

## UActorComponent::GetComponentChildElements

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1237 · function

```
void UActorComponent::GetComponentChildElements(TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

AST · строки 1237–1237

```
1237 Пустое тело функции.
```

<a id="sym-1285604"></a>

## UActorComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1240 · prototype

```
void UActorComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319834)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1285605"></a>

## UActorComponent::NeedsLoadForClient

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1241 · prototype

```
bool UActorComponent::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319835)

<a id="sym-1285606"></a>

## UActorComponent::NeedsLoadForServer

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1242 · prototype

```
bool UActorComponent::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319836)

<a id="sym-1285607"></a>

## UActorComponent::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1243 · prototype

```
bool UActorComponent::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319837)

<a id="sym-1285608"></a>

## UActorComponent::IsNameStableForNetworking

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1244 · prototype

```
bool UActorComponent::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319942)

<a id="sym-1285609"></a>

## UActorComponent::IsSupportedForNetworking

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1245 · prototype

```
bool UActorComponent::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319943)

<a id="sym-1285610"></a>

## UActorComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1246 · prototype

```
void UActorComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319953)

<a id="sym-1285611"></a>

## UActorComponent::GetFunctionCallspace

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1247 · prototype

```
int32 UActorComponent::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319838)

<a id="sym-1285612"></a>

## UActorComponent::CallRemoteFunction

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1248 · prototype

```
bool UActorComponent::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319839)

<a id="sym-1285613"></a>

## UActorComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1249 · prototype

```
void UActorComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319811)

<a id="sym-1285614"></a>

## UActorComponent::PostLoad

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1250 · prototype

```
void UActorComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319812)

<a id="sym-1285615"></a>

## UActorComponent::PostMigrate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1252 · prototype

```
void UActorComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319813)

<a id="sym-1285616"></a>

## UActorComponent::Rename

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1254 · prototype

```
bool UActorComponent::Rename(const TCHAR * NewName=NULL,UObject * NewOuter=NULL,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319816)

<a id="sym-1285617"></a>

## UActorComponent::PostRename

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1255 · prototype

```
void UActorComponent::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319817)

<a id="sym-1285618"></a>

## UActorComponent::Serialize

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1256 · prototype

```
void UActorComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319969)

<a id="sym-1285619"></a>

## UActorComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1257 · prototype

```
void UActorComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319966)

<a id="sym-1285620"></a>

## UActorComponent::Modify

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1259 · prototype

```
bool UActorComponent::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319840)

<a id="sym-1285621"></a>

## UActorComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1260 · prototype

```
bool UActorComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319955)

<a id="sym-1285622"></a>

## UActorComponent::PreEditChange

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1261 · prototype

```
void UActorComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319841)

<a id="sym-1285623"></a>

## UActorComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1262 · prototype

```
void UActorComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319846)

<a id="sym-1285624"></a>

## UActorComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1263 · prototype

```
void UActorComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319847)

<a id="sym-1285625"></a>

## UActorComponent::PreEditUndo

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1264 · prototype

```
void UActorComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319842)

<a id="sym-1285626"></a>

## UActorComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1265 · prototype

```
void UActorComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319843)

<a id="sym-1285627"></a>

## UActorComponent::IsSelectedInEditor

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1266 · prototype

```
bool UActorComponent::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319844)

<a id="sym-1285628"></a>

## UActorComponent::SetPackageExternal

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1267 · function

```
void UActorComponent::SetPackageExternal(bool bExternal,bool bShouldDirty)
```

AST · строки 1267–1267

```
1267 Пустое тело функции.
```

<a id="sym-1285629"></a>

## UActorComponent::GetStreamingBounds

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1268 · function

```
FBox UActorComponent::GetStreamingBounds() const
```

Возвращает результат FBox с аргументами ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1268

```
1268 Возвращает FBox(ForceInit)
```

<a id="sym-1285630"></a>

## UActorComponent::GetStreamingBoundsEditor

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1269 · function

```
FBox UActorComponent::GetStreamingBoundsEditor() const
```

Возвращает результат GetStreamingBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1269

```
1269 Возвращает GetStreamingBounds()
```

<a id="sym-1285631"></a>

## UActorComponent::ForceActorNonSpatiallyLoaded

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1270 · function

```
bool UActorComponent::ForceActorNonSpatiallyLoaded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1270–1270

```
1270 Возвращает false
```

<a id="sym-1285632"></a>

## UActorComponent::ForceActorNoDataLayers

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1271 · function

```
bool UActorComponent::ForceActorNoDataLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1271–1271

```
1271 Возвращает false
```

<a id="sym-1285633"></a>

## UActorComponent::AddAssetUserData

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1276 · prototype

```
void UActorComponent::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319935)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1285634"></a>

## UActorComponent::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1277 · prototype

```
void UActorComponent::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319938)

<a id="sym-1285635"></a>

## UActorComponent::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1278 · prototype

```
UAssetUserData * UActorComponent::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319936)

<a id="sym-1285636"></a>

## UActorComponent::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1279 · prototype

```
const TArray<UAssetUserData * > * UActorComponent::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319937)

<a id="sym-1285637"></a>

## UActorComponent::OnCreatedFromReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1284 · prototype

```
void UActorComponent::OnCreatedFromReplication()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319939)

Комментарий исходника

```
~ Begin IInterface_ActorSubobject Interface
We're using the same API as IInterface_ActorSubobject, but not using it directly as a size and performance optimization
```

<a id="sym-1285638"></a>

## UActorComponent::OnDestroyedFromReplication

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1285 · prototype

```
void UActorComponent::OnDestroyedFromReplication()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319940)

<a id="sym-1285639"></a>

## UActorComponent::IsOwnerRunningUserConstructionScript

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1289 · prototype

```
bool UActorComponent::IsOwnerRunningUserConstructionScript() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319934)

Комментарий исходника

```
See if the owning Actor is currently running the UCS
```

<a id="sym-1285640"></a>

## UActorComponent::IsPreRegistering

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1292 · function

```
bool UActorComponent::IsPreRegistering() const
```

Результат определяет оператор == для левого операнда RegistrationState и правого операнда EComponentRegistrationState::PreRegistering.

AST · строки 1292–1295

```
1294 Возвращает RegistrationState == EComponentRegistrationState::PreRegistering
```

<a id="sym-1285641"></a>

## UActorComponent::IsPreRegistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1298 · function

```
bool UActorComponent::IsPreRegistered() const
```

Результат определяет оператор == для левого операнда RegistrationState и правого операнда EComponentRegistrationState::PreRegistered.

AST · строки 1298–1301

```
1300 Возвращает RegistrationState == EComponentRegistrationState::PreRegistered
```

<a id="sym-1285642"></a>

## UActorComponent::IsPreUnregistering

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1304 · function

```
bool UActorComponent::IsPreUnregistering() const
```

Результат определяет оператор == для левого операнда RegistrationState и правого операнда EComponentRegistrationState::PreUnregistering.

AST · строки 1304–1307

```
1306 Возвращает RegistrationState == EComponentRegistrationState::PreUnregistering
```

<a id="sym-1285643"></a>

## UActorComponent::IsPreUnregistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1310 · function

```
bool UActorComponent::IsPreUnregistered() const
```

Результат определяет оператор == для левого операнда RegistrationState и правого операнда EComponentRegistrationState::PreUnregistered.

AST · строки 1310–1313

```
1312 Возвращает RegistrationState == EComponentRegistrationState::PreUnregistered
```

<a id="sym-1285644"></a>

## UActorComponent::IsRegistered

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1316 · function

```
bool UActorComponent::IsRegistered() const
```

AST · строки 1316–1316

```
1316 Возвращает bRegistered
```

<a id="sym-1285645"></a>

## UActorComponent::AllowReregistration

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1319 · function

```
bool UActorComponent::AllowReregistration() const
```

AST · строки 1319–1319

```
1319 Возвращает bAllowReregistration
```

<a id="sym-1285646"></a>

## UActorComponent::RegisterComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1322 · prototype

```
void UActorComponent::RegisterComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319882)

Комментарий исходника

```
Register this component, creating any rendering/physics state. Will also add itself to the outer Actor's Components array, if not already present.
```

<a id="sym-1285647"></a>

## UActorComponent::UnregisterComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1325 · prototype

```
void UActorComponent::UnregisterComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319885)

Комментарий исходника

```
Unregister this component, destroying any rendering/physics state.
```

<a id="sym-1285648"></a>

## UActorComponent::DestroyComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1328 · prototype

```
void UActorComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319886)

Комментарий исходника

```
Unregister the component, remove it from its outer Actor's Components array and mark for pending kill.
```

<a id="sym-1285649"></a>

## UActorComponent::OnComponentCreated

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1331 · prototype

```
void UActorComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319887)

Комментарий исходника

```
Called when a component is created (not loaded). This can happen in the editor or during gameplay
```

<a id="sym-1285650"></a>

## UActorComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1338 · prototype

```
void UActorComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319888)

Комментарий исходника

```
Called when a component is destroyed

@param	bDestroyingHierarchy  - True if the entire component hierarchy is being torn down, allows avoiding expensive operations
```

<a id="sym-1285651"></a>

## UActorComponent::K2_DestroyComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1344 · prototype

```
void UActorComponent::K2_DestroyComponent(UObject * Object)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319889)

Комментарий исходника

```
Unregister and mark for pending kill a component.  This may not be used to destroy a component that is owned by an actor unless the owning actor is calling the function.
```

<a id="sym-1285652"></a>

## UActorComponent::ReregisterComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1347 · prototype

```
void UActorComponent::ReregisterComponent()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319908)

Комментарий исходника

```
Unregisters and immediately re-registers component.
```

<a id="sym-1285653"></a>

## UActorComponent::SetTickGroup

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1351 · prototype

```
void UActorComponent::SetTickGroup(ETickingGroup NewTickGroup)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319911)

Комментарий исходника

```
Changes the ticking group for this component
```

<a id="sym-1285654"></a>

## UActorComponent::AddTickPrerequisiteActor

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1355 · prototype

```
void UActorComponent::AddTickPrerequisiteActor(AActor * PrerequisiteActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319912)

Комментарий исходника

```
Make this component tick after PrerequisiteActor
```

<a id="sym-1285655"></a>

## UActorComponent::AddTickPrerequisiteComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1359 · prototype

```
void UActorComponent::AddTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319913)

Комментарий исходника

```
Make this component tick after PrerequisiteComponent.
```

<a id="sym-1285656"></a>

## UActorComponent::RemoveTickPrerequisiteActor

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1363 · prototype

```
void UActorComponent::RemoveTickPrerequisiteActor(AActor * PrerequisiteActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319914)

Комментарий исходника

```
Remove tick dependency on PrerequisiteActor.
```

<a id="sym-1285657"></a>

## UActorComponent::RemoveTickPrerequisiteComponent

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1367 · prototype

```
void UActorComponent::RemoveTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319915)

Комментарий исходника

```
Remove tick dependency on PrerequisiteComponent.
```

<a id="sym-1285658"></a>

## UActorComponent::ReceiveTick

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1371 · prototype

```
void UActorComponent::ReceiveTick(float DeltaSeconds)
```

Явное объявление · строки 1371–1371

```
1371 Объявляет событие UActorComponent::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285659"></a>

## UActorComponent::ReceiveAsyncPhysicsTick

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1375 · prototype

```
void UActorComponent::ReceiveAsyncPhysicsTick(float DeltaSeconds,float SimSeconds)
```

Явное объявление · строки 1375–1375

```
1375 Объявляет событие UActorComponent::ReceiveAsyncPhysicsTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1285660"></a>

## UActorComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1384 · function

```
void UActorComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

Границы Ctags · строки 1384–1384

```
1384 Пустое тело функции.
```

<a id="sym-1285661"></a>

## UActorComponent::CanEverAffectNavigation

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1387 · prototype

```
bool UActorComponent::CanEverAffectNavigation() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285680)

Комментарий исходника

```
Can this component potentially influence navigation
```

<a id="sym-1285662"></a>

## UActorComponent::SetCanEverAffectNavigation

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1396 · prototype

```
void UActorComponent::SetCanEverAffectNavigation(bool bRelevant)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319967)

Комментарий исходника

```
Sets value of bCanEverAffectNavigation flag and update navigation octree if needed.
@note This flag influences the required updates when setting other properties associated
to the navigation data (e.g., transform, primitive, mesh, etc.).
So when setting it to 'true' it is more efficient to set the other properties first,
otherwise ('false') it is more efficient to set this one first, then the other properties.
```

<a id="sym-1285663"></a>

## UActorComponent::IsNavigationRelevant

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1399 · function

```
bool UActorComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1399–1399

```
1399 Возвращает false
```

<a id="sym-1285664"></a>

## UActorComponent::IsHLODRelevant

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1402 · function

```
bool UActorComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1402–1402

```
1402 Возвращает false
```

<a id="sym-1285665"></a>

## UActorComponent::GetHLODProxyComponents

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1406 · function

```
TArray<UActorComponent * > UActorComponent::GetHLODProxyComponents() const
```

AST · строки 1406–1406

```
1406 Возвращает TArray<UActorComponent*>()
```

<a id="sym-1285666"></a>

## UActorComponent::ComputeHLODHash

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1409 · function

```
void UActorComponent::ComputeHLODHash(class FHLODHashBuilder & HashBuilder) const
```

AST · строки 1409–1409

```
1409 Пустое тело функции.
```

<a id="sym-1285667"></a>

## UActorComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1415 · prototype

```
UActorComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMarkRenderStateDirty,UActorComponent &)
```

Явное объявление · строки 1415–1415

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMarkRenderStateDirty,UActorComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1285668"></a>

## UActorComponent::CanBeHLODRelevant

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1422 · prototype

```
bool UActorComponent::CanBeHLODRelevant(const UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319976)

Комментарий исходника

```
Utility method used by subclasses to test basic conditions a component must fulfill to be considered HLOD relevant.
```

<a id="sym-1285669"></a>

## UActorComponent::HandleCanEverAffectNavigationChange

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1428 · prototype

```
void UActorComponent::HandleCanEverAffectNavigationChange(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319968)

Комментарий исходника

```
Makes sure navigation system has up to date information regarding component's navigation relevancy 
and if it can affect navigation at all 
@param bForceUpdate by default updating navigation system will take place only if the component has
	already been registered. Setting bForceUpdate to true overrides that check
```

<a id="sym-1285670"></a>

## UActorComponent::SetAsyncPhysicsTickEnabled

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1435 · prototype

```
void UActorComponent::SetAsyncPhysicsTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319876)

Комментарий исходника

```
Sets bAsyncPhysicsTickEnabled which determines whether this component will receive a call to AsyncPhysicsTickComponent (in code) and ReceiveAsyncPhysicsTick (a Blueprint implementable event).
These functions will execute on the game thread and are allowed to read and write both Physics Thread (PT) and Game Thread (GT) Data .
Performance Warning: This will cause both threads to halt and force a full sync of data between PT and GT. The PT will block until the GT is done executing all AsyncPhysicsTick functions.
```

<a id="sym-1285671"></a>

## UActorComponent::DeferRemoveAsyncPhysicsTick

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1439 · prototype

```
void UActorComponent::DeferRemoveAsyncPhysicsTick()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319877)

Комментарий исходника

```
Defers the call to SetAsyncPhysicsTickEnabled(false) to the next async tick. This allows you to remove the
 async physics tick callback within the async physics tick safely.
```

<a id="sym-1285672"></a>

## UActorComponent::Tick

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1444 · function

```
void UActorComponent::Tick(float DeltaTime)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1444–1444

```
1444 Вызывает check(0)
```

<a id="sym-1285673"></a>

## UActorComponent::ClearNeedEndOfFrameUpdate_Internal

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1447 · prototype

```
void UActorComponent::ClearNeedEndOfFrameUpdate_Internal()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319922)

<a id="sym-1285674"></a>

## UActorComponent::RegisterAsyncPhysicsTickEnabled

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1449 · prototype

```
void UActorComponent::RegisterAsyncPhysicsTickEnabled(bool bRegister)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319875)

<a id="sym-1285675"></a>

## UActorComponent::SetIsReplicatedByDefault

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1471 · prototype

```
void UActorComponent::SetIsReplicatedByDefault(const bool bNewReplicates)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319972)

Комментарий исходника

```
Sets the value of bReplicates without causing other side effects to this instance.
This should only be called during component construction.

This method exists only to allow code to directly modify bReplicates to maintain existing
behavior.
```

<a id="sym-1285676"></a>

## UActorComponent::GetReplicatesPropertyName

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1479 · function

```
const FName UActorComponent::GetReplicatesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UActorComponent, bReplicates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1479–1482

```
1481 Возвращает GET_MEMBER_NAME_CHECKED(UActorComponent, bReplicates)
```

<a id="sym-1285677"></a>

## UActorComponent::SetActiveFlag

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1491 · prototype

```
void UActorComponent::SetActiveFlag(const bool bNewIsActive)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319973)

Комментарий исходника

```
Sets the value of bIsActive without causing other side effects to this instance.

Activate, Deactivate, and SetActive are preferred in most cases because they respect virtual behavior.
```

<a id="sym-1285678"></a>

## UActorComponent::OwnerNeedsInitialization

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1498 · prototype

```
bool UActorComponent::OwnerNeedsInitialization() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319974)

Комментарий исходника

```
Convenience method for testing whether or not our owner is still being constructed / initialized.
```

<a id="sym-1285679"></a>

## UActorComponent::NeedsInitialization

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1501 · prototype

```
bool UActorComponent::NeedsInitialization() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319975)

Комментарий исходника

```
Convenience method for testing whether or not we are still be constructed / initialized.
```

<a id="sym-1285680"></a>

## UActorComponent::CanEverAffectNavigation

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1507 · function

```
bool UActorComponent::CanEverAffectNavigation() const
```

AST · строки 1507–1510

```
1509 Возвращает bCanEverAffectNavigation
```

<a id="sym-1285681"></a>

## UActorComponent::IsNetSimulating

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1512 · function

```
bool UActorComponent::IsNetSimulating() const
```

AST · строки 1512–1515

```
1514 Возвращает GetIsReplicated() && GetOwnerRole() != ROLE_Authority
```

<a id="sym-1285682"></a>

## UActorComponent::GetNetMode

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1517 · function

```
ENetMode UActorComponent::GetNetMode() const
```

AST · строки 1517–1526

```
1520 Если (IsRunningDedicatedServer())
1522   Возвращает NM_DedicatedServer
1525 Возвращает InternalGetNetMode()
```

<a id="sym-1285683"></a>

## UActorComponent::IsNetMode

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1528 · function

```
bool UActorComponent::IsNetMode(ENetMode Mode) const
```

AST · строки 1528–1544

```
1530 Ветка препроцессора — #if UE_EDITOR
1532   Возвращает GetNetMode() == Mode
1533   Ветка препроцессора — #else
1535     Если (Mode == NM_DedicatedServer)
1537       Возвращает IsRunningDedicatedServer()
1539     Иначе
1541       Возвращает !IsRunningDedicatedServer() && (InternalGetNetMode() == Mode)
```

<a id="sym-1285684"></a>

## UActorComponent::ClearNeedEndOfFrameUpdate

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1546 · function

```
void UActorComponent::ClearNeedEndOfFrameUpdate()
```

AST · строки 1546–1552

```
1548 Если (MarkedForEndOfFrameUpdateState != 0)
1550   Вызывает ClearNeedEndOfFrameUpdate_Internal()
```

<a id="sym-1285685"></a>

## UActorComponent::GetOwner

Source/Runtime/Engine/Classes/Components/ActorComponent.h, строка 1554 · function

```
AActor * UActorComponent::GetOwner() const
```

AST · строки 1554–1571

```
1556 Ветка препроцессора — #if WITH_EDITOR
1558   Если (bCanUseCachedOwner)
1560     Вызывает checkSlow(OwnerPrivate == GetActorOwnerNoninline())
1561     Возвращает OwnerPrivate
1563   Иначе
1565     Возвращает GetActorOwnerNoninline()
1567   Ветка препроцессора — #else
1568     Вызывает checkSlow(OwnerPrivate == GetActorOwnerNoninline())
1569     Возвращает OwnerPrivate
```

<a id="sym-1285686"></a>

## FActorPrimitiveComponentInterface::IsRenderStateCreated

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 10 · prototype

```
bool FActorPrimitiveComponentInterface::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319977)

<a id="sym-1285687"></a>

## FActorPrimitiveComponentInterface::IsRenderStateDirty

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 11 · prototype

```
bool FActorPrimitiveComponentInterface::IsRenderStateDirty() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319978)

<a id="sym-1285688"></a>

## FActorPrimitiveComponentInterface::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 12 · prototype

```
bool FActorPrimitiveComponentInterface::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319979)

<a id="sym-1285689"></a>

## FActorPrimitiveComponentInterface::IsRegistered

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 13 · prototype

```
bool FActorPrimitiveComponentInterface::IsRegistered() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319980)

<a id="sym-1285690"></a>

## FActorPrimitiveComponentInterface::IsUnreachable

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 14 · prototype

```
bool FActorPrimitiveComponentInterface::IsUnreachable() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319981)

<a id="sym-1285691"></a>

## FActorPrimitiveComponentInterface::IsStaticMobility

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 15 · prototype

```
bool FActorPrimitiveComponentInterface::IsStaticMobility() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319982)

<a id="sym-1285692"></a>

## FActorPrimitiveComponentInterface::IsMipStreamingForced

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 16 · prototype

```
bool FActorPrimitiveComponentInterface::IsMipStreamingForced() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319983)

<a id="sym-1285693"></a>

## FActorPrimitiveComponentInterface::GetWorld

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 18 · prototype

```
UWorld * FActorPrimitiveComponentInterface::GetWorld() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319984)

<a id="sym-1285694"></a>

## FActorPrimitiveComponentInterface::GetScene

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 19 · prototype

```
FSceneInterface * FActorPrimitiveComponentInterface::GetScene() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319985)

<a id="sym-1285695"></a>

## FActorPrimitiveComponentInterface::GetSceneProxy

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 20 · prototype

```
FPrimitiveSceneProxy * FActorPrimitiveComponentInterface::GetSceneProxy() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319986)

<a id="sym-1285696"></a>

## FActorPrimitiveComponentInterface::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 21 · prototype

```
void FActorPrimitiveComponentInterface::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319987)

<a id="sym-1285697"></a>

## FActorPrimitiveComponentInterface::MarkRenderStateDirty

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 22 · prototype

```
void FActorPrimitiveComponentInterface::MarkRenderStateDirty()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319988)

<a id="sym-1285698"></a>

## FActorPrimitiveComponentInterface::DestroyRenderState

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 23 · prototype

```
void FActorPrimitiveComponentInterface::DestroyRenderState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319990)

<a id="sym-1285699"></a>

## FActorPrimitiveComponentInterface::CreateRenderState

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 24 · prototype

```
void FActorPrimitiveComponentInterface::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319991)

<a id="sym-1285700"></a>

## FActorPrimitiveComponentInterface::PrecachePSOs

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 25 · prototype

```
void FActorPrimitiveComponentInterface::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320010)

<a id="sym-1285701"></a>

## FActorPrimitiveComponentInterface::GetName

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 27 · prototype

```
FString FActorPrimitiveComponentInterface::GetName() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319992)

<a id="sym-1285702"></a>

## FActorPrimitiveComponentInterface::GetFullName

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 28 · prototype

```
FString FActorPrimitiveComponentInterface::GetFullName() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319993)

<a id="sym-1285703"></a>

## FActorPrimitiveComponentInterface::GetTransform

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 29 · prototype

```
FTransform FActorPrimitiveComponentInterface::GetTransform() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319994)

<a id="sym-1285704"></a>

## FActorPrimitiveComponentInterface::GetBounds

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 30 · prototype

```
const FBoxSphereBounds & FActorPrimitiveComponentInterface::GetBounds() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319995)

<a id="sym-1285705"></a>

## FActorPrimitiveComponentInterface::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 31 · prototype

```
float FActorPrimitiveComponentInterface::GetLastRenderTimeOnScreen() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319996)

<a id="sym-1285706"></a>

## FActorPrimitiveComponentInterface::GetPrimitiveStats

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 32 · prototype

```
void FActorPrimitiveComponentInterface::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319997)

<a id="sym-1285707"></a>

## FActorPrimitiveComponentInterface::GetUObject

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 34 · prototype

```
UObject * FActorPrimitiveComponentInterface::GetUObject()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319998)

<a id="sym-1285708"></a>

## FActorPrimitiveComponentInterface::GetUObject

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 35 · prototype

```
const UObject * FActorPrimitiveComponentInterface::GetUObject() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319999)

<a id="sym-1285709"></a>

## FActorPrimitiveComponentInterface::GetOwner

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 36 · prototype

```
UObject * FActorPrimitiveComponentInterface::GetOwner() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1320000)

<a id="sym-1285710"></a>

## FActorPrimitiveComponentInterface::GetOwnerName

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 37 · prototype

```
FString FActorPrimitiveComponentInterface::GetOwnerName() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320001)

<a id="sym-1285711"></a>

## FActorPrimitiveComponentInterface::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 38 · prototype

```
FPrimitiveSceneProxy * FActorPrimitiveComponentInterface::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320002)

<a id="sym-1285712"></a>

## FActorPrimitiveComponentInterface::GetStreamingState

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 40 · prototype

```
FRenderAssetOwnerStreamingState & FActorPrimitiveComponentInterface::GetStreamingState() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320003)

<a id="sym-1285713"></a>

## FActorPrimitiveComponentInterface::GetComponentLevel

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 41 · prototype

```
ULevel * FActorPrimitiveComponentInterface::GetComponentLevel() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320004)

<a id="sym-1285714"></a>

## FActorPrimitiveComponentInterface::GetLODParentPrimitive

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 42 · prototype

```
IPrimitiveComponent * FActorPrimitiveComponentInterface::GetLODParentPrimitive() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320005)

<a id="sym-1285715"></a>

## FActorPrimitiveComponentInterface::GetMinDrawDistance

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 43 · prototype

```
float FActorPrimitiveComponentInterface::GetMinDrawDistance() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320006)

<a id="sym-1285716"></a>

## FActorPrimitiveComponentInterface::GetStreamingScale

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 44 · prototype

```
float FActorPrimitiveComponentInterface::GetStreamingScale() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320007)

<a id="sym-1285717"></a>

## FActorPrimitiveComponentInterface::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 46 · prototype

```
void FActorPrimitiveComponentInterface::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319989)

<a id="sym-1285718"></a>

## FActorPrimitiveComponentInterface::GetStreamableNaniteAsset

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 47 · prototype

```
UStreamableRenderAsset * FActorPrimitiveComponentInterface::GetStreamableNaniteAsset() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320008)

<a id="sym-1285719"></a>

## FActorPrimitiveComponentInterface::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 48 · prototype

```
void FActorPrimitiveComponentInterface::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320009)

<a id="sym-1285720"></a>

## FActorPrimitiveComponentInterface::CreateMeshHitProxy

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 51 · prototype

```
HHitProxy * FActorPrimitiveComponentInterface::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320011)

<a id="sym-1285721"></a>

## FActorPrimitiveComponentInterface::CreatePrimitiveHitProxies

Source/Runtime/Engine/Classes/Components/ActorPrimitiveComponentInterface.h, строка 53 · prototype

```
HHitProxy * FActorPrimitiveComponentInterface::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347264)

<a id="sym-1285722"></a>

## FActorSkinnedMeshComponentInterface::PostAssetCompilation

Source/Runtime/Engine/Classes/Components/ActorSkinnedMeshComponentInterface.h, строка 11 · prototype

```
void FActorSkinnedMeshComponentInterface::PostAssetCompilation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320012)

<a id="sym-1285723"></a>

## FActorSkinnedMeshComponentInterface::PostSkeletalHierarchyChange

Source/Runtime/Engine/Classes/Components/ActorSkinnedMeshComponentInterface.h, строка 12 · prototype

```
void FActorSkinnedMeshComponentInterface::PostSkeletalHierarchyChange()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320013)

<a id="sym-1285724"></a>

## FActorSkinnedMeshComponentInterface::GetSkinnedAsset

Source/Runtime/Engine/Classes/Components/ActorSkinnedMeshComponentInterface.h, строка 14 · prototype

```
USkinnedAsset * FActorSkinnedMeshComponentInterface::GetSkinnedAsset() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320014)

<a id="sym-1285725"></a>

## FActorSkinnedMeshComponentInterface::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ActorSkinnedMeshComponentInterface.h, строка 15 · prototype

```
IPrimitiveComponent * FActorSkinnedMeshComponentInterface::GetPrimitiveComponentInterface()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320015)

<a id="sym-1285726"></a>

## FActorStaticMeshComponentInterface::OnMeshRebuild

Source/Runtime/Engine/Classes/Components/ActorStaticMeshComponentInterface.h, строка 11 · prototype

```
void FActorStaticMeshComponentInterface::OnMeshRebuild(bool bRenderDataChanged)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320016)

<a id="sym-1285727"></a>

## FActorStaticMeshComponentInterface::PreStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/ActorStaticMeshComponentInterface.h, строка 12 · prototype

```
void FActorStaticMeshComponentInterface::PreStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320017)

<a id="sym-1285728"></a>

## FActorStaticMeshComponentInterface::PostStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/ActorStaticMeshComponentInterface.h, строка 13 · prototype

```
void FActorStaticMeshComponentInterface::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320018)

<a id="sym-1285729"></a>

## FActorStaticMeshComponentInterface::GetStaticMesh

Source/Runtime/Engine/Classes/Components/ActorStaticMeshComponentInterface.h, строка 15 · prototype

```
UStaticMesh * FActorStaticMeshComponentInterface::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320019)

<a id="sym-1285730"></a>

## FActorStaticMeshComponentInterface::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ActorStaticMeshComponentInterface.h, строка 16 · prototype

```
IPrimitiveComponent * FActorStaticMeshComponentInterface::GetPrimitiveComponentInterface()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320020)

<a id="sym-1285731"></a>

## UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 33 · prototype

```
UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FApplicationLifetimeDelegate)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplicationLifetimeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1285732"></a>

## UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 34 · prototype

```
UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnTemperatureChangeDelegate,ETemperatureSeverityType,Severity)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTemperatureChangeDelegate,ETemperatureSeverityType,Severity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1285733"></a>

## UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 35 · prototype

```
UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLowPowerModeDelegate,bool,bInLowPowerMode)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLowPowerModeDelegate,bool,bInLowPowerMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1285734"></a>

## UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 67 · prototype

```
UApplicationLifecycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FApplicationStartupArgumentsDelegate,const TArray<FString> &,StartupArguments)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplicationStartupArgumentsDelegate,const TArray<FString> &,StartupArguments). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1285735"></a>

## UApplicationLifecycleComponent::OnRegister

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 82 · prototype

```
void UApplicationLifecycleComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320022)

<a id="sym-1285736"></a>

## UApplicationLifecycleComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 83 · prototype

```
void UApplicationLifecycleComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320023)

<a id="sym-1285737"></a>

## UApplicationLifecycleComponent::ApplicationWillDeactivateDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 87 · function

```
void UApplicationLifecycleComponent::ApplicationWillDeactivateDelegate_Handler()
```

Передаёт управление ApplicationWillDeactivateDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает ApplicationWillDeactivateDelegate.Broadcast()
```

<a id="sym-1285738"></a>

## UApplicationLifecycleComponent::ApplicationHasReactivatedDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 88 · function

```
void UApplicationLifecycleComponent::ApplicationHasReactivatedDelegate_Handler()
```

Передаёт управление ApplicationHasReactivatedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает ApplicationHasReactivatedDelegate.Broadcast()
```

<a id="sym-1285739"></a>

## UApplicationLifecycleComponent::ApplicationWillEnterBackgroundDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 89 · function

```
void UApplicationLifecycleComponent::ApplicationWillEnterBackgroundDelegate_Handler()
```

Передаёт управление ApplicationWillEnterBackgroundDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает ApplicationWillEnterBackgroundDelegate.Broadcast()
```

<a id="sym-1285740"></a>

## UApplicationLifecycleComponent::ApplicationHasEnteredForegroundDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 90 · function

```
void UApplicationLifecycleComponent::ApplicationHasEnteredForegroundDelegate_Handler()
```

Передаёт управление ApplicationHasEnteredForegroundDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает ApplicationHasEnteredForegroundDelegate.Broadcast()
```

<a id="sym-1285741"></a>

## UApplicationLifecycleComponent::ApplicationWillTerminateDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 91 · function

```
void UApplicationLifecycleComponent::ApplicationWillTerminateDelegate_Handler()
```

Передаёт управление ApplicationWillTerminateDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает ApplicationWillTerminateDelegate.Broadcast()
```

<a id="sym-1285742"></a>

## UApplicationLifecycleComponent::ApplicationShouldUnloadResourcesDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 92 · function

```
void UApplicationLifecycleComponent::ApplicationShouldUnloadResourcesDelegate_Handler()
```

Передаёт управление ApplicationShouldUnloadResourcesDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает ApplicationShouldUnloadResourcesDelegate.Broadcast()
```

<a id="sym-1285743"></a>

## UApplicationLifecycleComponent::ApplicationReceivedStartupArgumentsDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 93 · function

```
void UApplicationLifecycleComponent::ApplicationReceivedStartupArgumentsDelegate_Handler(const TArray<FString> & StartupArguments)
```

Передаёт управление ApplicationReceivedStartupArgumentsDelegate.Broadcast с аргументами StartupArguments. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает ApplicationReceivedStartupArgumentsDelegate.Broadcast(StartupArguments)
```

<a id="sym-1285744"></a>

## UApplicationLifecycleComponent::OnTemperatureChangeDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 94 · function

```
void UApplicationLifecycleComponent::OnTemperatureChangeDelegate_Handler(FCoreDelegates::ETemperatureSeverity Severity)
```

AST · строки 94–94

```
94 Вызывает OnTemperatureChangeDelegate.Broadcast((ETemperatureSeverityType)Severity)
```

<a id="sym-1285745"></a>

## UApplicationLifecycleComponent::OnLowPowerModeDelegate_Handler

Source/Runtime/Engine/Classes/Components/ApplicationLifecycleComponent.h, строка 95 · function

```
void UApplicationLifecycleComponent::OnLowPowerModeDelegate_Handler(bool bInLowerPowerMode)
```

Передаёт управление OnLowPowerModeDelegate.Broadcast с аргументами bInLowerPowerMode. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает OnLowPowerModeDelegate.Broadcast(bInLowerPowerMode)
```

<a id="sym-1285746"></a>

## UArrowComponent::SetArrowColor

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 66 · prototype

```
void UArrowComponent::SetArrowColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320038)

Комментарий исходника

```
Updates the arrow's colour, and tells it to refresh
```

<a id="sym-1285747"></a>

## UArrowComponent::SetArrowFColor

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 69 · prototype

```
void UArrowComponent::SetArrowFColor(FColor NewColor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320039)

<a id="sym-1285748"></a>

## UArrowComponent::SetArrowSize

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 72 · prototype

```
void UArrowComponent::SetArrowSize(float NewSize)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320040)

<a id="sym-1285749"></a>

## UArrowComponent::SetArrowLength

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 75 · prototype

```
void UArrowComponent::SetArrowLength(float NewLength)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320041)

<a id="sym-1285750"></a>

## UArrowComponent::SetScreenSize

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 78 · prototype

```
void UArrowComponent::SetScreenSize(float NewScreenSize)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320042)

<a id="sym-1285751"></a>

## UArrowComponent::SetIsScreenSizeScaled

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 81 · prototype

```
void UArrowComponent::SetIsScreenSizeScaled(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320043)

<a id="sym-1285752"></a>

## UArrowComponent::SetTreatAsASprite

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 84 · prototype

```
void UArrowComponent::SetTreatAsASprite(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320044)

<a id="sym-1285753"></a>

## UArrowComponent::SetUseInEditorScaling

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 87 · prototype

```
void UArrowComponent::SetUseInEditorScaling(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320045)

<a id="sym-1285754"></a>

## UArrowComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 90 · prototype

```
FPrimitiveSceneProxy * UArrowComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320034)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1285755"></a>

## UArrowComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 92 · prototype

```
bool UArrowComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320035)

<a id="sym-1285756"></a>

## UArrowComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 93 · prototype

```
bool UArrowComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320036)

<a id="sym-1285757"></a>

## UArrowComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 98 · prototype

```
FBoxSphereBounds UArrowComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320037)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1285758"></a>

## UArrowComponent::SetEditorScale

Source/Runtime/Engine/Classes/Components/ArrowComponent.h, строка 103 · prototype

```
void UArrowComponent::SetEditorScale(float InEditorScale)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320046)

Комментарий исходника

```
Set the scale that we use when rendering in-editor
```

<a id="sym-1285759"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 61 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAudioFinished)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1285760"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 64 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioFinishedNative,UAudioComponent *)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioFinishedNative,UAudioComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1285761"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 67 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnQueueSubtitles,const TArray<struct FSubtitleCue> &,Subtitles,float,CueDuration)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueueSubtitles,const TArray<struct FSubtitleCue> &,Subtitles,float,CueDuration). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1285762"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 70 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAudioPlayStateChanged,EAudioComponentPlayState,PlayState)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPlayStateChanged,EAudioComponentPlayState,PlayState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1285763"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 73 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioPlayStateChangedNative,const UAudioComponent *,EAudioComponentPlayState)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPlayStateChangedNative,const UAudioComponent *,EAudioComponentPlayState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1285764"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 76 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAudioVirtualizationChanged,bool,bIsVirtualized)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioVirtualizationChanged,bool,bIsVirtualized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1285765"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 79 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioVirtualizationChangedNative,const UAudioComponent *,bool)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioVirtualizationChangedNative,const UAudioComponent *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1285766"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 85 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAudioPlaybackPercent,const USoundWave *,PlayingSoundWave,const float,PlaybackPercent)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPlaybackPercent,const USoundWave *,PlayingSoundWave,const float,PlaybackPercent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1285767"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 88 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAudioPlaybackPercentNative,const UAudioComponent *,const USoundWave *,const float)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPlaybackPercentNative,const UAudioComponent *,const USoundWave *,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1285768"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 94 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAudioSingleEnvelopeValue,const class USoundWave *,PlayingSoundWave,const float,EnvelopeValue)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioSingleEnvelopeValue,const class USoundWave *,PlayingSoundWave,const float,EnvelopeValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1285769"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 97 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAudioSingleEnvelopeValueNative,const UAudioComponent *,const USoundWave *,const float)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioSingleEnvelopeValueNative,const UAudioComponent *,const USoundWave *,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1285770"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 103 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnAudioMultiEnvelopeValue,const float,AverageEnvelopeValue,const float,MaxEnvelope,const int32,NumWaveInstances)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioMultiEnvelopeValue,const float,AverageEnvelopeValue,const float,MaxEnvelope,const int32,NumWaveInstances). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1285771"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 106 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnAudioMultiEnvelopeValueNative,const UAudioComponent *,const float,const float,const int32)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioMultiEnvelopeValueNative,const UAudioComponent *,const float,const float,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1285772"></a>

## UInitialActiveSoundParams::Reset

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 154 · function

```
void UInitialActiveSoundParams::Reset(int32 ReserveSize=0)
```

Передаёт управление AudioParams.Reset с аргументами ReserveSize. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает AudioParams.Reset(ReserveSize)
```

<a id="sym-1285773"></a>

## UAudioComponent::SetOverrideAttenuation

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 216 · prototype

```
void UAudioComponent::SetOverrideAttenuation(bool bInOverrideAttenuation)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320104)

<a id="sym-1285774"></a>

## UAudioComponent::SetAttenuationSettings

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 383 · prototype

```
void UAudioComponent::SetAttenuationSettings(USoundAttenuation * InAttenuationSettings)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320100)

<a id="sym-1285775"></a>

## UAudioComponent::SetAttenuationOverrides

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 390 · prototype

```
void UAudioComponent::SetAttenuationOverrides(const FSoundAttenuationSettings & InAttenuationOverrides)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320102)

<a id="sym-1285776"></a>

## UAudioComponent::SetSound

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 489 · prototype

```
void UAudioComponent::SetSound(USoundBase * NewSound)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320063)

Комментарий исходника

```
Set what sound is played by this component
```

<a id="sym-1285777"></a>

## UAudioComponent::FadeIn

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 500 · prototype

```
void UAudioComponent::FadeIn(float FadeInDuration,float FadeVolumeLevel=1.0f,float StartTime=0.0f,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320079)

Комментарий исходника

```
This function allows designers to call Play on an Audio Component instance while applying a volume curve over time. 
Parameters allow designers to indicate the duration of the fade, the curve shape, and the start time if seeking into the sound.

@param FadeInDuration How long it should take to reach the FadeVolumeLevel
@param FadeVolumeLevel The percentage of the AudioComponents's calculated volume to fade to
@param FadeCurve The curve to use when interpolating between the old and new volume
```

<a id="sym-1285778"></a>

## UAudioComponent::FadeOut

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 511 · prototype

```
void UAudioComponent::FadeOut(float FadeOutDuration,float FadeVolumeLevel,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320080)

Комментарий исходника

```
This function allows designers to call a delayed Stop on an Audio Component instance while applying a
volume curve over time. Parameters allow designers to indicate the duration of the fade and the curve shape.

@param FadeOutDuration how long it should take to reach the FadeVolumeLevel
@param FadeVolumeLevel the percentage of the AudioComponents's calculated volume in which to fade to
@param FadeCurve The curve to use when interpolating between the old and new volume
```

<a id="sym-1285779"></a>

## UAudioComponent::Play

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 517 · prototype

```
void UAudioComponent::Play(float StartTime=0.0f)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320072)

Комментарий исходника

```
Begins playing the targeted Audio Component's sound at the designated Start Time, seeking into a sound.
@param StartTime The offset, in seconds, to begin reading the sound at
```

<a id="sym-1285780"></a>

## UAudioComponent::PlayQuantized

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 521 · prototype

```
void UAudioComponent::PlayQuantized(const UObject * WorldContextObject,UQuartzClockHandle * & InClockHandle,FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,float InStartTime=0.f,float InFadeInDuration=0.f,float InFadeVolumeLevel=1.f,EAudioFaderCurve InFadeCurve=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320074)

Комментарий исходника

```
Start a sound playing on an audio component on a given quantization boundary with the handle to an existing clock
```

<a id="sym-1285781"></a>

## UAudioComponent::SetBoolParameter

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 534 · function

```
void UAudioComponent::SetBoolParameter(FName InName,bool InBool)
```

Возвращает результат ISoundParameterControllerInterface::SetBoolParameter с аргументами InName, InBool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает ISoundParameterControllerInterface::SetBoolParameter(InName, InBool)
```

<a id="sym-1285782"></a>

## UAudioComponent::SetIntParameter

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 541 · function

```
void UAudioComponent::SetIntParameter(FName InName,int32 InInt)
```

Возвращает результат ISoundParameterControllerInterface::SetIntParameter с аргументами InName, InInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает ISoundParameterControllerInterface::SetIntParameter(InName, InInt)
```

<a id="sym-1285783"></a>

## UAudioComponent::SetFloatParameter

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 548 · function

```
void UAudioComponent::SetFloatParameter(FName InName,float InFloat)
```

Возвращает результат ISoundParameterControllerInterface::SetFloatParameter с аргументами InName, InFloat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает ISoundParameterControllerInterface::SetFloatParameter(InName, InFloat)
```

<a id="sym-1285784"></a>

## UAudioComponent::ResetParameters

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 553 · prototype

```
void UAudioComponent::ResetParameters()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320084)

<a id="sym-1285785"></a>

## UAudioComponent::PlayQueuedQuantizedInternal

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 579 · prototype

```
void UAudioComponent::PlayQueuedQuantizedInternal(const UObject * WorldContextObject,FAudioComponentCommandInfo InCommandInfo)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320075)

Комментарий исходника

```
For if this is being played through a sound queued through Quartz
```

<a id="sym-1285786"></a>

## UAudioComponent::Stop

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 583 · prototype

```
void UAudioComponent::Stop()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320085)

Комментарий исходника

```
Stop an audio component's sound, issue any delegates if needed
```

<a id="sym-1285787"></a>

## UAudioComponent::StopDelayed

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 587 · prototype

```
void UAudioComponent::StopDelayed(float DelayTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320086)

Комментарий исходника

```
Cues request to stop sound after the provided delay (in seconds), stopping immediately if delay is zero or negative
```

<a id="sym-1285788"></a>

## UAudioComponent::SetPaused

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 591 · prototype

```
void UAudioComponent::SetPaused(bool bPause)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320088)

Комментарий исходника

```
Pause an audio component playing its sound cue, issue any delegates if needed
```

<a id="sym-1285789"></a>

## UAudioComponent::IsPlaying

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 597 · prototype

```
bool UAudioComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320093)

Комментарий исходника

```
Returns TRUE if the targeted Audio Component’s sound is playing.
 Doesn't indicate if the sound is paused or fading in/out. Use GetPlayState() to get the full play state.
```

<a id="sym-1285790"></a>

## UAudioComponent::IsVirtualized

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 601 · prototype

```
bool UAudioComponent::IsVirtualized() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320094)

Комментарий исходника

```
Returns if the sound is virtualized.
```

<a id="sym-1285791"></a>

## UAudioComponent::GetPlayState

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 605 · prototype

```
EAudioComponentPlayState UAudioComponent::GetPlayState() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320095)

Комментарий исходника

```
Returns the enumerated play states of the audio component.
```

<a id="sym-1285792"></a>

## UAudioComponent::AdjustVolume

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 613 · prototype

```
void UAudioComponent::AdjustVolume(float AdjustVolumeDuration,float AdjustVolumeLevel,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320081)

Комментарий исходника

```
This function allows designers to trigger an adjustment to the sound instance’s playback Volume with options for smoothly applying a curve over time.
@param AdjustVolumeDuration The length of time in which to interpolate between the initial volume and the new volume.
@param AdjustVolumeLevel The new volume to set the Audio Component to.
@param FadeCurve The curve used when interpolating between the old and new volume.
```

<a id="sym-1285793"></a>

## UAudioComponent::SetWaveParameter

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 622 · prototype

```
void UAudioComponent::SetWaveParameter(FName InName,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320113)

Комментарий исходника

```
Sets the parameter matching the name indicated to the provided Wave. Provided for convenience/backward compatibility
with SoundCues (The parameter interface supports any object and is up to the system querying it to determine whether
it is a valid type).
@param InName The name of the parameter to assign the wave to.
@param InWave The wave value to set.
```

<a id="sym-1285794"></a>

## UAudioComponent::SetVolumeMultiplier

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 626 · prototype

```
void UAudioComponent::SetVolumeMultiplier(float NewVolumeMultiplier)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320114)

Комментарий исходника

```
Set a new volume multiplier
```

<a id="sym-1285795"></a>

## UAudioComponent::SetPitchMultiplier

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 630 · prototype

```
void UAudioComponent::SetPitchMultiplier(float NewPitchMultiplier)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320116)

Комментарий исходника

```
Set a new pitch multiplier
```

<a id="sym-1285796"></a>

## UAudioComponent::SetUISound

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 634 · prototype

```
void UAudioComponent::SetUISound(bool bInUISound)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320118)

Комментарий исходника

```
Set whether sounds generated by this audio component should be considered UI sounds
```

<a id="sym-1285797"></a>

## UAudioComponent::AdjustAttenuation

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 638 · prototype

```
void UAudioComponent::AdjustAttenuation(const FSoundAttenuationSettings & InAttenuationSettings)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320120)

Комментарий исходника

```
This function is used to modify the Attenuation Settings on the targeted Audio Component instance. It is worth noting that Attenuation Settings are only passed to new Active Sounds on start, so modified Attenuation data should be set before sound playback.
```

<a id="sym-1285798"></a>

## UAudioComponent::SetSubmixSend

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 644 · prototype

```
void UAudioComponent::SetSubmixSend(USoundSubmixBase * Submix,float SendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320122)

Комментарий исходника

```
Allows designers to target a specific Audio Component instance’s sound set the send level (volume of sound copied) to the indicated Submix.
@param Submix The Submix to send the signal to.
@param SendLevel The scalar used to alter the volume of the copied signal.
```

<a id="sym-1285799"></a>

## UAudioComponent::SetSourceBusSendPreEffect

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 653 · prototype

```
void UAudioComponent::SetSourceBusSendPreEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320126)

Комментарий исходника

```
Allows designers to target a specific Audio Component instance’s sound and set the send level (volume of sound copied)
 to the indicated Source Bus. If the Source Bus is not already part of the sound’s sends, the reference will be added to
 this instance’s Override sends. This particular send occurs before the Source Effect processing chain.
@param SoundSourceBus The Bus to send the signal to.
@param SourceBusSendLevel The scalar used to alter the volume of the copied signal.
```

<a id="sym-1285800"></a>

## UAudioComponent::SetSourceBusSendPostEffect

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 662 · prototype

```
void UAudioComponent::SetSourceBusSendPostEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320127)

Комментарий исходника

```
Allows designers to target a specific Audio Component instance’s sound and set the send level (volume of sound copied)
 to the indicated Source Bus. If the Source Bus is not already part of the sound’s sends, the reference will be added to
 this instance’s Override sends. This particular send occurs after the Source Effect processing chain.
@param SoundSourceBus The Bus to send the signal to
@param SourceBusSendLevel The scalar used to alter the volume of the copied signal
```

<a id="sym-1285801"></a>

## UAudioComponent::SetSourceBusSendPostAttenuation

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 671 · prototype

```
void UAudioComponent::SetSourceBusSendPostAttenuation(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320128)

Комментарий исходника

```
Allows designers to target a specific Audio Component instance’s sound and set the send level (volume of sound copied)
 to the indicated Source Bus. If the Source Bus is not already part of the sound’s sends, the reference will be added to
 this instance’s Override sends. This particular send occurs after attenuation processing.
@param SoundSourceBus The Bus to send the signal to
@param SourceBusSendLevel The scalar used to alter the volume of the copied signal
```

<a id="sym-1285802"></a>

## UAudioComponent::SetAudioBusSendPreEffect

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 679 · prototype

```
void UAudioComponent::SetAudioBusSendPreEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320129)

Комментарий исходника

```
Sets how much audio the sound should send to the given Audio Bus (PRE Source Effects).
 if the Bus Send doesn't already exist, it will be added to the overrides on the active sound. 
@param AudioBus The Bus to send the signal to
@param AudioBusSendLevel The scalar used to alter the volume of the copied signal
```

<a id="sym-1285803"></a>

## UAudioComponent::SetAudioBusSendPostEffect

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 687 · prototype

```
void UAudioComponent::SetAudioBusSendPostEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320130)

Комментарий исходника

```
Sets how much audio the sound should send to the given Audio Bus (POST Source Effects).
 if the Audio Bus Send doesn't already exist, it will be added to the overrides on the active sound. 
@param AudioBus The Bus to send the signal to
@param AudioBusSendLevel The scalar used to alter the volume of the copied signal
```

<a id="sym-1285804"></a>

## UAudioComponent::SetAudioBusSendPostAttenuation

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 695 · prototype

```
void UAudioComponent::SetAudioBusSendPostAttenuation(UAudioBus * AudioBus,float AudioBusSendLevel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320131)

Комментарий исходника

```
Sets how much audio the sound should send to the given Audio Bus (POST Attenuation).
 if the Audio Bus Send doesn't already exist, it will be added to the overrides on the active sound. 
@param AudioBus The Bus to send the signal to
@param AudioBusSendLevel The scalar used to alter the volume of the copied signal
```

<a id="sym-1285805"></a>

## UAudioComponent::SetLowPassFilterEnabled

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 702 · prototype

```
void UAudioComponent::SetLowPassFilterEnabled(bool InLowPassFilterEnabled)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320132)

Комментарий исходника

```
When set to TRUE, enables an additional Low Pass Filter Frequency to be calculated in with the
 sound instance’s LPF total, allowing designers to set filter settings for the targeted Audio Component’s
 sound instance.
```

<a id="sym-1285806"></a>

## UAudioComponent::SetHighPassFilterEnabled

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 709 · prototype

```
void UAudioComponent::SetHighPassFilterEnabled(bool InHighPassFilterEnabled)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320134)

Комментарий исходника

```
When set to TRUE, enables an additional High Pass Filter Frequency to be calculated in with the
 sound instance’s HPF total, allowing designers to set filter settings for the targeted Audio Component’s
 sound instance.
```

<a id="sym-1285807"></a>

## UAudioComponent::SetLowPassFilterFrequency

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 715 · prototype

```
void UAudioComponent::SetLowPassFilterFrequency(float InLowPassFilterFrequency)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320136)

Комментарий исходника

```
Sets a cutoff frequency, in Hz, for the targeted Audio Component’s sound’s Low Pass Filter calculation.
 The lowest cutoff frequency from all of the sound instance’s possible LPF calculations wins.
```

<a id="sym-1285808"></a>

## UAudioComponent::SetHighPassFilterFrequency

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 721 · prototype

```
void UAudioComponent::SetHighPassFilterFrequency(float InHighPassFilterFrequency)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320138)

Комментарий исходника

```
Sets a cutoff frequency, in Hz, for the targeted Audio Component’s sound’s High Pass Filter calculation.
 The highest cutoff frequency from all of the sound instance’s possible HPF calculations wins.
```

<a id="sym-1285809"></a>

## UAudioComponent::SetOutputToBusOnly

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 725 · prototype

```
void UAudioComponent::SetOutputToBusOnly(bool bInOutputToBusOnly)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320140)

Комментарий исходника

```
Sets whether or not to output the audio to bus only.
```

<a id="sym-1285810"></a>

## UAudioComponent::HasCookedFFTData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 729 · prototype

```
bool UAudioComponent::HasCookedFFTData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320142)

Комментарий исходника

```
Queries if the sound wave playing in this audio component has cooked FFT data, returns FALSE if none found.
```

<a id="sym-1285811"></a>

## UAudioComponent::HasCookedAmplitudeEnvelopeData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 733 · prototype

```
bool UAudioComponent::HasCookedAmplitudeEnvelopeData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320143)

Комментарий исходника

```
Queries whether or not the targeted Audio Component instance’s sound has Amplitude Envelope Data, returns FALSE if none found.
```

<a id="sym-1285812"></a>

## UAudioComponent::GetCookedFFTData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 741 · prototype

```
bool UAudioComponent::GetCookedFFTData(const TArray<float> & FrequenciesToGet,TArray<FSoundWaveSpectralData> & OutSoundWaveSpectralData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320145)

Комментарий исходника

```
Retrieves the current-time cooked spectral data of the sounds playing on the audio component.
Spectral data is averaged and interpolated for all playing sounds on this audio component.
Returns true if there is data and the audio component is playing.
```

<a id="sym-1285813"></a>

## UAudioComponent::GetCookedFFTDataForAllPlayingSounds

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 749 · prototype

```
bool UAudioComponent::GetCookedFFTDataForAllPlayingSounds(TArray<FSoundWaveSpectralDataPerSound> & OutSoundWaveSpectralData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320146)

Комментарий исходника

```
Retrieves the current-time cooked spectral data of the sounds playing on the audio component.
Spectral data is not averaged or interpolated. Instead an array of data with all playing sound waves with cooked data is returned.
Returns true if there is data and the audio component is playing.
```

<a id="sym-1285814"></a>

## UAudioComponent::GetCookedEnvelopeData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 757 · prototype

```
bool UAudioComponent::GetCookedEnvelopeData(float & OutEnvelopeData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320147)

Комментарий исходника

```
Retrieves Cooked Amplitude Envelope Data at the current playback time. If there are multiple
SoundWaves playing, data is interpolated and averaged across all playing sound waves.
Returns FALSE if no data was found.
```

<a id="sym-1285815"></a>

## UAudioComponent::GetCookedEnvelopeDataForAllPlayingSounds

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 765 · prototype

```
bool UAudioComponent::GetCookedEnvelopeDataForAllPlayingSounds(TArray<FSoundWaveEnvelopeDataPerSound> & OutEnvelopeData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320148)

Комментарий исходника

```
Retrieves the current-time amplitude envelope data of the sounds playing on the audio component.
Envelope data is not averaged or interpolated. Instead an array of data with all playing sound waves with cooked data is returned.
Returns true if there is data and the audio component is playing.
```

<a id="sym-1285816"></a>

## UAudioComponent::SetModulationRouting

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 775 · prototype

```
void UAudioComponent::SetModulationRouting(const TSet<USoundModulatorBase * > & Modulators,const EModulationDestination Destination,const EModulationRouting RoutingMethod=EModulationRouting::Inherit)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320149)

Комментарий исходника

```
Sets the routing for one of the given Audio component's Modulation Destinations. This will overwrite the current settings.
To Add modulators without removing previously set ones, use AddModulators.
@param Modulators The set of modulators to apply to the given destination on the component.
@param Destination The destination to assign the modulators to.
@param RoutingMethod The routing method to use for the given modulator.
```

<a id="sym-1285817"></a>

## UAudioComponent::AddModulationRouting

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 786 · prototype

```
void UAudioComponent::AddModulationRouting(const TSet<USoundModulatorBase * > & Modulators,const EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320155)

Комментарий исходника

```
Adds the given set of Modulators to the modulators currently set on the Audio Component. This performs a logical Union, so duplicate modulators will not be added.
This function automatically sets the destination's routing method to Union, overriding whatever was set before.
To completely overwrite existing Modulation settings, use SetModulationRouting.
@param Modulators The set of modulators to add to the given destination on the component.
@param Destination The destination to add the modulators to.
@param bShouldModulationRoutingBeUpdated Whether we should get the ActiveSound to update the modulator on its next update call
```

<a id="sym-1285818"></a>

## UAudioComponent::RemoveModulationRouting

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 795 · prototype

```
void UAudioComponent::RemoveModulationRouting(const TSet<USoundModulatorBase * > & Modulators,const EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320157)

Комментарий исходника

```
Removes the given set of Modulators to the modulators currently set on the Audio Component. This performs a logical subtraction of the sets, so modulators that are not in the given set will stay.
To completely overwrite current Modulation settings, use SetModulationRouting.
@param Modulators The set of modulators to remove from the given destination on the component.
@param Destination The destination to remove the modulators from.
```

<a id="sym-1285819"></a>

## UAudioComponent::GetModulators

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 803 · prototype

```
TSet<USoundModulatorBase * > UAudioComponent::GetModulators(const EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320159)

Комментарий исходника

```
Gets the set of currently active modulators for a given Modulation Destination.
@param Destination The Destination to retrieve the Modulators from.
@return The set of of Modulators applied to this component for the given Destination.
```

<a id="sym-1285820"></a>

## UAudioComponent::PlaybackCompleted

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 805 · prototype

```
void UAudioComponent::PlaybackCompleted(uint64 AudioComponentID,bool bFailedToStart)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320090)

<a id="sym-1285821"></a>

## UAudioComponent::GetDisableParameterUpdatesWhilePlaying

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 808 · function

```
bool UAudioComponent::GetDisableParameterUpdatesWhilePlaying() const
```

AST · строки 808–808

```
808 Возвращает static_cast<bool>(bDisableParameterUpdatesWhilePlaying)
```

<a id="sym-1285822"></a>

## UAudioComponent::PlaybackCompleted

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 812 · prototype

```
void UAudioComponent::PlaybackCompleted(bool bFailedToStart)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320092)

Комментарий исходника

```
Called by the ActiveSound to inform the component that playback is finished
```

<a id="sym-1285823"></a>

## UAudioComponent::IsInAudibleRange

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 815 · prototype

```
bool UAudioComponent::IsInAudibleRange(float * OutMaxDistance) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320071)

Комментарий исходника

```
Whether or not the sound is audible.
```

<a id="sym-1285824"></a>

## UAudioComponent::SetBusSendEffectInternal

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 817 · prototype

```
void UAudioComponent::SetBusSendEffectInternal(USoundSourceBus * InSourceBus,UAudioBus * InAudioBus,float SendLevel,EBusSendType InBusSendType)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320124)

<a id="sym-1285825"></a>

## UAudioComponent::BroadcastPlayState

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 819 · prototype

```
void UAudioComponent::BroadcastPlayState()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320067)

<a id="sym-1285826"></a>

## UAudioComponent::GetAudioTimeSeconds

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 822 · prototype

```
float UAudioComponent::GetAudioTimeSeconds() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320068)

Комментарий исходника

```
Returns the owning world's "AudioTime" - affected by world pause, but not time dilation.  If no world exists, returns the application time
```

<a id="sym-1285827"></a>

## UAudioComponent::SetFadeInComplete

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 826 · prototype

```
void UAudioComponent::SetFadeInComplete()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320110)

Комментарий исходника

```
Set when the sound is finished with initial fading in
```

<a id="sym-1285828"></a>

## UAudioComponent::SetIsVirtualized

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 829 · prototype

```
void UAudioComponent::SetIsVirtualized(bool bInIsVirtualized)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320111)

Комментарий исходника

```
Sets whether or not sound instance is virtualized
```

<a id="sym-1285829"></a>

## UAudioComponent::SetSourceBufferListener

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 832 · prototype

```
void UAudioComponent::SetSourceBufferListener(const FSharedISourceBufferListenerPtr & InSourceBufferListener,bool bShouldZeroBufferAfter)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320112)

Комментарий исходника

```
Sets Source Buffer Listener
```

<a id="sym-1285830"></a>

## UAudioComponent::GetSourceBufferListener

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 835 · function

```
const FSharedISourceBufferListenerPtr & UAudioComponent::GetSourceBufferListener() const
```

Границы Ctags · строки 835–835

```
835 Возвращает SourceBufferListener
```

<a id="sym-1285831"></a>

## UAudioComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 839 · prototype

```
void UAudioComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320097)

<a id="sym-1285832"></a>

## UAudioComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 841 · prototype

```
FString UAudioComponent::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320056)

<a id="sym-1285833"></a>

## UAudioComponent::PostLoad

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 842 · prototype

```
void UAudioComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320058)

<a id="sym-1285834"></a>

## UAudioComponent::Serialize

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 843 · prototype

```
void UAudioComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320057)

<a id="sym-1285835"></a>

## UAudioComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 844 · prototype

```
void UAudioComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320055)

<a id="sym-1285836"></a>

## UAudioComponent::Activate

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 848 · prototype

```
void UAudioComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320108)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1285837"></a>

## UAudioComponent::Deactivate

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 849 · prototype

```
void UAudioComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320109)

<a id="sym-1285838"></a>

## UAudioComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 850 · prototype

```
void UAudioComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320065)

<a id="sym-1285839"></a>

## UAudioComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 851 · prototype

```
FBoxSphereBounds UAudioComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320069)

<a id="sym-1285840"></a>

## UAudioComponent::OnRegister

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 855 · prototype

```
void UAudioComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320059)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-1285841"></a>

## UAudioComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 856 · prototype

```
void UAudioComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320060)

<a id="sym-1285842"></a>

## UAudioComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 857 · prototype

```
const UObject * UAudioComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320062)

<a id="sym-1285843"></a>

## UAudioComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 858 · prototype

```
bool UAudioComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320064)

<a id="sym-1285844"></a>

## UAudioComponent::EndPlay

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 859 · prototype

```
void UAudioComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320061)

<a id="sym-1285845"></a>

## UAudioComponent::AdjustVolumeInternal

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 862 · prototype

```
void UAudioComponent::AdjustVolumeInternal(float AdjustVolumeDuration,float AdjustVolumeLevel,bool bIsFadeOut,EAudioFaderCurve FadeCurve)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320082)

<a id="sym-1285846"></a>

## UAudioComponent::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 865 · prototype

```
const FSoundAttenuationSettings * UAudioComponent::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320099)

Комментарий исходника

```
Returns a pointer to the attenuation settings to be used (if any) for this audio component dependent on the SoundAttenuation asset or overrides set.
```

<a id="sym-1285847"></a>

## UAudioComponent::GetAttenuationSettingsAsset

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 866 · prototype

```
const TObjectPtr<USoundAttenuation> UAudioComponent::GetAttenuationSettingsAsset() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320098)

<a id="sym-1285848"></a>

## UAudioComponent::BP_GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 872 · prototype

```
bool UAudioComponent::BP_GetAttenuationSettingsToApply(FSoundAttenuationSettings & OutAttenuationSettings)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320106)

Комментарий исходника

```
Retrieves Attenuation Settings data on the targeted Audio Component. Returns FALSE if no settings were found. 
 Because the Attenuation Settings data structure is copied, FALSE returns will return default values.
```

<a id="sym-1285849"></a>

## UAudioComponent::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 877 · prototype

```
void UAudioComponent::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320107)

Комментарий исходника

```
Collects the various attenuation shapes that may be applied to the sound played by the audio component for visualization
in the editor or via the in game debug visualization.
```

<a id="sym-1285850"></a>

## UAudioComponent::GetAudioComponentID

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 879 · function

```
uint64 UAudioComponent::GetAudioComponentID() const
```

AST · строки 879–879

```
879 Возвращает AudioComponentID
```

<a id="sym-1285851"></a>

## UAudioComponent::GetAudioComponentUserID

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 881 · function

```
FName UAudioComponent::GetAudioComponentUserID() const
```

AST · строки 881–881

```
881 Возвращает AudioComponentUserID
```

<a id="sym-1285852"></a>

## UAudioComponent::GetAudioComponentFromID

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 883 · prototype

```
UAudioComponent * UAudioComponent::GetAudioComponentFromID(uint64 AudioComponentID)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320054)

<a id="sym-1285853"></a>

## UAudioComponent::SetPlaybackTimes

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 887 · prototype

```
void UAudioComponent::SetPlaybackTimes(const TMap<uint32,float> & InSoundWavePlaybackTimes)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320144)

Комментарий исходника

```
Sets the audio thread playback time as used by the active sound playing this audio component
Will be set if the audio component is using baked FFT or envelope following data so as to be able to feed that data to BP based on playback time
```

<a id="sym-1285854"></a>

## UAudioComponent::SetSourceEffectChain

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 889 · prototype

```
void UAudioComponent::SetSourceEffectChain(USoundEffectSourcePresetChain * InSourceEffectChain)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320160)

<a id="sym-1285855"></a>

## UAudioComponent::GetAudioDevice

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 892 · prototype

```
FAudioDevice * UAudioComponent::GetAudioDevice() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320077)

Комментарий исходника

```
SoundParameterControllerInterface Implementation
```

<a id="sym-1285856"></a>

## UAudioComponent::GetInstanceParameters

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 893 · function

```
TArray<FAudioParameter> & UAudioComponent::GetInstanceParameters()
```

Границы Ctags · строки 893–893

```
893 Возвращает InstanceParameters
```

<a id="sym-1285857"></a>

## UAudioComponent::GetInstanceOwnerID

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 894 · function

```
uint64 UAudioComponent::GetInstanceOwnerID() const
```

AST · строки 894–894

```
894 Возвращает AudioComponentID
```

<a id="sym-1285858"></a>

## UAudioComponent::GetLastPlayOrder

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 895 · function

```
uint32 UAudioComponent::GetLastPlayOrder() const
```

AST · строки 895–895

```
895 Возвращает LastSoundPlayOrder
```

<a id="sym-1285859"></a>

## UAudioComponent::GetSound

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 896 · function

```
USoundBase * UAudioComponent::GetSound()
```

AST · строки 896–896

```
896 Возвращает Sound
```

<a id="sym-1285860"></a>

## UAudioComponent::GetFNameForStatID

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 898 · prototype

```
FName UAudioComponent::GetFNameForStatID() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320078)

<a id="sym-1285861"></a>

## UAudioComponent::FSoundWavePlaybackTimeData::FSoundWavePlaybackTimeData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 953 · function

```
UAudioComponent::FSoundWavePlaybackTimeData::FSoundWavePlaybackTimeData()
```

AST · строки 953–958

```
954 Инициализирует — : SoundWave(nullptr) , PlaybackTime(0.0f) , LastEnvelopeCookedIndex(INDEX_NONE) , LastFFTCookedIndex(INDEX_NONE)
958 Пустое тело функции.
```

<a id="sym-1285862"></a>

## UAudioComponent::FSoundWavePlaybackTimeData::FSoundWavePlaybackTimeData

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 960 · function

```
UAudioComponent::FSoundWavePlaybackTimeData::FSoundWavePlaybackTimeData(USoundWave * InSoundWave)
```

AST · строки 960–965

```
961 Инициализирует — : SoundWave(InSoundWave) , PlaybackTime(0.0f) , LastEnvelopeCookedIndex(INDEX_NONE) , LastFFTCookedIndex(INDEX_NONE)
965 Пустое тело функции.
```

<a id="sym-1285863"></a>

## UAudioComponent::CancelAutoAttachment

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 971 · prototype

```
void UAudioComponent::CancelAutoAttachment(bool bDetachFromParent,const UWorld * MyWorld)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320070)

Комментарий исходника

```
Restore relative transform from auto attachment and optionally detach from parent (regardless of whether it was an auto attachment).
```

<a id="sym-1285864"></a>

## UAudioComponent::PlayInternal

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 991 · prototype

```
void UAudioComponent::PlayInternal(const PlayInternalRequestData & InPlayRequestData,USoundBase * InSoundOverride=nullptr)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320076)

Комментарий исходника

```
Utility function called by Play and FadeIn to start a sound playing.
```

<a id="sym-1285865"></a>

## UAudioComponent::UpdateSpriteTexture

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 995 · prototype

```
void UAudioComponent::UpdateSpriteTexture()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320096)

Комментарий исходника

```
Utility function that updates which texture is displayed on the sprite dependent on the properties of the Audio Component.
```

<a id="sym-1285866"></a>

## UAudioComponent::ProcessCommand

Source/Runtime/Engine/Classes/Components/AudioComponent.h, строка 1000 · prototype

```
void UAudioComponent::ProcessCommand(const Audio::FQuartzQueueCommandData & InQueueCommandData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320073)

Комментарий исходника

```
Used for processing queue commands
~ Begin FQuartzTickableObject
```

<a id="sym-1285867"></a>

## UBillboardComponent::SetSprite

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 66 · prototype

```
void UBillboardComponent::SetSprite(class UTexture2D * NewSprite)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320175)

Комментарий исходника

```
Change the sprite texture used by this component
```

<a id="sym-1285868"></a>

## UBillboardComponent::SetUV

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 70 · prototype

```
void UBillboardComponent::SetUV(int32 NewU,int32 NewUL,int32 NewV,int32 NewVL)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320176)

Комментарий исходника

```
Change the sprite's UVs
```

<a id="sym-1285869"></a>

## UBillboardComponent::SetSpriteAndUV

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 74 · prototype

```
void UBillboardComponent::SetSpriteAndUV(class UTexture2D * NewSprite,int32 NewU,int32 NewUL,int32 NewV,int32 NewVL)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320177)

Комментарий исходника

```
Change the sprite texture and the UV's used by this component
```

<a id="sym-1285870"></a>

## UBillboardComponent::SetOpacityMaskRefVal

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 78 · prototype

```
void UBillboardComponent::SetOpacityMaskRefVal(float RefVal)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320178)

Комментарий исходника

```
Changed the opacity masked used by this component
```

<a id="sym-1285871"></a>

## UBillboardComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 81 · prototype

```
FPrimitiveSceneProxy * UBillboardComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320170)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1285872"></a>

## UBillboardComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 82 · prototype

```
FBoxSphereBounds UBillboardComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320171)

<a id="sym-1285873"></a>

## UBillboardComponent::IsShown

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 84 · prototype

```
bool UBillboardComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320172)

<a id="sym-1285874"></a>

## UBillboardComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 86 · prototype

```
bool UBillboardComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320173)

<a id="sym-1285875"></a>

## UBillboardComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 87 · prototype

```
bool UBillboardComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320174)

<a id="sym-1285876"></a>

## UBillboardComponent::SetEditorScale

Source/Runtime/Engine/Classes/Components/BillboardComponent.h, строка 93 · prototype

```
void UBillboardComponent::SetEditorScale(float InEditorScale)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320179)

Комментарий исходника

```
Set the scale that we use when rendering in-editor
```

<a id="sym-1285877"></a>

## UBoundsCopyComponent::IsEditorOnly

Source/Runtime/Engine/Classes/Components/BoundsCopyComponent.h, строка 46 · function

```
bool UBoundsCopyComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1285878"></a>

## UBoundsCopyComponent::SetRotation

Source/Runtime/Engine/Classes/Components/BoundsCopyComponent.h, строка 52 · prototype

```
void UBoundsCopyComponent::SetRotation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320181)

Комментарий исходника

```
Copy the rotation from BoundsSourceActor to this component
```

<a id="sym-1285879"></a>

## UBoundsCopyComponent::SetTransformToBounds

Source/Runtime/Engine/Classes/Components/BoundsCopyComponent.h, строка 56 · prototype

```
void UBoundsCopyComponent::SetTransformToBounds()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320182)

Комментарий исходника

```
Set this component transform to include the BoundsSourceActor bounds
```

<a id="sym-1285880"></a>

## UBoxComponent::SetBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 39 · prototype

```
void UBoxComponent::SetBoxExtent(FVector InBoxExtent,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320184)

Комментарий исходника

```
Change the box extent size. This is the unscaled size, before component scale is applied.
@param	InBoxExtent: new extent (radius) for the box.
@param	bUpdateOverlaps: if true and this shape is registered and collides, updates touching array for owner actor.
```

<a id="sym-1285881"></a>

## UBoxComponent::GetScaledBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 43 · prototype

```
FVector UBoxComponent::GetScaledBoxExtent() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285891)

Комментарий исходника

```
@return the box extent, scaled by the component scale.
```

<a id="sym-1285882"></a>

## UBoxComponent::GetUnscaledBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 47 · prototype

```
FVector UBoxComponent::GetUnscaledBoxExtent() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285892)

Комментарий исходника

```
@return the box extent, ignoring component scale.
```

<a id="sym-1285883"></a>

## UBoxComponent::IsZeroExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 50 · prototype

```
bool UBoxComponent::IsZeroExtent() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320188)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1285884"></a>

## UBoxComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 51 · prototype

```
FPrimitiveSceneProxy * UBoxComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320190)

<a id="sym-1285885"></a>

## UBoxComponent::GetCollisionShape

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 52 · prototype

```
struct:FCollisionShape UBoxComponent::GetCollisionShape(float Inflation=0.0f) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320201)

<a id="sym-1285886"></a>

## UBoxComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 56 · prototype

```
FBoxSphereBounds UBoxComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320189)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1285887"></a>

## UBoxComponent::UpdateBodySetup

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 60 · prototype

```
void UBoxComponent::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320186)

Комментарий исходника

```
~ Begin UShapeComponent Interface
```

<a id="sym-1285888"></a>

## UBoxComponent::InitBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 64 · function

```
void UBoxComponent::InitBoxExtent(const FVector & InBoxExtent)
```

Выполняет присваивание BoxExtent из InBoxExtent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в BoxExtent значение InBoxExtent
```

<a id="sym-1285889"></a>

## UBoxComponent::GetShowFlags

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 67 · function

```
FEngineShowFlags UBoxComponent::GetShowFlags() const
```

AST · строки 67–67

```
67 Возвращает ShowFlags
```

<a id="sym-1285890"></a>

## UBoxComponent::SetShowFlags

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 68 · prototype

```
void UBoxComponent::SetShowFlags(const FEngineShowFlags & InShowFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320187)

<a id="sym-1285891"></a>

## UBoxComponent::GetScaledBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 75 · function

```
FVector UBoxComponent::GetScaledBoxExtent() const
```

AST · строки 75–78

```
77 Возвращает BoxExtent * GetComponentTransform().GetScale3D()
```

<a id="sym-1285892"></a>

## UBoxComponent::GetUnscaledBoxExtent

Source/Runtime/Engine/Classes/Components/BoxComponent.h, строка 80 · function

```
FVector UBoxComponent::GetUnscaledBoxExtent() const
```

AST · строки 80–83

```
82 Возвращает BoxExtent
```

<a id="sym-1285893"></a>

## UBoxReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/BoxReflectionCaptureComponent.h, строка 28 · prototype

```
void UBoxReflectionCaptureComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321955)

<a id="sym-1285894"></a>

## UBoxReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Classes/Components/BoxReflectionCaptureComponent.h, строка 29 · prototype

```
float UBoxReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321956)

<a id="sym-1285895"></a>

## UBoxReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/BoxReflectionCaptureComponent.h, строка 33 · prototype

```
void UBoxReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321957)

<a id="sym-1285896"></a>

## UBrushComponent::PostLoad

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 39 · prototype

```
void UBrushComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320219)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1285897"></a>

## UBrushComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 41 · prototype

```
void UBrushComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320220)

<a id="sym-1285898"></a>

## UBrushComponent::ConditionalRebuildAlteredBSP

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 44 · prototype

```
void UBrushComponent::ConditionalRebuildAlteredBSP() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320221)

<a id="sym-1285899"></a>

## UBrushComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 48 · prototype

```
FBoxSphereBounds UBrushComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320217)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1285900"></a>

## UBrushComponent::ShouldCollideWhenPlacing

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 49 · function

```
bool UBrushComponent::ShouldCollideWhenPlacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1285901"></a>

## UBrushComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 55 · prototype

```
FPrimitiveSceneProxy * UBrushComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320216)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1285902"></a>

## UBrushComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 56 · function

```
class:UBodySetup * UBrushComponent::GetBodySetup()
```

AST · строки 56–56

```
56 Возвращает BrushBodySetup
```

<a id="sym-1285903"></a>

## UBrushComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 57 · prototype

```
void UBrushComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320218)

<a id="sym-1285904"></a>

## UBrushComponent::GetStaticDepthPriorityGroup

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 58 · prototype

```
ESceneDepthPriorityGroup UBrushComponent::GetStaticDepthPriorityGroup() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320222)

<a id="sym-1285905"></a>

## UBrushComponent::IsEditorOnly

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 59 · prototype

```
bool UBrushComponent::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320228)

<a id="sym-1285906"></a>

## UBrushComponent::IsShown

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 61 · prototype

```
bool UBrushComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320223)

<a id="sym-1285907"></a>

## UBrushComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 63 · prototype

```
bool UBrushComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320224)

<a id="sym-1285908"></a>

## UBrushComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 64 · prototype

```
bool UBrushComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320225)

<a id="sym-1285909"></a>

## UBrushComponent::HasInvertedPolys

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 68 · prototype

```
bool UBrushComponent::HasInvertedPolys() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320230)

Комментарий исходника

```
Return true if the brush appears to have inverted polys
```

<a id="sym-1285910"></a>

## UBrushComponent::RequestUpdateBrushCollision

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 71 · prototype

```
void UBrushComponent::RequestUpdateBrushCollision()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320226)

Комментарий исходника

```
If the transform mirroring no longer reflects the body setup, request its recalculation
```

<a id="sym-1285911"></a>

## UBrushComponent::BuildSimpleBrushCollision

Source/Runtime/Engine/Classes/Components/BrushComponent.h, строка 75 · prototype

```
void UBrushComponent::BuildSimpleBrushCollision()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320227)

Комментарий исходника

```
Create the AggGeom collection-of-convex-primitives from the Brush UModel data.
```

<a id="sym-1285912"></a>

## UCapsuleComponent::SetCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 48 · prototype

```
void UCapsuleComponent::SetCapsuleSize(float InRadius,float InHalfHeight,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320244)

Комментарий исходника

```
Change the capsule size. This is the unscaled size, before component scale is applied.
@param	InRadius : radius of end-cap hemispheres and center cylinder.
@param	InHalfHeight : half-height, from capsule center to end of top or bottom hemisphere. 
@param	bUpdateOverlaps: if true and this shape is registered and collides, updates touching array for owner actor.
```

<a id="sym-1285913"></a>

## UCapsuleComponent::SetCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 57 · prototype

```
void UCapsuleComponent::SetCapsuleRadius(float Radius,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1286.md#sym-1285937)

Комментарий исходника

```
Set the capsule radius. This is the unscaled radius, before component scale is applied.
If this capsule collides, updates touching array for owner actor.
@param	Radius : radius of end-cap hemispheres and center cylinder.
@param	bUpdateOverlaps: if true and this shape is registered and collides, updates touching array for owner actor.
```

<a id="sym-1285914"></a>

## UCapsuleComponent::SetCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 66 · prototype

```
void UCapsuleComponent::SetCapsuleHalfHeight(float HalfHeight,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1286.md#sym-1285938)

Комментарий исходника

```
Set the capsule half-height. This is the unscaled half-height, before component scale is applied.
If this capsule collides, updates touching array for owner actor.
@param	HalfHeight : half-height, from capsule center to end of top or bottom hemisphere. 
@param	bUpdateOverlaps: if true and this shape is registered and collides, updates touching array for owner actor.
```

<a id="sym-1285915"></a>

## UCapsuleComponent::PostLoad

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 69 · prototype

```
void UCapsuleComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320242)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1285916"></a>

## UCapsuleComponent::Serialize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 71 · prototype

```
void UCapsuleComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320241)

<a id="sym-1285917"></a>

## UCapsuleComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 74 · prototype

```
void UCapsuleComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320243)

<a id="sym-1285918"></a>

## UCapsuleComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 79 · prototype

```
FBoxSphereBounds UCapsuleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320239)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1285919"></a>

## UCapsuleComponent::CalcBoundingCylinder

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 80 · prototype

```
void UCapsuleComponent::CalcBoundingCylinder(float & CylinderRadius,float & CylinderHalfHeight) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320240)

<a id="sym-1285920"></a>

## UCapsuleComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 84 · prototype

```
FPrimitiveSceneProxy * UCapsuleComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320232)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1285921"></a>

## UCapsuleComponent::IsZeroExtent

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 85 · prototype

```
bool UCapsuleComponent::IsZeroExtent() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320247)

<a id="sym-1285922"></a>

## UCapsuleComponent::GetCollisionShape

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 86 · prototype

```
struct:FCollisionShape UCapsuleComponent::GetCollisionShape(float Inflation=0.0f) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320248)

<a id="sym-1285923"></a>

## UCapsuleComponent::AreSymmetricRotations

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 87 · prototype

```
bool UCapsuleComponent::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320249)

<a id="sym-1285924"></a>

## UCapsuleComponent::UpdateBodySetup

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 91 · prototype

```
void UCapsuleComponent::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320246)

Комментарий исходника

```
~ Begin UShapeComponent Interface
```

<a id="sym-1285925"></a>

## UCapsuleComponent::GetScaledCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 99 · prototype

```
float UCapsuleComponent::GetScaledCapsuleRadius() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285939)

Комментарий исходника

```
Returns the capsule radius scaled by the component scale.
@return The capsule radius scaled by the component scale.
```

<a id="sym-1285926"></a>

## UCapsuleComponent::GetScaledCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 106 · prototype

```
float UCapsuleComponent::GetScaledCapsuleHalfHeight() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285940)

Комментарий исходника

```
Returns the capsule half-height scaled by the component scale. This includes both the cylinder and hemisphere cap.
@return The capsule half-height scaled by the component scale.
```

<a id="sym-1285927"></a>

## UCapsuleComponent::GetScaledCapsuleHalfHeight_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 114 · prototype

```
float UCapsuleComponent::GetScaledCapsuleHalfHeight_WithoutHemisphere() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285941)

Комментарий исходника

```
Returns the capsule half-height minus radius (to exclude the hemisphere), scaled by the component scale.
From the center of the capsule this is the vertical distance along the straight cylindrical portion to the point just before the curve of top hemisphere begins.
@return The capsule half-height minus radius, scaled by the component scale.
```

<a id="sym-1285928"></a>

## UCapsuleComponent::GetScaledCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 123 · prototype

```
void UCapsuleComponent::GetScaledCapsuleSize(float & OutRadius,float & OutHalfHeight) const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285942)

Комментарий исходника

```
Returns the capsule radius and half-height scaled by the component scale. Half-height includes the hemisphere end cap.
@param OutRadius Radius of the capsule, scaled by the component scale.
@param OutHalfHeight Half-height of the capsule, scaled by the component scale. Includes the hemisphere end cap.
@return The capsule radius and half-height scaled by the component scale.
```

<a id="sym-1285929"></a>

## UCapsuleComponent::GetScaledCapsuleSize_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 132 · prototype

```
void UCapsuleComponent::GetScaledCapsuleSize_WithoutHemisphere(float & OutRadius,float & OutHalfHeightWithoutHemisphere) const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285943)

Комментарий исходника

```
Returns the capsule radius and half-height scaled by the component scale. Half-height excludes the hemisphere end cap.
@param OutRadius Radius of the capsule, ignoring component scaling.
@param OutHalfHeightWithoutHemisphere Half-height of the capsule, scaled by the component scale. Excludes the hemisphere end cap.
@return The capsule radius and half-height scaled by the component scale.
```

<a id="sym-1285930"></a>

## UCapsuleComponent::GetUnscaledCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 139 · prototype

```
float UCapsuleComponent::GetUnscaledCapsuleRadius() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285944)

Комментарий исходника

```
Returns the capsule radius, ignoring component scaling.
@return the capsule radius, ignoring component scaling.
```

<a id="sym-1285931"></a>

## UCapsuleComponent::GetUnscaledCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 146 · prototype

```
float UCapsuleComponent::GetUnscaledCapsuleHalfHeight() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285945)

Комментарий исходника

```
Returns the capsule half-height, ignoring component scaling. This includes the hemisphere end cap.
@return The capsule radius, ignoring component scaling.
```

<a id="sym-1285932"></a>

## UCapsuleComponent::GetUnscaledCapsuleHalfHeight_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 154 · prototype

```
float UCapsuleComponent::GetUnscaledCapsuleHalfHeight_WithoutHemisphere() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285946)

Комментарий исходника

```
Returns the capsule half-height minus radius (to exclude the hemisphere), ignoring component scaling. This excludes the hemisphere end cap.
From the center of the capsule this is the vertical distance along the straight cylindrical portion to the point just before the curve of top hemisphere begins.
@return The capsule half-height minus radius, ignoring component scaling.
```

<a id="sym-1285933"></a>

## UCapsuleComponent::GetUnscaledCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 163 · prototype

```
void UCapsuleComponent::GetUnscaledCapsuleSize(float & OutRadius,float & OutHalfHeight) const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285947)

Комментарий исходника

```
Returns the capsule radius and half-height scaled by the component scale. Half-height includes the hemisphere end cap.
@param OutRadius Radius of the capsule, scaled by the component scale.
@param OutHalfHeight Half-height of the capsule, scaled by the component scale. Includes the hemisphere end cap.
@return The capsule radius and half-height scaled by the component scale.
```

<a id="sym-1285934"></a>

## UCapsuleComponent::GetUnscaledCapsuleSize_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 172 · prototype

```
void UCapsuleComponent::GetUnscaledCapsuleSize_WithoutHemisphere(float & OutRadius,float & OutHalfHeightWithoutHemisphere) const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285948)

Комментарий исходника

```
Returns the capsule radius and half-height, ignoring component scaling. Half-height excludes the hemisphere end cap.
@param OutRadius Radius of the capsule, ignoring component scaling.
@param OutHalfHeightWithoutHemisphere Half-height of the capsule, scaled by the component scale. Excludes the hemisphere end cap.
@return The capsule radius and half-height (excluding hemisphere end cap), ignoring component scaling.
```

<a id="sym-1285935"></a>

## UCapsuleComponent::GetShapeScale

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 179 · prototype

```
float UCapsuleComponent::GetShapeScale() const
```

[Разбор связанной реализации](symbols-1286.md#sym-1285949)

Комментарий исходника

```
Get the scale used by this shape. This is a uniform scale that is the minimum of any non-uniform scaling.
@return the scale used by this shape.
```

<a id="sym-1285936"></a>

## UCapsuleComponent::InitCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 182 · function

```
void UCapsuleComponent::InitCapsuleSize(float InRadius,float InHalfHeight)
```

AST · строки 182–186

```
184 Записывает в CapsuleRadius значение FMath::Max(0.f, InRadius)
185 Записывает в CapsuleHalfHeight значение FMath::Max3(0.f, InHalfHeight, InRadius)
```

<a id="sym-1285937"></a>

## UCapsuleComponent::SetCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 192 · function

```
void UCapsuleComponent::SetCapsuleRadius(float Radius,bool bUpdateOverlaps)
```

AST · строки 192–195

```
194 Вызывает SetCapsuleSize(Radius, GetUnscaledCapsuleHalfHeight(), bUpdateOverlaps)
```

<a id="sym-1285938"></a>

## UCapsuleComponent::SetCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 197 · function

```
void UCapsuleComponent::SetCapsuleHalfHeight(float HalfHeight,bool bUpdateOverlaps)
```

AST · строки 197–200

```
199 Вызывает SetCapsuleSize(GetUnscaledCapsuleRadius(), HalfHeight, bUpdateOverlaps)
```

<a id="sym-1285939"></a>

## UCapsuleComponent::GetScaledCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 202 · function

```
float UCapsuleComponent::GetScaledCapsuleRadius() const
```

AST · строки 202–206

```
204 Объявляет — const FVector& ComponentScale = GetComponentTransform().GetScale3D();
205 Возвращает CapsuleRadius * UE_REAL_TO_FLOAT(ComponentScale.X < ComponentScale.Y ? ComponentScale.X : ComponentScale.Y)
```

<a id="sym-1285940"></a>

## UCapsuleComponent::GetScaledCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 208 · function

```
float UCapsuleComponent::GetScaledCapsuleHalfHeight() const
```

AST · строки 208–211

```
210 Возвращает CapsuleHalfHeight * UE_REAL_TO_FLOAT(GetComponentTransform().GetScale3D().Z)
```

<a id="sym-1285941"></a>

## UCapsuleComponent::GetScaledCapsuleHalfHeight_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 213 · function

```
float UCapsuleComponent::GetScaledCapsuleHalfHeight_WithoutHemisphere() const
```

AST · строки 213–216

```
215 Возвращает GetScaledCapsuleHalfHeight() - GetScaledCapsuleRadius()
```

<a id="sym-1285942"></a>

## UCapsuleComponent::GetScaledCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 218 · function

```
void UCapsuleComponent::GetScaledCapsuleSize(float & OutRadius,float & OutHalfHeight) const
```

AST · строки 218–222

```
220 Записывает в OutRadius значение GetScaledCapsuleRadius()
221 Записывает в OutHalfHeight значение GetScaledCapsuleHalfHeight()
```

<a id="sym-1285943"></a>

## UCapsuleComponent::GetScaledCapsuleSize_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 224 · function

```
void UCapsuleComponent::GetScaledCapsuleSize_WithoutHemisphere(float & OutRadius,float & OutHalfHeightWithoutHemisphere) const
```

AST · строки 224–228

```
226 Записывает в OutRadius значение GetScaledCapsuleRadius()
227 Записывает в OutHalfHeightWithoutHemisphere значение GetScaledCapsuleHalfHeight_WithoutHemisphere()
```

<a id="sym-1285944"></a>

## UCapsuleComponent::GetUnscaledCapsuleRadius

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 231 · function

```
float UCapsuleComponent::GetUnscaledCapsuleRadius() const
```

AST · строки 231–234

```
233 Возвращает CapsuleRadius
```

<a id="sym-1285945"></a>

## UCapsuleComponent::GetUnscaledCapsuleHalfHeight

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 236 · function

```
float UCapsuleComponent::GetUnscaledCapsuleHalfHeight() const
```

AST · строки 236–239

```
238 Возвращает CapsuleHalfHeight
```

<a id="sym-1285946"></a>

## UCapsuleComponent::GetUnscaledCapsuleHalfHeight_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 241 · function

```
float UCapsuleComponent::GetUnscaledCapsuleHalfHeight_WithoutHemisphere() const
```

AST · строки 241–244

```
243 Возвращает CapsuleHalfHeight - CapsuleRadius
```

<a id="sym-1285947"></a>

## UCapsuleComponent::GetUnscaledCapsuleSize

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 246 · function

```
void UCapsuleComponent::GetUnscaledCapsuleSize(float & OutRadius,float & OutHalfHeight) const
```

AST · строки 246–250

```
248 Записывает в OutRadius значение CapsuleRadius
249 Записывает в OutHalfHeight значение CapsuleHalfHeight
```

<a id="sym-1285948"></a>

## UCapsuleComponent::GetUnscaledCapsuleSize_WithoutHemisphere

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 252 · function

```
void UCapsuleComponent::GetUnscaledCapsuleSize_WithoutHemisphere(float & OutRadius,float & OutHalfHeightWithoutHemisphere) const
```

AST · строки 252–256

```
254 Записывает в OutRadius значение CapsuleRadius
255 Записывает в OutHalfHeightWithoutHemisphere значение CapsuleHalfHeight - CapsuleRadius
```

<a id="sym-1285949"></a>

## UCapsuleComponent::GetShapeScale

Source/Runtime/Engine/Classes/Components/CapsuleComponent.h, строка 258 · function

```
float UCapsuleComponent::GetShapeScale() const
```

AST · строки 258–261

```
260 Возвращает GetComponentTransform().GetMinimumAxisScale()
```

<a id="sym-1285950"></a>

## FChildActorComponentInstanceData::FChildActorComponentInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 32 · prototype

```
FChildActorComponentInstanceData::FChildActorComponentInstanceData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1285951"></a>

## FChildActorComponentInstanceData::FChildActorComponentInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 33 · prototype

```
FChildActorComponentInstanceData::FChildActorComponentInstanceData(const class UChildActorComponent * Component)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320648)

<a id="sym-1285952"></a>

## FChildActorComponentInstanceData::~FChildActorComponentInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 35 · prototype

```
FChildActorComponentInstanceData::~FChildActorComponentInstanceData()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1285953"></a>

## FChildActorComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 37 · prototype

```
bool FChildActorComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320649)

<a id="sym-1285954"></a>

## FChildActorComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 39 · prototype

```
void FChildActorComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320650)

<a id="sym-1285955"></a>

## FChildActorComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 40 · prototype

```
void FChildActorComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320651)

<a id="sym-1285956"></a>

## UChildActorComponent::SetChildActorClass

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 95 · function

```
void UChildActorComponent::SetChildActorClass(TSubclassOf<AActor> InClass)
```

Передаёт управление SetChildActorClass с аргументами InClass, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SetChildActorClass(InClass, nullptr)
```

<a id="sym-1285957"></a>

## UChildActorComponent::SetChildActorClass

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 110 · prototype

```
void UChildActorComponent::SetChildActorClass(TSubclassOf<AActor> InClass,AActor * NewChildActorTemplate)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320656)

Комментарий исходника

```
Sets then class to use for the child actor providing an optional Actor to use as the template.
If called on a template component (owned by a CDO) and NewChildActorTemplate is not null, the new child actor template will be created using the supplied Actor as template.
If called on a template component and NewChildActorTemplate is null, the properties of any existing child actor template will be copied as best possible to the template.
If called on a component instance in a world with NewChildActorTemplate not null, then if registered a new child actor will be created using the supplied Actor as template, 
   otherwise if not registered it will ensure. If the class also changed, then future ChildActors created by this component the class defaults will be used.
If called on a component instance in a world with NewChildActorTemplate null and the class is changing, the created ChildActor will use the class defaults as template.
@param InClass                 The Actor subclass to spawn as a child actor
@param NewChildActorTemplate   An Actor to use as the template when spawning a child actor using this component (per the rules listed above)
```

<a id="sym-1285958"></a>

## UChildActorComponent::GetChildActorClass

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 112 · function

```
TSubclassOf<AActor> UChildActorComponent::GetChildActorClass() const
```

AST · строки 112–112

```
112 Возвращает ChildActorClass
```

<a id="sym-1285959"></a>

## UChildActorComponent::SetChildActorOwnerOnCreation

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 118 · function

```
void UChildActorComponent::SetChildActorOwnerOnCreation(bool bInSetChildActorOwner)
```

Выполняет присваивание bSetOwner из bInSetChildActorOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в bSetOwner значение bInSetChildActorOwner
```

<a id="sym-1285960"></a>

## UChildActorComponent::DeleteCachedInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 169 · prototype

```
void UChildActorComponent::DeleteCachedInstanceData()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320636)

<a id="sym-1285961"></a>

## UChildActorComponent::SetPackageExternal

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 172 · prototype

```
void UChildActorComponent::SetPackageExternal(bool bExternal,bool bShouldDirty)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320637)

<a id="sym-1285962"></a>

## UChildActorComponent::ExperimentalAllowPerInstanceChildActorProperties

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 177 · prototype

```
bool UChildActorComponent::ExperimentalAllowPerInstanceChildActorProperties()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320632)

<a id="sym-1285963"></a>

## UChildActorComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 181 · prototype

```
void UChildActorComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320639)

<a id="sym-1285964"></a>

## UChildActorComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 182 · prototype

```
void UChildActorComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320640)

<a id="sym-1285965"></a>

## UChildActorComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 183 · prototype

```
void UChildActorComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320638)

<a id="sym-1285966"></a>

## UChildActorComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 184 · prototype

```
void UChildActorComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320641)

<a id="sym-1285967"></a>

## UChildActorComponent::PostLoad

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 185 · prototype

```
void UChildActorComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320657)

<a id="sym-1285968"></a>

## UChildActorComponent::IsDataValid

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 186 · prototype

```
EDataValidationResult UChildActorComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320658)

<a id="sym-1285969"></a>

## UChildActorComponent::Serialize

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 188 · prototype

```
void UChildActorComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320635)

<a id="sym-1285970"></a>

## UChildActorComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 189 · prototype

```
void UChildActorComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320653)

<a id="sym-1285971"></a>

## UChildActorComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 190 · prototype

```
void UChildActorComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320643)

<a id="sym-1285972"></a>

## UChildActorComponent::PostRepNotifies

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 191 · prototype

```
void UChildActorComponent::PostRepNotifies()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320645)

<a id="sym-1285973"></a>

## UChildActorComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 192 · prototype

```
void UChildActorComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320652)

<a id="sym-1285974"></a>

## UChildActorComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 196 · prototype

```
void UChildActorComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320646)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-1285975"></a>

## UChildActorComponent::OnRegister

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 197 · prototype

```
void UChildActorComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320634)

<a id="sym-1285976"></a>

## UChildActorComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 198 · prototype

```
void UChildActorComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320647)

<a id="sym-1285977"></a>

## UChildActorComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 199 · prototype

```
TStructOnScope<FActorComponentInstanceData> UChildActorComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320654)

<a id="sym-1285978"></a>

## UChildActorComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 200 · prototype

```
void UChildActorComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320669)

<a id="sym-1285979"></a>

## UChildActorComponent::IsHLODRelevant

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 201 · prototype

```
bool UChildActorComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320670)

<a id="sym-1285980"></a>

## UChildActorComponent::GetCustomHLODBuilderClass

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 203 · prototype

```
TSubclassOf<class UHLODBuilder> UChildActorComponent::GetCustomHLODBuilderClass() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320672)

<a id="sym-1285981"></a>

## UChildActorComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 208 · prototype

```
void UChildActorComponent::ApplyComponentInstanceData(FChildActorComponentInstanceData * ComponentInstanceData,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320655)

Комментарий исходника

```
Apply the component instance data to the child actor component
```

<a id="sym-1285982"></a>

## UChildActorComponent::CreateChildActor

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 211 · prototype

```
void UChildActorComponent::CreateChildActor(TFunction<void (AActor *)> CustomizerFunc=nullptr)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320665)

Комментарий исходника

```
Create the child actor
```

<a id="sym-1285983"></a>

## UChildActorComponent::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 213 · prototype

```
UChildActorComponent::DECLARE_EVENT_OneParam(UChildActorComponent,FOnChildActorCreated,AActor *)
```

Явное объявление · строки 213–213

```
Объявляет событие. Аргументы объявления — (UChildActorComponent,FOnChildActorCreated,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1285984"></a>

## UChildActorComponent::OnChildActorCreated

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 214 · function

```
FOnChildActorCreated & UChildActorComponent::OnChildActorCreated()
```

Границы Ctags · строки 214–214

```
214 Возвращает OnChildActorCreatedDelegate
```

<a id="sym-1285985"></a>

## UChildActorComponent::GetChildActor

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 216 · function

```
AActor * UChildActorComponent::GetChildActor() const
```

AST · строки 216–216

```
216 Возвращает ChildActor
```

<a id="sym-1285986"></a>

## UChildActorComponent::GetChildActorTemplate

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 217 · function

```
AActor * UChildActorComponent::GetChildActorTemplate() const
```

AST · строки 217–217

```
217 Возвращает ChildActorTemplate
```

<a id="sym-1285987"></a>

## UChildActorComponent::GetSpawnableChildActorTemplate

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 218 · prototype

```
AActor * UChildActorComponent::GetSpawnableChildActorTemplate() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320642)

<a id="sym-1285988"></a>

## UChildActorComponent::GetChildActorName

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 220 · function

```
FName UChildActorComponent::GetChildActorName() const
```

AST · строки 220–220

```
220 Возвращает ChildActorName
```

<a id="sym-1285989"></a>

## UChildActorComponent::SetChildActorName

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 221 · prototype

```
void UChildActorComponent::SetChildActorName(const FName InName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320666)

<a id="sym-1285990"></a>

## UChildActorComponent::SetChildActorNameIsExact

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 224 · prototype

```
void UChildActorComponent::SetChildActorNameIsExact(bool bInExact)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320667)

Комментарий исходника

```
When true, does not modify ChildActorName during spawn such as removing _UAID_
```

<a id="sym-1285991"></a>

## UChildActorComponent::DestroyChildActor

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 227 · prototype

```
void UChildActorComponent::DestroyChildActor()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320668)

Комментарий исходника

```
Kill any currently present child actor
```

<a id="sym-1285992"></a>

## UChildActorComponent::GetEditorTreeViewVisualizationMode

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 230 · function

```
EChildActorComponentTreeViewVisualizationMode UChildActorComponent::GetEditorTreeViewVisualizationMode() const
```

AST · строки 230–233

```
232 Возвращает EditorTreeViewVisualizationMode
```

<a id="sym-1285993"></a>

## UChildActorComponent::SetEditorTreeViewVisualizationMode

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 235 · prototype

```
void UChildActorComponent::SetEditorTreeViewVisualizationMode(EChildActorComponentTreeViewVisualizationMode InMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320673)

<a id="sym-1285994"></a>

## UChildActorComponent::RegisterReplicationFragments

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 239 · prototype

```
void UChildActorComponent::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320671)

Комментарий исходника

```
Register all replication fragments
```

<a id="sym-1285995"></a>

## UChildActorComponent::IsChildActorReplicated

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 243 · prototype

```
bool UChildActorComponent::IsChildActorReplicated() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320659)

<a id="sym-1285996"></a>

## UChildActorComponent::IsLevelBeingRemoved

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 245 · prototype

```
bool UChildActorComponent::IsLevelBeingRemoved() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320660)

<a id="sym-1285997"></a>

## UChildActorComponent::OnRep_ChildActor

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 248 · prototype

```
void UChildActorComponent::OnRep_ChildActor()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320661)

<a id="sym-1285998"></a>

## UChildActorComponent::RegisterChildActorDestroyedDelegate

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 250 · prototype

```
void UChildActorComponent::RegisterChildActorDestroyedDelegate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320662)

<a id="sym-1285999"></a>

## UChildActorComponent::OnChildActorDestroyed

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 253 · prototype

```
void UChildActorComponent::OnChildActorDestroyed(AActor * Actor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320663)

<a id="sym-1286000"></a>

## FActorParentComponentSetter::Set

Source/Runtime/Engine/Classes/Components/ChildActorComponent.h, строка 260 · prototype

```
void FActorParentComponentSetter::Set(AActor * ChildActor,UChildActorComponent * ParentComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320644)

