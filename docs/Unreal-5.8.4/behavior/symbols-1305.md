# Записи 1304001–1305000

[По модулям](README.md) · [Предыдущий том](symbols-1304.md) · [Следующий том](symbols-1306.md)

<a id="sym-1304001"></a>

## UBlueprintSpringMathLibrary::TrackVelocityQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 600 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityQuat(FQuat & InOutValue,FVector & InOutVelocity,FQuat InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318512)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304002"></a>

## UBlueprintSpringMathLibrary::TrackVelocityRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 604 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityRotator(FRotator & InOutValue,FVector & InOutVelocity,FRotator InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318513)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304003"></a>

## UBlueprintSpringMathLibrary::TrackVelocityAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 608 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityAngle(float & InOutValue,float & InOutVelocity,float InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318514)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304004"></a>

## UBlueprintSpringMathLibrary::TrackVelocityScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 612 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityScale(FVector & InOutValue,FVector & InOutVelocity,FVector InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318515)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304005"></a>

## UBlueprintSpringMathLibrary::TrackVelocityTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 616 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityTransform(FTransform & InOutValue,FSpringTransformVelocity & InOutVelocity,FTransform InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318516)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304006"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 630 · prototype

```
float UBlueprintSpringMathLibrary::SpringInertializeApplyToFloat(float InValue,float InValueOffset,float InVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318517)

Комментарий исходника

```
Applies a spring inertialization to a float value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304007"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 644 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionFloat(float & InOutValueOffset,float & InOutVelocityOffset,float InSrcValue,float InSrcVelocity,float InDstValue,float InDstVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318518)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304008"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 656 · prototype

```
FVector UBlueprintSpringMathLibrary::SpringInertializeApplyToVector(FVector InValue,FVector InValueOffset,FVector InVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318519)

Комментарий исходника

```
Applies a spring inertialization to a vector value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304009"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 670 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionVector(FVector & InOutValueOffset,FVector & InOutVelocityOffset,FVector InSrcValue,FVector InSrcVelocity,FVector InDstValue,FVector InDstVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318520)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304010"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 682 · prototype

```
FVector2D UBlueprintSpringMathLibrary::SpringInertializeApplyToVector2D(FVector2D InValue,FVector2D InValueOffset,FVector2D InVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318521)

Комментарий исходника

```
Applies a spring inertialization to a Vector2D value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304011"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 696 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionVector2D(FVector2D & InOutValueOffset,FVector2D & InOutVelocityOffset,FVector2D InSrcValue,FVector2D InSrcVelocity,FVector2D InDstValue,FVector2D InDstVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318522)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param SmoothingTime			Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304012"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 708 · prototype

```
FQuat UBlueprintSpringMathLibrary::SpringInertializeApplyToQuat(FQuat InRotation,FQuat InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318523)

Комментарий исходника

```
Applies a spring inertialization to a quaternion, applying the appropriate offset given the time since transition.

@param InRotation					The rotation to apply the inertialization to
@param InRotationOffset			Offset rotation at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The rotation with appropriate offset applied
```

<a id="sym-1304013"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 722 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FQuat InSrcRotation,FVector InSrcAngularVelocity,FQuat InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318524)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutRotationOffset		Offset rotation to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcRotation				Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstRotation				Rotation of the destination (rotation transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304014"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 734 · prototype

```
FRotator UBlueprintSpringMathLibrary::SpringInertializeApplyToRotator(FRotator InRotation,FRotator InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318525)

Комментарий исходника

```
Applies a spring inertialization to a rotator, applying the appropriate offset given the time since transition.

@param InRotation					The rotation to apply the inertialization to
@param InRotationOffset			Offset rotation at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The rotation with appropriate offset applied
```

<a id="sym-1304015"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 748 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionRotator(FRotator & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FRotator InSrcRotation,FVector InSrcAngularVelocity,FRotator InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318526)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutRotationOffset		Offset rotation to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcRotation				Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstRotation				Rotation of the destination (rotation transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304016"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 760 · prototype

```
float UBlueprintSpringMathLibrary::SpringInertializeApplyToAngle(float InAngle,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318527)

Комментарий исходника

```
Applies a spring inertialization to a angle, adding the appropriate offset given the time since transition.

@param InAngle					The angle to apply the inertialization to
@param InAngleOffset				Offset angle at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The angle with appropriate offset applied
```

<a id="sym-1304017"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 774 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318528)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutAngleOffset			Offset angle to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcAngle					Angle of the source (angle transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstAngle					Angle of the destination (angle transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304018"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 786 · prototype

```
FVector UBlueprintSpringMathLibrary::SpringInertializeApplyToScale(FVector InScale,FVector InScaleOffset,FVector InScalarVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318529)

Комментарий исходника

```
Applies a spring inertialization to a scale, applying the appropriate offset given the time since transition.

@param InScale					The scale to apply the inertialization to
@param InScaleOffset				Offset scale at the time of transition
@param InScalarVelocityOffset		Offset scalar velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The scale with appropriate offset applied
```

<a id="sym-1304019"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 800 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,FVector InSrcScale,FVector InSrcScalarVelocity,FVector InDstScale,FVector InDstScalarVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318530)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutScaleOffset			Offset scale to update
@param InOutScalarVelocityOffset	Offset scalar velocity to update
@param InSrcScale					Scale of the source (scale transitioning from)
@param InSrcScalarVelocity		Scalar velocity of the source (scalar velocity transitioning from)
@param InDstScale					Scale of the destination (scale transitioning to)
@param InDstScalarVelocity		Scalar velocity of the destination (scalar velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304020"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 812 · prototype

```
FTransform UBlueprintSpringMathLibrary::SpringInertializeApplyToTransform(FTransform InTransform,FTransform InTransformOffset,FSpringTransformVelocity InVelocityOffset,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318531)

Комментарий исходника

```
Applies a spring inertialization to a transform, applying the appropriate offset given the time since transition.

@param InTransform				The transform to apply the inertialization to
@param InTransformOffset			Offset transform at the time of transition
@param InVelocityOffset			Offset velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The transform with appropriate offset applied
```

<a id="sym-1304021"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 826 · prototype

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionTransform(FTransform & InOutTransformOffset,FSpringTransformVelocity & InOutVelocityOffset,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,FTransform InDstTransform,FSpringTransformVelocity InDstVelocity,float TimeSinceTransition,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318532)

Комментарий исходника

```
Transitions a spring inertialization, updating the appropriate offsets.

@param InOutTransformOffset		Offset transform to update
@param InOutVelocityOffset		Offset velocity to update
@param InSrcTransform				Transform of the source (transform transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param InDstTransform				Transform of the destination (transform transitioning to)
@param InDstVelocity				Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param SmoothingTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304022"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 840 · prototype

```
float UBlueprintSpringMathLibrary::CubicInertializeApplyToFloat(float InValue,float InValueOffset,float InVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318533)

Комментарий исходника

```
Applies a cubic inertialization to a float value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304023"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 854 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionFloat(float & InOutValueOffset,float & InOutVelocityOffset,float InSrcValue,float InSrcVelocity,float InDstValue,float InDstVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318534)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304024"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 866 · prototype

```
FVector UBlueprintSpringMathLibrary::CubicInertializeApplyToVector(FVector InValue,FVector InValueOffset,FVector InVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318535)

Комментарий исходника

```
Applies a cubic inertialization to a vector value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304025"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 880 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionVector(FVector & InOutValueOffset,FVector & InOutVelocityOffset,FVector InSrcValue,FVector InSrcVelocity,FVector InDstValue,FVector InDstVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318536)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304026"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 892 · prototype

```
FVector2D UBlueprintSpringMathLibrary::CubicInertializeApplyToVector2D(FVector2D InValue,FVector2D InValueOffset,FVector2D InVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318537)

Комментарий исходника

```
Applies a cubic inertialization to a Vector2D value, adding the appropriate offset given the time since transition.

@param InValue				The value to apply the inertialization to
@param InValueOffset			Offset value at the time of transition
@param InVelocityOffset		Offset velocity at the time of transition
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return						The value with appropriate offset applied
```

<a id="sym-1304027"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 906 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionVector2D(FVector2D & InOutValueOffset,FVector2D & InOutVelocityOffset,FVector2D InSrcValue,FVector2D InSrcVelocity,FVector2D InDstValue,FVector2D InDstVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318538)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutValueOffset		Offset value to update
@param InOutVelocityOffset	Offset velocity to update
@param InSrcValue				Value of the source (value transitioning from)
@param InSrcVelocity			Velocity of the source (velocity transitioning from)
@param InDstValue				Value of the destination (value transitioning to)
@param InDstVelocity			Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition	Time since the last transition
@param BlendTime				Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304028"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 918 · prototype

```
FQuat UBlueprintSpringMathLibrary::CubicInertializeApplyToQuat(FQuat InRotation,FQuat InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318539)

Комментарий исходника

```
Applies a cubic inertialization to a quaternion, applying the appropriate offset given the time since transition.

@param InRotation					The rotation to apply the inertialization to
@param InRotationOffset			Offset rotation at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The rotation with appropriate offset applied
```

<a id="sym-1304029"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 932 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FQuat InSrcRotation,FVector InSrcAngularVelocity,FQuat InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318540)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutRotationOffset		Offset rotation to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcRotation				Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstRotation				Rotation of the destination (rotation transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304030"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 944 · prototype

```
FRotator UBlueprintSpringMathLibrary::CubicInertializeApplyToRotator(FRotator InRotation,FRotator InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318541)

Комментарий исходника

```
Applies a cubic inertialization to a rotator, applying the appropriate offset given the time since transition.

@param InRotation					The rotation to apply the inertialization to
@param InRotationOffset			Offset rotation at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The rotation with appropriate offset applied
```

<a id="sym-1304031"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 958 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionRotator(FRotator & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FRotator InSrcRotation,FVector InSrcAngularVelocity,FRotator InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318542)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutRotationOffset		Offset rotation to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcRotation				Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstRotation				Rotation of the destination (rotation transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304032"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 970 · prototype

```
float UBlueprintSpringMathLibrary::CubicInertializeApplyToAngle(float InAngle,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318543)

Комментарий исходника

```
Applies a cubic inertialization to an angle, applying the appropriate offset given the time since transition.

@param InAngle					The angle to apply the inertialization to
@param InAngleOffset				Offset angle at the time of transition
@param InAngularVelocityOffset	Offset angular velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The angle with appropriate offset applied
```

<a id="sym-1304033"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 984 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318544)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutAngleOffset			Offset angle to update
@param InOutAngularVelocityOffset	Offset angular velocity to update
@param InSrcAngle					Angle of the source (angle transitioning from)
@param InSrcAngularVelocity		Angular velocity of the source (angular velocity transitioning from)
@param InDstAngle					Angle of the destination (angle transitioning to)
@param InDstAngularVelocity		Angular velocity of the destination (angular velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304034"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 996 · prototype

```
FVector UBlueprintSpringMathLibrary::CubicInertializeApplyToScale(FVector InScale,FVector InScaleOffset,FVector InScalarVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318545)

Комментарий исходника

```
Applies a cubic inertialization to a scale, applying the appropriate offset given the time since transition.

@param InScale					The scale to apply the inertialization to
@param InScaleOffset				Offset scale at the time of transition
@param InScalarVelocityOffset		Offset scalar velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The scale with appropriate offset applied
```

<a id="sym-1304035"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1010 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,FVector InSrcScale,FVector InSrcScalarVelocity,FVector InDstScale,FVector InDstScalarVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318546)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutScaleOffset			Offset scale to update
@param InOutScalarVelocityOffset	Offset scalar velocity to update
@param InSrcScale					Scale of the source (scale transitioning from)
@param InSrcScalarVelocity		Scalar velocity of the source (scalar velocity transitioning from)
@param InDstScale					Scale of the destination (scale transitioning to)
@param InDstScalarVelocity		Scalar velocity of the destination (scalar velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304036"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1022 · prototype

```
FTransform UBlueprintSpringMathLibrary::CubicInertializeApplyToTransform(FTransform InTransform,FTransform InTransformOffset,FSpringTransformVelocity InVelocityOffset,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318547)

Комментарий исходника

```
Applies a cubic inertialization to a transform, applying the appropriate offset given the time since transition.

@param InTransform				The transform to apply the inertialization to
@param InTransformOffset			Offset transform at the time of transition
@param InVelocityOffset			Offset velocity at the time of transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@return							The transform with appropriate offset applied
```

<a id="sym-1304037"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1036 · prototype

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionTransform(FTransform & InOutTransformOffset,FSpringTransformVelocity & InOutVelocityOffset,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,FTransform InDstTransform,FSpringTransformVelocity InDstVelocity,float TimeSinceTransition,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318548)

Комментарий исходника

```
Transitions a cubic inertialization, updating the appropriate offsets.

@param InOutTransformOffset		Offset transform to update
@param InOutVelocityOffset		Offset velocity to update
@param InSrcTransform				Transform of the source (transform transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param InDstTransform				Transform of the destination (transform transitioning to)
@param InDstVelocity				Velocity of the destination (velocity transitioning to)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
```

<a id="sym-1304038"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1051 · prototype

```
float UBlueprintSpringMathLibrary::DeadBlendApplyToFloat(float InValue,float InValueTransition,float InVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318549)

Комментарий исходника

```
Applies a dead blend to a float value, blending it with an extrapolation of the value and velocity at the point of the last transition.

@param InValue					The value to apply the dead blend to
@param InValueTransition			The value at the time of the last transition
@param InVelocityTransition		The velocity at the time of the last transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return							The blended value
```

<a id="sym-1304039"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1064 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionFloat(float & InOutValueTransition,float & InOutVelocityTransition,float InSrcValue,float InSrcVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318550)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutValueTransition		Value at the point of transition
@param InOutVelocityTransition	Velocity at the point of transition
@param InSrcValue					Value of the source (value transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304040"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1077 · prototype

```
FVector UBlueprintSpringMathLibrary::DeadBlendApplyToVector(FVector InValue,FVector InValueTransition,FVector InVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318551)

Комментарий исходника

```
Applies a dead blend to a vector value, blending it with an extrapolation of the value and velocity at the point of the last transition.

@param InValue					The value to apply the dead blend to
@param InValueTransition			The value at the time of the last transition
@param InVelocityTransition		The velocity at the time of the last transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return							The blended value
```

<a id="sym-1304041"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1090 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionVector(FVector & InOutValueTransition,FVector & InOutVelocityTransition,FVector InSrcValue,FVector InSrcVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318552)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutValueTransition		Value at the point of transition
@param InOutVelocityTransition	Velocity at the point of transition
@param InSrcValue					Value of the source (value transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304042"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1103 · prototype

```
FVector2D UBlueprintSpringMathLibrary::DeadBlendApplyToVector2D(FVector2D InValue,FVector2D InValueTransition,FVector2D InVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318553)

Комментарий исходника

```
Applies a dead blend to a Vector2D value, blending it with an extrapolation of the value and velocity at the point of the last transition.

@param InValue					The value to apply the dead blend to
@param InValueTransition			The value at the time of the last transition
@param InVelocityTransition		The velocity at the time of the last transition
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return							The blended value
```

<a id="sym-1304043"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1116 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionVector2D(FVector2D & InOutValueTransition,FVector2D & InOutVelocityTransition,FVector2D InSrcValue,FVector2D InSrcVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318554)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutValueTransition		Value at the point of transition
@param InOutVelocityTransition	Velocity at the point of transition
@param InSrcValue					Value of the source (value transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304044"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1129 · prototype

```
FQuat UBlueprintSpringMathLibrary::DeadBlendApplyToQuat(FQuat InRotation,FQuat InRotationTransition,FVector InAngularVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318555)

Комментарий исходника

```
Applies a dead blend to a quaternion, blending it with an extrapolation of the rotation and velocity at the point of the last transition.

@param InRotation						The rotation to apply the dead blend to
@param InRotationTransition			The rotation at the time of the last transition
@param InAngularVelocityTransition	The angular velocity at the time of the last transition
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return								The blended rotation
```

<a id="sym-1304045"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1142 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionQuat(FQuat & InOutRotationTransition,FVector & InOutAngularVelocityTransition,FQuat InSrcRotation,FVector InSrcAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318556)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutRotationTransition		Rotation at the point of transition
@param InOutAngularVelocityTransition	Angular velocity at the point of transition
@param InSrcRotation					Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity			Angular velocity of the source (angular velocity transitioning from)
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304046"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1155 · prototype

```
FRotator UBlueprintSpringMathLibrary::DeadBlendApplyToRotator(FRotator InRotation,FRotator InRotationTransition,FVector InAngularVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318557)

Комментарий исходника

```
Applies a dead blend to a rotator, blending it with an extrapolation of the rotation and velocity at the point of the last transition.

@param InRotation						The rotation to apply the dead blend to
@param InRotationTransition			The rotation at the time of the last transition
@param InAngularVelocityTransition	The angular velocity at the time of the last transition
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return								The blended rotation
```

<a id="sym-1304047"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1168 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionRotator(FRotator & InOutRotationTransition,FVector & InOutAngularVelocityTransition,FRotator InSrcRotation,FVector InSrcAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318558)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutRotationTransition		Rotation at the point of transition
@param InOutAngularVelocityTransition	Angular velocity at the point of transition
@param InSrcRotation					Rotation of the source (rotation transitioning from)
@param InSrcAngularVelocity			Angular velocity of the source (angular velocity transitioning from)
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304048"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1181 · prototype

```
float UBlueprintSpringMathLibrary::DeadBlendApplyToAngle(float InAngle,float InAngleTransition,float InAngularVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318559)

Комментарий исходника

```
Applies a dead blend to an angle, blending it with an extrapolation of the angle and velocity at the point of the last transition.

@param InAngle						The angle to apply the dead blend to
@param InAngleTransition				The angle at the time of the last transition
@param InAngularVelocityTransition	The angular velocity at the time of the last transition
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return								The blended angle
```

<a id="sym-1304049"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1194 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionAngle(float & InOutAngleTransition,float & InOutAngularVelocityTransition,float InSrcAngle,float InSrcAngularVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318560)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutAngleTransition			Angle at the point of transition
@param InOutAngularVelocityTransition	Angular velocity at the point of transition
@param InSrcAngle						Angle of the source (angle transitioning from)
@param InSrcAngularVelocity			Angular velocity of the source (angular velocity transitioning from)
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304050"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1207 · prototype

```
FVector UBlueprintSpringMathLibrary::DeadBlendApplyToScale(FVector InScale,FVector InScaleTransition,FVector InScalarVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318561)

Комментарий исходника

```
Applies a dead blend to a scale, blending it with an extrapolation of the scale and velocity at the point of the last transition.

@param InScale						The scale to apply the dead blend to
@param InScaleTransition				The scale at the time of the last transition
@param InScalarVelocityTransition		The scalar velocity at the time of the last transition
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return								The blended scale
```

<a id="sym-1304051"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1220 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionScale(FVector & InOutScaleTransition,FVector & InOutScalarVelocityTransition,FVector InSrcScale,FVector InSrcScalarVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318562)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutScaleTransition			Scale at the point of transition
@param InOutScalarVelocityTransition	Scalar velocity at the point of transition
@param InSrcScale						Scale of the source (scale transitioning from)
@param InSrcScalarVelocity			Scalar velocity of the source (scalar velocity transitioning from)
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304052"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1233 · prototype

```
FTransform UBlueprintSpringMathLibrary::DeadBlendApplyToTransform(FTransform InTransform,FTransform InTransformTransition,FSpringTransformVelocity InVelocityTransition,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318563)

Комментарий исходника

```
Applies a dead blend to a transform, blending it with an extrapolation of the transform and velocity at the point of the last transition.

@param InTransform					The transform to apply the dead blend to
@param InTransformTransition			The transform at the time of the last transition
@param InVelocityTransition			The velocity at the time of the last transition
@param TimeSinceTransition			Time since the last transition
@param BlendTime						Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime					Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
@return								The blended transform
```

<a id="sym-1304053"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 1246 · prototype

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionTransform(FTransform & InOutTransformTransition,FSpringTransformVelocity & InOutVelocityTransition,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,float TimeSinceTransition,float BlendTime=0.2f,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318564)

Комментарий исходника

```
Transitions a dead blend, computing the new value and velocity at the point of transition.

@param InOutTransformTransition	Transform at the point of transition
@param InOutVelocityTransition	Velocity at the point of transition
@param InSrcTransform				Transform of the source (transform transitioning from)
@param InSrcVelocity				Velocity of the source (velocity transitioning from)
@param TimeSinceTransition		Time since the last transition
@param BlendTime					Timescale over which to apply the offset. Larger values result in longer blend times. Can be zero.
@param SmoothingTime				Decay rate of the extrapolated velocity. Smaller values make the velocity decay faster.
```

<a id="sym-1304054"></a>

## UDataTableFunctionLibrary::EvaluateCurveTableRow

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 37 · prototype

```
void UDataTableFunctionLibrary::EvaluateCurveTableRow(UCurveTable * CurveTable,FName RowName,float InXY,TEnumAsByte<EEvaluateCurveTableResult::Type> & OutResult,float & OutXY,const FString & ContextString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324728)

<a id="sym-1304055"></a>

## UDataTableFunctionLibrary::CurveTableToJson

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 45 · prototype

```
FString UDataTableFunctionLibrary::CurveTableToJson(UCurveTable * CurveTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324729)

Комментарий исходника

```
Convert a curve table to JSON.
@param CurveTable The Curve Table to export.
@return The CurveTable contents encoded as a string.
```

<a id="sym-1304056"></a>

## UDataTableFunctionLibrary::JsonToCurveTable

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 51 · prototype

```
TArray<FString> UDataTableFunctionLibrary::JsonToCurveTable(UCurveTable * CurveTable,const FString & InString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324730)

Комментарий исходника

```
Convert a curve table to JSON.
```

<a id="sym-1304057"></a>

## UDataTableFunctionLibrary::AddSimpleCurveToTable

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 60 · prototype

```
bool UDataTableFunctionLibrary::AddSimpleCurveToTable(UCurveTable * CurveTable,FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324731)

Комментарий исходника

```
Adds a simple curve to a curve table.
@param CurveTable The Curve Table to modify
@param RowName The name of the new row
@return True if the operation was successful.
```

<a id="sym-1304058"></a>

## UDataTableFunctionLibrary::GetCurveTableRowNames

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 68 · prototype

```
TArray<FName> UDataTableFunctionLibrary::GetCurveTableRowNames(UCurveTable * CurveTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324732)

Комментарий исходника

```
Returns the names of the rows in the curve table.
@param CurveTable The Curve Table to query
@return A list of names of rows.
```

<a id="sym-1304059"></a>

## UDataTableFunctionLibrary::SetCurveTableRowDefault

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 78 · prototype

```
bool UDataTableFunctionLibrary::SetCurveTableRowDefault(UCurveTable * CurveTable,FName RowName,float DefaultValue)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324733)

Комментарий исходника

```
Adds a simple curve to a curve table.
@param CurveTable The Curve Table to modify
@param RowName The name of the row to modify
@param DefaultValue The default value of the row.
@return True if the operation was successful.
```

<a id="sym-1304060"></a>

## UDataTableFunctionLibrary::AddCurveTableKey

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 89 · prototype

```
bool UDataTableFunctionLibrary::AddCurveTableKey(UCurveTable * CurveTable,FName RowName,float InTime,float InValue)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324734)

Комментарий исходника

```
Adds a key to a row in a CurveTable
@param CurveTable The Curve Table to modify.
@param RowName The name of the row to modify.
@param InTime The time of the new key.
@param InValue The value of the new key.
@return True if the operation was successful.
```

<a id="sym-1304061"></a>

## UDataTableFunctionLibrary::GetCurveTableKeys

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 98 · prototype

```
TArray<FSimpleCurveKey> UDataTableFunctionLibrary::GetCurveTableKeys(UCurveTable * CurveTable,FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324735)

Комментарий исходника

```
Returns a list of keys in a row of a SimpleCurve table.
@param CurveTable The Curve Table to query.
@param RowName The name of the row to query.
@return The list of keys in the curve, or empty if the curve doesn't exist.
```

<a id="sym-1304062"></a>

## UDataTableFunctionLibrary::RemoveCurveTableRow

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 107 · prototype

```
bool UDataTableFunctionLibrary::RemoveCurveTableRow(UCurveTable * CurveTable,FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324736)

Комментарий исходника

```
Removes a curve from a curve table.
@param CurveTable The Curve Table to modify
@param RowName The name of the row to remove
@return True if the operation was successful.
```

<a id="sym-1304063"></a>

## UDataTableFunctionLibrary::RenameCurveTableRow

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 117 · prototype

```
bool UDataTableFunctionLibrary::RenameCurveTableRow(UCurveTable * CurveTable,const FName & RowName,const FName & NewRowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324737)

Комментарий исходника

```
Renames a curve table row.
@param CurveTable The Curve Table to modify
@param RowName The name of the row to rename
@param NewRowName The new name of the row
@return True if the operation was successful.
```

<a id="sym-1304064"></a>

## UDataTableFunctionLibrary::GetDataTableRowStruct

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 122 · prototype

```
const UScriptStruct * UDataTableFunctionLibrary::GetDataTableRowStruct(const UDataTable * Table)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324738)

Комментарий исходника

```
Get the row struct used by the given Data Table, if any
```

<a id="sym-1304065"></a>

## UDataTableFunctionLibrary::DoesDataTableRowExist

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 126 · prototype

```
bool UDataTableFunctionLibrary::DoesDataTableRowExist(const UDataTable * Table,FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324739)

Комментарий исходника

```
Returns whether or not Table contains a row named RowName
```

<a id="sym-1304066"></a>

## UDataTableFunctionLibrary::GetDataTableRowNames

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 129 · prototype

```
void UDataTableFunctionLibrary::GetDataTableRowNames(const UDataTable * Table,TArray<FName> & OutRowNames)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324744)

<a id="sym-1304067"></a>

## UDataTableFunctionLibrary::GetDataTableColumnNames

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 136 · prototype

```
void UDataTableFunctionLibrary::GetDataTableColumnNames(const UDataTable * Table,TArray<FName> & OutColumnNames)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324745)

Комментарий исходника

```
Get the name of each column in this Data Table.
@note These are always the raw property names (@see GetDataTableColumnAsString) rather than the friendly export name that would be used in a CSV/JSON export (@see GetDataTableColumnNameFromExportName).
```

<a id="sym-1304068"></a>

## UDataTableFunctionLibrary::GetDataTableColumnExportNames

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 143 · prototype

```
void UDataTableFunctionLibrary::GetDataTableColumnExportNames(const UDataTable * Table,TArray<FString> & OutExportColumnNames)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324746)

Комментарий исходника

```
Get the friendly export name of each column in this Data Table.
@see GetDataTableColumnNameFromExportName.
```

<a id="sym-1304069"></a>

## UDataTableFunctionLibrary::GetDataTableColumnNameFromExportName

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 150 · prototype

```
bool UDataTableFunctionLibrary::GetDataTableColumnNameFromExportName(const UDataTable * Table,const FString & ColumnExportName,FName & OutColumnName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324747)

Комментарий исходника

```
Get the raw property name of a data table column from its friendly export name.
@return True if a column was found for the friendly name, false otherwise.
```

<a id="sym-1304070"></a>

## UDataTableFunctionLibrary::GetDataTableColumnAsString

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 158 · prototype

```
TArray<FString> UDataTableFunctionLibrary::GetDataTableColumnAsString(const UDataTable * DataTable,FName PropertyName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324740)

Комментарий исходника

```
Export from the DataTable all the row for one column. Export it as string. The row name is not included.
@see GetDataTableColumnNames.
@see GetDataTableColumnNameFromExportName.
```

<a id="sym-1304071"></a>

## UDataTableFunctionLibrary::GetDataTableRowFromName

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 162 · prototype

```
bool UDataTableFunctionLibrary::GetDataTableRowFromName(UDataTable * Table,FName RowName,FTableRowBase & OutRow)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324742)

Комментарий исходника

```
Get a Row from a DataTable given a RowName
```

<a id="sym-1304072"></a>

## UDataTableFunctionLibrary::Generic_GetDataTableRowFromName

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 163 · prototype

```
bool UDataTableFunctionLibrary::Generic_GetDataTableRowFromName(const UDataTable * Table,FName RowName,void * OutRowPtr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324741)

<a id="sym-1304073"></a>

## UDataTableFunctionLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 164 · prototype

```
UDataTableFunctionLibrary::DECLARE_FUNCTION(execGetDataTableRowFromName)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1304074"></a>

## UDataTableFunctionLibrary::FillDataTableFromCSVString

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 174 · prototype

```
bool UDataTableFunctionLibrary::FillDataTableFromCSVString(UDataTable * DataTable,const FString & CSVString,UScriptStruct * ImportRowStruct=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324748)

Комментарий исходника

```
Empty and fill a Data Table from CSV string.
@param	CSVString			The Data that representing the contents of a CSV file.
@param	ImportRowStruct		Optional row struct to apply on import. If set will also force the import to run automated (no questions or dialogs).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304075"></a>

## UDataTableFunctionLibrary::FillDataTableFromCSVFile

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 183 · prototype

```
bool UDataTableFunctionLibrary::FillDataTableFromCSVFile(UDataTable * DataTable,const FString & CSVFilePath,UScriptStruct * ImportRowStruct=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324749)

Комментарий исходника

```
Empty and fill a Data Table from CSV file.
@param	CSVFilePath			The file path of the CSV file.
@param	ImportRowStruct		Optional row struct to apply on import. If set will also force the import to run automated (no questions or dialogs).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304076"></a>

## UDataTableFunctionLibrary::FillDataTableFromJSONString

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 192 · prototype

```
bool UDataTableFunctionLibrary::FillDataTableFromJSONString(UDataTable * DataTable,const FString & JSONString,UScriptStruct * ImportRowStruct=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324750)

Комментарий исходника

```
Empty and fill a Data Table from JSON string.
@param	JSONString			The Data that representing the contents of a JSON file.
@param	ImportRowStruct		Optional row struct to apply on import. If set will also force the import to run automated (no questions or dialogs).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304077"></a>

## UDataTableFunctionLibrary::FillDataTableFromJSONFile

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 201 · prototype

```
bool UDataTableFunctionLibrary::FillDataTableFromJSONFile(UDataTable * DataTable,const FString & JSONFilePath,UScriptStruct * ImportRowStruct=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324751)

Комментарий исходника

```
Empty and fill a Data Table from JSON file.
@param	JSONFilePath		The file path of the JSON file.
@param	ImportRowStruct		Optional row struct to apply on import. If set will also force the import to run automated (no questions or dialogs).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304078"></a>

## UDataTableFunctionLibrary::ExportDataTableToCSVString

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 209 · prototype

```
bool UDataTableFunctionLibrary::ExportDataTableToCSVString(const UDataTable * DataTable,FString & OutCSVString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324752)

Комментарий исходника

```
Export a Data Table to CSV string.
@param	OutCSVString Output representing the contents of a CSV file.
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304079"></a>

## UDataTableFunctionLibrary::ExportDataTableToCSVFile

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 217 · prototype

```
bool UDataTableFunctionLibrary::ExportDataTableToCSVFile(const UDataTable * DataTable,const FString & CSVFilePath)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324753)

Комментарий исходника

```
Export a Data Table to CSV file.
@param	CSVFilePath	The file path of the CSV file to write (output file is UTF-8).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304080"></a>

## UDataTableFunctionLibrary::ExportDataTableToJSONString

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 225 · prototype

```
bool UDataTableFunctionLibrary::ExportDataTableToJSONString(const UDataTable * DataTable,FString & OutJSONString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324754)

Комментарий исходника

```
Export a Data Table to JSON string.
@param	OutJSONString Output representing the contents of a JSON file.
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304081"></a>

## UDataTableFunctionLibrary::ExportDataTableToJSONFile

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 233 · prototype

```
bool UDataTableFunctionLibrary::ExportDataTableToJSONFile(const UDataTable * DataTable,const FString & JSONFilePath)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324755)

Комментарий исходника

```
Export a Data Table to JSON file.
@param	JSONFilePath The file path of the JSON file to write (output file is UTF-8).
@return	True if the operation succeeds, check the log for errors if it didn't succeed.
```

<a id="sym-1304082"></a>

## UDataTableFunctionLibrary::AddDataTableRow

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 237 · prototype

```
void UDataTableFunctionLibrary::AddDataTableRow(UDataTable * const DataTable,const FName & RowName,const FTableRowBase & RowData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324756)

Комментарий исходника

```
Add a row to a Data Table with the provided name and data.
```

<a id="sym-1304083"></a>

## UDataTableFunctionLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 238 · prototype

```
UDataTableFunctionLibrary::DECLARE_FUNCTION(execAddDataTableRow)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1304084"></a>

## UDataTableFunctionLibrary::RemoveDataTableRow

Source/Runtime/Engine/Classes/Kismet/DataTableFunctionLibrary.h, строка 242 · prototype

```
void UDataTableFunctionLibrary::RemoveDataTableRow(UDataTable * DataTable,const FName & RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324758)

Комментарий исходника

```
Removes the row with the provided name from a Data Table.
```

<a id="sym-1304085"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 44 · prototype

```
DECLARE_DELEGATE_ThreeParams(FAsyncSaveGameToSlotDelegate,const FString &,const int32,bool)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FAsyncSaveGameToSlotDelegate,const FString &,const int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1304086"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 47 · prototype

```
DECLARE_DELEGATE_ThreeParams(FAsyncLoadGameFromSlotDelegate,const FString &,const int32,USaveGame *)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FAsyncLoadGameFromSlotDelegate,const FString &,const int32,USaveGame *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1304087"></a>

## UGameplayStatics::SpawnObject

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 57 · prototype

```
UObject * UGameplayStatics::SpawnObject(TSubclassOf<UObject> ObjectClass,UObject * Outer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328503)

Комментарий исходника

```
--- Create Object
```

<a id="sym-1304088"></a>

## UGameplayStatics::BeginSpawningActorFromBlueprint

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 63 · prototype

```
class:AActor * UGameplayStatics::BeginSpawningActorFromBlueprint(const UObject * WorldContextObject,const class UBlueprint * Blueprint,const FTransform & SpawnTransform,bool bNoCollisionFail)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328504)

Комментарий исходника

```
Spawns an instance of a blueprint, but does not automatically run its construction script.
```

<a id="sym-1304089"></a>

## UGameplayStatics::BeginDeferredActorSpawnFromClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 67 · prototype

```
class:AActor * UGameplayStatics::BeginDeferredActorSpawnFromClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,const FTransform & SpawnTransform,ESpawnActorCollisionHandlingMethod CollisionHandlingOverride=ESpawnActorCollisionHandlingMethod::Undefined,AActor * Owner=nullptr,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::MultiplyWithRoot)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1329.md#sym-1328505)

Комментарий исходника

```
Spawns an instance of an actor class, but does not automatically run its construction script.
```

<a id="sym-1304090"></a>

## UGameplayStatics::FinishSpawningActor

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 71 · prototype

```
class:AActor * UGameplayStatics::FinishSpawningActor(class AActor * Actor,const FTransform & SpawnTransform,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::MultiplyWithRoot)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1329.md#sym-1328506)

Комментарий исходника

```
'Finish' spawning an actor.  This will run the construction script.
```

<a id="sym-1304091"></a>

## UGameplayStatics::GetActorArrayAverageLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 77 · prototype

```
FVector UGameplayStatics::GetActorArrayAverageLocation(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328517)

Комментарий исходника

```
Find the average location (centroid) of an array of Actors
```

<a id="sym-1304092"></a>

## UGameplayStatics::GetActorArrayBounds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 81 · prototype

```
void UGameplayStatics::GetActorArrayBounds(const TArray<AActor * > & Actors,bool bOnlyCollidingComponents,FVector & Center,FVector & BoxExtent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328518)

Комментарий исходника

```
Bind the bounds of an array of Actors
```

<a id="sym-1304093"></a>

## UGameplayStatics::GetActorOfClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 89 · prototype

```
class:AActor * UGameplayStatics::GetActorOfClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328519)

Комментарий исходника

```
Find the first Actor in the world of the specified class. 
@param	ActorClass	Class of Actor to find. Must be specified or result will be empty.
@return				Actor of the specified class.
```

<a id="sym-1304094"></a>

## UGameplayStatics::GetAllActorsOfClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 98 · prototype

```
void UGameplayStatics::GetAllActorsOfClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328520)

Комментарий исходника

```
Find all Actors in the world of the specified class. 
This will be slow if there are many actors of the specified class.
@param	ActorClass	Class of Actor to find. Must be specified or result array will be empty.
@param	OutActors	Output array of Actors of the specified class.
```

<a id="sym-1304095"></a>

## UGameplayStatics::GetAllActorsWithInterface

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 107 · prototype

```
void UGameplayStatics::GetAllActorsWithInterface(const UObject * WorldContextObject,TSubclassOf<UInterface> Interface,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328521)

Комментарий исходника

```
Find all Actors in the world with the specified interface.
This is a very slow operation, as it will search over every actor in the world.
@param	Interface	Interface to find. Must be specified or result array will be empty.
@param	OutActors	Output array of Actors of the specified interface.
```

<a id="sym-1304096"></a>

## UGameplayStatics::GetAllActorsWithTag

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 116 · prototype

```
void UGameplayStatics::GetAllActorsWithTag(const UObject * WorldContextObject,FName Tag,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328522)

Комментарий исходника

```
Find all Actors in the world with the specified tag.
This is a very slow operation, as it will search over every actor in the world.
@param	Tag			Tag to find. Must be specified or result array will be empty.
@param	OutActors	Output array of Actors of the specified tag.
```

<a id="sym-1304097"></a>

## UGameplayStatics::GetAllActorsOfClassWithTag

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 126 · prototype

```
void UGameplayStatics::GetAllActorsOfClassWithTag(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,FName Tag,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328523)

Комментарий исходника

```
Find all Actors in the world of the specified class with the specified tag.
This will be slow if there are many actors of the specified class.
@param	Tag			Tag to find. Must be specified or result array will be empty.
@param	ActorClass	Class of Actor to find. Must be specified or result array will be empty.
@param	OutActors	Output array of Actors of the specified tag.
```

<a id="sym-1304098"></a>

## UGameplayStatics::FindNearestActor

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 136 · prototype

```
AActor * UGameplayStatics::FindNearestActor(FVector Origin,const TArray<AActor * > & ActorsToCheck,float & Distance)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328524)

Комментарий исходника

```
Returns an Actor nearest to Origin from ActorsToCheck array.
@param	Origin			World Location from which the distance is measured.
@param	ActorsToCheck	Array of Actors to examine and return Actor nearest to Origin.
@param	Distance	Distance from Origin to the returned Actor.
@return				Nearest Actor.
```

<a id="sym-1304099"></a>

## UGameplayStatics::GetGameInstance

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 142 · prototype

```
class:UGameInstance * UGameplayStatics::GetGameInstance(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328465)

Комментарий исходника

```
Returns the game instance object
```

<a id="sym-1304100"></a>

## UGameplayStatics::GetNumPlayerStates

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 149 · prototype

```
int32 UGameplayStatics::GetNumPlayerStates(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328466)

Комментарий исходника

```
Returns the number of active player states, there is one player state for every connected player even if they are a remote client.
Indexes up to this can be use as PlayerStateIndex parameters for other functions.
```

<a id="sym-1304101"></a>

## UGameplayStatics::GetPlayerState

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 159 · prototype

```
class:APlayerState * UGameplayStatics::GetPlayerState(const UObject * WorldContextObject,int32 PlayerStateIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328467)

Комментарий исходника

```
Returns the player state at the given index in the game state's PlayerArray. 
This will work on both the client and server and the index will be consistent.
After initial replication, all clients and the server will have access to PlayerStates for all connected players.

@param PlayerStateIndex	Index into the game state's PlayerArray
```

<a id="sym-1304102"></a>

## UGameplayStatics::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 168 · prototype

```
class:APlayerState * UGameplayStatics::GetPlayerStateFromUniqueNetId(const UObject * WorldContextObject,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328468)

Комментарий исходника

```
Returns the player state that matches the passed in online id, or null for an invalid one.
This will work on both the client and server for local and remote players.

@param UniqueId	The player's unique net/online id
```

<a id="sym-1304103"></a>

## UGameplayStatics::GetNumPlayerControllers

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 175 · prototype

```
int32 UGameplayStatics::GetNumPlayerControllers(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328469)

Комментарий исходника

```
Returns the total number of available player controllers, including remote players when called on a server.
Indexes up to this can be used as PlayerIndex parameters for the following functions.
```

<a id="sym-1304104"></a>

## UGameplayStatics::GetNumLocalPlayerControllers

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 182 · prototype

```
int32 UGameplayStatics::GetNumLocalPlayerControllers(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328470)

Комментарий исходника

```
Returns the number of fully initialized local players, this will be 0 on dedicated servers.
Indexes up to this can be used as PlayerIndex parameters for the following functions, and you are guaranteed to get a local player controller.
```

<a id="sym-1304105"></a>

## UGameplayStatics::GetPlayerController

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 192 · prototype

```
class:APlayerController * UGameplayStatics::GetPlayerController(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328471)

Комментарий исходника

```
Returns the player controller found while iterating through the local and available remote player controllers.
On a network client, this will only include local players as remote player controllers are not available.
The index will be consistent as long as no new players join or leave, but it will not be the same across different clients and servers.

@param PlayerIndex	Index in the player controller list, starting first with local players and then available remote ones
```

<a id="sym-1304106"></a>

## UGameplayStatics::GetPlayerPawn

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 201 · prototype

```
class:APawn * UGameplayStatics::GetPlayerPawn(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328475)

Комментарий исходника

```
Returns the pawn for the player controller at the specified player index.
This will not include pawns of remote clients with no available player controller, you can use the player states list for that.

@param PlayerIndex	Index in the player controller list, starting first with local players and then available remote ones
```

<a id="sym-1304107"></a>

## UGameplayStatics::GetPlayerCharacter

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 210 · prototype

```
class:ACharacter * UGameplayStatics::GetPlayerCharacter(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328474)

Комментарий исходника

```
Returns the pawn for the player controller at the specified player index, will return null if the pawn is not a character.
This will not include characters of remote clients with no available player controller, you can iterate the PlayerStates list for that.

@param PlayerIndex	Index in the player controller list, starting first with local players and then available remote ones
```

<a id="sym-1304108"></a>

## UGameplayStatics::GetPlayerCameraManager

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 219 · prototype

```
class:APlayerCameraManager * UGameplayStatics::GetPlayerCameraManager(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328476)

Комментарий исходника

```
Returns the camera manager for the Player Controller at the specified player index.
This will not include remote clients with no player controller.

@param PlayerIndex	Index in the player controller list, starting first with local players and then available remote ones
```

<a id="sym-1304109"></a>

## UGameplayStatics::IsAnyLocalPlayerCameraWithinRange

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 228 · prototype

```
bool UGameplayStatics::IsAnyLocalPlayerCameraWithinRange(const UObject * WorldContextObject,const FVector & Location,float MaximumRange)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328477)

Комментарий исходника

```
Determines if any local player controller's camera is within range of the specified location.
@param Location		The location from which test range
@param MaximumRange	The distance away from Location to test range
@note This will always return false on dedicated servers.
```

<a id="sym-1304110"></a>

## UGameplayStatics::GetPlayerControllerFromID

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 236 · prototype

```
class:APlayerController * UGameplayStatics::GetPlayerControllerFromID(const UObject * WorldContextObject,int32 ControllerID)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328472)

Комментарий исходника

```
Returns the player controller with the specified physical controller ID. This only works for local players.

@param ControllerID	Physical controller ID, the same value returned from Get Player Controller ID
```

<a id="sym-1304111"></a>

## UGameplayStatics::GetPlayerControllerFromPlatformUser

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 244 · prototype

```
APlayerController * UGameplayStatics::GetPlayerControllerFromPlatformUser(const UObject * WorldContextObject,FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328473)

Комментарий исходника

```
Returns the player controller with the specified physical controller ID. This only works for local players.

@param ControllerID	Physical controller ID, the same value returned from Get Player Controller ID
```

<a id="sym-1304112"></a>

## UGameplayStatics::CreatePlayer

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 254 · prototype

```
class:APlayerController * UGameplayStatics::CreatePlayer(const UObject * WorldContextObject,int32 ControllerId=-1,bool bSpawnPlayerController=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328478)

Комментарий исходника

```
Create a new local player for this game, for cases like local multiplayer.

@param ControllerId             The ID of the physical controller that the should control the newly created player. A value of -1 specifies to use the next available ID
@param bSpawnPlayerController   Whether a player controller should be spawned immediately for this player. If false a player controller will not be created automatically until transition to the next map.
@return                         The created player controller if one is created.
```

<a id="sym-1304113"></a>

## UGameplayStatics::CreatePlayerFromPlatformUser

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 264 · prototype

```
class:APlayerController * UGameplayStatics::CreatePlayerFromPlatformUser(const UObject * WorldContextObject,FPlatformUserId UserId,bool bSpawnPlayerController=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328479)

Комментарий исходника

```
Create a new local player for this game, for cases like local multiplayer.

@param UserId             	   The platform user id that should control the newly created player. A valude of PLATFRMUSERID_NONE specifies to use the next available ID	
@param bSpawnPlayerController   Whether a player controller should be spawned immediately for this player. If false a player controller will not be created automatically until transition to the next map.
@return                         The created player controller if one is created.
```

<a id="sym-1304114"></a>

## UGameplayStatics::RemovePlayer

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 273 · prototype

```
void UGameplayStatics::RemovePlayer(APlayerController * Player,bool bDestroyPawn)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328480)

Комментарий исходника

```
Removes a local player from this game.

@param Player			The player controller of the player to be removed
@param bDestroyPawn		Whether the controlled pawn should be deleted as well
```

<a id="sym-1304115"></a>

## UGameplayStatics::GetPlayerControllerID

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 282 · prototype

```
int32 UGameplayStatics::GetPlayerControllerID(APlayerController * Player)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328481)

Комментарий исходника

```
Gets what physical controller ID a player is using. This only works for local player controllers.

@param Player	The player controller of the player to get the ID of
@return			The ID of the passed in player. -1 if there is no physical controller assigned to the passed in player
```

<a id="sym-1304116"></a>

## UGameplayStatics::SetPlayerControllerID

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 291 · prototype

```
void UGameplayStatics::SetPlayerControllerID(APlayerController * Player,int32 ControllerId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328482)

Комментарий исходника

```
Sets what physical controller ID a player should be using. This only works for local player controllers.

@param Player			The player controller of the player to change the controller ID of
@param ControllerId		The controller ID to assign to this player
```

<a id="sym-1304117"></a>

## UGameplayStatics::SetPlayerPlatformUserId

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 300 · prototype

```
void UGameplayStatics::SetPlayerPlatformUserId(APlayerController * PlayerController,FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328483)

Комментарий исходника

```
Sets what platform user id a player should be using. This only works for local player controllers.

@param Player			The player controller of the player to change the platform user of
@param PlatformUserId	The platform user id to assign this player
```

<a id="sym-1304118"></a>

## UGameplayStatics::LoadStreamLevel

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 306 · prototype

```
void UGameplayStatics::LoadStreamLevel(const UObject * WorldContextObject,FName LevelName,bool bMakeVisibleAfterLoad,bool bShouldBlockOnLoad,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328507)

Комментарий исходника

```
Stream the level (by Name); Calling again before it finishes has no effect
```

<a id="sym-1304119"></a>

## UGameplayStatics::LoadStreamLevelBySoftObjectPtr

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 310 · prototype

```
void UGameplayStatics::LoadStreamLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,bool bMakeVisibleAfterLoad,bool bShouldBlockOnLoad,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328508)

Комментарий исходника

```
Stream the level (by Object Reference); Calling again before it finishes has no effect
```

<a id="sym-1304120"></a>

## UGameplayStatics::UnloadStreamLevel

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 314 · prototype

```
void UGameplayStatics::UnloadStreamLevel(const UObject * WorldContextObject,FName LevelName,FLatentActionInfo LatentInfo,bool bShouldBlockOnUnload)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328509)

Комментарий исходника

```
Unload a streamed in level (by Name)
```

<a id="sym-1304121"></a>

## UGameplayStatics::UnloadStreamLevelBySoftObjectPtr

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 318 · prototype

```
void UGameplayStatics::UnloadStreamLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,FLatentActionInfo LatentInfo,bool bShouldBlockOnUnload)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328510)

Комментарий исходника

```
Unload a streamed in level (by Object Reference)
```

<a id="sym-1304122"></a>

## UGameplayStatics::GetStreamingLevel

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 322 · prototype

```
class:ULevelStreaming * UGameplayStatics::GetStreamingLevel(const UObject * WorldContextObject,FName PackageName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328511)

Комментарий исходника

```
Returns level streaming object with specified level package name
```

<a id="sym-1304123"></a>

## UGameplayStatics::FlushLevelStreaming

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 326 · prototype

```
void UGameplayStatics::FlushLevelStreaming(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328512)

Комментарий исходника

```
Flushes level streaming in blocking fashion and returns when all sub-levels are loaded / visible / hidden
```

<a id="sym-1304124"></a>

## UGameplayStatics::CancelAsyncLoading

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 330 · prototype

```
void UGameplayStatics::CancelAsyncLoading()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328513)

Комментарий исходника

```
Does nothing
```

<a id="sym-1304125"></a>

## UGameplayStatics::OpenLevel

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 340 · prototype

```
void UGameplayStatics::OpenLevel(const UObject * WorldContextObject,FName LevelName,bool bAbsolute=true,FString Options=FString (TEXT ("")))
```

[Разбор связанной реализации](symbols-1329.md#sym-1328514)

Комментарий исходника

```
Travel to another level

@param	LevelName			the level to open
@param	bAbsolute			if true options are reset, if false options are carried over from current level
@param	Options				a string of options to use for the travel URL
```

<a id="sym-1304126"></a>

## UGameplayStatics::OpenLevelBySoftObjectPtr

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 350 · prototype

```
void UGameplayStatics::OpenLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,bool bAbsolute=true,FString Options=FString (TEXT ("")))
```

[Разбор связанной реализации](symbols-1329.md#sym-1328515)

Комментарий исходника

```
Travel to another level

@param	Level				the level to open
@param	bAbsolute			if true options are reset, if false options are carried over from current level
@param	Options				a string of options to use for the travel URL
```

<a id="sym-1304127"></a>

## UGameplayStatics::GetCurrentLevelName

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 358 · prototype

```
FString UGameplayStatics::GetCurrentLevelName(const UObject * WorldContextObject,bool bRemovePrefixString=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328516)

Комментарий исходника

```
Get the name of the currently-open level.

@param bRemovePrefixString	remove any streaming- or editor- added prefixes from the level name.
```

<a id="sym-1304128"></a>

## UGameplayStatics::GetGameMode

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 364 · prototype

```
class:AGameModeBase * UGameplayStatics::GetGameMode(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328484)

Комментарий исходника

```
Returns the current GameModeBase or Null if it can't be retrieved, such as on the client
```

<a id="sym-1304129"></a>

## UGameplayStatics::GetGameState

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 368 · prototype

```
class:AGameStateBase * UGameplayStatics::GetGameState(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328485)

Комментарий исходника

```
Returns the current GameStateBase or Null if it can't be retrieved
```

<a id="sym-1304130"></a>

## UGameplayStatics::GetObjectClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 372 · prototype

```
class:UClass * UGameplayStatics::GetObjectClass(const UObject * Object)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328486)

Комментарий исходника

```
Returns the class of a passed in Object, will always be valid if Object is not NULL
```

<a id="sym-1304131"></a>

## UGameplayStatics::ObjectIsA

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 379 · prototype

```
bool UGameplayStatics::ObjectIsA(const UObject * Object,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328487)

Комментарий исходника

```
Returns whether or not the object passed in is of (or inherits from) the class type.
@return True if the object is of (or inherits from) the class type.
```

<a id="sym-1304132"></a>

## UGameplayStatics::GetGlobalTimeDilation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 386 · prototype

```
float UGameplayStatics::GetGlobalTimeDilation(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328488)

Комментарий исходника

```
Gets the current global time dilation.
@return Current time dilation.
```

<a id="sym-1304133"></a>

## UGameplayStatics::SetGlobalTimeDilation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 393 · prototype

```
void UGameplayStatics::SetGlobalTimeDilation(const UObject * WorldContextObject,float TimeDilation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328489)

Комментарий исходника

```
Sets the global time dilation.
@param	TimeDilation	value to set the global time dilation to
```

<a id="sym-1304134"></a>

## UGameplayStatics::SetGamePaused

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 401 · prototype

```
bool UGameplayStatics::SetGamePaused(const UObject * WorldContextObject,bool bPaused)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328490)

Комментарий исходника

```
Sets the game's paused state
@param	bPaused		Whether the game should be paused or not
@return	Whether the game was successfully paused/unpaused
```

<a id="sym-1304135"></a>

## UGameplayStatics::IsGamePaused

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 408 · prototype

```
bool UGameplayStatics::IsGamePaused(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328491)

Комментарий исходника

```
Returns the game's paused state
@return	Whether the game is currently paused or not
```

<a id="sym-1304136"></a>

## UGameplayStatics::SetForceDisableSplitscreen

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 415 · prototype

```
void UGameplayStatics::SetForceDisableSplitscreen(const UObject * WorldContextObject,bool bDisable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328492)

Комментарий исходника

```
Enables split screen
@param	bDisable		Whether the viewport should split screen between local players or not
```

<a id="sym-1304137"></a>

## UGameplayStatics::IsSplitscreenForceDisabled

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 422 · prototype

```
bool UGameplayStatics::IsSplitscreenForceDisabled(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328493)

Комментарий исходника

```
Returns the split screen state
@return	Whether the game viewport is split screen or not
```

<a id="sym-1304138"></a>

## UGameplayStatics::SetEnableWorldRendering

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 429 · prototype

```
void UGameplayStatics::SetEnableWorldRendering(const UObject * WorldContextObject,bool bEnable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328494)

Комментарий исходника

```
Enabled rendering of the world
@param	bEnable		Whether the world should be rendered or not
```

<a id="sym-1304139"></a>

## UGameplayStatics::GetEnableWorldRendering

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 436 · prototype

```
bool UGameplayStatics::GetEnableWorldRendering(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328495)

Комментарий исходника

```
Returns the world rendering state
@return	Whether the world should be rendered or not
```

<a id="sym-1304140"></a>

## UGameplayStatics::GetViewportMouseCaptureMode

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 442 · prototype

```
EMouseCaptureMode UGameplayStatics::GetViewportMouseCaptureMode(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328496)

Комментарий исходника

```
Returns the current viewport mouse capture mode
```

<a id="sym-1304141"></a>

## UGameplayStatics::SetViewportMouseCaptureMode

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 448 · prototype

```
void UGameplayStatics::SetViewportMouseCaptureMode(const UObject * WorldContextObject,const EMouseCaptureMode MouseCaptureMode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328497)

Комментарий исходника

```
Sets the current viewport mouse capture mode
```

<a id="sym-1304142"></a>

## UGameplayStatics::ApplyRadialDamage

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 463 · prototype

```
bool UGameplayStatics::ApplyRadialDamage(const UObject * WorldContextObject,float BaseDamage,const FVector & Origin,float DamageRadius,TSubclassOf<class UDamageType> DamageTypeClass,const TArray<AActor * > & IgnoreActors,AActor * DamageCauser=NULL,AController * InstigatedByController=NULL,bool bDoFullDamage=false,ECollisionChannel DamagePreventionChannel=ECC_Visibility)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328499)

Комментарий исходника

```
Hurt locally authoritative actors within the radius. Will only hit components that block the Visibility channel.
@param BaseDamage - The base damage to apply, i.e. the damage at the origin.
@param Origin - Epicenter of the damage area.
@param DamageRadius - Radius of the damage area, from Origin
@param DamageTypeClass - Class that describes the damage that was done.
@param IgnoreActors - List of Actors to ignore
@param DamageCauser - Actor that actually caused the damage (e.g. the grenade that exploded).  This actor will not be damaged and it will not block damage.
@param InstigatedByController - Controller that was responsible for causing this damage (e.g. player who threw the grenade)
@param bFullDamage - if true, damage not scaled based on distance from Origin
@param DamagePreventionChannel - Damage will not be applied to victim if there is something between the origin and the victim which blocks traces on this channel
@return true if damage was applied to at least one actor.
```

<a id="sym-1304143"></a>

## UGameplayStatics::ApplyRadialDamageWithFalloff

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 480 · prototype

```
bool UGameplayStatics::ApplyRadialDamageWithFalloff(const UObject * WorldContextObject,float BaseDamage,float MinimumDamage,const FVector & Origin,float DamageInnerRadius,float DamageOuterRadius,float DamageFalloff,TSubclassOf<class UDamageType> DamageTypeClass,const TArray<AActor * > & IgnoreActors,AActor * DamageCauser=NULL,AController * InstigatedByController=NULL,ECollisionChannel DamagePreventionChannel=ECC_Visibility)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328500)

Комментарий исходника

```
Hurt locally authoritative actors within the radius. Will only hit components that block the Visibility channel.
@param BaseDamage - The base damage to apply, i.e. the damage at the origin.
@param Origin - Epicenter of the damage area.
@param DamageInnerRadius - Radius of the full damage area, from Origin
@param DamageOuterRadius - Radius of the minimum damage area, from Origin
@param DamageFalloff - Falloff exponent of damage from DamageInnerRadius to DamageOuterRadius
@param DamageTypeClass - Class that describes the damage that was done.
@param IgnoreActors - List of Actors to ignore
@param DamageCauser - Actor that actually caused the damage (e.g. the grenade that exploded)
@param InstigatedByController - Controller that was responsible for causing this damage (e.g. player who threw the grenade)
@param bFullDamage - if true, damage not scaled based on distance from Origin
@param DamagePreventionChannel - Damage will not be applied to victim if there is something between the origin and the victim which blocks traces on this channel
@return true if damage was applied to at least one actor.
```

<a id="sym-1304144"></a>

## UGameplayStatics::ApplyPointDamage

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 494 · prototype

```
float UGameplayStatics::ApplyPointDamage(AActor * DamagedActor,float BaseDamage,const FVector & HitFromDirection,const FHitResult & HitInfo,AController * EventInstigator,AActor * DamageCauser,TSubclassOf<class UDamageType> DamageTypeClass)
```

Комментарий исходника

```
Hurts the specified actor with the specified impact.
@param DamagedActor - Actor that will be damaged.
@param BaseDamage - The base damage to apply.
@param HitFromDirection - Direction the hit came FROM
@param HitInfo - Collision or trace result that describes the hit
@param EventInstigator - Controller that was responsible for causing this damage (e.g. player who shot the weapon)
@param DamageCauser - Actor that actually caused the damage (e.g. the grenade that exploded)
@param DamageTypeClass - Class that describes the damage that was done.
@return Actual damage the ended up being applied to the actor.
```

<a id="sym-1304145"></a>

## UGameplayStatics::ApplyDamage

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 505 · prototype

```
float UGameplayStatics::ApplyDamage(AActor * DamagedActor,float BaseDamage,AController * EventInstigator,AActor * DamageCauser,TSubclassOf<class UDamageType> DamageTypeClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328502)

Комментарий исходника

```
Hurts the specified actor with generic damage.
@param DamagedActor - Actor that will be damaged.
@param BaseDamage - The base damage to apply.
@param EventInstigator - Controller that was responsible for causing this damage (e.g. player who shot the weapon)
@param DamageCauser - Actor that actually caused the damage (e.g. the grenade that exploded)
@param DamageTypeClass - Class that describes the damage that was done.
@return Actual damage the ended up being applied to the actor.
```

<a id="sym-1304146"></a>

## UGameplayStatics::PlayWorldCameraShake

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 519 · prototype

```
void UGameplayStatics::PlayWorldCameraShake(const UObject * WorldContextObject,TSubclassOf<class UCameraShakeBase> Shake,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff=1.f,bool bOrientShakeTowardsEpicenter=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328525)

Комментарий исходника

```
Plays an in-world camera shake that affects all nearby local players, with distance-based attenuation. Does not replicate.
@param WorldContextObject - Object that we can obtain a world context from
@param Shake - Camera shake asset to use
@param Epicenter - location to place the effect in world space
@param InnerRadius - Cameras inside this radius are ignored
@param OuterRadius - Cameras outside of InnerRadius and inside this are effected
@param Falloff - Affects falloff of effect as it nears OuterRadius
@param bOrientShakeTowardsEpicenter - Changes the rotation of shake to point towards epicenter instead of forward
```

<a id="sym-1304147"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 534 · prototype

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(const UObject * WorldContextObject,UParticleSystem * EmitterTemplate,FVector Location,FRotator Rotation=FRotator::ZeroRotator,FVector Scale=FVector (1.f),bool bAutoDestroy=true,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivateSystem=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328529)

Комментарий исходника

```
Plays the specified effect at the given location and rotation, fire and forget. The system will go away when the effect is complete. Does not replicate.
@param WorldContextObject - Object that we can obtain a world context from
@param EmitterTemplate - particle system to create
@param Location - location to place the effect in world space
@param Rotation - rotation to place the effect in world space	
@param Scale - scale to create the effect at
@param bAutoDestroy - Whether the component will automatically be destroyed when the particle system completes playing or whether it can be reactivated
@param PoolingMethod - Method used for pooling this component. Defaults to none.
@param bAutoActivate - Whether the component will be automatically activated on creation.
```

<a id="sym-1304148"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 537 · prototype

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(const UObject * WorldContextObject,UParticleSystem * EmitterTemplate,FVector Location,FRotator Rotation,bool bAutoDestroy,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivateSystem=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328527)

Комментарий исходника

```
Backwards compatible version of SpawnEmitterAttached for C++ without Scale
```

<a id="sym-1304149"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 547 · prototype

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(UWorld * World,UParticleSystem * EmitterTemplate,const FTransform & SpawnTransform,bool bAutoDestroy=true,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivate=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328530)

Комментарий исходника

```
Plays the specified effect at the given location and rotation, fire and forget. The system will go away when the effect is complete. Does not replicate.
@param World - The World to spawn in
@param EmitterTemplate - particle system to create
@param SpawnTransform - transform with which to place the effect in world space
@param bAutoDestroy - Whether the component will automatically be destroyed when the particle system completes playing or whether it can be reactivated
@param PoolingMethod - Method used for pooling this component. Defaults to none.
@param bAutoActivate - Whether the component will be automatically activated on creation.
```

<a id="sym-1304150"></a>

## UGameplayStatics::InternalSpawnEmitterAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 550 · prototype

```
UParticleSystemComponent * UGameplayStatics::InternalSpawnEmitterAtLocation(UWorld * World,UParticleSystem * EmitterTemplate,FVector Location,FRotator Rotation,FVector Scale,bool bAutoDestroy,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivate=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328528)

<a id="sym-1304151"></a>

## UGameplayStatics::FSuggestProjectileVelocityParameters::FSuggestProjectileVelocityParameters

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 571 · function

```
UGameplayStatics::FSuggestProjectileVelocityParameters::FSuggestProjectileVelocityParameters(const UObject * World,FVector StartLocation,FVector EndLocation,float Speed)
```

AST · строки 571–572

```
572 Инициализирует — : WorldContextObject{ World }, Start{ StartLocation }, End{ EndLocation }, TossSpeed{ Speed }
572 Пустое тело функции.
```

<a id="sym-1304152"></a>

## UGameplayStatics::SpawnEmitterAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 588 · prototype

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAttached(class UParticleSystem * EmitterTemplate,class USceneComponent * AttachToComponent,FName AttachPointName=NAME_None,FVector Location=FVector (ForceInit),FRotator Rotation=FRotator::ZeroRotator,FVector Scale=FVector (1.f),EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bAutoDestroy=true,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivate=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328532)

Комментарий исходника

```
Plays the specified effect attached to and following the specified component. The system will go away when the effect is complete. Does not replicate.
@param EmitterTemplate - particle system to create
@param AttachComponent - Component to attach to.
@param AttachPointName - Optional named point within the AttachComponent to spawn the emitter at
@param Location - Depending on the value of LocationType this is either a relative offset from the attach component/point or an absolute world location that will be translated to a relative offset (if LocationType is KeepWorldPosition).
@param Rotation - Depending on the value of LocationType this is either a relative offset from the attach component/point or an absolute world rotation that will be translated to a relative offset (if LocationType is KeepWorldPosition).
@param Scale - Depending on the value of LocationType this is either a relative scale from the attach component or an absolute world scale that will be translated to a relative scale (if LocationType is KeepWorldPosition).
@param LocationType - Specifies whether Location is a relative offset or an absolute world position
@param bAutoDestroy - Whether the component will automatically be destroyed when the particle system completes playing or whether it can be reactivated
@param PoolingMethod - Method used for pooling this component. Defaults to none.
@param bAutoActivate - Whether the component will be automatically activated on creation.
```

<a id="sym-1304153"></a>

## UGameplayStatics::SpawnEmitterAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 591 · prototype

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAttached(class UParticleSystem * EmitterTemplate,class USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,bool bAutoDestroy=true,EPSCPoolMethod PoolingMethod=EPSCPoolMethod::None,bool bAutoActivate=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328531)

Комментарий исходника

```
Backwards compatible version of SpawnEmitterAttached for C++ without Scale
```

<a id="sym-1304154"></a>

## UGameplayStatics::AreAnyListenersWithinRange

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 602 · prototype

```
bool UGameplayStatics::AreAnyListenersWithinRange(const UObject * WorldContextObject,const FVector & Location,float MaximumRange)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328537)

Комментарий исходника

```
Determines if any audio listeners are within range of the specified location
@param Location		The location from which test if a listener is in range
@param MaximumRange	The distance away from Location to test if any listener is within
@note This will always return false if there is no audio device, or the audio device is disabled.
```

<a id="sym-1304155"></a>

## UGameplayStatics::GetClosestListenerLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 615 · prototype

```
bool UGameplayStatics::GetClosestListenerLocation(const UObject * WorldContextObject,const FVector & Location,float MaximumRange,const bool bAllowAttenuationOverride,FVector & ListenerPosition)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328538)

Комментарий исходника

```
Finds and returns the position of the closest listener to the specified location
@param Location						The location from which we'd like to find the closest listener, in world space.
@param MaximumRange					The maximum distance away from Location that a listener can be.
@param bAllowAttenuationOverride		True for the adjusted listener position (if attenuation override is set), false for the raw listener position (for panning)
@param ListenerPosition				[Out] The position of the closest listener in world space, if found.
@return true if we've successfully found a listener within MaximumRange of Location, otherwise false.
@note This will always return false if there is no audio device, or the audio device is disabled.
```

<a id="sym-1304156"></a>

## UGameplayStatics::SetGlobalPitchModulation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 626 · prototype

```
void UGameplayStatics::SetGlobalPitchModulation(const UObject * WorldContextObject,float PitchModulation,float TimeSec)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328539)

Комментарий исходника

```
Sets a global pitch modulation scalar that will apply to all non-UI sounds

* Fire and Forget.
* Not Replicated.
@param PitchModulation - A pitch modulation value to globally set.
@param TimeSec - A time value to linearly interpolate the global modulation pitch over from it's current value.
```

<a id="sym-1304157"></a>

## UGameplayStatics::SetSoundClassDistanceScale

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 639 · prototype

```
void UGameplayStatics::SetSoundClassDistanceScale(const UObject * WorldContextObject,USoundClass * SoundClass,float DistanceAttenuationScale,float TimeSec=0.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328540)

Комментарий исходника

```
Linearly interpolates the attenuation distance scale value from it's current attenuation distance override value 
(1.0f it not overridden) to its new attenuation distance override, over the given amount of time

* Fire and Forget.
* Not Replicated.
@param SoundClass - Sound class to to use to set the attenuation distance scale on.
@param DistanceAttenuationScale - A scalar for the attenuation distance used for computing distance attenuation. 
@param TimeSec - A time value to linearly interpolate from the current distance attenuation scale value to the new value.
```

<a id="sym-1304158"></a>

## UGameplayStatics::SetGlobalListenerFocusParameters

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 663 · prototype

```
void UGameplayStatics::SetGlobalListenerFocusParameters(const UObject * WorldContextObject,float FocusAzimuthScale=1.0f,float NonFocusAzimuthScale=1.0f,float FocusDistanceScale=1.0f,float NonFocusDistanceScale=1.0f,float FocusVolumeScale=1.0f,float NonFocusVolumeScale=1.0f,float FocusPriorityScale=1.0f,float NonFocusPriorityScale=1.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328541)

Комментарий исходника

```
Sets the global listener focus parameters, which will scale focus behavior of sounds based on their focus azimuth
settings in their attenuation settings.

* Fire and Forget.
* Not Replicated.
@param FocusAzimuthScale - An angle scale value used to scale the azimuth angle that defines where sounds are in-focus.
@param NonFocusAzimuthScale- An angle scale value used to scale the azimuth angle that defines where sounds are out-of-focus.
@param FocusDistanceScale - A distance scale value to use for sounds which are in-focus. Values < 1.0 will reduce perceived 
						  distance to sounds, values > 1.0 will increase perceived distance to in-focus sounds.
@param NonFocusDistanceScale - A distance scale value to use for sounds which are out-of-focus. Values < 1.0 will reduce 
							 perceived distance to sounds, values > 1.0 will increase perceived distance to in-focus sounds.
@param FocusVolumeScale- A volume attenuation value to use for sounds which are in-focus.
@param NonFocusVolumeScale- A volume attenuation value to use for sounds which are out-of-focus.
@param FocusPriorityScale - A priority scale value (> 0.0) to use for sounds which are in-focus. Values < 1.0 will reduce
						  the priority of in-focus sounds, values > 1.0 will increase the priority of in-focus sounds.
@param NonFocusPriorityScale - A priority scale value (> 0.0) to use for sounds which are out-of-focus. Values < 1.0 will
							 reduce the priority of sounds out-of-focus sounds, values > 1.0 will increase the priority of
							 out-of-focus sounds.
```

<a id="sym-1304159"></a>

## UGameplayStatics::PlaySound2D

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 680 · prototype

```
void UGameplayStatics::PlaySound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundConcurrency * ConcurrencySettings=nullptr,const AActor * OwningActor=nullptr,bool bIsUISound=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328542)

Комментарий исходника

```
Plays a sound directly with no attenuation, perfect for UI sounds.

* Fire and Forget.
* Not Replicated.
@param Sound - Sound to play.
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the sound to begin playback at
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param OwningActor - The actor to use as the "owner" for concurrency settings purposes. 
					Allows PlaySound calls to do a concurrency limit per owner.
@param bIsUISound - True if sound is UI related, else false
```

<a id="sym-1304160"></a>

## UGameplayStatics::SpawnSound2D

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 699 · prototype

```
UAudioComponent * UGameplayStatics::SpawnSound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundConcurrency * ConcurrencySettings=nullptr,bool bPersistAcrossLevelTransition=false,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328544)

Комментарий исходника

```
This function allows users to create Audio Components with settings specifically for non-spatialized,
non-distance-attenuated sounds. Audio Components created using this function by default will not have 
Spatialization applied. Sound instances will begin playing upon spawning this Audio Component.

* Not Replicated.
@param Sound - Sound to play.
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the sound to begin playback at
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param PersistAcrossLevelTransition - Whether the sound should continue to play when the map it was played in is unloaded
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes 
					 (by completing or stopping) or whether it can be reactivated
@return An audio component to manipulate the spawned sound
```

<a id="sym-1304161"></a>

## UGameplayStatics::CreateSound2D

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 715 · prototype

```
UAudioComponent * UGameplayStatics::CreateSound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundConcurrency * ConcurrencySettings=nullptr,bool bPersistAcrossLevelTransition=false,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328543)

Комментарий исходника

```
This function allows users to create Audio Components in advance of playback with settings specifically for non-spatialized,
non-distance-attenuated sounds. Audio Components created using this function by default will not have Spatialization applied.
@param Sound - Sound to create.
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far into the sound to begin playback at
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param PersistAcrossLevelTransition - Whether the sound should continue to play when the map it was played in is unloaded
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes 
					 (by completing or stopping), or whether it can be reactivated
@return An audio component to manipulate the created sound
```

<a id="sym-1304162"></a>

## UGameplayStatics::PlaySoundAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 732 · prototype

```
void UGameplayStatics::PlaySoundAtLocation(const UObject * WorldContextObject,USoundBase * Sound,FVector Location,FRotator Rotation,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,class USoundAttenuation * AttenuationSettings=nullptr,USoundConcurrency * ConcurrencySettings=nullptr,const AActor * OwningActor=nullptr,const UInitialActiveSoundParams * InitialParams=nullptr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328545)

Комментарий исходника

```
Plays a sound at the given location. This is a fire and forget sound and does not travel with any actor. 
Replication is also not handled at this point.
@param Sound - sound to play
@param Location - World position to play sound at
@param Rotation - World rotation to play sound at
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the sound to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param OwningActor - The actor to use as the "owner" for concurrency settings purposes. Allows PlaySound calls
					to do a concurrency limit per owner.
```

<a id="sym-1304163"></a>

## UGameplayStatics::PlaySoundAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 734 · function

```
void UGameplayStatics::PlaySoundAtLocation(const UObject * WorldContextObject,USoundBase * Sound,FVector Location,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,class USoundAttenuation * AttenuationSettings=nullptr,USoundConcurrency * ConcurrencySettings=nullptr,const UInitialActiveSoundParams * InitialParams=nullptr)
```

Передаёт управление PlaySoundAtLocation с аргументами WorldContextObject, Sound, Location, FRotator::ZeroRotator, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, nullptr, InitialParams. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает PlaySoundAtLocation(WorldContextObject, Sound, Location, FRotator::ZeroRotator, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, nullptr, InitialParams)
```

<a id="sym-1304164"></a>

## UGameplayStatics::SpawnSoundAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 754 · prototype

```
UAudioComponent * UGameplayStatics::SpawnSoundAtLocation(const UObject * WorldContextObject,USoundBase * Sound,FVector Location,FRotator Rotation=FRotator::ZeroRotator,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,class USoundAttenuation * AttenuationSettings=nullptr,USoundConcurrency * ConcurrencySettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328546)

Комментарий исходника

```
Spawns a sound at the given location. This does not travel with any actor. Replication is also not handled at this point.
@param Sound - sound to play
@param Location - World position to play sound at
@param Rotation - World rotation to play sound at
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the sound to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes 
					 (by completing or stopping) or whether it can be reactivated
@return An audio component to manipulate the spawned sound
```

<a id="sym-1304165"></a>

## UGameplayStatics::SpawnSoundAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 778 · prototype

```
UAudioComponent * UGameplayStatics::SpawnSoundAttached(USoundBase * Sound,USceneComponent * AttachToComponent,FName AttachPointName=NAME_None,FVector Location=FVector (ForceInit),FRotator Rotation=FRotator::ZeroRotator,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bStopWhenAttachedToDestroyed=false,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr,USoundConcurrency * ConcurrencySettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328547)

Комментарий исходника

```
This function allows users to create and play Audio Components attached to a specific Scene Component. 
 Useful for spatialized and/or distance-attenuated sounds that need to follow another object in space.
@param Sound - sound to play
@param AttachComponent - Component to attach to.
@param AttachPointName - Optional named point within the AttachComponent to play the sound at
@param Location - Depending on the value of Location Type this is either a relative offset from 
				 the attach component/point or an absolute world position that will be translated to a relative offset
@param Rotation - Depending on the value of Location Type this is either a relative offset from
				 the attach component/point or an absolute world rotation that will be translated to a relative offset
@param LocationType - Specifies whether Location is a relative offset or an absolute world position
@param bStopWhenAttachedToDestroyed - Specifies whether the sound should stop playing when the
									 owner of the attach to component is destroyed.
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the sound to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
@param ConcurrencySettings - Override concurrency settings package to play sound with
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes
					 (by completing or stopping) or whether it can be reactivated
@return An audio component to manipulate the spawned sound
```

<a id="sym-1304166"></a>

## UGameplayStatics::SpawnSoundAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 780 · function

```
class:UAudioComponent * UGameplayStatics::SpawnSoundAttached(USoundBase * Sound,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bStopWhenAttachedToDestroyed=false,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr,USoundConcurrency * ConcurrencySettings=nullptr,bool bAutoDestroy=true)
```

Возвращает результат SpawnSoundAttached с аргументами Sound, AttachToComponent, AttachPointName, Location, FRotator::ZeroRotator, LocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, bAutoDestroy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает SpawnSoundAttached(Sound, AttachToComponent, AttachPointName, Location, FRotator::ZeroRotator, LocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, bAutoDestroy)
```

<a id="sym-1304167"></a>

## UGameplayStatics::PlayDialogue2D

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 797 · prototype

```
void UGameplayStatics::PlayDialogue2D(const UObject * WorldContextObject,UDialogueWave * Dialogue,const struct FDialogueContext & Context,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328548)

Комментарий исходника

```
Plays a dialogue directly with no attenuation, perfect for UI.

* Fire and Forget.
* Not Replicated.
@param Dialogue - dialogue to play
@param Context - context the dialogue is to play in
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the dialogue to begin playback at
```

<a id="sym-1304168"></a>

## UGameplayStatics::SpawnDialogue2D

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 815 · prototype

```
UAudioComponent * UGameplayStatics::SpawnDialogue2D(const UObject * WorldContextObject,UDialogueWave * Dialogue,const struct FDialogueContext & Context,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328549)

Комментарий исходника

```
Spawns a DialogueWave, a special type of Asset that requires Context data in order to resolve a specific SoundBase,
which is then passed on to the new Audio Component. Audio Components created using this function by default will not
have Spatialization applied. Sound instances will begin playing upon spawning this Audio Component.

* Not Replicated.
@param Dialogue - dialogue to play
@param Context - context the dialogue is to play in
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the dialogue to begin playback at
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound
					 finishes (by completing or stopping) or whether it can be reactivated
@return An audio component to manipulate the spawned sound
```

<a id="sym-1304169"></a>

## UGameplayStatics::PlayDialogueAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 829 · prototype

```
void UGameplayStatics::PlayDialogueAtLocation(const UObject * WorldContextObject,class UDialogueWave * Dialogue,const FDialogueContext & Context,FVector Location,FRotator Rotation,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328550)

Комментарий исходника

```
Plays a dialogue at the given location. This is a fire and forget sound and does not travel with any actor. 
Replication is also not handled at this point.
@param Dialogue - dialogue to play
@param Context - context the dialogue is to play in
@param Location - World position to play dialogue at
@param Rotation - World rotation to play dialogue at
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the dialogue to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
```

<a id="sym-1304170"></a>

## UGameplayStatics::PlayDialogueAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 831 · function

```
void UGameplayStatics::PlayDialogueAtLocation(const UObject * WorldContextObject,UDialogueWave * Dialogue,const FDialogueContext & Context,FVector Location,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr)
```

Передаёт управление PlayDialogueAtLocation с аргументами WorldContextObject, Dialogue, Context, Location, FRotator::ZeroRotator, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings. Сам вызов записан как отдельная инструкция.

AST · строки 831–834

```
833 Вызывает PlayDialogueAtLocation(WorldContextObject, Dialogue, Context, Location, FRotator::ZeroRotator, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings)
```

<a id="sym-1304171"></a>

## UGameplayStatics::SpawnDialogueAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 852 · prototype

```
UAudioComponent * UGameplayStatics::SpawnDialogueAtLocation(const UObject * WorldContextObject,UDialogueWave * Dialogue,const struct FDialogueContext & Context,FVector Location,FRotator Rotation=FRotator::ZeroRotator,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328551)

Комментарий исходника

```
Spawns a DialogueWave, a special type of Asset that requires Context data in order to resolve a specific SoundBase,
 which is then passed on to the new Audio Component. This function allows users to create and play Audio Components at a
 specific World Location and Rotation. Useful for spatialized and/or distance-attenuated dialogue.
@param Dialogue - Dialogue to play
@param Context - Context the dialogue is to play in
@param Location - World position to play dialogue at
@param Rotation - World rotation to play dialogue at
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far into the dialogue to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes
					 (by completing or stopping) or whether it can be reactivated
@return Audio Component to manipulate the playing dialogue with
```

<a id="sym-1304172"></a>

## UGameplayStatics::SpawnDialogueAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 878 · prototype

```
UAudioComponent * UGameplayStatics::SpawnDialogueAttached(UDialogueWave * Dialogue,const FDialogueContext & Context,USceneComponent * AttachToComponent,FName AttachPointName=NAME_None,FVector Location=FVector (ForceInit),FRotator Rotation=FRotator::ZeroRotator,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bStopWhenAttachedToDestroyed=false,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328552)

Комментарий исходника

```
Spawns a DialogueWave, a special type of Asset that requires Context data in order to resolve a specific SoundBase,
which is then passed on to the new Audio Component. This function allows users to create and play Audio Components
attached to a specific Scene Component. Useful for spatialized and/or distance-attenuated dialogue that needs to 
follow another object in space.
@param Dialogue - dialogue to play
@param Context - context the dialogue is to play in
@param AttachComponent - Component to attach to.
@param AttachPointName - Optional named point within the AttachComponent to play the sound at
@param Location - Depending on the value of Location Type this is either a relative offset from the 
				 attach component/point or an absolute world position that will be translated to a relative offset
@param Rotation - Depending on the value of Location Type this is either a relative offset from the 
				 attach component/point or an absolute world rotation that will be translated to a relative offset
@param LocationType - Specifies whether Location is a relative offset or an absolute world position
@param bStopWhenAttachedToDestroyed - Specifies whether the sound should stop playing when the owner its attached
									 to is destroyed.
@param VolumeMultiplier - A linear scalar multiplied with the volume, in order to make the sound louder or softer.
@param PitchMultiplier - A linear scalar multiplied with the pitch.
@param StartTime - How far in to the dialogue to begin playback at
@param AttenuationSettings - Override attenuation settings package to play sound with
@param bAutoDestroy - Whether the returned audio component will be automatically cleaned up when the sound finishes 
					 (by completing or stopping) or whether it can be reactivated
@return Audio Component to manipulate the playing dialogue with
```

<a id="sym-1304173"></a>

## UGameplayStatics::SpawnDialogueAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 880 · function

```
UAudioComponent * UGameplayStatics::SpawnDialogueAttached(UDialogueWave * Dialogue,const FDialogueContext & Context,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bStopWhenAttachedToDestroyed=false,float VolumeMultiplier=1.f,float PitchMultiplier=1.f,float StartTime=0.f,USoundAttenuation * AttenuationSettings=nullptr,bool bAutoDestroy=true)
```

Возвращает результат SpawnDialogueAttached с аргументами Dialogue, Context, AttachToComponent, AttachPointName, Location, FRotator::ZeroRotator, LocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, bAutoDestroy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает SpawnDialogueAttached(Dialogue, Context, AttachToComponent, AttachPointName, Location, FRotator::ZeroRotator, LocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, bAutoDestroy)
```

<a id="sym-1304174"></a>

## UGameplayStatics::SpawnForceFeedbackAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 896 · prototype

```
UForceFeedbackComponent * UGameplayStatics::SpawnForceFeedbackAtLocation(const UObject * WorldContextObject,UForceFeedbackEffect * ForceFeedbackEffect,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bLooping=false,float IntensityMultiplier=1.f,float StartTime=0.f,UForceFeedbackAttenuation * AttenuationSettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328577)

Комментарий исходника

```
Plays a force feedback effect at the given location. This is a fire and forget effect and does not travel with any actor. Replication is also not handled at this point.
@param ForceFeedbackEffect - effect to play
@param Location - World position to center the effect at
@param Rotation - World rotation to center the effect at
@param IntensityMultiplier - Intensity multiplier 
@param StartTime - How far in to the feedback effect to begin playback at
@param AttenuationSettings - Override attenuation settings package to play effect with
@param bAutoDestroy - Whether the returned force feedback component will be automatically cleaned up when the feedback pattern finishes (by completing or stopping) or whether it can be reactivated
@return Force Feedback Component to manipulate the playing feedback effect with
```

<a id="sym-1304175"></a>

## UGameplayStatics::SpawnForceFeedbackAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 913 · prototype

```
UForceFeedbackComponent * UGameplayStatics::SpawnForceFeedbackAttached(UForceFeedbackEffect * ForceFeedbackEffect,USceneComponent * AttachToComponent,FName AttachPointName=NAME_None,FVector Location=FVector (ForceInit),FRotator Rotation=FRotator::ZeroRotator,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,bool bStopWhenAttachedToDestroyed=false,bool bLooping=false,float IntensityMultiplier=1.f,float StartTime=0.f,class UForceFeedbackAttenuation * AttenuationSettings=nullptr,bool bAutoDestroy=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328578)

Комментарий исходника

```
Plays a force feedback effect attached to and following the specified component. This is a fire and forget effect. Replication is also not handled at this point.
@param ForceFeedbackEffect - effect to play
@param AttachComponent - Component to attach to.
@param AttachPointName - Optional named point within the AttachComponent to attach to
@param Location - Depending on the value of Location Type this is either a relative offset from the attach component/point or an absolute world position that will be translated to a relative offset
@param Rotation - Depending on the value of Location Type this is either a relative offset from the attach component/point or an absolute world rotation that will be translated to a relative offset
@param LocationType - Specifies whether Location is a relative offset or an absolute world position
@param bStopWhenAttachedToDestroyed - Specifies whether the feedback effect should stop playing when the owner of the attach to component is destroyed.
@param IntensityMultiplier - Intensity multiplier 
@param StartTime - How far in to the feedback effect to begin playback at
@param AttenuationSettings - Override attenuation settings package to play effect with
@param bAutoDestroy - Whether the returned force feedback component will be automatically cleaned up when the feedback patern finishes (by completing or stopping) or whether it can be reactivated
@return Force Feedback Component to manipulate the playing feedback effect with
```

<a id="sym-1304176"></a>

## UGameplayStatics::SetSubtitlesEnabled

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 920 · prototype

```
void UGameplayStatics::SetSubtitlesEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328553)

Комментарий исходника

```
Will set subtitles to be enabled or disabled.
@param bEnabled will enable subtitle drawing if true, disable if false.
```

<a id="sym-1304177"></a>

## UGameplayStatics::AreSubtitlesEnabled

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 927 · prototype

```
bool UGameplayStatics::AreSubtitlesEnabled()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328554)

Комментарий исходника

```
Returns whether or not subtitles are currently enabled.
@return true if subtitles are enabled.
```

<a id="sym-1304178"></a>

## UGameplayStatics::SetBaseSoundMix

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 932 · prototype

```
void UGameplayStatics::SetBaseSoundMix(const UObject * WorldContextObject,class USoundMix * InSoundMix)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328555)

Комментарий исходника

```
Set the sound mix of the audio system for special EQing
```

<a id="sym-1304179"></a>

## UGameplayStatics::PrimeSound

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 936 · prototype

```
void UGameplayStatics::PrimeSound(USoundBase * InSound)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328557)

Комментарий исходника

```
Primes the sound, caching the first chunk of streamed audio.
```

<a id="sym-1304180"></a>

## UGameplayStatics::GetAvailableSpatialPluginNames

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 940 · prototype

```
TArray<FName> UGameplayStatics::GetAvailableSpatialPluginNames(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328559)

Комментарий исходника

```
Get list of available Audio Spatialization Plugin names
```

<a id="sym-1304181"></a>

## UGameplayStatics::GetActiveSpatialPluginName

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 944 · prototype

```
FName UGameplayStatics::GetActiveSpatialPluginName(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328560)

Комментарий исходника

```
Get currently active Audio Spatialization Plugin name
```

<a id="sym-1304182"></a>

## UGameplayStatics::SetActiveSpatialPluginByName

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 948 · prototype

```
bool UGameplayStatics::SetActiveSpatialPluginByName(const UObject * WorldContextObject,FName InPluginName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328561)

Комментарий исходника

```
Get list of available Audio Spatialization Plugins
```

<a id="sym-1304183"></a>

## UGameplayStatics::PrimeAllSoundsInSoundClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 952 · prototype

```
void UGameplayStatics::PrimeAllSoundsInSoundClass(class USoundClass * InSoundClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328562)

Комментарий исходника

```
Primes the sound waves in the given USoundClass, caching the first chunk of streamed audio.
```

<a id="sym-1304184"></a>

## UGameplayStatics::UnRetainAllSoundsInSoundClass

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 956 · prototype

```
void UGameplayStatics::UnRetainAllSoundsInSoundClass(class USoundClass * InSoundClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328563)

Комментарий исходника

```
Iterate through all sound waves and releases handles to retained chunks. (If the chunk is not being played it will be up for eviction)
```

<a id="sym-1304185"></a>

## UGameplayStatics::SetSoundMixClassOverride

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 968 · prototype

```
void UGameplayStatics::SetSoundMixClassOverride(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier,class USoundClass * InSoundClass,float Volume=1.0f,float Pitch=1.0f,float FadeInTime=1.0f,bool bApplyToChildren=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328564)

Комментарий исходника

```
Overrides the sound class adjuster in the given sound mix. If the sound class does not exist in the input sound mix, 
the sound class adjuster will be added to the list of active sound mix modifiers. 
@param InSoundMixModifier The sound mix to modify.
@param InSoundClass The sound class to override (or add) in the sound mix.
@param Volume The volume scale to set the sound class adjuster to.
@param Pitch The pitch scale to set the sound class adjuster to.
@param FadeInTime The interpolation time to use to go from the current sound class adjuster values to the new values.
@param bApplyToChildren Whether or not to apply this override to the sound class' children or to just the specified sound class.
```

<a id="sym-1304186"></a>

## UGameplayStatics::ClearSoundMixClassOverride

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 976 · prototype

```
void UGameplayStatics::ClearSoundMixClassOverride(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier,class USoundClass * InSoundClass,float FadeOutTime=1.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328565)

Комментарий исходника

```
Clears any existing override of the Sound Class Adjuster in the given Sound Mix
@param InSoundMixModifier The sound mix to modify.
@param InSoundClass The sound class in the sound mix to clear overrides from.
@param FadeOutTime The interpolation time to use to go from the current sound class adjuster override values to the non-override values.
```

<a id="sym-1304187"></a>

## UGameplayStatics::PushSoundMixModifier

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 982 · prototype

```
void UGameplayStatics::PushSoundMixModifier(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328556)

Комментарий исходника

```
Push a sound mix modifier onto the audio system 
@param InSoundMixModifier The Sound Mix Modifier to add to the system
```

<a id="sym-1304188"></a>

## UGameplayStatics::PopSoundMixModifier

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 988 · prototype

```
void UGameplayStatics::PopSoundMixModifier(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328566)

Комментарий исходника

```
Pop a sound mix modifier from the audio system 
@param InSoundMixModifier The Sound Mix Modifier to remove from the system
```

<a id="sym-1304189"></a>

## UGameplayStatics::ClearSoundMixModifiers

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 992 · prototype

```
void UGameplayStatics::ClearSoundMixModifiers(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328567)

Комментарий исходника

```
Clear all sound mix modifiers from the audio system
```

<a id="sym-1304190"></a>

## UGameplayStatics::ActivateReverbEffect

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1002 · prototype

```
void UGameplayStatics::ActivateReverbEffect(const UObject * WorldContextObject,class UReverbEffect * ReverbEffect,FName TagName,float Priority=0.f,float Volume=0.5f,float FadeTime=2.f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328568)

Комментарий исходника

```
Activates a Reverb Effect without the need for an Audio Volume
@param ReverbEffect Reverb Effect to use
@param TagName Tag to associate with Reverb Effect
@param Priority Priority of the Reverb Effect
@param Volume Volume level of Reverb Effect
@param FadeTime Time before Reverb Effect is fully active
```

<a id="sym-1304191"></a>

## UGameplayStatics::DeactivateReverbEffect

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1010 · prototype

```
void UGameplayStatics::DeactivateReverbEffect(const UObject * WorldContextObject,FName TagName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328569)

Комментарий исходника

```
Deactivates a Reverb Effect that was applied outside of an Audio Volume

@param TagName Tag associated with Reverb Effect to remove
```

<a id="sym-1304192"></a>

## UGameplayStatics::GetCurrentReverbEffect

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1016 · prototype

```
class:UReverbEffect * UGameplayStatics::GetCurrentReverbEffect(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328570)

Комментарий исходника

```
Returns the highest priority reverb settings currently active from any source (Audio Volumes or manual settings).
```

<a id="sym-1304193"></a>

## UGameplayStatics::SetMaxAudioChannelsScaled

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1024 · prototype

```
void UGameplayStatics::SetMaxAudioChannelsScaled(const UObject * WorldContextObject,float MaxChannelCountScale)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328571)

Комментарий исходника

```
Sets the max number of voices (also known as "channels") dynamically by percentage. E.g. if you want to temporarily
reduce voice count by 50%, use 0.50. Later, you can return to the original max voice count by using 1.0.
@param MaxChannelCountScale The percentage of the original voice count to set the max number of voices to
```

<a id="sym-1304194"></a>

## UGameplayStatics::GetMaxAudioChannelCount

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1030 · prototype

```
int32 UGameplayStatics::GetMaxAudioChannelCount(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328572)

Комментарий исходника

```
Retrieves the max voice count currently used by the audio engine.
```

<a id="sym-1304195"></a>

## UGameplayStatics::SpawnDecalAtLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1043 · prototype

```
UDecalComponent * UGameplayStatics::SpawnDecalAtLocation(const UObject * WorldContextObject,class UMaterialInterface * DecalMaterial,FVector DecalSize,FVector Location,FRotator Rotation=FRotator (-90,0,0),float LifeSpan=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328574)

Комментарий исходника

```
Spawns a decal at the given location and rotation, fire and forget. Does not replicate.
@param DecalMaterial - decal's material
@param DecalSize - size of decal
@param Location - location to place the decal in world space
@param Rotation - rotation to place the decal in world space	
@param LifeSpan - destroy decal component after time runs out (0 = infinite)
```

<a id="sym-1304196"></a>

## UGameplayStatics::SpawnDecalAttached

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1056 · prototype

```
UDecalComponent * UGameplayStatics::SpawnDecalAttached(class UMaterialInterface * DecalMaterial,FVector DecalSize,class USceneComponent * AttachToComponent,FName AttachPointName=NAME_None,FVector Location=FVector (ForceInit),FRotator Rotation=FRotator::ZeroRotator,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset,float LifeSpan=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328575)

Комментарий исходника

```
Spawns a decal attached to and following the specified component. Does not replicate.
@param DecalMaterial - decal's material
@param DecalSize - size of decal
@param AttachComponent - Component to attach to.
@param AttachPointName - Optional named point within the AttachComponent to spawn the emitter at
@param Location - Depending on the value of Location Type this is either a relative offset from the attach component/point or an absolute world position that will be translated to a relative offset
@param Rotation - Depending on the value of LocationType this is either a relative offset from the attach component/point or an absolute world rotation that will be translated to a realative offset
@param LocationType - Specifies whether Location is a relative offset or an absolute world position
@param LifeSpan - destroy decal component after time runs out (0 = infinite)
```

<a id="sym-1304197"></a>

## UGameplayStatics::BreakHitResult

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1078 · prototype

```
void UGameplayStatics::BreakHitResult(const struct FHitResult & Hit,bool & bBlockingHit,bool & bInitialOverlap,float & Time,float & Distance,FVector & Location,FVector & ImpactPoint,FVector & Normal,FVector & ImpactNormal,class UPhysicalMaterial * & PhysMat,class AActor * & HitActor,class UPrimitiveComponent * & HitComponent,FName & HitBoneName,FName & BoneName,int32 & HitItem,int32 & ElementIndex,int32 & FaceIndex,FVector & TraceStart,FVector & TraceEnd)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328533)

Комментарий исходника

```
Extracts data from a HitResult. 
@param Hit			The source HitResult.
@param bBlockingHit	True if there was a blocking hit, false otherwise.
@param bInitialOverlap True if the hit started in an initial overlap. In this case some other values should be interpreted differently. Time will be 0, ImpactPoint will equal Location, and normals will be equal and indicate a depenetration vector.
@param Time			'Time' of impact along trace direction ranging from [0.0 to 1.0) if there is a hit, indicating time between start and end. Equals 1.0 if there is no hit.
@param Distance		The distance from the TraceStart to the Location in world space. This value is 0 if there was an initial overlap (trace started inside another colliding object).
@param Location		Location of the hit in world space. If this was a swept shape test, this is the location where we can place the shape in the world where it will not penetrate.
@param Normal		Normal of the hit in world space, for the object that was swept (e.g. for a sphere trace this points towards the sphere's center). Equal to ImpactNormal for line tests.
@param ImpactPoint	Location of the actual contact point of the trace shape with the surface of the hit object. Equal to Location in the case of an initial overlap.
@param ImpactNormal	Normal of the hit in world space, for the object that was hit by the sweep.
@param PhysMat		Physical material that was hit. Must set bReturnPhysicalMaterial to true in the query params for this to be returned.
@param HitActor		Actor hit by the trace.
@param HitComponent	PrimitiveComponent hit by the trace.
@param HitBoneName	Name of the bone hit (valid only if we hit a skeletal mesh).
@param BoneName		Name of the trace bone hit (valid only if we hit a skeletal mesh).
@param HitItem		Primitive-specific data recording which item in the primitive was hit
@param ElementIndex	If colliding with a primitive with multiple parts, index of the part that was hit.
@param FaceIndex		If colliding with trimesh or landscape, index of face that was hit.
```

<a id="sym-1304198"></a>

## UGameplayStatics::MakeHitResult

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1101 · prototype

```
FHitResult UGameplayStatics::MakeHitResult(bool bBlockingHit,bool bInitialOverlap,float Time,float Distance,FVector Location,FVector ImpactPoint,FVector Normal,FVector ImpactNormal,class UPhysicalMaterial * PhysMat,class AActor * HitActor,class UPrimitiveComponent * HitComponent,FName HitBoneName,FName BoneName,int32 HitItem,int32 ElementIndex,int32 FaceIndex,FVector TraceStart,FVector TraceEnd)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328534)

Комментарий исходника

```
Create a HitResult struct
@param Hit			The source HitResult.
@param bBlockingHit	True if there was a blocking hit, false otherwise.
@param bInitialOverlap True if the hit started in an initial overlap. In this case some other values should be interpreted differently. Time will be 0, ImpactPoint will equal Location, and normals will be equal and indicate a depenetration vector.
@param Time			'Time' of impact along trace direction ranging from [0.0 to 1.0) if there is a hit, indicating time between start and end. Equals 1.0 if there is no hit.
@param Distance		The distance from the TraceStart to the Location in world space. This value is 0 if there was an initial overlap (trace started inside another colliding object).
@param Location		Location of the hit in world space. If this was a swept shape test, this is the location where we can place the shape in the world where it will not penetrate.
@param Normal		Normal of the hit in world space, for the object that was swept (e.g. for a sphere trace this points towards the sphere's center). Equal to ImpactNormal for line tests.
@param ImpactPoint	Location of the actual contact point of the trace shape with the surface of the hit object. Equal to Location in the case of an initial overlap.
@param ImpactNormal	Normal of the hit in world space, for the object that was hit by the sweep.
@param PhysMat		Physical material that was hit. Must set bReturnPhysicalMaterial to true in the query params for this to be returned.
@param HitActor		Actor hit by the trace.
@param HitComponent	PrimitiveComponent hit by the trace.
@param HitBoneName	Name of the bone hit (valid only if we hit a skeletal mesh).
@param BoneName		Name of the trace bone hit (valid only if we hit a skeletal mesh).
@param HitItem		Primitive-specific data recording which item in the primitive was hit
@param ElementIndex	If colliding with a primitive with multiple parts, index of the part that was hit.
@param FaceIndex		If colliding with trimesh or landscape, index of face that was hit.
```

<a id="sym-1304199"></a>

## UGameplayStatics::GetSurfaceType

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1108 · prototype

```
EPhysicalSurface UGameplayStatics::GetSurfaceType(const struct FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328535)

Комментарий исходника

```
Returns the EPhysicalSurface type of the given Hit. 
To edit surface type for your project, use ProjectSettings/Physics/PhysicalSurface section
```

<a id="sym-1304200"></a>

## UGameplayStatics::FindCollisionUV

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1114 · prototype

```
bool UGameplayStatics::FindCollisionUV(const struct FHitResult & Hit,int32 UVChannel,FVector2D & UV)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328536)

Комментарий исходника

```
Try and find the UV for a collision impact. Note this ONLY works if 'Support UV From Hit Results' is enabled in Physics Settings.
```

<a id="sym-1304201"></a>

## UGameplayStatics::CreateSaveGameObject

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1124 · prototype

```
USaveGame * UGameplayStatics::CreateSaveGameObject(TSubclassOf<USaveGame> SaveGameClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328579)

Комментарий исходника

```
Create a new, empty SaveGame object to set data on and then pass to SaveGameToSlot.
@param	SaveGameClass	Class of SaveGame to create
@return					New SaveGame object to write data to
```

<a id="sym-1304202"></a>

## UGameplayStatics::SaveGameToMemory

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1134 · prototype

```
bool UGameplayStatics::SaveGameToMemory(USaveGame * SaveGameObject,TArray<uint8> & OutSaveData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328580)

Комментарий исходника

```
Serialize our USaveGame object into a given array of bytes
@note This will write out all non-transient properties, the SaveGame property flag is not checked

@param SaveGameObject	Object that contains data about the save game that we want to write out
@param OutSaveData		Byte array that is written into
@return					Whether we successfully wrote data
```

<a id="sym-1304203"></a>

## UGameplayStatics::SaveDataToSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1143 · prototype

```
bool UGameplayStatics::SaveDataToSlot(const TArray<uint8> & InSaveData,const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328581)

Комментарий исходника

```
Save the contents of the buffer to a platform-specific save slot/file 
@param InSaveData		Data to save
@param SlotName			Name of save game slot to save to.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@return					Whether we successfully saved this information
```

<a id="sym-1304204"></a>

## UGameplayStatics::AsyncSaveGameToSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1155 · prototype

```
void UGameplayStatics::AsyncSaveGameToSlot(USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex,FAsyncSaveGameToSlotDelegate SavedDelegate=FAsyncSaveGameToSlotDelegate ())
```

[Разбор связанной реализации](symbols-1329.md#sym-1328582)

Комментарий исходника

```
Schedule an async save to a specific slot. UAsyncActionHandleSaveGame::AsyncSaveGameToSlot is the blueprint version of this.
This will do the serialize on the game thread, the platform-specific write on a worker thread, then call the complete delegate on the game thread.
The passed in delegate will be copied to a worker thread so make sure any payload is thread safe to copy by value.

@param SaveGameObject	Object that contains data about the save game that we want to write out.
@param SlotName			Name of the save game slot to load from.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@param SavedDelegate		Delegate that will be called on game thread when save succeeds or fails.
```

<a id="sym-1304205"></a>

## UGameplayStatics::SaveGameToSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1167 · prototype

```
bool UGameplayStatics::SaveGameToSlot(USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328584)

Комментарий исходника

```
Save the contents of the SaveGameObject to a platform-specific save slot/file.
@note This will write out all non-transient properties, the SaveGame property flag is not checked

@param SaveGameObject	Object that contains data about the save game that we want to write out
@param SlotName			Name of save game slot to save to.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@return					Whether we successfully saved this information
```

<a id="sym-1304206"></a>

## UGameplayStatics::DoesSaveGameExist

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1175 · prototype

```
bool UGameplayStatics::DoesSaveGameExist(const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328585)

Комментарий исходника

```
See if a save game exists with the specified name.
@param SlotName			Name of save game slot.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
```

<a id="sym-1304207"></a>

## UGameplayStatics::LoadGameFromMemory

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1182 · prototype

```
USaveGame * UGameplayStatics::LoadGameFromMemory(const TArray<uint8> & InSaveData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328587)

Комментарий исходника

```
Tries to load a SaveGame object from a given array of bytes.
@param InSaveData		The array containing the serialized USaveGame data to load
@return					Object containing loaded game state (nullptr if load fails)
```

<a id="sym-1304208"></a>

## UGameplayStatics::LoadDataFromSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1191 · prototype

```
bool UGameplayStatics::LoadDataFromSlot(TArray<uint8> & OutSaveData,const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328588)

Комментарий исходника

```
Load contents from a slot/file into a buffer of save data.
@param OutSaveData		Data buffer to load into
@param SlotName			Name of save game slot to save to.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@return					Whether valid save data was found and loaded.
```

<a id="sym-1304209"></a>

## UGameplayStatics::AsyncLoadGameFromSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1202 · prototype

```
void UGameplayStatics::AsyncLoadGameFromSlot(const FString & SlotName,const int32 UserIndex,FAsyncLoadGameFromSlotDelegate LoadedDelegate)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328589)

Комментарий исходника

```
Schedule an async load of a specific slot. UAsyncActionHandleSaveGame::AsyncLoadGameFromSlot is the blueprint version of this.
This will do the platform-specific read on a worker thread, the serialize and creation on the game thread, and then will call the passed in delegate
The passed in delegate will be copied to a worker thread so make sure any payload is thread safe to copy by value

@param SlotName			Name of the save game slot to load from.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@param LoadedDelegate	Delegate that will be called on game thread when load succeeds or fails.
```

<a id="sym-1304210"></a>

## UGameplayStatics::LoadGameFromSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1211 · prototype

```
USaveGame * UGameplayStatics::LoadGameFromSlot(const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328591)

Комментарий исходника

```
Load the contents from a given slot.
@param SlotName			Name of the save game slot to load from.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@return					Object containing loaded game state (nullptr if load fails)
```

<a id="sym-1304211"></a>

## UGameplayStatics::StripSaveGameHeader

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1222 · prototype

```
FMemoryReader UGameplayStatics::StripSaveGameHeader(const TArray<uint8> & SaveData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328592)

Комментарий исходника

```
Takes the provided buffer and consumes it, parsing past the internal header data, returning a MemoryReader
that has: 1) been set up with all the related header information, and 2) offset to where tagged USaveGame object 
serialization begins. NOTE: that the returned object has a reference to the supplied data - scope them 
accordingly.

@param SaveData			A byte array, presumably produced by one of the SaveGame functions here.
@return					A memory reader, wrapping SaveData, offset to the point past the header data.
```

<a id="sym-1304212"></a>

## UGameplayStatics::DeleteGameInSlot

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1231 · prototype

```
bool UGameplayStatics::DeleteGameInSlot(const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328586)

Комментарий исходника

```
Delete a save game in a particular slot.
@param SlotName			Name of save game slot to delete.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
@return					True if a file was actually able to be deleted. use DoesSaveGameExist to distinguish between delete failures and failure due to file not existing.
```

<a id="sym-1304213"></a>

## UGameplayStatics::GetWorldDeltaSeconds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1235 · prototype

```
double UGameplayStatics::GetWorldDeltaSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328593)

Комментарий исходника

```
Returns the frame delta time in seconds, adjusted by time dilation.
```

<a id="sym-1304214"></a>

## UGameplayStatics::GetTimeSeconds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1239 · prototype

```
double UGameplayStatics::GetTimeSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328594)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, adjusted by time dilation and IS stopped when game pauses
```

<a id="sym-1304215"></a>

## UGameplayStatics::GetUnpausedTimeSeconds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1243 · prototype

```
double UGameplayStatics::GetUnpausedTimeSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328595)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, adjusted by time dilation and IS NOT stopped when game pauses
```

<a id="sym-1304216"></a>

## UGameplayStatics::GetRealTimeSeconds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1247 · prototype

```
double UGameplayStatics::GetRealTimeSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328596)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, does NOT stop when game pauses, NOT dilated/clamped
```

<a id="sym-1304217"></a>

## UGameplayStatics::GetAudioTimeSeconds

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1251 · prototype

```
double UGameplayStatics::GetAudioTimeSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328597)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS stopped when game pauses, NOT dilated/clamped.
```

<a id="sym-1304218"></a>

## UGameplayStatics::GetAccurateRealTime

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1255 · prototype

```
void UGameplayStatics::GetAccurateRealTime(int32 & Seconds,double & PartialSeconds)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328598)

Комментарий исходника

```
Returns time in seconds since the application was started. Unlike the other time functions this is accurate to the exact time this function is called instead of set once per frame.
```

<a id="sym-1304219"></a>

## UGameplayStatics::EnableLiveStreaming

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1264 · prototype

```
void UGameplayStatics::EnableLiveStreaming(bool Enable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328599)

Комментарий исходника

```
Toggle live DVR streaming.
@param Enable			If true enable streaming, otherwise disable.
```

<a id="sym-1304220"></a>

## UGameplayStatics::GetPlatformName

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1270 · prototype

```
FString UGameplayStatics::GetPlatformName()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328600)

Комментарий исходника

```
Returns the string name of the current platform, to perform different behavior based on platform. 
(Platform names include Windows, Mac, Linux, IOS, Android, consoles, etc.).
```

<a id="sym-1304221"></a>

## UGameplayStatics::BlueprintSuggestProjectileVelocity

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1287 · prototype

```
bool UGameplayStatics::BlueprintSuggestProjectileVelocity(const UObject * WorldContextObject,FVector & TossVelocity,FVector StartLocation,FVector EndLocation,float LaunchSpeed,float OverrideGravityZ,ESuggestProjVelocityTraceOption::Type TraceOption,float CollisionRadius,bool bFavorHighArc,bool bDrawDebug,bool bAcceptClosestOnNoSolutions=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328601)

Комментарий исходника

```
Calculates an launch velocity for a projectile to hit a specified point.
@param TossVelocity					(output) Result launch velocity.
@param StartLocation					Intended launch location
@param EndLocation					Desired landing location
@param LaunchSpeed					Desired launch speed
@param OverrideGravityZ				Optional gravity override.  0 means "do not override".
@param TraceOption					Controls whether or not to validate a clear path by tracing along the calculated arc
@param CollisionRadius				Radius of the projectile (assumed spherical), used when tracing
@param bFavorHighArc					If true and there are 2 valid solutions, will return the higher arc.  If false, will favor the lower arc.
@param bDrawDebug					When true, a debug arc is drawn (red for an invalid arc, green for a valid arc)
@param bAcceptClosestOnNoSolutions	If target is unreachable and no solutions are possible, provide a velocity that gets as close to the target as possible given this launch speed
@return								Returns false if there is no valid solution or the valid solutions are blocked.  Returns true otherwise.
```

<a id="sym-1304222"></a>

## UGameplayStatics::SuggestProjectileVelocity

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1290 · prototype

```
bool UGameplayStatics::SuggestProjectileVelocity(const UObject * WorldContextObject,FVector & TossVelocity,FVector StartLocation,FVector EndLocation,float TossSpeed,bool bHighArc=false,float CollisionRadius=0.f,float OverrideGravityZ=0,ESuggestProjVelocityTraceOption::Type TraceOption=ESuggestProjVelocityTraceOption::TraceFullPath,FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam,TArray<AActor * > ActorsToIgnore=TArray<AActor * > (),bool bDrawDebug=false,bool bAcceptClosestOnNoSolutions=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328602)

<a id="sym-1304223"></a>

## UGameplayStatics::SuggestProjectileVelocity

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1293 · prototype

```
bool UGameplayStatics::SuggestProjectileVelocity(const FSuggestProjectileVelocityParameters & ProjectileParams,FVector & OutTossVelocity)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328603)

Комментарий исходника

```
Native version, has more options than the Blueprint version.
```

<a id="sym-1304224"></a>

## UGameplayStatics::IsProjectileTrajectoryBlocked

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1297 · prototype

```
bool UGameplayStatics::IsProjectileTrajectoryBlocked(const UWorld * World,FVector StartLocation,FVector & ProjectileVelocity,float TargetDeltaXY,float GravityZ,float CollisionRadius=0.f,ESuggestProjVelocityTraceOption::Type TraceOption=ESuggestProjVelocityTraceOption::TraceFullPath,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam,const TArray<AActor * > & ActorsToIgnore=TArray<AActor * > (),bool bDrawDebug=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328604)

Комментарий исходника

```
Stepwise trace along the path of a given velocity
```

<a id="sym-1304225"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_ByObjectType

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1321 · prototype

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_ByObjectType(const UObject * WorldContextObject,FHitResult & OutHit,TArray<FVector> & OutPathPositions,FVector & OutLastTraceDestination,FVector StartPos,FVector LaunchVelocity,bool bTracePath,float ProjectileRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,float DrawDebugTime,float SimFrequency=15.f,float MaxSimTime=2.f,float OverrideGravityZ=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328607)

Комментарий исходника

```
Predict the arc of a virtual projectile affected by gravity with collision checks along the arc. Returns a list of positions of the simulated arc and the destination reached by the simulation.
Returns true if it hit something.

@param OutPathPositions			Predicted projectile path. Ordered series of positions from StartPos to the end. Includes location at point of impact if it hit something.
@param OutHit						Predicted hit result, if the projectile will hit something
@param OutLastTraceDestination	Goal position of the final trace it did. Will not be in the path if there is a hit.
@param StartPos					First start trace location
@param LaunchVelocity				Velocity the "virtual projectile" is launched at
@param bTracePath					Trace along the entire path to look for blocking hits
@param ProjectileRadius			Radius of the virtual projectile to sweep against the environment
@param ObjectTypes				ObjectTypes to trace against, if bTracePath is true.
@param bTraceComplex				Use TraceComplex (trace against triangles not primitives)
@param ActorsToIgnore				Actors to exclude from the traces
@param DrawDebugType				Debug type (one-frame, duration, persistent)
@param DrawDebugTime				Duration of debug lines (only relevant for DrawDebugType::Duration)
@param SimFrequency				Determines size of each sub-step in the simulation (chopping up MaxSimTime)
@param MaxSimTime					Maximum simulation time for the virtual projectile.
@param OverrideGravityZ			Optional override of Gravity (if 0, uses WorldGravityZ)
@return							True if hit something along the path if tracing for collision.
```

<a id="sym-1304226"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_ByTraceChannel

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1345 · prototype

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_ByTraceChannel(const UObject * WorldContextObject,FHitResult & OutHit,TArray<FVector> & OutPathPositions,FVector & OutLastTraceDestination,FVector StartPos,FVector LaunchVelocity,bool bTracePath,float ProjectileRadius,TEnumAsByte<ECollisionChannel> TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,float DrawDebugTime,float SimFrequency=15.f,float MaxSimTime=2.f,float OverrideGravityZ=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328608)

Комментарий исходника

```
Predict the arc of a virtual projectile affected by gravity with collision checks along the arc. Returns a list of positions of the simulated arc and the destination reached by the simulation.
Returns true if it hit something (if tracing with collision).

@param OutPathPositions			Predicted projectile path. Ordered series of positions from StartPos to the end. Includes location at point of impact if it hit something.
@param OutHit						Predicted hit result, if the projectile will hit something
@param OutLastTraceDestination	Goal position of the final trace it did. Will not be in the path if there is a hit.
@param StartPos					First start trace location
@param LaunchVelocity				Velocity the "virtual projectile" is launched at
@param bTracePath					Trace along the entire path to look for blocking hits
@param ProjectileRadius			Radius of the virtual projectile to sweep against the environment
@param TraceChannel				TraceChannel to trace against, if bTracePath is true.
@param bTraceComplex				Use TraceComplex (trace against triangles not primitives)
@param ActorsToIgnore				Actors to exclude from the traces
@param DrawDebugType				Debug type (one-frame, duration, persistent)
@param DrawDebugTime				Duration of debug lines (only relevant for DrawDebugType::Duration)
@param SimFrequency				Determines size of each sub-step in the simulation (chopping up MaxSimTime)
@param MaxSimTime					Maximum simulation time for the virtual projectile.
@param OverrideGravityZ			Optional override of Gravity (if 0, uses WorldGravityZ)
@return							True if hit something along the path (if tracing with collision).
```

<a id="sym-1304227"></a>

## UGameplayStatics::PredictProjectilePath

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1355 · prototype

```
bool UGameplayStatics::PredictProjectilePath(const UObject * WorldContextObject,const FPredictProjectilePathParams & PredictParams,FPredictProjectilePathResult & PredictResult)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328605)

Комментарий исходника

```
Predict the arc of a virtual projectile affected by gravity with collision checks along the arc.
Returns true if it hit something.

@param PredictParams				Input params to the trace (start location, velocity, time to simulate, etc).
@param PredictResult				Output result of the trace (Hit result, array of location/velocity/times for each trace step, etc).
@return							True if hit something along the path (if tracing with collision).
```

<a id="sym-1304228"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_Advanced

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1366 · prototype

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_Advanced(const UObject * WorldContextObject,const FPredictProjectilePathParams & PredictParams,FPredictProjectilePathResult & PredictResult)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328606)

Комментарий исходника

```
Predict the arc of a virtual projectile affected by gravity with collision checks along the arc.
Returns true if it hit something.

@param PredictParams				Input params to the trace (start location, velocity, time to simulate, etc).
@param PredictResult				Output result of the trace (Hit result, array of location/velocity/times for each trace step, etc).
@return							True if hit something along the path (if tracing with collision).
```

<a id="sym-1304229"></a>

## UGameplayStatics::SuggestProjectileVelocity_CustomArc

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1380 · prototype

```
bool UGameplayStatics::SuggestProjectileVelocity_CustomArc(const UObject * WorldContextObject,FVector & OutLaunchVelocity,FVector StartPos,FVector EndPos,float OverrideGravityZ=0,float ArcParam=0.5f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328609)

Комментарий исходника

```
Returns the launch velocity needed for a projectile at rest at StartPos to land on EndPos.
Assumes a medium arc (e.g. 45 deg on level ground). Projectile velocity is variable and unconstrained.
Does no tracing.

@param OutLaunchVelocity			Returns the launch velocity required to reach the EndPos
@param StartPos					Start position of the simulation
@param EndPos						Desired end location for the simulation
@param OverrideGravityZ			Optional override of WorldGravityZ
@param ArcParam					Change height of arc between 0.0-1.0 where 0.5 is the default medium arc, 0 is up, and 1 is directly toward EndPos.
```

<a id="sym-1304230"></a>

## UGameplayStatics::SuggestProjectileVelocity_MovingTarget

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1394 · prototype

```
bool UGameplayStatics::SuggestProjectileVelocity_MovingTarget(const UObject * WorldContextObject,FVector & OutLaunchVelocity,FVector ProjectileStartLocation,AActor * TargetActor,FVector TargetLocationOffset=FVector::ZeroVector,double GravityZOverride=0.f,double TimeToTarget=1.f,EDrawDebugTrace::Type DrawDebugType=EDrawDebugTrace::Type::None,float DrawDebugTime=3.f,FLinearColor DrawDebugColor=FLinearColor::Red)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328610)

Комментарий исходника

```
Returns a launch velocity need for a projectile to hit the TargetActor in TimeToTarget seconds based on the TargetActor's current velocity.
This assumes the projectile is only accelerated by gravity (i.e. no outside forces), and that the TargetActor is moving at a constant velocity.

@param OutLaunchVelocity			The launch velocity returned from this calculation
@param ProjectileStartLocation	Location the projectile is launched from
@param TargetActor				Actor that the projectile should hit in TimeToTarget seconds
@param TargetLocationOffset		Offset to apply to the location the projectile is aiming for
@param GravityZOverride			Optional override of WorldGravityZ
@param TimeToTarget				Time (in seconds) between the projectile being launched and the projectile hitting the TargetActor - clamped to be at least 0.1
```

<a id="sym-1304231"></a>

## UGameplayStatics::GetWorldOriginLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1398 · prototype

```
FIntVector UGameplayStatics::GetWorldOriginLocation(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328611)

Комментарий исходника

```
Returns world origin current location.
```

<a id="sym-1304232"></a>

## UGameplayStatics::SetWorldOriginLocation

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1402 · prototype

```
void UGameplayStatics::SetWorldOriginLocation(const UObject * WorldContextObject,FIntVector NewLocation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328612)

Комментарий исходника

```
Requests a new location for a world origin.
```

<a id="sym-1304233"></a>

## UGameplayStatics::RebaseLocalOriginOntoZero

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1406 · prototype

```
FVector UGameplayStatics::RebaseLocalOriginOntoZero(UObject * WorldContextObject,FVector WorldLocation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328613)

Комментарий исходника

```
Returns origin based position for local world location.
```

<a id="sym-1304234"></a>

## UGameplayStatics::RebaseZeroOriginOntoLocal

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1410 · prototype

```
FVector UGameplayStatics::RebaseZeroOriginOntoLocal(UObject * WorldContextObject,FVector WorldLocation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328614)

Комментарий исходника

```
Returns local location for origin based position.
```

<a id="sym-1304235"></a>

## UGameplayStatics::GrassOverlappingSphereCount

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1422 · prototype

```
int32 UGameplayStatics::GrassOverlappingSphereCount(const UObject * WorldContextObject,const UStaticMesh * StaticMesh,FVector CenterPosition,float Radius)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328615)

Комментарий исходника

```
Counts how many grass foliage instances overlap a given sphere.

@param	Mesh			The static mesh we are interested in counting.
@param	CenterPosition	The center position of the sphere.
@param	Radius			The radius of the sphere.

@return Number of foliage instances with their mesh set to Mesh that overlap the sphere.
```

<a id="sym-1304236"></a>

## UGameplayStatics::DeprojectScreenToWorld

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1432 · prototype

```
bool UGameplayStatics::DeprojectScreenToWorld(APlayerController const * Player,const FVector2D & ScreenPosition,FVector & WorldPosition,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328616)

Комментарий исходника

```
Transforms the given 2D screen space coordinate into a 3D world-space point and direction.
@param Player			Deproject using this player's view.
@param ScreenPosition	2D screen space to deproject.
@param WorldPosition		(out) Corresponding 3D position in world space.
@param WorldDirection	(out) World space direction vector away from the camera at the given 2d point.
```

<a id="sym-1304237"></a>

## UGameplayStatics::DeprojectSceneCaptureToWorld

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1442 · prototype

```
bool UGameplayStatics::DeprojectSceneCaptureToWorld(ASceneCapture2D const * SceneCapture2D,const FVector2D & TargetUV,FVector & WorldPosition,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328617)

Комментарий исходника

```
Transforms the given 2D UV coordinate into a 3D world-space point and direction.
@param SceneCapture2D	Deproject using this scene capture's view.
@param ScreenPosition	UV in scene capture render target to deproject.
@param WorldPosition		(out) Corresponding 3D position on camera near plane, in world space.
@param WorldDirection	(out) World space direction vector away from the camera at the given 2d point.
```

<a id="sym-1304238"></a>

## UGameplayStatics::DeprojectSceneCaptureComponentToWorld

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1452 · prototype

```
bool UGameplayStatics::DeprojectSceneCaptureComponentToWorld(USceneCaptureComponent2D * SceneCaptureComponent2D,const FVector2D & TargetUV,FVector & WorldPosition,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328618)

Комментарий исходника

```
Transforms the given 2D UV coordinate into a 3D world-space point and direction.
@param SceneCaptureComponent2D	Deproject using this scene capture component's view.
@param ScreenPosition			UV in scene capture render target to deproject.
@param WorldPosition				(out) Corresponding 3D position on camera near plane, in world space.
@param WorldDirection			(out) World space direction vector away from the camera at the given 2d point.
```

<a id="sym-1304239"></a>

## UGameplayStatics::ProjectWorldToScreen

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1462 · prototype

```
bool UGameplayStatics::ProjectWorldToScreen(APlayerController const * Player,const FVector & WorldPosition,FVector2D & ScreenPosition,bool bPlayerViewportRelative=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328619)

Комментарий исходника

```
Transforms the given 3D world-space point into a its 2D screen space coordinate. 
@param Player			Project using this player's view.
@param WorldPosition		World position to project.
@param ScreenPosition	(out) Corresponding 2D position in screen space
@param bPlayerViewportRelative	Should this be relative to the player viewport subregion (useful when using player attached widgets in split screen)
```

<a id="sym-1304240"></a>

## UGameplayStatics::TransformWorldToFirstPerson

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1473 · prototype

```
FVector UGameplayStatics::TransformWorldToFirstPerson(const FMinimalViewInfo & ViewInfo,const FVector & WorldPosition,bool bIgnoreFirstPersonScale)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328620)

Комментарий исходника

```
Transforms a world space location into "first person space". This function mirrors the morphing that is applied to first person primitives
when they are rendered on the GPU, so it can be used for spawning objects (e.g. projectiles or ejected shell casings) relative to the morphed
first person geometry on screen.
@param ViewInfo					FMinimalViewInfo struct holding the first person camera parameters.
@param WorldPosition				World space position to transform.
@param bIgnoreFirstPersonScale	Ignores the scaling that is applied to first person primitives which can be useful when spawning full size world space projectiles relative to a first person weapon.
```

<a id="sym-1304241"></a>

## UGameplayStatics::TransformFirstPersonToWorld

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1482 · prototype

```
FVector UGameplayStatics::TransformFirstPersonToWorld(const FMinimalViewInfo & ViewInfo,const FVector & FirstPersonPosition,bool bScaleWasIgnoredOnInput)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328621)

Комментарий исходника

```
Transforms a first person space location back into world space. This function is the inverse of TransformWorldToFirstPerson.
@param ViewInfo					FMinimalViewInfo struct holding the first person camera parameters.
@param FirstPersonPosition		First person space position to transform.
@param bScaleWasIgnoredOnInput	Should be set to true if FirstPersonPosition was computed with TransformWorldToFirstPerson and the bIgnoreFirstPersonScale parameter set to true.
```

<a id="sym-1304242"></a>

## UGameplayStatics::GetViewProjectionMatrix

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1492 · prototype

```
void UGameplayStatics::GetViewProjectionMatrix(FMinimalViewInfo DesiredView,FMatrix & ViewMatrix,FMatrix & ProjectionMatrix,FMatrix & ViewProjectionMatrix)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328624)

Комментарий исходника

```
Returns the View Matrix, Projection Matrix and the View x Projection Matrix for a given view
@param DesiredView			FMinimalViewInfo struct for a camera.
@param ViewMatrix			(out) Corresponding View Matrix
@param ProjectionMatrix		(out) Corresponding Projection Matrix
@param ViewProjectionMatrix	(out) Corresponding View x Projection Matrix
```

<a id="sym-1304243"></a>

## UGameplayStatics::CalculateViewProjectionMatricesFromViewTarget

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1497 · prototype

```
void UGameplayStatics::CalculateViewProjectionMatricesFromViewTarget(AActor * InViewTarget,FMatrix & OutViewMatrix,FMatrix & OutProjectionMatrix,FMatrix & OutViewProjectionMatrix)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328622)

Комментарий исходника

```
Calculate view-projection matrices from a specified view target
```

<a id="sym-1304244"></a>

## UGameplayStatics::CalculateViewProjectionMatricesFromMinimalView

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1502 · prototype

```
void UGameplayStatics::CalculateViewProjectionMatricesFromMinimalView(const FMinimalViewInfo & MinimalViewInfo,const TOptional<FMatrix> & CustomProjectionMatrix,FMatrix & OutViewMatrix,FMatrix & OutProjectionMatrix,FMatrix & OutViewProjectionMatrix)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328623)

Комментарий исходника

```
Calculate view-projection matrices from a specified MinimalViewInfo and optional custom projection matrix
```

<a id="sym-1304245"></a>

## UGameplayStatics::GrabOption

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1509 · prototype

```
bool UGameplayStatics::GrabOption(FString & Options,FString & ResultString)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328625)

<a id="sym-1304246"></a>

## UGameplayStatics::GetKeyValue

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1518 · prototype

```
void UGameplayStatics::GetKeyValue(const FString & Pair,FString & Key,FString & Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328626)

Комментарий исходника

```
Break up a key=value pair into its key and value. 
@param Pair			The string containing a pair to split apart.
@param Key			(out) Key portion of Pair. If no = in string will be the same as Pair.
@param Value			(out) Value portion of Pair. If no = in string will be empty.
```

<a id="sym-1304247"></a>

## UGameplayStatics::ParseOption

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1527 · prototype

```
FString UGameplayStatics::ParseOption(FString Options,const FString & Key)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328627)

Комментарий исходника

```
Find an option in the options string and return it.
@param Options		The string containing the options.
@param Key			The key to find the value of in Options.
@return				The value associated with Key if Key found in Options string.
```

<a id="sym-1304248"></a>

## UGameplayStatics::HasOption

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1536 · prototype

```
bool UGameplayStatics::HasOption(FString Options,const FString & InKey)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328628)

Комментарий исходника

```
Returns whether a key exists in an options string.
@param Options		The string containing the options.
@param Key			The key to determine if it exists in Options.
@return				Whether Key was found in Options.
```

<a id="sym-1304249"></a>

## UGameplayStatics::GetIntOption

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1545 · prototype

```
int32 UGameplayStatics::GetIntOption(const FString & Options,const FString & Key,int32 DefaultValue)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328629)

Комментарий исходника

```
Find an option in the options string and return it as an integer.
@param Options		The string containing the options.
@param Key			The key to find the value of in Options.
@return				The value associated with Key as an integer if Key found in Options string, otherwise DefaultValue.
```

<a id="sym-1304250"></a>

## UGameplayStatics::HasLaunchOption

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1555 · prototype

```
bool UGameplayStatics::HasLaunchOption(const FString & OptionToCheck)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328630)

Комментарий исходника

```
Checks the commandline to see if the desired option was specified on the commandline (e.g. -demobuild)
@return				True if the launch option was specified on the commandline, false otherwise
```

<a id="sym-1304251"></a>

## UGameplayStatics::AnnounceAccessibleString

Source/Runtime/Engine/Classes/Kismet/GameplayStatics.h, строка 1565 · prototype

```
void UGameplayStatics::AnnounceAccessibleString(const FString & AnnouncementString)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328631)

Комментарий исходника

```
If accessibility is enabled, have the platform announce a string to the player.
These announcements can be interrupted by system accessibiliity announcements or other accessibility announcement requests.
This should be used judiciously as flooding a player with announcements can be overrwhelming and confusing.
Try to make announcements concise and clear.
NOTE: Currently only supported on Win10, Mac, iOS
```

<a id="sym-1304252"></a>

## FPredictProjectilePathParams::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 24 · prototype

```
FPredictProjectilePathParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1304253"></a>

## FPredictProjectilePathParams::FPredictProjectilePathParams

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 83 · function

```
FPredictProjectilePathParams::FPredictProjectilePathParams()
```

Передаёт управление Init с аргументами 0.f, FVector::ZeroVector, FVector::ForwardVector, 1.f, false. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Init(0.f, FVector::ZeroVector, FVector::ForwardVector, 1.f, false)
```

<a id="sym-1304254"></a>

## FPredictProjectilePathParams::FPredictProjectilePathParams

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 89 · function

```
FPredictProjectilePathParams::FPredictProjectilePathParams(float InProjectileRadius,FVector InStartLocation,FVector InLaunchVelocity,float InMaxSimTime)
```

Передаёт управление Init с аргументами InProjectileRadius, InStartLocation, InLaunchVelocity, InMaxSimTime, false. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Init(InProjectileRadius, InStartLocation, InLaunchVelocity, InMaxSimTime, false)
```

<a id="sym-1304255"></a>

## FPredictProjectilePathParams::FPredictProjectilePathParams

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 95 · function

```
FPredictProjectilePathParams::FPredictProjectilePathParams(float InProjectileRadius,FVector InStartLocation,FVector InLaunchVelocity,float InMaxSimTime,EObjectTypeQuery ObjectType,AActor * ActorToIgnore=nullptr)
```

AST · строки 95–104

```
97 Вызывает Init(InProjectileRadius, InStartLocation, InLaunchVelocity, InMaxSimTime, true)
98 Вызывает ObjectTypes.Add(ObjectType)
99 Записывает в bTraceWithChannel значение false
100 Если (ActorToIgnore)
102   Вызывает ActorsToIgnore.Add(ActorToIgnore)
```

<a id="sym-1304256"></a>

## FPredictProjectilePathParams::FPredictProjectilePathParams

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 107 · function

```
FPredictProjectilePathParams::FPredictProjectilePathParams(float InProjectileRadius,FVector InStartLocation,FVector InLaunchVelocity,float InMaxSimTime,ECollisionChannel InTraceChannel,AActor * ActorToIgnore=nullptr)
```

AST · строки 107–115

```
109 Вызывает Init(InProjectileRadius, InStartLocation, InLaunchVelocity, InMaxSimTime, true)
110 Записывает в TraceChannel значение InTraceChannel
111 Если (ActorToIgnore)
113   Вызывает ActorsToIgnore.Add(ActorToIgnore)
```

<a id="sym-1304257"></a>

## FPredictProjectilePathParams::Init

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 119 · function

```
void FPredictProjectilePathParams::Init(float InProjectileRadius,FVector InStartLocation,FVector InLaunchVelocity,float InMaxSimTime,bool InTraceWithCollision)
```

AST · строки 119–133

```
121 Записывает в StartLocation значение InStartLocation
122 Записывает в LaunchVelocity значение InLaunchVelocity
123 Записывает в bTraceWithCollision значение InTraceWithCollision
124 Записывает в ProjectileRadius значение InProjectileRadius
125 Записывает в MaxSimTime значение InMaxSimTime
126 Записывает в SimFrequency значение 20.f
127 Записывает в OverrideGravityZ значение 0.f
128 Записывает в DrawDebugTime значение 1.f
129 Записывает в bTraceWithChannel значение true
130 Записывает в TraceChannel значение ECC_WorldStatic
131 Записывает в DrawDebugType значение EDrawDebugTrace::None
132 Записывает в bTraceComplex значение false
```

<a id="sym-1304258"></a>

## FPredictProjectilePathPointData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 141 · prototype

```
FPredictProjectilePathPointData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1304259"></a>

## FPredictProjectilePathPointData::FPredictProjectilePathPointData

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 155 · function

```
FPredictProjectilePathPointData::FPredictProjectilePathPointData()
```

AST · строки 155–160

```
156 Инициализирует — : Location(ForceInitToZero) , Velocity(ForceInitToZero) , Time(0.f)
159 Пустое тело функции.
```

<a id="sym-1304260"></a>

## FPredictProjectilePathPointData::FPredictProjectilePathPointData

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 162 · function

```
FPredictProjectilePathPointData::FPredictProjectilePathPointData(FVector InLocation,FVector InVelocity,float InTime)
```

AST · строки 162–167

```
163 Инициализирует — : Location(InLocation) , Velocity(InVelocity) , Time(InTime)
166 Пустое тело функции.
```

<a id="sym-1304261"></a>

## FPredictProjectilePathPointData::Reset

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 169 · function

```
void FPredictProjectilePathPointData::Reset()
```

AST · строки 169–172

```
171 Вызывает Set(FVector(ForceInitToZero), FVector(ForceInitToZero), 0.f)
```

<a id="sym-1304262"></a>

## FPredictProjectilePathPointData::Set

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 174 · function

```
void FPredictProjectilePathPointData::Set(FVector InLocation,FVector InVelocity,float InTime)
```

AST · строки 174–179

```
176 Записывает в Location значение InLocation
177 Записывает в Velocity значение InVelocity
178 Записывает в Time значение InTime
```

<a id="sym-1304263"></a>

## FPredictProjectilePathResult::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 187 · prototype

```
FPredictProjectilePathResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1304264"></a>

## FPredictProjectilePathResult::Reset

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 201 · function

```
void FPredictProjectilePathResult::Reset(int32 ReserveSize=0)
```

AST · строки 201–206

```
203 Вызывает PathData.Reset(ReserveSize)
204 Записывает в LastTraceDestination значение FPredictProjectilePathPointData()
205 Вызывает HitResult.Init()
```

<a id="sym-1304265"></a>

## FPredictProjectilePathResult::AddPoint

Source/Runtime/Engine/Classes/Kismet/GameplayStaticsTypes.h, строка 208 · function

```
void FPredictProjectilePathResult::AddPoint(FVector Location,FVector Velocity,float Time)
```

AST · строки 208–211

```
210 Вызывает PathData.Emplace(FPredictProjectilePathPointData(Location, Velocity, Time))
```

<a id="sym-1304266"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 79 · prototype

```
FImportanceTexture::FImportanceTexture()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330136)

Комментарий исходника

```
Default constructor, must Initialize before use
```

<a id="sym-1304267"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 82 · prototype

```
FImportanceTexture::FImportanceTexture(UTexture2D * SourceTexture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330137)

Комментарий исходника

```
Constructor with initialization
```

<a id="sym-1304268"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 84 · prototype

```
FImportanceTexture::FImportanceTexture(const FImportanceTexture & Other)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330138)

<a id="sym-1304269"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 85 · prototype

```
FImportanceTexture::FImportanceTexture(FImportanceTexture && Other)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330139)

<a id="sym-1304270"></a>

## FImportanceTexture::operator =

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 86 · prototype

```
FImportanceTexture & FImportanceTexture::operator =(const FImportanceTexture & Other)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330140)

<a id="sym-1304271"></a>

## FImportanceTexture::operator =

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 87 · prototype

```
FImportanceTexture & FImportanceTexture::operator =(FImportanceTexture && Other)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330141)

<a id="sym-1304272"></a>

## FImportanceTexture::Initialize

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 91 · prototype

```
void FImportanceTexture::Initialize(UTexture2D * SourceTexture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330147)

Комментарий исходника

```
Allocate and compute PDF arrays for a texture
```

<a id="sym-1304273"></a>

## FImportanceTexture::ImportanceSample

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 103 · prototype

```
void FImportanceTexture::ImportanceSample(const FVector2D & Rand,int Samples,float Intensity,FVector2D & SamplePosition,FLinearColor & SampleColor,float & SampleIntensity,float & SampleSize) const
```

[Разбор связанной реализации](symbols-1331.md#sym-1330148)

Комментарий исходника

```
Distribute sample points proportional to Texture2D luminance.
@param Rand - Random 2D point with components evenly distributed between 0 and 1
@param Samples - Total number of samples that will be used
@param Intensity - Overall target intensity scale
@outparam SamplePosition - Importance sampled 2D output texture coordinate (0-1)
@outparam SampleColor - Representative color near Position from MIP level for SampleSize
@outparam SampleIntensity - Intensity of individual point
@outparam SampleSize - Local density of points near Position (scaled for 1x1 texture space)
```

<a id="sym-1304274"></a>

## FImportanceTexture::GetColorBilinear

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 107 · prototype

```
FLinearColor FImportanceTexture::GetColorBilinear(FVector2D Position,int32 Mip) const
```

[Разбор связанной реализации](symbols-1331.md#sym-1330143)

Комментарий исходника

```
return color of texel at given MIP level, clamped to available Mip levels
```

<a id="sym-1304275"></a>

## FImportanceTexture::GetColorTrilinear

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 110 · prototype

```
FLinearColor FImportanceTexture::GetColorTrilinear(FVector2D Position,float Mip) const
```

[Разбор связанной реализации](symbols-1331.md#sym-1330142)

Комментарий исходника

```
return color interpolated between MIP levels
```

<a id="sym-1304276"></a>

## FImportanceTexture::ImportanceWeight

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 113 · prototype

```
float FImportanceTexture::ImportanceWeight(FColor Texel,TEnumAsByte<EImportanceWeight::Type> WeightingFunc) const
```

[Разбор связанной реализации](symbols-1331.md#sym-1330145)

Комментарий исходника

```
importance probability weight for given texel
```

<a id="sym-1304277"></a>

## UImportanceSamplingLibrary::RandomSobolFloat

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 133 · prototype

```
float UImportanceSamplingLibrary::RandomSobolFloat(int32 Index,int32 Dimension,float Seed)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330150)

Комментарий исходника

```
@param Index - Which sequential point
@param Dimension - Which Sobol dimension (0 to 15)
@param Seed - Random seed (in the range 0-1) to randomize across multiple sequences
@return Sobol-distributed random number between 0 and 1
```

<a id="sym-1304278"></a>

## UImportanceSamplingLibrary::NextSobolFloat

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 142 · prototype

```
float UImportanceSamplingLibrary::NextSobolFloat(int32 Index,int32 Dimension,float PreviousValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330151)

Комментарий исходника

```
@param Index - Which sequential point
@param Dimension - Which Sobol dimension (0 to 15)
@param PreviousValue - The Sobol value for Index-1
@return Sobol-distributed random number between 0 and 1
```

<a id="sym-1304279"></a>

## UImportanceSamplingLibrary::RandomSobolCell2D

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 152 · prototype

```
FVector2D UImportanceSamplingLibrary::RandomSobolCell2D(int32 Index,int32 NumCells=1,FVector2D Cell=FVector2D (0,0),FVector2D Seed=FVector2D (0,0))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330152)

Комментарий исходника

```
@param Index - Which sequential point in the cell (starting at 0)
@param NumCells - Size of cell grid, 1 to 32768. Rounded up to the next power of two
@param Cell - Give a point from this integer grid cell
@param Seed - Random 2D seed (components in the range 0-1) to randomize across multiple sequences
@return Sobol-distributed random 2D position in the given grid cell
```

<a id="sym-1304280"></a>

## UImportanceSamplingLibrary::NextSobolCell2D

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 161 · prototype

```
FVector2D UImportanceSamplingLibrary::NextSobolCell2D(int32 Index,int32 NumCells=1,FVector2D PreviousValue=FVector2D (0,0))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330153)

Комментарий исходника

```
@param Index - Which sequential point
@param NumCells - Size of cell grid, 1 to 32768. Rounded up to the next power of two
@param PreviousValue - The Sobol value for Index-1
@return Sobol-distributed random 2D position in the same grid cell
```

<a id="sym-1304281"></a>

## UImportanceSamplingLibrary::RandomSobolCell3D

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 171 · prototype

```
FVector UImportanceSamplingLibrary::RandomSobolCell3D(int32 Index,int32 NumCells=1,FVector Cell=FVector (0,0,0),FVector Seed=FVector (0,0,0))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330154)

Комментарий исходника

```
@param Index - Which sequential point in the cell (starting at 0)
@param NumCells - Size of cell grid, 1 to 1024. Rounded up to the next power of two
@param Cell - Give a point from this integer grid cell
@param Seed - Random 3D seed (components in the range 0-1) to randomize across multiple sequences
@return Sobol-distributed random 3D vector in the given grid cell
```

<a id="sym-1304282"></a>

## UImportanceSamplingLibrary::NextSobolCell3D

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 180 · prototype

```
FVector UImportanceSamplingLibrary::NextSobolCell3D(int32 Index,int32 NumCells=1,FVector PreviousValue=FVector (0,0,0))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330155)

Комментарий исходника

```
@param Index - Which sequential point
@param NumCells - Size of cell grid, 1 to 1024. Rounded up to the next power of two
@param PreviousValue - The Sobol value for Index-1
@return Sobol-distributed random 3D position in the same grid cell
```

<a id="sym-1304283"></a>

## UImportanceSamplingLibrary::MakeImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 189 · prototype

```
FImportanceTexture UImportanceSamplingLibrary::MakeImportanceTexture(UTexture2D * Texture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330156)

Комментарий исходника

```
Create an FImportanceTexture object for texture-driven importance sampling from a 2D RGBA8 texture
@param Texture - Texture object to use. Must be RGBA8 format.
@param WeightingFunc - How to turn the texture data into probability weights
@return new ImportanceTexture object for use with ImportanceSample
```

<a id="sym-1304284"></a>

## UImportanceSamplingLibrary::BreakImportanceTexture

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 199 · prototype

```
void UImportanceSamplingLibrary::BreakImportanceTexture(const FImportanceTexture & ImportanceTexture,UTexture2D * & Texture,TEnumAsByte<EImportanceWeight::Type> & WeightingFunc)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330157)

Комментарий исходника

```
Get texture used to create an ImportanceTexture object
@param ImportanceTexture - The source ImportanceTexture object
@outparam Texture - Texture object for this ImportanceTexture.
@param WeightingFunc - How to turn the texture data into probability weights
@return new ImportanceTexture object for use with ImportanceSample
```

<a id="sym-1304285"></a>

## UImportanceSamplingLibrary::ImportanceSample

Source/Runtime/Engine/Classes/Kismet/ImportanceSamplingLibrary.h, строка 212 · prototype

```
void UImportanceSamplingLibrary::ImportanceSample(const FImportanceTexture & Texture,const FVector2D & Rand,int Samples,float Intensity,FVector2D & SamplePosition,FLinearColor & SampleColor,float & SampleIntensity,float & SampleSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330158)

Комментарий исходника

```
Distribute sample points proportional to Texture2D luminance.
@param Rand - Random 2D point with components evenly distributed between 0 and 1
@param Samples - Total number of samples that will be used
@param Intensity - Total intensity for light
@outparam SamplePosition - Importance sampled 2D output texture coordinate (0-1)
@outparam SampleColor - Representative color near Position from MIP level for SampleSize
@outparam SampleIntensity - Intensity of individual points, scaled by probability and number of samples
@outparam SampleSize - Local density of points near Position (scaled for 1x1 texture space)
```

<a id="sym-1304286"></a>

## UKismetArrayLibrary::Array_Add

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 37 · prototype

```
int32 UKismetArrayLibrary::Array_Add(TArray<int32> & TargetArray,const int32 & NewItem)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330196)

Комментарий исходника

```
Add item to array

@param	TargetArray		The array to add item to
@param	NewItem			The item to add to the array
@return	The index of the newly added item
```

<a id="sym-1304287"></a>

## UKismetArrayLibrary::Array_AddUnique

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 47 · prototype

```
int32 UKismetArrayLibrary::Array_AddUnique(TArray<int32> & TargetArray,const int32 & NewItem)
```

Комментарий исходника

```
Add item to array (unique)

@param		TargetArray		The array to add item to
@param		NewItem			The item to add to the array
@return	The index of the newly added item, or INDEX_NONE if the item is already present in the array
```

<a id="sym-1304288"></a>

## UKismetArrayLibrary::Array_Shuffle

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 55 · prototype

```
void UKismetArrayLibrary::Array_Shuffle(TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330197)

Комментарий исходника

```
Shuffle (randomize) the elements of an array

@param	TargetArray		The array to shuffle
```

<a id="sym-1304289"></a>

## UKismetArrayLibrary::Array_ShuffleFromStream

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 64 · prototype

```
void UKismetArrayLibrary::Array_ShuffleFromStream(TArray<int32> & TargetArray,FRandomStream & RandomStream)
```

Комментарий исходника

```
Shuffle (randomize) the elements of an array from a specific stream of random data, useful for achieving determinism

@param	TargetArray		The array to shuffle
@param	RandomStream	The random stream
```

<a id="sym-1304290"></a>

## UKismetArrayLibrary::Array_Identical

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 74 · prototype

```
bool UKismetArrayLibrary::Array_Identical(const TArray<int32> & ArrayA,const TArray<int32> & ArrayB)
```

Комментарий исходника

```
Checks if two arrays are memberwise identical

@param	ArrayA		One of the arrays to compare
@param	ArrayB		The other array to compare
@return Whether the two arrays are identical
```

<a id="sym-1304291"></a>

## UKismetArrayLibrary::Array_Append

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 83 · prototype

```
void UKismetArrayLibrary::Array_Append(TArray<int32> & TargetArray,const TArray<int32> & SourceArray)
```

Комментарий исходника

```
Append an array to another array

@param	TargetArray		The array to add the source array to
@param	SourceArray		The array to add to the target array
```

<a id="sym-1304292"></a>

## UKismetArrayLibrary::Array_Insert

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 93 · prototype

```
void UKismetArrayLibrary::Array_Insert(TArray<int32> & TargetArray,const int32 & NewItem,int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330198)

Комментарий исходника

```
Insert item at the given index into the array.

@param	TargetArray		The array to insert into
@param	NewItem			The item to insert into the array
@param	Index			The index at which to insert the item into the array
```

<a id="sym-1304293"></a>

## UKismetArrayLibrary::Array_Remove

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 103 · prototype

```
void UKismetArrayLibrary::Array_Remove(TArray<int32> & TargetArray,int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330199)

Комментарий исходника

```
Remove item at the given index from the array.

@param	TargetArray		The array to remove from
@param	IndexToRemove	The index into the array to remove from
```

<a id="sym-1304294"></a>

## UKismetArrayLibrary::Array_RemoveItem

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 113 · prototype

```
bool UKismetArrayLibrary::Array_RemoveItem(TArray<int32> & TargetArray,const int32 & Item)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330200)

Комментарий исходника

```
Remove all instances of item from array.

@param	TargetArray		The array to remove from
@param	Item			The item to remove from the array
@return	True if one or more items were removed
```

<a id="sym-1304295"></a>

## UKismetArrayLibrary::Array_Clear

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 121 · prototype

```
void UKismetArrayLibrary::Array_Clear(TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330201)

Комментарий исходника

```
Clear an array, removes all content

@param	TargetArray		The array to clear
```

<a id="sym-1304296"></a>

## UKismetArrayLibrary::Array_Resize

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 130 · prototype

```
void UKismetArrayLibrary::Array_Resize(TArray<int32> & TargetArray,int32 Size)
```

Комментарий исходника

```
Resize Array to specified size. 

@param	TargetArray		The array to resize
@param	Size			The new size of the array
```

<a id="sym-1304297"></a>

## UKismetArrayLibrary::Array_Reverse

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 138 · prototype

```
void UKismetArrayLibrary::Array_Reverse(TArray<int32> & TargetArray)
```

Комментарий исходника

```
Reverse the elements of an array

@param	TargetArray		The array to reverse
```

<a id="sym-1304298"></a>

## UKismetArrayLibrary::Array_Length

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 147 · prototype

```
int32 UKismetArrayLibrary::Array_Length(const TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330203)

Комментарий исходника

```
Get the number of items in an array

@param	TargetArray		The array to get the length of
@return	The length of the array
```

<a id="sym-1304299"></a>

## UKismetArrayLibrary::Array_IsEmpty

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 156 · prototype

```
bool UKismetArrayLibrary::Array_IsEmpty(const TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330204)

Комментарий исходника

```
Check if the array is empty

@param	TargetArray		The array to check
@return	A boolean indicating if the array is empty
```

<a id="sym-1304300"></a>

## UKismetArrayLibrary::Array_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 165 · prototype

```
bool UKismetArrayLibrary::Array_IsNotEmpty(const TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330205)

Комментарий исходника

```
Check if the array has any elements

@param	TargetArray		The array to check
@return	A boolean indicating if the array has any elements
```

<a id="sym-1304301"></a>

## UKismetArrayLibrary::Array_LastIndex

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 175 · prototype

```
int32 UKismetArrayLibrary::Array_LastIndex(const TArray<int32> & TargetArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330206)

Комментарий исходника

```
Get the last valid index into an array

@param	TargetArray		The array to perform the operation on
@return	The last valid index of the array
```

<a id="sym-1304302"></a>

## UKismetArrayLibrary::Array_Get

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 185 · prototype

```
void UKismetArrayLibrary::Array_Get(const TArray<int32> & TargetArray,int32 Index,int32 & Item)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330207)

Комментарий исходника

```
Given an array and an index, returns a copy of the item found at that index

@param	TargetArray		The array to get an item from
@param	Index			The index in the array to get an item from
@return	A copy of the item stored at the index
```

<a id="sym-1304303"></a>

## UKismetArrayLibrary::Array_Set

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 196 · prototype

```
void UKismetArrayLibrary::Array_Set(TArray<int32> & TargetArray,int32 Index,const int32 & Item,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330208)

Комментарий исходника

```
Given an array and an index, assigns the item to that array element

@param	TargetArray		The array to perform the operation on
@param	Index			The index to assign the item to
@param	Item			The item to assign to the index of the array
@param	bSizeToFit		If true, the array will expand if Index is greater than the current size of the array
```

<a id="sym-1304304"></a>

## UKismetArrayLibrary::Array_Swap

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 207 · prototype

```
void UKismetArrayLibrary::Array_Swap(TArray<int32> & TargetArray,int32 FirstIndex,int32 SecondIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330209)

Комментарий исходника

```
Swaps the elements at the specified positions in the specified array
If the specified positions are equal, invoking this method leaves the array unchanged

@param	TargetArray		The array to perform the operation on
@param    FirstIndex      The index of one element to be swapped
@param    SecondIndex     The index of the other element to be swapped
```

<a id="sym-1304305"></a>

## UKismetArrayLibrary::Array_Find

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 217 · prototype

```
int32 UKismetArrayLibrary::Array_Find(const TArray<int32> & TargetArray,const int32 & ItemToFind)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330210)

Комментарий исходника

```
Finds the index of the first instance of the item within the array

@param	TargetArray		The array to search for the item
@param	ItemToFind		The item to look for
@return	The index the item was found at, or -1 if not found
```

<a id="sym-1304306"></a>

## UKismetArrayLibrary::Array_Contains

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 227 · prototype

```
bool UKismetArrayLibrary::Array_Contains(const TArray<int32> & TargetArray,const int32 & ItemToFind)
```

Комментарий исходника

```
Returns true if the array contains the given item

@param	TargetArray		The array to search for the item
@param	ItemToFind		The item to look for
@return	True if the item was found within the array
```

<a id="sym-1304307"></a>

## UKismetArrayLibrary::FilterArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 237 · prototype

```
void UKismetArrayLibrary::FilterArray(const TArray<AActor * > & TargetArray,TSubclassOf<class AActor> FilterClass,TArray<AActor * > & FilteredArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330162)

Комментарий исходника

```
Filter an array based on a Class derived from Actor.  

@param	TargetArray		The array to filter from
@param	FilterClass		The Actor sub-class type that acts as the filter, only objects derived from it will be returned.
@return	An array containing only those objects which are derived from the class specified.
```

<a id="sym-1304308"></a>

## UKismetArrayLibrary::SetArrayPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 243 · prototype

```
void UKismetArrayLibrary::SetArrayPropertyByName(UObject * Object,FName PropertyName,const TArray<int32> & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330211)

Комментарий исходника

```
Not exposed to users. Supports setting an array property on an object by name.
```

<a id="sym-1304309"></a>

## UKismetArrayLibrary::Array_IsValidIndex

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 253 · prototype

```
bool UKismetArrayLibrary::Array_IsValidIndex(const TArray<int32> & TargetArray,int32 IndexToTest)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330212)

Комментарий исходника

```
Tests if IndexToTest is valid, i.e. greater than or equal to zero, and less than the number of elements in TargetArray.

@param	TargetArray		Array to use for the IsValidIndex test
@param	IndexToTest		The Index, that we want to test for being valid
@return	True if the Index is Valid, i.e. greater than or equal to zero, and less than the number of elements in TargetArray.
```

<a id="sym-1304310"></a>

## UKismetArrayLibrary::Array_Random

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 263 · prototype

```
void UKismetArrayLibrary::Array_Random(const TArray<int32> & TargetArray,int32 & OutItem,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330213)

Комментарий исходника

```
Gets a random item from specified array

@param	TargetArray		The array
@param	OutItem			The random item from this array
@param	OutIndex		The index of random item (will be -1 if array is empty)
```

<a id="sym-1304311"></a>

## UKismetArrayLibrary::Array_RandomFromStream

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 274 · prototype

```
void UKismetArrayLibrary::Array_RandomFromStream(const TArray<int32> & TargetArray,FRandomStream & RandomStream,int32 & OutItem,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330214)

Комментарий исходника

```
Gets a random item from specified array (using random stream)

@param	TargetArray		The array
@param	RandomStream	The random stream
@param	OutItem			The random item from this array
@param	OutIndex		The index of random item (will be -1 if array is empty)
```

<a id="sym-1304312"></a>

## UKismetArrayLibrary::SortStringArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 284 · prototype

```
void UKismetArrayLibrary::SortStringArray(TArray<FString> & TargetArray,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330163)

Комментарий исходника

```
Sorts an array of strings alphabetically.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304313"></a>

## UKismetArrayLibrary::SortNameArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 295 · prototype

```
void UKismetArrayLibrary::SortNameArray(TArray<FName> & TargetArray,bool bStableSort=false,bool bLexicalSort=true,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330164)

Комментарий исходника

```
Sorts an array of FNames.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	bLexicalSort	If the names should be sorted based on the string value of the name rather than the comparison index. This is slower when enabled.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304314"></a>

## UKismetArrayLibrary::SortByteArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 305 · prototype

```
void UKismetArrayLibrary::SortByteArray(TArray<uint8> & TargetArray,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330167)

Комментарий исходника

```
Sorts an array of bytes.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304315"></a>

## UKismetArrayLibrary::SortIntArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 315 · prototype

```
void UKismetArrayLibrary::SortIntArray(TArray<int32> & TargetArray,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330168)

Комментарий исходника

```
Sorts an array of integers.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304316"></a>

## UKismetArrayLibrary::SortInt64Array

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 325 · prototype

```
void UKismetArrayLibrary::SortInt64Array(TArray<int64> & TargetArray,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330169)

Комментарий исходника

```
Sorts an array of 64-bit integers.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304317"></a>

## UKismetArrayLibrary::SortFloatArray

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 335 · prototype

```
void UKismetArrayLibrary::SortFloatArray(TArray<double> & TargetArray,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330170)

Комментарий исходника

```
Sorts an array of doubles.

@param	TargetArray		The array to sort.
@param	bStableSort		If a stable sort should be used. This preserves the order of identical elements, but is slower.
@param	SortOrder		If the array should be sorted in ascending or descending order.
```

<a id="sym-1304318"></a>

## UKismetArrayLibrary::GenericArray_Add

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 338 · prototype

```
int32 UKismetArrayLibrary::GenericArray_Add(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330171)

Комментарий исходника

```
Native functions that will be called by the below custom thunk layers, which read off the property address, and call the appropriate native handler
```

<a id="sym-1304319"></a>

## UKismetArrayLibrary::GenericArray_AddUnique

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 339 · prototype

```
int32 UKismetArrayLibrary::GenericArray_AddUnique(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330172)

<a id="sym-1304320"></a>

## UKismetArrayLibrary::GenericArray_Shuffle

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 340 · prototype

```
void UKismetArrayLibrary::GenericArray_Shuffle(void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330178)

<a id="sym-1304321"></a>

## UKismetArrayLibrary::GenericArray_ShuffleFromStream

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 341 · prototype

```
void UKismetArrayLibrary::GenericArray_ShuffleFromStream(void * TargetArray,const FArrayProperty * ArrayProp,FRandomStream * RandomStream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330179)

<a id="sym-1304322"></a>

## UKismetArrayLibrary::GenericArray_Identical

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 342 · prototype

```
bool UKismetArrayLibrary::GenericArray_Identical(void * ArrayA,const FArrayProperty * ArrayAProp,void * ArrayB,const FArrayProperty * ArrayBProperty)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330173)

<a id="sym-1304323"></a>

## UKismetArrayLibrary::GenericArray_Append

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 343 · prototype

```
void UKismetArrayLibrary::GenericArray_Append(void * TargetArray,const FArrayProperty * TargetArrayProp,void * SourceArray,const FArrayProperty * SourceArrayProperty)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330174)

<a id="sym-1304324"></a>

## UKismetArrayLibrary::GenericArray_Insert

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 344 · prototype

```
void UKismetArrayLibrary::GenericArray_Insert(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem,int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330175)

<a id="sym-1304325"></a>

## UKismetArrayLibrary::GenericArray_Remove

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 345 · prototype

```
void UKismetArrayLibrary::GenericArray_Remove(void * TargetArray,const FArrayProperty * ArrayProp,int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330176)

<a id="sym-1304326"></a>

## UKismetArrayLibrary::GenericArray_RemoveItem

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 346 · prototype

```
bool UKismetArrayLibrary::GenericArray_RemoveItem(void * TargetArray,const FArrayProperty * ArrayProp,const void * Item)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330177)

<a id="sym-1304327"></a>

## UKismetArrayLibrary::GenericArray_Clear

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 347 · prototype

```
void UKismetArrayLibrary::GenericArray_Clear(void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330180)

<a id="sym-1304328"></a>

## UKismetArrayLibrary::GenericArray_Resize

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 348 · prototype

```
void UKismetArrayLibrary::GenericArray_Resize(void * TargetArray,const FArrayProperty * ArrayProp,int32 Size)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330181)

<a id="sym-1304329"></a>

## UKismetArrayLibrary::GenericArray_Reverse

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 349 · prototype

```
void UKismetArrayLibrary::GenericArray_Reverse(void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330182)

<a id="sym-1304330"></a>

## UKismetArrayLibrary::GenericArray_Length

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 350 · prototype

```
int32 UKismetArrayLibrary::GenericArray_Length(const void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330183)

<a id="sym-1304331"></a>

## UKismetArrayLibrary::GenericArray_IsEmpty

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 351 · prototype

```
bool UKismetArrayLibrary::GenericArray_IsEmpty(const void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330184)

<a id="sym-1304332"></a>

## UKismetArrayLibrary::GenericArray_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 352 · prototype

```
bool UKismetArrayLibrary::GenericArray_IsNotEmpty(const void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330185)

<a id="sym-1304333"></a>

## UKismetArrayLibrary::GenericArray_LastIndex

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 353 · prototype

```
int32 UKismetArrayLibrary::GenericArray_LastIndex(const void * TargetArray,const FArrayProperty * ArrayProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330186)

<a id="sym-1304334"></a>

## UKismetArrayLibrary::GenericArray_Get

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 354 · prototype

```
void UKismetArrayLibrary::GenericArray_Get(void * TargetArray,const FArrayProperty * ArrayProp,int32 Index,void * Item)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330187)

<a id="sym-1304335"></a>

## UKismetArrayLibrary::GenericArray_Set

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 355 · prototype

```
void UKismetArrayLibrary::GenericArray_Set(void * TargetArray,const FArrayProperty * ArrayProp,int32 Index,const void * NewItem,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330188)

<a id="sym-1304336"></a>

## UKismetArrayLibrary::GenericArray_Swap

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 356 · prototype

```
void UKismetArrayLibrary::GenericArray_Swap(const void * TargetArray,const FArrayProperty * ArrayProp,int32 First,int32 Second)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330189)

<a id="sym-1304337"></a>

## UKismetArrayLibrary::GenericArray_Find

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 357 · prototype

```
int32 UKismetArrayLibrary::GenericArray_Find(const void * TargetArray,const FArrayProperty * ArrayProperty,const void * ItemToFind)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330190)

<a id="sym-1304338"></a>

## UKismetArrayLibrary::GenericArray_SetArrayPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 358 · prototype

```
void UKismetArrayLibrary::GenericArray_SetArrayPropertyByName(UObject * OwnerObject,FName ArrayPropertyName,const void * SrcArrayAddr)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330191)

<a id="sym-1304339"></a>

## UKismetArrayLibrary::GenericArray_Random

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 359 · prototype

```
void UKismetArrayLibrary::GenericArray_Random(void * TargetArray,const FArrayProperty * ArrayProp,void * OutItem,int32 * OutIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330194)

<a id="sym-1304340"></a>

## UKismetArrayLibrary::GenericArray_RandomFromStream

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 360 · prototype

```
void UKismetArrayLibrary::GenericArray_RandomFromStream(void * TargetArray,const FArrayProperty * ArrayProp,FRandomStream * RandomStream,void * OutItem,int32 * OutIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330195)

<a id="sym-1304341"></a>

## UKismetArrayLibrary::GenericArray_IsValidIndex

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 361 · prototype

```
bool UKismetArrayLibrary::GenericArray_IsValidIndex(const void * TargetArray,const FArrayProperty * ArrayProp,int32 IndexToTest)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330192)

<a id="sym-1304342"></a>

## UKismetArrayLibrary::GenericArray_HandleBool

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 366 · prototype

```
void UKismetArrayLibrary::GenericArray_HandleBool(const FProperty * Property,void * ItemPtr)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330193)

<a id="sym-1304343"></a>

## UKismetArrayLibrary::GetLastIndex

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 373 · function

```
int32 UKismetArrayLibrary::GetLastIndex(const FScriptArrayHelper & ArrayHelper)
```

AST · строки 373–377

```
375 Объявляет — const int32 ArraySize = ArrayHelper.Num();
376 Возвращает (ArraySize > 0) ? ArraySize-1 : 0
```

<a id="sym-1304344"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 379 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Add)
```

AST · строки 379–406

```
381 Записывает в Stack.MostRecentProperty значение nullptr
382 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
383 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
384 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
385 Если (!ArrayProperty)
387   Записывает в Stack.bArrayContextFailed значение true
388   Завершает вызов без значения
392 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
393 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
394 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
395 Вызывает InnerProp->InitializeValue(StorageSpace)
397 Записывает в Stack.MostRecentPropertyAddress значение nullptr
398 Записывает в Stack.MostRecentPropertyContainer значение nullptr
399 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
401 Операция — P_FINISH
402 Операция — P_NATIVE_BEGIN
403 Записывает в *(int32*)RESULT_PARAM значение GenericArray_Add(ArrayAddr, ArrayProperty, StorageSpace)
404 Операция — P_NATIVE_END
405 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304345"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 408 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_AddUnique)
```

AST · строки 408–435

```
410 Записывает в Stack.MostRecentProperty значение nullptr
411 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
412 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
413 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
414 Если (!ArrayProperty)
416   Записывает в Stack.bArrayContextFailed значение true
417   Завершает вызов без значения
421 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
422 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
423 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
424 Вызывает InnerProp->InitializeValue(StorageSpace)
426 Записывает в Stack.MostRecentPropertyAddress значение nullptr
427 Записывает в Stack.MostRecentPropertyContainer значение nullptr
428 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
430 Операция — P_FINISH
431 Операция — P_NATIVE_BEGIN
432 Записывает в *(int32*)RESULT_PARAM значение GenericArray_AddUnique(ArrayAddr, ArrayProperty, StorageSpace)
433 Операция — P_NATIVE_END
434 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304346"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 437 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Shuffle)
```

AST · строки 437–453

```
439 Записывает в Stack.MostRecentProperty значение nullptr
440 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
441 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
442 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
443 Если (!ArrayProperty)
445   Записывает в Stack.bArrayContextFailed значение true
446   Завершает вызов без значения
449 Операция — P_FINISH
450 Операция — P_NATIVE_BEGIN
451 Вызывает GenericArray_Shuffle(ArrayAddr, ArrayProperty)
452 Операция — P_NATIVE_END
```

<a id="sym-1304347"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 455 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_ShuffleFromStream)
```

AST · строки 455–475

```
457 Записывает в Stack.MostRecentProperty значение nullptr
458 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
459 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
460 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
461 Если (!ArrayProperty)
463   Записывает в Stack.bArrayContextFailed значение true
464   Завершает вызов без значения
467 Записывает в Stack.MostRecentProperty значение nullptr
468 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
469 Объявляет — FRandomStream* RandomStream = (FRandomStream*)Stack.MostRecentPropertyAddress;
471 Операция — P_FINISH
472 Операция — P_NATIVE_BEGIN
473 Вызывает GenericArray_ShuffleFromStream(ArrayAddr, ArrayProperty, RandomStream)
474 Операция — P_NATIVE_END
```

<a id="sym-1304348"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 477 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Identical)
```

AST · строки 477–504

```
480 Записывает в Stack.MostRecentProperty значение nullptr
481 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
482 Объявляет — void* ArrayAAddr = Stack.MostRecentPropertyAddress;
483 Объявляет — FArrayProperty* ArrayAProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
484 Если (!ArrayAProperty)
486   Записывает в Stack.bArrayContextFailed значение true
487   Завершает вызов без значения
490 Записывает в Stack.MostRecentProperty значение nullptr
491 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
492 Объявляет — void* ArrayBAddr = Stack.MostRecentPropertyAddress;
493 Объявляет — FArrayProperty* ArrayBProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
494 Если (!ArrayBProperty)
496   Записывает в Stack.bArrayContextFailed значение true
497   Завершает вызов без значения
500 Операция — P_FINISH
501 Операция — P_NATIVE_BEGIN
502 Записывает в *(bool*)RESULT_PARAM значение GenericArray_Identical(ArrayAAddr, ArrayAProperty, ArrayBAddr, ArrayBProperty)
503 Операция — P_NATIVE_END
```

<a id="sym-1304349"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 506 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Append)
```

AST · строки 506–533

```
509 Записывает в Stack.MostRecentProperty значение nullptr
510 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
511 Объявляет — void* TargetArrayAddr = Stack.MostRecentPropertyAddress;
512 Объявляет — FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
513 Если (!TargetArrayProperty)
515   Записывает в Stack.bArrayContextFailed значение true
516   Завершает вызов без значения
519 Записывает в Stack.MostRecentProperty значение nullptr
520 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
521 Объявляет — void* SourceArrayAddr = Stack.MostRecentPropertyAddress;
522 Объявляет — FArrayProperty* SourceArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
523 Если (!SourceArrayProperty )
525   Записывает в Stack.bArrayContextFailed значение true
526   Завершает вызов без значения
529 Операция — P_FINISH
530 Операция — P_NATIVE_BEGIN
531 Вызывает GenericArray_Append(TargetArrayAddr, TargetArrayProperty, SourceArrayAddr, SourceArrayProperty)
532 Операция — P_NATIVE_END
```

<a id="sym-1304350"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 535 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Insert)
```

AST · строки 535–563

```
537 Записывает в Stack.MostRecentProperty значение nullptr
538 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
539 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
540 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
541 Если (!ArrayProperty)
543   Записывает в Stack.bArrayContextFailed значение true
544   Завершает вызов без значения
548 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
549 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
550 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
551 Вызывает InnerProp->InitializeValue(StorageSpace)
553 Записывает в Stack.MostRecentPropertyAddress значение nullptr
554 Записывает в Stack.MostRecentPropertyContainer значение nullptr
555 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
557 Вызывает P_GET_PROPERTY(FIntProperty, Index)
558 Операция — P_FINISH
559 Операция — P_NATIVE_BEGIN
560 Вызывает GenericArray_Insert(ArrayAddr, ArrayProperty, StorageSpace, Index)
561 Операция — P_NATIVE_END
562 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304351"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 565 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Remove)
```

AST · строки 565–582

```
567 Записывает в Stack.MostRecentProperty значение nullptr
568 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
569 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
570 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
571 Если (!ArrayProperty)
573   Записывает в Stack.bArrayContextFailed значение true
574   Завершает вызов без значения
577 Вызывает P_GET_PROPERTY(FIntProperty, Index)
578 Операция — P_FINISH
579 Операция — P_NATIVE_BEGIN
580 Вызывает GenericArray_Remove(ArrayAddr, ArrayProperty, Index)
581 Операция — P_NATIVE_END
```

<a id="sym-1304352"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 584 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_RemoveItem)
```

AST · строки 584–615

```
586 Записывает в Stack.MostRecentProperty значение nullptr
587 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
588 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
589 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
590 Если (!ArrayProperty)
592   Записывает в Stack.bArrayContextFailed значение true
593   Завершает вызов без значения
596 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
597 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
598 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
599 Вызывает InnerProp->InitializeValue(StorageSpace)
601 Записывает в Stack.MostRecentPropertyAddress значение nullptr
602 Записывает в Stack.MostRecentPropertyContainer значение nullptr
603 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
604 Объявляет — void* ItemPtr = StorageSpace;
606 Операция — P_FINISH
609 Вызывает GenericArray_HandleBool(InnerProp, ItemPtr)
610 Операция — P_NATIVE_BEGIN
611 Записывает в *(bool*)RESULT_PARAM значение GenericArray_RemoveItem(ArrayAddr, ArrayProperty, ItemPtr)
612 Операция — P_NATIVE_END
614 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304353"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 617 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Clear)
```

AST · строки 617–632

```
619 Записывает в Stack.MostRecentProperty значение nullptr
620 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
621 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
622 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
623 Если (!ArrayProperty)
625   Записывает в Stack.bArrayContextFailed значение true
626   Завершает вызов без значения
628 Операция — P_FINISH
629 Операция — P_NATIVE_BEGIN
630 Вызывает GenericArray_Clear(ArrayAddr, ArrayProperty)
631 Операция — P_NATIVE_END
```

<a id="sym-1304354"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 634 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Resize)
```

AST · строки 634–650

```
636 Записывает в Stack.MostRecentProperty значение nullptr
637 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
638 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
639 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
640 Если (!ArrayProperty)
642   Записывает в Stack.bArrayContextFailed значение true
643   Завершает вызов без значения
645 Вызывает P_GET_PROPERTY(FIntProperty, Size)
646 Операция — P_FINISH
647 Операция — P_NATIVE_BEGIN
648 Вызывает GenericArray_Resize(ArrayAddr, ArrayProperty, Size)
649 Операция — P_NATIVE_END
```

<a id="sym-1304355"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 652 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Reverse)
```

AST · строки 652–667

```
654 Записывает в Stack.MostRecentProperty значение nullptr
655 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
656 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
657 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
658 Если (!ArrayProperty)
660   Записывает в Stack.bArrayContextFailed значение true
661   Завершает вызов без значения
663 Операция — P_FINISH
664 Операция — P_NATIVE_BEGIN
665 Вызывает GenericArray_Reverse(ArrayAddr, ArrayProperty)
666 Операция — P_NATIVE_END
```

<a id="sym-1304356"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 669 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Length)
```

AST · строки 669–684

```
671 Записывает в Stack.MostRecentProperty значение nullptr
672 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
673 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
674 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
675 Если (!ArrayProperty)
677   Записывает в Stack.bArrayContextFailed значение true
678   Завершает вызов без значения
680 Операция — P_FINISH
681 Операция — P_NATIVE_BEGIN
682 Записывает в *(int32*)RESULT_PARAM значение GenericArray_Length(ArrayAddr, ArrayProperty)
683 Операция — P_NATIVE_END
```

<a id="sym-1304357"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 686 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_IsEmpty)
```

AST · строки 686–701

```
688 Записывает в Stack.MostRecentProperty значение nullptr
689 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
690 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
691 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
692 Если (!ArrayProperty)
694   Записывает в Stack.bArrayContextFailed значение true
695   Завершает вызов без значения
697 Операция — P_FINISH
698 Операция — P_NATIVE_BEGIN
699 Записывает в *(bool*)RESULT_PARAM значение GenericArray_IsEmpty(ArrayAddr, ArrayProperty)
700 Операция — P_NATIVE_END
```

<a id="sym-1304358"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 703 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_IsNotEmpty)
```

AST · строки 703–718

```
705 Записывает в Stack.MostRecentProperty значение nullptr
706 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
707 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
708 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
709 Если (!ArrayProperty)
711   Записывает в Stack.bArrayContextFailed значение true
712   Завершает вызов без значения
714 Операция — P_FINISH
715 Операция — P_NATIVE_BEGIN
716 Записывает в *(bool*)RESULT_PARAM значение GenericArray_IsNotEmpty(ArrayAddr, ArrayProperty)
717 Операция — P_NATIVE_END
```

<a id="sym-1304359"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 720 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_LastIndex)
```

AST · строки 720–735

```
722 Записывает в Stack.MostRecentProperty значение nullptr
723 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
724 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
725 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
726 Если (!ArrayProperty)
728   Записывает в Stack.bArrayContextFailed значение true
729   Завершает вызов без значения
731 Операция — P_FINISH
732 Операция — P_NATIVE_BEGIN
733 Записывает в *(int32*)RESULT_PARAM значение GenericArray_LastIndex(ArrayAddr, ArrayProperty)
734 Операция — P_NATIVE_END
```

<a id="sym-1304360"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 737 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Get)
```

AST · строки 737–778

```
739 Записывает в Stack.MostRecentProperty значение nullptr
740 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
741 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
742 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
743 Если (!ArrayProperty)
745   Записывает в Stack.bArrayContextFailed значение true
746   Завершает вызов без значения
748 Вызывает P_GET_PROPERTY(FIntProperty, Index)
751 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
752 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
753 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
754 Вызывает InnerProp->InitializeValue(StorageSpace)
756 Записывает в Stack.MostRecentPropertyAddress значение nullptr
757 Записывает в Stack.MostRecentPropertyContainer значение nullptr
758 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
759 Объявляет — const FFieldClass* InnerPropClass = InnerProp->GetClass();
760 Объявляет — const FFieldClass* MostRecentPropClass = Stack.MostRecentProperty->GetClass();
761 Объявляет — void* ItemPtr;
763 Если (Stack.MostRecentPropertyAddress != NULL && (PropertySize == Stack.MostRecentProperty->GetElementSize()*Stack.MostRecentProperty->ArrayDim) && (MostRecentPropClass->IsChildOf(InnerPropClass) || InnerPropClass->IsChildOf(MostRecentPropClass)))
766   Записывает в ItemPtr значение Stack.MostRecentPropertyAddress
768 Иначе
770   Записывает в ItemPtr значение StorageSpace
773 Операция — P_FINISH
774 Операция — P_NATIVE_BEGIN
775 Вызывает GenericArray_Get(ArrayAddr, ArrayProperty, Index, ItemPtr)
776 Операция — P_NATIVE_END
777 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304361"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 780 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Set)
```

AST · строки 780–811

```
782 Записывает в Stack.MostRecentProperty значение nullptr
783 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
784 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
785 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
786 Если (!ArrayProperty)
788   Записывает в Stack.bArrayContextFailed значение true
789   Завершает вызов без значения
791 Вызывает P_GET_PROPERTY(FIntProperty, Index)
794 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
795 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
796 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
797 Вызывает InnerProp->InitializeValue(StorageSpace)
799 Записывает в Stack.MostRecentPropertyAddress значение nullptr
800 Записывает в Stack.MostRecentPropertyContainer значение nullptr
801 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
803 Вызывает P_GET_UBOOL(bSizeToFit)
805 Операция — P_FINISH
807 Операция — P_NATIVE_BEGIN
808 Вызывает GenericArray_Set(ArrayAddr, ArrayProperty, Index, StorageSpace, bSizeToFit)
809 Операция — P_NATIVE_END
810 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304362"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 814 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Swap)
```

AST · строки 814–833

```
816 Записывает в Stack.MostRecentProperty значение nullptr
817 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
818 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
819 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
820 Если (!ArrayProperty)
822   Записывает в Stack.bArrayContextFailed значение true
823   Завершает вызов без значения
826 Вызывает P_GET_PROPERTY(FIntProperty, First)
827 Вызывает P_GET_PROPERTY(FIntProperty, Second)
829 Операция — P_FINISH
830 Операция — P_NATIVE_BEGIN
831 Вызывает GenericArray_Swap(ArrayAddr, ArrayProperty, First, Second)
832 Операция — P_NATIVE_END
```

<a id="sym-1304363"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 835 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Find)
```

AST · строки 835–868

```
837 Записывает в Stack.MostRecentProperty значение nullptr
838 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
839 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
840 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
841 Если (!ArrayProperty)
843   Записывает в Stack.bArrayContextFailed значение true
844   Завершает вызов без значения
847 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
848 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
849 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
850 Вызывает InnerProp->InitializeValue(StorageSpace)
852 Записывает в Stack.MostRecentPropertyAddress значение nullptr
853 Записывает в Stack.MostRecentPropertyContainer значение nullptr
854 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
855 Объявляет — void* ItemToFindPtr = StorageSpace;
857 Операция — P_FINISH
860 Вызывает GenericArray_HandleBool(InnerProp, ItemToFindPtr)
862 Операция — P_NATIVE_BEGIN
864 Записывает в *(int32*)RESULT_PARAM значение GenericArray_Find(ArrayAddr, ArrayProperty, ItemToFindPtr)
865 Операция — P_NATIVE_END
867 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304364"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 870 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Contains)
```

AST · строки 870–903

```
872 Записывает в Stack.MostRecentProperty значение nullptr
873 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
874 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
875 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
876 Если (!ArrayProperty)
878   Записывает в Stack.bArrayContextFailed значение true
879   Завершает вызов без значения
882 Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
883 Объявляет — const int32 PropertySize = InnerProp->GetElementSize() * InnerProp->ArrayDim;
884 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
885 Вызывает InnerProp->InitializeValue(StorageSpace)
887 Записывает в Stack.MostRecentPropertyAddress значение nullptr
888 Записывает в Stack.MostRecentPropertyContainer значение nullptr
889 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
890 Объявляет — void* ItemToFindPtr = StorageSpace;
892 Операция — P_FINISH
895 Вызывает GenericArray_HandleBool(InnerProp, ItemToFindPtr)
898 Операция — P_NATIVE_BEGIN
899 Записывает в *(bool*)RESULT_PARAM значение GenericArray_Find(ArrayAddr, ArrayProperty, ItemToFindPtr) >= 0
900 Операция — P_NATIVE_END
902 Вызывает InnerProp->DestroyValue(StorageSpace)
```

<a id="sym-1304365"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 905 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execSetArrayPropertyByName)
```

AST · строки 905–925

```
907 Вызывает P_GET_OBJECT(UObject, OwnerObject)
908 Вызывает P_GET_PROPERTY(FNameProperty, ArrayPropertyName)
910 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
911 Объявляет — void* SrcArrayAddr = Stack.MostRecentPropertyAddress;
912 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
913 Если (!ArrayProperty)
915   Записывает в Stack.bArrayContextFailed значение true
916   Завершает вызов без значения
919 Операция — P_FINISH
921 Операция — P_NATIVE_BEGIN
922 Вызывает MARK_PROPERTY_DIRTY(Stack.Object, Stack.MostRecentProperty)
923 Вызывает GenericArray_SetArrayPropertyByName(OwnerObject, ArrayPropertyName, SrcArrayAddr)
924 Операция — P_NATIVE_END
```

<a id="sym-1304366"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 927 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_IsValidIndex)
```

AST · строки 927–946

```
929 Записывает в Stack.MostRecentProperty значение nullptr
930 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
931 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
932 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
933 Если (!ArrayProperty)
935   Записывает в Stack.bArrayContextFailed значение true
936   Завершает вызов без значения
939 Вызывает P_GET_PROPERTY(FIntProperty, IndexToTest)
941 Операция — P_FINISH
943 Операция — P_NATIVE_BEGIN
944 Записывает в *(bool*)RESULT_PARAM значение GenericArray_IsValidIndex(ArrayAddr, ArrayProperty, IndexToTest)
945 Операция — P_NATIVE_END
```

<a id="sym-1304367"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 948 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_Random)
```

AST · строки 948–972

```
950 Записывает в Stack.MostRecentProperty значение nullptr
951 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
952 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
953 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
954 Если (!ArrayProperty)
956   Записывает в Stack.bArrayContextFailed значение true
957   Завершает вызов без значения
960 Записывает в Stack.MostRecentProperty значение nullptr
961 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
962 Объявляет — void* Result = Stack.MostRecentPropertyAddress;
964 Записывает в Stack.MostRecentProperty значение nullptr
965 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
966 Объявляет — int32* OutIndex = (int32*)Stack.MostRecentPropertyAddress;
968 Операция — P_FINISH
969 Операция — P_NATIVE_BEGIN
970 Вызывает GenericArray_Random(ArrayAddr, ArrayProperty, Result, OutIndex)
971 Операция — P_NATIVE_END
```

<a id="sym-1304368"></a>

## UKismetArrayLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetArrayLibrary.h, строка 974 · function

```
UKismetArrayLibrary::DECLARE_FUNCTION(execArray_RandomFromStream)
```

AST · строки 974–1002

```
976 Записывает в Stack.MostRecentProperty значение nullptr
977 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
978 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
979 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
980 Если (!ArrayProperty)
982   Записывает в Stack.bArrayContextFailed значение true
983   Завершает вызов без значения
986 Записывает в Stack.MostRecentProperty значение nullptr
987 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
988 Объявляет — FRandomStream* RandomStream = (FRandomStream*)Stack.MostRecentPropertyAddress;
990 Записывает в Stack.MostRecentProperty значение nullptr
991 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
992 Объявляет — void* Result = Stack.MostRecentPropertyAddress;
994 Записывает в Stack.MostRecentProperty значение nullptr
995 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
996 Объявляет — int32* OutIndex = (int32*)Stack.MostRecentPropertyAddress;
998 Операция — P_FINISH
999 Операция — P_NATIVE_BEGIN
1000 Вызывает GenericArray_RandomFromStream(ArrayAddr, ArrayProperty, RandomStream, Result, OutIndex)
1001 Операция — P_NATIVE_END
```

<a id="sym-1304369"></a>

## UKismetGuidLibrary::EqualEqual_GuidGuid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 20 · prototype

```
bool UKismetGuidLibrary::EqualEqual_GuidGuid(const FGuid & A,const FGuid & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330217)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1304370"></a>

## UKismetGuidLibrary::NotEqual_GuidGuid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 24 · prototype

```
bool UKismetGuidLibrary::NotEqual_GuidGuid(const FGuid & A,const FGuid & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330218)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1304371"></a>

## UKismetGuidLibrary::IsValid_Guid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 28 · prototype

```
bool UKismetGuidLibrary::IsValid_Guid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330219)

Комментарий исходника

```
Checks whether the given GUID is valid
```

<a id="sym-1304372"></a>

## UKismetGuidLibrary::Invalidate_Guid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 32 · prototype

```
void UKismetGuidLibrary::Invalidate_Guid(FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330220)

Комментарий исходника

```
Invalidates the given GUID
```

<a id="sym-1304373"></a>

## UKismetGuidLibrary::NewGuid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 36 · prototype

```
FGuid UKismetGuidLibrary::NewGuid()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330221)

Комментарий исходника

```
Returns a new unique GUID
```

<a id="sym-1304374"></a>

## UKismetGuidLibrary::Conv_GuidToString

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 40 · prototype

```
FString UKismetGuidLibrary::Conv_GuidToString(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330216)

Комментарий исходника

```
Converts a GUID value to a string, in the form 'A-B-C-D'
```

<a id="sym-1304375"></a>

## UKismetGuidLibrary::Parse_StringToGuid

Source/Runtime/Engine/Classes/Kismet/KismetGuidLibrary.h, строка 44 · prototype

```
void UKismetGuidLibrary::Parse_StringToGuid(const FString & GuidString,FGuid & OutGuid,bool & Success)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330222)

Комментарий исходника

```
Converts a String of format EGuidFormats to a Guid. Returns Guid OutGuid, Returns bool Success
```

<a id="sym-1304376"></a>

## FSlateModifierKeysState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 33 · prototype

```
FSlateModifierKeysState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1304377"></a>

## FSlateModifierKeysState::FSlateModifierKeysState

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 38 · function

```
FSlateModifierKeysState::FSlateModifierKeysState()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1304378"></a>

## FSlateModifierKeysState::FSlateModifierKeysState

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 39 · prototype

```
FSlateModifierKeysState::FSlateModifierKeysState(const FModifierKeysState & InModifierKeysState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330223)

<a id="sym-1304379"></a>

## UKismetInputLibrary::CalibrateTilt

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 49 · prototype

```
void UKismetInputLibrary::CalibrateTilt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330225)

Комментарий исходника

```
Calibrate the tilt for the input device
```

<a id="sym-1304380"></a>

## UKismetInputLibrary::EqualEqual_KeyKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 58 · prototype

```
bool UKismetInputLibrary::EqualEqual_KeyKey(FKey A,FKey B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330226)

Комментарий исходника

```
Test if the input key are equal (A == B)
@param A - The key to compare against
@param B - The key to compare
Returns true if the key are equal, false otherwise
```

<a id="sym-1304381"></a>

## UKismetInputLibrary::EqualEqual_InputChordInputChord

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 67 · prototype

```
bool UKismetInputLibrary::EqualEqual_InputChordInputChord(FInputChord A,FInputChord B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330227)

Комментарий исходника

```
Test if the input chords are equal (A == B)
@param A - The chord to compare against
@param B - The chord to compare
Returns true if the chords are equal, false otherwise
```

<a id="sym-1304382"></a>

## UKismetInputLibrary::Key_IsModifierKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 73 · prototype

```
bool UKismetInputLibrary::Key_IsModifierKey(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330228)

Комментарий исходника

```
Returns true if the key is a modifier key: Ctrl, Command, Alt, Shift
```

<a id="sym-1304383"></a>

## UKismetInputLibrary::Key_IsGamepadKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 79 · prototype

```
bool UKismetInputLibrary::Key_IsGamepadKey(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330229)

Комментарий исходника

```
Returns true if the key is a gamepad button
```

<a id="sym-1304384"></a>

## UKismetInputLibrary::Key_IsMouseButton

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 85 · prototype

```
bool UKismetInputLibrary::Key_IsMouseButton(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330230)

Комментарий исходника

```
Returns true if the key is a mouse button
```

<a id="sym-1304385"></a>

## UKismetInputLibrary::Key_IsKeyboardKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 91 · prototype

```
bool UKismetInputLibrary::Key_IsKeyboardKey(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330231)

Комментарий исходника

```
Returns true if the key is a keyboard button
```

<a id="sym-1304386"></a>

## UKismetInputLibrary::Key_IsAxis1D

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 97 · prototype

```
bool UKismetInputLibrary::Key_IsAxis1D(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330232)

Комментарий исходника

```
Returns true if the key is a 1D (float) axis
```

<a id="sym-1304387"></a>

## UKismetInputLibrary::Key_IsAxis2D

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 103 · prototype

```
bool UKismetInputLibrary::Key_IsAxis2D(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330233)

Комментарий исходника

```
Returns true if the key is a 2D (vector) axis
```

<a id="sym-1304388"></a>

## UKismetInputLibrary::Key_IsAxis3D

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 109 · prototype

```
bool UKismetInputLibrary::Key_IsAxis3D(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330234)

Комментарий исходника

```
Returns true if the key is a 3D (vector) axis
```

<a id="sym-1304389"></a>

## UKismetInputLibrary::Key_IsButtonAxis

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 115 · prototype

```
bool UKismetInputLibrary::Key_IsButtonAxis(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330235)

Комментарий исходника

```
Returns true if the key is a 1D axis emulating a digital button press.
```

<a id="sym-1304390"></a>

## UKismetInputLibrary::Key_IsAnalog

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 121 · prototype

```
bool UKismetInputLibrary::Key_IsAnalog(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330236)

Комментарий исходника

```
Returns true if the key is an analog axis
```

<a id="sym-1304391"></a>

## UKismetInputLibrary::Key_IsDigital

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 127 · prototype

```
bool UKismetInputLibrary::Key_IsDigital(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330237)

Комментарий исходника

```
Returns true if the key is a digital button press
```

<a id="sym-1304392"></a>

## UKismetInputLibrary::Key_IsValid

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 133 · prototype

```
bool UKismetInputLibrary::Key_IsValid(const FKey & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330238)

Комментарий исходника

```
Returns true if this is a valid key.
```

<a id="sym-1304393"></a>

## UKismetInputLibrary::Key_GetNavigationAction

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 136 · prototype

```
EUINavigationAction UKismetInputLibrary::Key_GetNavigationAction(const FKey & InKey)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330239)

<a id="sym-1304394"></a>

## UKismetInputLibrary::Key_GetNavigationActionFromKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 140 · prototype

```
EUINavigationAction UKismetInputLibrary::Key_GetNavigationActionFromKey(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330240)

Комментарий исходника

```
Returns the navigation action corresponding to this key, or Invalid if not found
```

<a id="sym-1304395"></a>

## UKismetInputLibrary::Key_GetNavigationDirectionFromKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 144 · prototype

```
EUINavigation UKismetInputLibrary::Key_GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330241)

Комментарий исходника

```
Returns the navigation action corresponding to this key, or Invalid if not found
```

<a id="sym-1304396"></a>

## UKismetInputLibrary::Key_GetNavigationDirectionFromAnalog

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 148 · prototype

```
EUINavigation UKismetInputLibrary::Key_GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330242)

Комментарий исходника

```
Returns the navigation action corresponding to this key, or Invalid if not found
```

<a id="sym-1304397"></a>

## UKismetInputLibrary::Key_GetDisplayName

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 154 · prototype

```
FText UKismetInputLibrary::Key_GetDisplayName(const FKey & Key,bool bLongDisplayName=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330243)

Комментарий исходника

```
Returns the display name of the key.
```

<a id="sym-1304398"></a>

## UKismetInputLibrary::InputEvent_IsRepeat

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 160 · prototype

```
bool UKismetInputLibrary::InputEvent_IsRepeat(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330244)

Комментарий исходника

```
Returns whether or not this character is an auto-repeated keystroke
```

<a id="sym-1304399"></a>

## UKismetInputLibrary::InputEvent_IsShiftDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 166 · prototype

```
bool UKismetInputLibrary::InputEvent_IsShiftDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330245)

Комментарий исходника

```
Returns true if either shift key was down when this event occurred
```

<a id="sym-1304400"></a>

## UKismetInputLibrary::InputEvent_IsLeftShiftDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 172 · prototype

```
bool UKismetInputLibrary::InputEvent_IsLeftShiftDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330246)

Комментарий исходника

```
Returns true if left shift key was down when this event occurred
```

<a id="sym-1304401"></a>

## UKismetInputLibrary::InputEvent_IsRightShiftDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 178 · prototype

```
bool UKismetInputLibrary::InputEvent_IsRightShiftDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330247)

Комментарий исходника

```
Returns true if right shift key was down when this event occurred
```

<a id="sym-1304402"></a>

## UKismetInputLibrary::InputEvent_IsControlDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 184 · prototype

```
bool UKismetInputLibrary::InputEvent_IsControlDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330248)

Комментарий исходника

```
Returns true if either control key was down when this event occurred
```

<a id="sym-1304403"></a>

## UKismetInputLibrary::InputEvent_IsLeftControlDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 190 · prototype

```
bool UKismetInputLibrary::InputEvent_IsLeftControlDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330249)

Комментарий исходника

```
Returns true if left control key was down when this event occurred
```

<a id="sym-1304404"></a>

## UKismetInputLibrary::InputEvent_IsRightControlDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 196 · prototype

```
bool UKismetInputLibrary::InputEvent_IsRightControlDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330250)

Комментарий исходника

```
Returns true if left control key was down when this event occurred
```

<a id="sym-1304405"></a>

## UKismetInputLibrary::InputEvent_IsAltDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 202 · prototype

```
bool UKismetInputLibrary::InputEvent_IsAltDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330251)

Комментарий исходника

```
Returns true if either alt key was down when this event occurred
```

<a id="sym-1304406"></a>

## UKismetInputLibrary::InputEvent_IsLeftAltDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 208 · prototype

```
bool UKismetInputLibrary::InputEvent_IsLeftAltDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330252)

Комментарий исходника

```
Returns true if left alt key was down when this event occurred
```

<a id="sym-1304407"></a>

## UKismetInputLibrary::InputEvent_IsRightAltDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 214 · prototype

```
bool UKismetInputLibrary::InputEvent_IsRightAltDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330253)

Комментарий исходника

```
Returns true if right alt key was down when this event occurred
```

<a id="sym-1304408"></a>

## UKismetInputLibrary::InputEvent_IsCommandDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 220 · prototype

```
bool UKismetInputLibrary::InputEvent_IsCommandDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330254)

Комментарий исходника

```
Returns true if either command key was down when this event occurred
```

<a id="sym-1304409"></a>

## UKismetInputLibrary::InputEvent_IsLeftCommandDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 226 · prototype

```
bool UKismetInputLibrary::InputEvent_IsLeftCommandDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330255)

Комментарий исходника

```
Returns true if left command key was down when this event occurred
```

<a id="sym-1304410"></a>

## UKismetInputLibrary::InputEvent_IsRightCommandDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 232 · prototype

```
bool UKismetInputLibrary::InputEvent_IsRightCommandDown(const FInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330256)

Комментарий исходника

```
Returns true if right command key was down when this event occurred
```

<a id="sym-1304411"></a>

## UKismetInputLibrary::ModifierKeysState_IsShiftDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 238 · prototype

```
bool UKismetInputLibrary::ModifierKeysState_IsShiftDown(const FSlateModifierKeysState & KeysState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330257)

Комментарий исходника

```
Returns true if either shift key was down when the key state was captured
```

<a id="sym-1304412"></a>

## UKismetInputLibrary::ModifierKeysState_IsControlDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 244 · prototype

```
bool UKismetInputLibrary::ModifierKeysState_IsControlDown(const FSlateModifierKeysState & KeysState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330258)

Комментарий исходника

```
Returns true if either control key was down when the key state was captured
```

<a id="sym-1304413"></a>

## UKismetInputLibrary::ModifierKeysState_IsAltDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 250 · prototype

```
bool UKismetInputLibrary::ModifierKeysState_IsAltDown(const FSlateModifierKeysState & KeysState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330259)

Комментарий исходника

```
Returns true if either alt key was down when the key state was captured
```

<a id="sym-1304414"></a>

## UKismetInputLibrary::ModifierKeysState_IsCommandDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 256 · prototype

```
bool UKismetInputLibrary::ModifierKeysState_IsCommandDown(const FSlateModifierKeysState & KeysState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330260)

Комментарий исходника

```
Returns true if either command key was down when the key state was captured
```

<a id="sym-1304415"></a>

## UKismetInputLibrary::GetModifierKeysState

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 260 · prototype

```
FSlateModifierKeysState UKismetInputLibrary::GetModifierKeysState()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330261)

Комментарий исходника

```
Returns a snapshot of the cached modifier-keys state for the application.
```

<a id="sym-1304416"></a>

## UKismetInputLibrary::InputChord_GetDisplayName

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 264 · prototype

```
FText UKismetInputLibrary::InputChord_GetDisplayName(const FInputChord & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330262)

Комментарий исходника

```
@return The display name of the input chord
```

<a id="sym-1304417"></a>

## UKismetInputLibrary::GetKey

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 272 · prototype

```
FKey UKismetInputLibrary::GetKey(const FKeyEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330263)

Комментарий исходника

```
Returns the key for this event.

@return  Key name
```

<a id="sym-1304418"></a>

## UKismetInputLibrary::GetUserIndex

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 275 · prototype

```
int32 UKismetInputLibrary::GetUserIndex(const FKeyEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330264)

<a id="sym-1304419"></a>

## UKismetInputLibrary::GetAnalogValue

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 278 · prototype

```
float UKismetInputLibrary::GetAnalogValue(const FAnalogInputEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330265)

<a id="sym-1304420"></a>

## UKismetInputLibrary::PointerEvent_GetScreenSpacePosition

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 282 · prototype

```
FVector2D UKismetInputLibrary::PointerEvent_GetScreenSpacePosition(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330266)

Комментарий исходника

```
Returns The position of the cursor in screen space
```

<a id="sym-1304421"></a>

## UKismetInputLibrary::PointerEvent_GetLastScreenSpacePosition

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 286 · prototype

```
FVector2D UKismetInputLibrary::PointerEvent_GetLastScreenSpacePosition(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330267)

Комментарий исходника

```
Returns the position of the cursor in screen space last time we handled an input event
```

<a id="sym-1304422"></a>

## UKismetInputLibrary::PointerEvent_GetCursorDelta

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 290 · prototype

```
FVector2D UKismetInputLibrary::PointerEvent_GetCursorDelta(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330268)

Комментарий исходника

```
Returns the distance the mouse traveled since the last event was handled.
```

<a id="sym-1304423"></a>

## UKismetInputLibrary::PointerEvent_IsMouseButtonDown

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 294 · prototype

```
bool UKismetInputLibrary::PointerEvent_IsMouseButtonDown(const FPointerEvent & Input,FKey MouseButton)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330269)

Комментарий исходника

```
Mouse buttons that are currently pressed
```

<a id="sym-1304424"></a>

## UKismetInputLibrary::PointerEvent_GetEffectingButton

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 298 · prototype

```
FKey UKismetInputLibrary::PointerEvent_GetEffectingButton(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330270)

Комментарий исходника

```
Mouse button that caused this event to be raised (possibly FKey::Invalid)
```

<a id="sym-1304425"></a>

## UKismetInputLibrary::PointerEvent_GetWheelDelta

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 302 · prototype

```
float UKismetInputLibrary::PointerEvent_GetWheelDelta(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330271)

Комментарий исходника

```
How much did the mouse wheel turn since the last mouse event
```

<a id="sym-1304426"></a>

## UKismetInputLibrary::PointerEvent_GetUserIndex

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 306 · prototype

```
int32 UKismetInputLibrary::PointerEvent_GetUserIndex(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330272)

Комментарий исходника

```
Returns the index of the user that caused the event
```

<a id="sym-1304427"></a>

## UKismetInputLibrary::PointerEvent_GetPointerIndex

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 310 · prototype

```
int32 UKismetInputLibrary::PointerEvent_GetPointerIndex(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330273)

Комментарий исходника

```
Returns the unique identifier of the pointer (e.g., finger index)
```

<a id="sym-1304428"></a>

## UKismetInputLibrary::PointerEvent_GetTouchpadIndex

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 315 · prototype

```
int32 UKismetInputLibrary::PointerEvent_GetTouchpadIndex(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330274)

Комментарий исходника

```
Returns the index of the touch pad that generated this event (for platforms with multiple touch pads per user)
```

<a id="sym-1304429"></a>

## UKismetInputLibrary::PointerEvent_IsTouchEvent

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 319 · prototype

```
bool UKismetInputLibrary::PointerEvent_IsTouchEvent(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330275)

Комментарий исходника

```
Returns true if this event a result from a touch (as opposed to a mouse)
```

<a id="sym-1304430"></a>

## UKismetInputLibrary::PointerEvent_GetGestureType

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 323 · prototype

```
ESlateGesture UKismetInputLibrary::PointerEvent_GetGestureType(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330276)

Комментарий исходника

```
Returns the type of touch gesture
```

<a id="sym-1304431"></a>

## UKismetInputLibrary::PointerEvent_GetGestureDelta

Source/Runtime/Engine/Classes/Kismet/KismetInputLibrary.h, строка 327 · prototype

```
FVector2D UKismetInputLibrary::PointerEvent_GetGestureDelta(const FPointerEvent & Input)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330277)

Комментарий исходника

```
Returns the change in gesture value since the last gesture event of the same type.
```

<a id="sym-1304432"></a>

## UKismetInternationalizationLibrary::SetCurrentCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 28 · prototype

```
bool UKismetInternationalizationLibrary::SetCurrentCulture(const FString & Culture,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330278)

Комментарий исходника

```
Set the current culture.
@note This function is a sledgehammer, and will set both the language and locale, as well as clear out any asset group cultures that may be set.
@param Culture The culture to set, as an IETF language tag (eg, "zh-Hans-CN").
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
@return True if the culture was set, false otherwise.
```

<a id="sym-1304433"></a>

## UKismetInternationalizationLibrary::GetCurrentCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 39 · prototype

```
FString UKismetInternationalizationLibrary::GetCurrentCulture()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330279)

Комментарий исходника

```
Get the current culture as an IETF language tag:
 - A two-letter ISO 639-1 language code (eg, "zh").
 - An optional four-letter ISO 15924 script code (eg, "Hans").
 - An optional two-letter ISO 3166-1 country code (eg, "CN").
@note This function exists for legacy API parity with SetCurrentCulture and is equivalent to GetCurrentLanguage.
@return The culture as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304434"></a>

## UKismetInternationalizationLibrary::SetCurrentLanguage

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 49 · prototype

```
bool UKismetInternationalizationLibrary::SetCurrentLanguage(const FString & Culture,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330280)

Комментарий исходника

```
Set *only* the current language (for localization).
@note Unless you're doing something advanced, you likely want SetCurrentLanguageAndLocale or SetCurrentCulture instead.
@param Culture The language to set, as an IETF language tag (eg, "zh-Hans-CN").
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
@return True if the language was set, false otherwise.
```

<a id="sym-1304435"></a>

## UKismetInternationalizationLibrary::GetCurrentLanguage

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 59 · prototype

```
FString UKismetInternationalizationLibrary::GetCurrentLanguage()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330281)

Комментарий исходника

```
Get the current language (for localization) as an IETF language tag:
 - A two-letter ISO 639-1 language code (eg, "zh").
 - An optional four-letter ISO 15924 script code (eg, "Hans").
 - An optional two-letter ISO 3166-1 country code (eg, "CN").
@return The language as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304436"></a>

## UKismetInternationalizationLibrary::SetCurrentLocale

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 69 · prototype

```
bool UKismetInternationalizationLibrary::SetCurrentLocale(const FString & Culture,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330282)

Комментарий исходника

```
Set *only* the current locale (for internationalization).
@note Unless you're doing something advanced, you likely want SetCurrentLanguageAndLocale or SetCurrentCulture instead.
@param Culture The locale to set, as an IETF language tag (eg, "zh-Hans-CN").
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
@return True if the locale was set, false otherwise.
```

<a id="sym-1304437"></a>

## UKismetInternationalizationLibrary::GetCurrentLocale

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 79 · prototype

```
FString UKismetInternationalizationLibrary::GetCurrentLocale()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330283)

Комментарий исходника

```
Get the current locale (for internationalization) as an IETF language tag:
 - A two-letter ISO 639-1 language code (eg, "zh").
 - An optional four-letter ISO 15924 script code (eg, "Hans").
 - An optional two-letter ISO 3166-1 country code (eg, "CN").
@return The locale as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304438"></a>

## UKismetInternationalizationLibrary::SetCurrentLanguageAndLocale

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 88 · prototype

```
bool UKismetInternationalizationLibrary::SetCurrentLanguageAndLocale(const FString & Culture,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330284)

Комментарий исходника

```
Set the current language (for localization) and locale (for internationalization).
@param Culture The language and locale to set, as an IETF language tag (eg, "zh-Hans-CN").
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
@return True if the language and locale were set, false otherwise.
```

<a id="sym-1304439"></a>

## UKismetInternationalizationLibrary::SetCurrentAssetGroupCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 98 · prototype

```
bool UKismetInternationalizationLibrary::SetCurrentAssetGroupCulture(const FName AssetGroup,const FString & Culture,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330285)

Комментарий исходника

```
Set the given asset group category culture from an IETF language tag (eg, "zh-Hans-CN").
@param AssetGroup The asset group to set the culture for.
@param Culture The culture to set, as an IETF language tag (eg, "zh-Hans-CN").
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
@return True if the culture was set, false otherwise.
```

<a id="sym-1304440"></a>

## UKismetInternationalizationLibrary::GetCurrentAssetGroupCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 107 · prototype

```
FString UKismetInternationalizationLibrary::GetCurrentAssetGroupCulture(const FName AssetGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330286)

Комментарий исходника

```
Get the given asset group category culture.
@note Returns the current language if the group category doesn't have a culture override.
@param AssetGroup The asset group to get the culture for.
@return The culture as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304441"></a>

## UKismetInternationalizationLibrary::ClearCurrentAssetGroupCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 115 · prototype

```
void UKismetInternationalizationLibrary::ClearCurrentAssetGroupCulture(const FName AssetGroup,const bool SaveToConfig=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330287)

Комментарий исходника

```
Clear the given asset group category culture.
@param AssetGroup The asset group to clear the culture for.
@param SaveToConfig If true, save the new setting to the users' "GameUserSettings" config so that it persists after a reload.
```

<a id="sym-1304442"></a>

## UKismetInternationalizationLibrary::GetNativeCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 123 · prototype

```
FString UKismetInternationalizationLibrary::GetNativeCulture(const ELocalizedTextSourceCategory TextCategory)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330288)

Комментарий исходника

```
Get the native culture for the given localization category.
@param Category The localization category to query.
@return The culture as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304443"></a>

## UKismetInternationalizationLibrary::GetLocalizedCultures

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 134 · prototype

```
TArray<FString> UKismetInternationalizationLibrary::GetLocalizedCultures(const bool IncludeGame=true,const bool IncludeEngine=false,const bool IncludeEditor=false,const bool IncludeAdditional=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330289)

Комментарий исходника

```
Get the list of cultures that have localization data available for them.
@param IncludeGame Check for localized game resources.
@param IncludeEngine Check for localized engine resources.
@param IncludeEditor Check for localized editor resources.
@param IncludeAdditional Check for localized additional (eg, plugin) resources.
@return The list of cultures as IETF language tags (eg, "zh-Hans-CN").
```

<a id="sym-1304444"></a>

## UKismetInternationalizationLibrary::GetLocalizedCultures

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 141 · prototype

```
TArray<FString> UKismetInternationalizationLibrary::GetLocalizedCultures(const ELocalizationLoadFlags LoadFlags)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330290)

Комментарий исходника

```
Get the list of cultures that have localization data available for them.
@param LoadFlags Controls which resource groups should be checked.
@return The list of cultures as IETF language tags (eg, "zh-Hans-CN").
```

<a id="sym-1304445"></a>

## UKismetInternationalizationLibrary::GetLocalizedLanguage

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 148 · prototype

```
FString UKismetInternationalizationLibrary::GetLocalizedLanguage()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330291)

Комментарий исходника

```
Get the language that we last loaded localization data for.
eg) If the available languages were [en, fr, de] and the current language was "en-US", this function would return "en".
```

<a id="sym-1304446"></a>

## UKismetInternationalizationLibrary::GetSuitableCulture

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 160 · prototype

```
FString UKismetInternationalizationLibrary::GetSuitableCulture(const TArray<FString> & AvailableCultures,const FString & CultureToMatch,const FString & FallbackCulture=TEXT ("en"))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330292)

Комментарий исходника

```
Given a list of available cultures, try and find the most suitable culture from the list based on culture prioritization.
  eg) If your list was [en, fr, de] and the given culture was "en-US", this function would return "en".
  eg) If your list was [zh, ar, pl] and the given culture was "en-US", this function would return the fallback culture.
@param AvailableCultures List of available cultures to filter against (see GetLocalizedCultures).
@param CultureToMatch Culture to try and match (see GetCurrentLanguage).
@param FallbackCulture The culture to return if there is no suitable match in the list (typically your native culture, see GetNativeCulture).
@return The culture as an IETF language tag (eg, "zh-Hans-CN").
```

<a id="sym-1304447"></a>

## UKismetInternationalizationLibrary::GetCultureDisplayName

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 169 · prototype

```
FString UKismetInternationalizationLibrary::GetCultureDisplayName(const FString & Culture,const bool Localized=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330293)

Комментарий исходника

```
Get the display name of the given culture.
@param Culture The culture to get the display name of, as an IETF language tag (eg, "zh-Hans-CN")
@param Localized True to get the localized display name (the name of the culture in its own language), or False to get the display name in the current language.
@return The display name of the culture, or the given culture code on failure.
```

<a id="sym-1304448"></a>

## UKismetInternationalizationLibrary::IsCultureRightToLeft

Source/Runtime/Engine/Classes/Kismet/KismetInternationalizationLibrary.h, строка 177 · prototype

```
bool UKismetInternationalizationLibrary::IsCultureRightToLeft(const FString & Culture)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330294)

Комментарий исходника

```
Returns if the given culture reads left to right
@param Culture The culture to get the display name of, as an IETF language tag (eg, "zh-Hans-CN")
@return True if the given culture reads left to right.
```

<a id="sym-1304449"></a>

## UKismetMaterialLibrary::SetScalarParameterValue

Source/Runtime/Engine/Classes/Kismet/KismetMaterialLibrary.h, строка 30 · prototype

```
void UKismetMaterialLibrary::SetScalarParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName,float ParameterValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330295)

Комментарий исходника

```
Sets a scalar parameter value on the material collection instance. Logs if ParameterName is invalid.
```

<a id="sym-1304450"></a>

## UKismetMaterialLibrary::SetVectorParameterValue

Source/Runtime/Engine/Classes/Kismet/KismetMaterialLibrary.h, строка 34 · prototype

```
void UKismetMaterialLibrary::SetVectorParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName,const FLinearColor & ParameterValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330296)

Комментарий исходника

```
Sets a vector parameter value on the material collection instance. Logs if ParameterName is invalid.
```

<a id="sym-1304451"></a>

## UKismetMaterialLibrary::GetScalarParameterValue

Source/Runtime/Engine/Classes/Kismet/KismetMaterialLibrary.h, строка 38 · prototype

```
float UKismetMaterialLibrary::GetScalarParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330297)

Комментарий исходника

```
Gets a scalar parameter value from the material collection instance. Logs if ParameterName is invalid.
```

<a id="sym-1304452"></a>

## UKismetMaterialLibrary::GetVectorParameterValue

Source/Runtime/Engine/Classes/Kismet/KismetMaterialLibrary.h, строка 42 · prototype

```
FLinearColor UKismetMaterialLibrary::GetVectorParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330298)

Комментарий исходника

```
Gets a vector parameter value from the material collection instance. Logs if ParameterName is invalid.
```

<a id="sym-1304453"></a>

## UKismetMaterialLibrary::CreateDynamicMaterialInstance

Source/Runtime/Engine/Classes/Kismet/KismetMaterialLibrary.h, строка 46 · prototype

```
class:UMaterialInstanceDynamic * UKismetMaterialLibrary::CreateDynamicMaterialInstance(UObject * WorldContextObject,class UMaterialInterface * Parent,FName OptionalName=NAME_None,EMIDCreationFlags CreationFlags=EMIDCreationFlags::None)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330299)

Комментарий исходника

```
Creates a Dynamic Material Instance which you can modify during gameplay.
```

<a id="sym-1304454"></a>

## FFloatSpringState::FFloatSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 119 · function

```
FFloatSpringState::FFloatSpringState()
```

AST · строки 119–124

```
120 Инициализирует — : PrevTarget(0.f) , Velocity(0.f) , bPrevTargetValid(false)
123 Пустое тело функции.
```

<a id="sym-1304455"></a>

## FFloatSpringState::Reset

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 126 · function

```
void FFloatSpringState::Reset()
```

AST · строки 126–130

```
128 Записывает в PrevTarget значение Velocity = 0.f
129 Записывает в bPrevTargetValid значение false
```

<a id="sym-1304456"></a>

## FVectorSpringState::FVectorSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 142 · function

```
FVectorSpringState::FVectorSpringState()
```

AST · строки 142–147

```
143 Инициализирует — : PrevTarget(FVector::ZeroVector) , Velocity(FVector::ZeroVector) , bPrevTargetValid(false)
146 Пустое тело функции.
```

<a id="sym-1304457"></a>

## FVectorSpringState::Reset

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 149 · function

```
void FVectorSpringState::Reset()
```

AST · строки 149–153

```
151 Записывает в PrevTarget значение Velocity = FVector::ZeroVector
152 Записывает в bPrevTargetValid значение false
```

<a id="sym-1304458"></a>

## FQuaternionSpringState::FQuaternionSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 165 · function

```
FQuaternionSpringState::FQuaternionSpringState()
```

AST · строки 165–170

```
166 Инициализирует — : PrevTarget(FQuat::Identity) , AngularVelocity(FVector::ZeroVector) , bPrevTargetValid(false)
169 Пустое тело функции.
```

<a id="sym-1304459"></a>

## FQuaternionSpringState::Reset

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 172 · function

```
void FQuaternionSpringState::Reset()
```

AST · строки 172–177

```
174 Записывает в PrevTarget значение FQuat::Identity
175 Записывает в AngularVelocity значение FVector::ZeroVector
176 Записывает в bPrevTargetValid значение false
```

<a id="sym-1304460"></a>

## UKismetMathLibrary::RandomBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 199 · prototype

```
UE_INL_API bool UKismetMathLibrary::RandomBool()
```

Комментарий исходника

```
Returns a uniformly distributed random bool
```

<a id="sym-1304461"></a>

## UKismetMathLibrary::RandomBoolWithWeight

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 206 · prototype

```
bool UKismetMathLibrary::RandomBoolWithWeight(float Weight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330320)

Комментарий исходника

```
Get a random chance with the specified weight. Range of weight is 0.0 - 1.0 E.g.,
	Weight = .6 return value = True 60% of the time
```

<a id="sym-1304462"></a>

## UKismetMathLibrary::RandomBoolWithWeightFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 213 · prototype

```
bool UKismetMathLibrary::RandomBoolWithWeightFromStream(const FRandomStream & RandomStream,float Weight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330321)

Комментарий исходника

```
Get a random chance with the specified weight. Range of weight is 0.0 - 1.0 E.g.,
	Weight = .6 return value = True 60% of the time
```

<a id="sym-1304463"></a>

## UKismetMathLibrary::Not_PreBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 217 · prototype

```
UE_INL_API bool UKismetMathLibrary::Not_PreBool(bool A)
```

Комментарий исходника

```
Returns the logical complement of the Boolean value (NOT A)
```

<a id="sym-1304464"></a>

## UKismetMathLibrary::EqualEqual_BoolBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 221 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_BoolBool(bool A,bool B)
```

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1304465"></a>

## UKismetMathLibrary::NotEqual_BoolBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 225 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_BoolBool(bool A,bool B)
```

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1304466"></a>

## UKismetMathLibrary::BooleanAND

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 229 · prototype

```
UE_INL_API bool UKismetMathLibrary::BooleanAND(bool A,bool B)
```

Комментарий исходника

```
Returns the logical AND of two values (A AND B)
```

<a id="sym-1304467"></a>

## UKismetMathLibrary::BooleanNAND

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 233 · prototype

```
UE_INL_API bool UKismetMathLibrary::BooleanNAND(bool A,bool B)
```

Комментарий исходника

```
Returns the logical NAND of two values (A AND B)
```

<a id="sym-1304468"></a>

## UKismetMathLibrary::BooleanOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 237 · prototype

```
UE_INL_API bool UKismetMathLibrary::BooleanOR(bool A,bool B)
```

Комментарий исходника

```
Returns the logical OR of two values (A OR B)
```

<a id="sym-1304469"></a>

## UKismetMathLibrary::BooleanXOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 241 · prototype

```
UE_INL_API bool UKismetMathLibrary::BooleanXOR(bool A,bool B)
```

Комментарий исходника

```
Returns the logical eXclusive OR of two values (A XOR B)
```

<a id="sym-1304470"></a>

## UKismetMathLibrary::BooleanNOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 245 · prototype

```
UE_INL_API bool UKismetMathLibrary::BooleanNOR(bool A,bool B)
```

Комментарий исходника

```
Returns the logical Not OR of two values (A NOR B)
```

<a id="sym-1304471"></a>

## UKismetMathLibrary::Multiply_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 253 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Multiply_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304472"></a>

## UKismetMathLibrary::Divide_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 257 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Divide_ByteByte(uint8 A,uint8 B=1)
```

Комментарий исходника

```
Division (A / B)
```

<a id="sym-1304473"></a>

## UKismetMathLibrary::Percent_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 261 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Percent_ByteByte(uint8 A,uint8 B=1)
```

Комментарий исходника

```
Modulo (A % B)
```

<a id="sym-1304474"></a>

## UKismetMathLibrary::Add_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 265 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Add_ByteByte(uint8 A,uint8 B=1)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304475"></a>

## UKismetMathLibrary::Subtract_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 269 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Subtract_ByteByte(uint8 A,uint8 B=1)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304476"></a>

## UKismetMathLibrary::BMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 273 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::BMin(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns the minimum value of A and B
```

<a id="sym-1304477"></a>

## UKismetMathLibrary::BMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 277 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::BMax(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns the maximum value of A and B
```

<a id="sym-1304478"></a>

## UKismetMathLibrary::Less_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 281 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is less than B (A < B)
```

<a id="sym-1304479"></a>

## UKismetMathLibrary::Greater_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 285 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

<a id="sym-1304480"></a>

## UKismetMathLibrary::LessEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 289 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is less than or equal to B (A <= B)
```

<a id="sym-1304481"></a>

## UKismetMathLibrary::GreaterEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 293 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1304482"></a>

## UKismetMathLibrary::EqualEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 297 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is equal to B (A == B)
```

<a id="sym-1304483"></a>

## UKismetMathLibrary::NotEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 301 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_ByteByte(uint8 A,uint8 B)
```

Комментарий исходника

```
Returns true if A is not equal to B (A != B)
```

<a id="sym-1304484"></a>

## UKismetMathLibrary::Multiply_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 309 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Multiply_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304485"></a>

## UKismetMathLibrary::Divide_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 313 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Divide_IntInt(int32 A,int32 B=1)
```

Комментарий исходника

```
Division (A / B)
```

<a id="sym-1304486"></a>

## UKismetMathLibrary::Percent_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 317 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Percent_IntInt(int32 A,int32 B=1)
```

Комментарий исходника

```
Modulo (A % B)
```

<a id="sym-1304487"></a>

## UKismetMathLibrary::Add_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 321 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Add_IntInt(int32 A,int32 B=1)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304488"></a>

## UKismetMathLibrary::Subtract_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 325 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Subtract_IntInt(int32 A,int32 B=1)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304489"></a>

## UKismetMathLibrary::Less_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 329 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is less than B (A < B)
```

<a id="sym-1304490"></a>

## UKismetMathLibrary::Greater_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 333 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

<a id="sym-1304491"></a>

## UKismetMathLibrary::LessEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 337 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is less than or equal to B (A <= B)
```

<a id="sym-1304492"></a>

## UKismetMathLibrary::GreaterEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 341 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1304493"></a>

## UKismetMathLibrary::EqualEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 345 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is equal to B (A == B)
```

<a id="sym-1304494"></a>

## UKismetMathLibrary::NotEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 349 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Returns true if A is not equal to B (A != B)
```

<a id="sym-1304495"></a>

## UKismetMathLibrary::InRange_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 356 · prototype

```
bool UKismetMathLibrary::InRange_IntInt(int32 Value,int32 Min,int32 Max,bool InclusiveMin=true,bool InclusiveMax=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330406)

Комментарий исходника

```
Returns true if value is between Min and Max (V >= Min && V <= Max)
If InclusiveMin is true, value needs to be equal or larger than Min, else it needs to be larger
If InclusiveMax is true, value needs to be smaller or equal than Max, else it needs to be smaller
```

<a id="sym-1304496"></a>

## UKismetMathLibrary::And_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 360 · prototype

```
UE_INL_API int32 UKismetMathLibrary::And_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Bitwise AND (A & B)
```

<a id="sym-1304497"></a>

## UKismetMathLibrary::Xor_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 364 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Xor_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Bitwise XOR (A ^ B)
```

<a id="sym-1304498"></a>

## UKismetMathLibrary::Or_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 368 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Or_IntInt(int32 A,int32 B)
```

Комментарий исходника

```
Bitwise OR (A | B)
```

<a id="sym-1304499"></a>

## UKismetMathLibrary::Not_Int

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 372 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Not_Int(int32 A)
```

Комментарий исходника

```
Bitwise NOT (~A)
```

<a id="sym-1304500"></a>

## UKismetMathLibrary::SignOfInteger

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 376 · prototype

```
UE_INL_API int32 UKismetMathLibrary::SignOfInteger(int32 A)
```

Комментарий исходника

```
Sign (integer, returns -1 if A < 0, 0 if A is zero, and +1 if A > 0)
```

<a id="sym-1304501"></a>

## UKismetMathLibrary::RandomInteger

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 380 · prototype

```
UE_INL_API int32 UKismetMathLibrary::RandomInteger(int32 Max)
```

Комментарий исходника

```
Returns a uniformly distributed random number between 0 and Max - 1
```

<a id="sym-1304502"></a>

## UKismetMathLibrary::RandomIntegerInRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 384 · prototype

```
UE_INL_API int32 UKismetMathLibrary::RandomIntegerInRange(int32 Min,int32 Max)
```

Комментарий исходника

```
Return a random integer between Min and Max (>= Min and <= Max)
```

<a id="sym-1304503"></a>

## UKismetMathLibrary::Min

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 388 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Min(int32 A,int32 B)
```

Комментарий исходника

```
Returns the minimum value of A and B
```

<a id="sym-1304504"></a>

## UKismetMathLibrary::Max

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 392 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Max(int32 A,int32 B)
```

Комментарий исходника

```
Returns the maximum value of A and B
```

<a id="sym-1304505"></a>

## UKismetMathLibrary::Clamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 396 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Clamp(int32 Value,int32 Min,int32 Max)
```

Комментарий исходника

```
Returns Value clamped to be between A and B (inclusive)
```

<a id="sym-1304506"></a>

## UKismetMathLibrary::Wrap

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 400 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Wrap(int32 Value,int32 Min,int32 Max)
```

Комментарий исходника

```
Returns Value between A and B (inclusive) that wraps around
```

<a id="sym-1304507"></a>

## UKismetMathLibrary::Abs_Int

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 404 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Abs_Int(int32 A)
```

Комментарий исходника

```
Returns the absolute (positive) value of A
```

<a id="sym-1304508"></a>

## UKismetMathLibrary::Multiply_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 412 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Multiply_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304509"></a>

## UKismetMathLibrary::Divide_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 416 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Divide_Int64Int64(int64 A,int64 B=1)
```

Комментарий исходника

```
Division (A / B)
```

<a id="sym-1304510"></a>

## UKismetMathLibrary::Percent_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 420 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Percent_Int64Int64(int64 A,int64 B=1)
```

Комментарий исходника

```
Modulo (A % B)
```

<a id="sym-1304511"></a>

## UKismetMathLibrary::Add_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 424 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Add_Int64Int64(int64 A,int64 B=1)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304512"></a>

## UKismetMathLibrary::Subtract_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 428 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Subtract_Int64Int64(int64 A,int64 B=1)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304513"></a>

## UKismetMathLibrary::Less_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 432 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is less than B (A < B)
```

<a id="sym-1304514"></a>

## UKismetMathLibrary::Greater_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 436 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

<a id="sym-1304515"></a>

## UKismetMathLibrary::LessEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 440 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is less than or equal to B (A <= B)
```

<a id="sym-1304516"></a>

## UKismetMathLibrary::GreaterEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 444 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1304517"></a>

## UKismetMathLibrary::EqualEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 448 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is equal to B (A == B)
```

<a id="sym-1304518"></a>

## UKismetMathLibrary::NotEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 452 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Returns true if A is not equal to B (A != B)
```

<a id="sym-1304519"></a>

## UKismetMathLibrary::InRange_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 459 · prototype

```
bool UKismetMathLibrary::InRange_Int64Int64(int64 Value,int64 Min,int64 Max,bool InclusiveMin=true,bool InclusiveMax=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330407)

Комментарий исходника

```
Returns true if value is between Min and Max (V >= Min && V <= Max)
If InclusiveMin is true, value needs to be equal or larger than Min, else it needs to be larger
If InclusiveMax is true, value needs to be smaller or equal than Max, else it needs to be smaller
```

<a id="sym-1304520"></a>

## UKismetMathLibrary::And_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 463 · prototype

```
UE_INL_API int64 UKismetMathLibrary::And_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Bitwise AND (A & B)
```

<a id="sym-1304521"></a>

## UKismetMathLibrary::Xor_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 467 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Xor_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Bitwise XOR (A ^ B)
```

<a id="sym-1304522"></a>

## UKismetMathLibrary::Or_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 471 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Or_Int64Int64(int64 A,int64 B)
```

Комментарий исходника

```
Bitwise OR (A | B)
```

<a id="sym-1304523"></a>

## UKismetMathLibrary::Not_Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 475 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Not_Int64(int64 A)
```

Комментарий исходника

```
Bitwise NOT (~A)
```

<a id="sym-1304524"></a>

## UKismetMathLibrary::SignOfInteger64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 479 · prototype

```
UE_INL_API int64 UKismetMathLibrary::SignOfInteger64(int64 A)
```

Комментарий исходника

```
Sign (integer64, returns -1 if A < 0, 0 if A is zero, and +1 if A > 0)
```

<a id="sym-1304525"></a>

## UKismetMathLibrary::RandomInteger64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 483 · prototype

```
UE_INL_API int64 UKismetMathLibrary::RandomInteger64(int64 Max)
```

Комментарий исходника

```
Returns a uniformly distributed random number between 0 and Max - 1
```

<a id="sym-1304526"></a>

## UKismetMathLibrary::RandomInteger64InRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 487 · prototype

```
UE_INL_API int64 UKismetMathLibrary::RandomInteger64InRange(int64 Min,int64 Max)
```

Комментарий исходника

```
Return a random integer64 between Min and Max (>= Min and <= Max)
```

<a id="sym-1304527"></a>

## UKismetMathLibrary::MinInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 491 · prototype

```
UE_INL_API int64 UKismetMathLibrary::MinInt64(int64 A,int64 B)
```

Комментарий исходника

```
Returns the minimum value of A and B
```

<a id="sym-1304528"></a>

## UKismetMathLibrary::MaxInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 495 · prototype

```
UE_INL_API int64 UKismetMathLibrary::MaxInt64(int64 A,int64 B)
```

Комментарий исходника

```
Returns the maximum value of A and B
```

<a id="sym-1304529"></a>

## UKismetMathLibrary::ClampInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 499 · prototype

```
UE_INL_API int64 UKismetMathLibrary::ClampInt64(int64 Value,int64 Min,int64 Max)
```

Комментарий исходника

```
Returns Value clamped to be between A and B (inclusive)
```

<a id="sym-1304530"></a>

## UKismetMathLibrary::Abs_Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 503 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Abs_Int64(int64 A)
```

Комментарий исходника

```
Returns the absolute (positive) value of A
```

<a id="sym-1304531"></a>

## UKismetMathLibrary::MultiplyMultiply_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 511 · prototype

```
UE_INL_API double UKismetMathLibrary::MultiplyMultiply_FloatFloat(double Base,double Exp)
```

Комментарий исходника

```
Power (Base to the Exp-th power)
```

<a id="sym-1304532"></a>

## UKismetMathLibrary::Multiply_IntFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 515 · prototype

```
UE_INL_API double UKismetMathLibrary::Multiply_IntFloat(int32 A,double B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304533"></a>

## UKismetMathLibrary::Percent_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 519 · prototype

```
double UKismetMathLibrary::Percent_FloatFloat(double A,double B=1.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330322)

Комментарий исходника

```
Modulo (A % B)
```

<a id="sym-1304534"></a>

## UKismetMathLibrary::GenericPercent_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 521 · prototype

```
double UKismetMathLibrary::GenericPercent_FloatFloat(double A,double B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330323)

<a id="sym-1304535"></a>

## UKismetMathLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 524 · function

```
UKismetMathLibrary::DECLARE_FUNCTION(execPercent_FloatFloat)
```

AST · строки 524–539

```
526 Вызывает P_GET_PROPERTY(FDoubleProperty, A)
527 Вызывает P_GET_PROPERTY(FDoubleProperty, B)
529 Операция — P_FINISH
531 Если (B == 0.f)
533   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Modulo by zero detected: %f %% 0\n%s"), A, *Stack.GetStackTrace()), ELogVerbosity::Warning)
534   Записывает в *(double*)RESULT_PARAM значение 0
535   Завершает вызов без значения
538 Записывает в *(double*)RESULT_PARAM значение GenericPercent_FloatFloat(A, B)
```

<a id="sym-1304536"></a>

## UKismetMathLibrary::Fraction

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 543 · prototype

```
UE_INL_API double UKismetMathLibrary::Fraction(double A)
```

Комментарий исходника

```
Returns the fractional part of a float.
```

<a id="sym-1304537"></a>

## UKismetMathLibrary::Add_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 547 · prototype

```
UE_INL_API double UKismetMathLibrary::Add_DoubleDouble(double A,double B=1.0)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304538"></a>

## UKismetMathLibrary::Subtract_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 551 · prototype

```
UE_INL_API double UKismetMathLibrary::Subtract_DoubleDouble(double A,double B=1.0)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304539"></a>

## UKismetMathLibrary::Multiply_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 555 · prototype

```
UE_INL_API double UKismetMathLibrary::Multiply_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304540"></a>

## UKismetMathLibrary::Divide_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 559 · prototype

```
UE_INL_API double UKismetMathLibrary::Divide_DoubleDouble(double A,double B=1.0)
```

Комментарий исходника

```
Division (A / B)
```

<a id="sym-1304541"></a>

## UKismetMathLibrary::Less_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 563 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A is Less than B (A < B)
```

<a id="sym-1304542"></a>

## UKismetMathLibrary::Greater_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 567 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

<a id="sym-1304543"></a>

## UKismetMathLibrary::LessEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 571 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A is Less than or equal to B (A <= B)
```

<a id="sym-1304544"></a>

## UKismetMathLibrary::GreaterEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 575 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1304545"></a>

## UKismetMathLibrary::EqualEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 579 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A is exactly equal to B (A == B)
```

<a id="sym-1304546"></a>

## UKismetMathLibrary::NearlyEqual_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 583 · prototype

```
UE_INL_API bool UKismetMathLibrary::NearlyEqual_FloatFloat(double A,double B,double ErrorTolerance=1.e-6)
```

Комментарий исходника

```
Returns true if A is nearly equal to B (|A - B| < ErrorTolerance)
```

<a id="sym-1304547"></a>

## UKismetMathLibrary::NotEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 587 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_DoubleDouble(double A,double B)
```

Комментарий исходника

```
Returns true if A does not equal B (A != B)
```

<a id="sym-1304548"></a>

## UKismetMathLibrary::InRange_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 594 · prototype

```
bool UKismetMathLibrary::InRange_FloatFloat(double Value,double Min,double Max,bool InclusiveMin=true,bool InclusiveMax=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330324)

Комментарий исходника

```
Returns true if value is between Min and Max (V >= Min && V <= Max)
If InclusiveMin is true, value needs to be equal or larger than Min, else it needs to be larger
If InclusiveMax is true, value needs to be smaller or equal than Max, else it needs to be smaller
```

<a id="sym-1304549"></a>

## UKismetMathLibrary::Hypotenuse

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 598 · prototype

```
double UKismetMathLibrary::Hypotenuse(double Width,double Height)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330325)

Комментарий исходника

```
Returns the hypotenuse of a right-angled triangle given the width and height.
```

<a id="sym-1304550"></a>

## UKismetMathLibrary::GridSnap_Float

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 606 · prototype

```
UE_INL_API double UKismetMathLibrary::GridSnap_Float(double Location,double GridSize)
```

Комментарий исходника

```
Snaps a value to the nearest grid multiple. E.g.,
	Location = 5.1, GridSize = 10.0 : return value = 10.0
If GridSize is 0 Location is returned
if GridSize is very small precision issues may occur.
```

<a id="sym-1304551"></a>

## UKismetMathLibrary::Abs

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 610 · prototype

```
UE_INL_API double UKismetMathLibrary::Abs(double A)
```

Комментарий исходника

```
Returns the absolute (positive) value of A
```

<a id="sym-1304552"></a>

## UKismetMathLibrary::Sin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 614 · prototype

```
UE_INL_API double UKismetMathLibrary::Sin(double A)
```

Комментарий исходника

```
Returns the sine of A (expects Radians)
```

<a id="sym-1304553"></a>

## UKismetMathLibrary::Asin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 618 · prototype

```
UE_INL_API double UKismetMathLibrary::Asin(double A)
```

Комментарий исходника

```
Returns the inverse sine (arcsin) of A (result is in Radians)
```

<a id="sym-1304554"></a>

## UKismetMathLibrary::Cos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 622 · prototype

```
UE_INL_API double UKismetMathLibrary::Cos(double A)
```

Комментарий исходника

```
Returns the cosine of A (expects Radians)
```

<a id="sym-1304555"></a>

## UKismetMathLibrary::Acos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 626 · prototype

```
UE_INL_API double UKismetMathLibrary::Acos(double A)
```

Комментарий исходника

```
Returns the inverse cosine (arccos) of A (result is in Radians)
```

<a id="sym-1304556"></a>

## UKismetMathLibrary::Tan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 630 · prototype

```
UE_INL_API double UKismetMathLibrary::Tan(double A)
```

Комментарий исходника

```
Returns the tan of A (expects Radians)
```

<a id="sym-1304557"></a>

## UKismetMathLibrary::Atan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 634 · prototype

```
UE_INL_API double UKismetMathLibrary::Atan(double A)
```

Комментарий исходника

```
Returns the inverse tan (atan) (result is in Radians)
```

<a id="sym-1304558"></a>

## UKismetMathLibrary::Atan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 638 · prototype

```
UE_INL_API double UKismetMathLibrary::Atan2(double Y,double X)
```

Комментарий исходника

```
Returns the inverse tan (atan2) of A/B (result is in Radians)
```

<a id="sym-1304559"></a>

## UKismetMathLibrary::Exp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 642 · prototype

```
UE_INL_API double UKismetMathLibrary::Exp(double A)
```

Комментарий исходника

```
Returns exponential(e) to the power A (e^A)
```

<a id="sym-1304560"></a>

## UKismetMathLibrary::Log

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 646 · prototype

```
double UKismetMathLibrary::Log(double A,double Base=1.0)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330326)

Комментарий исходника

```
Returns log of A base B (if B^R == A, returns R)
```

<a id="sym-1304561"></a>

## UKismetMathLibrary::Loge

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 650 · prototype

```
UE_INL_API double UKismetMathLibrary::Loge(double A)
```

Комментарий исходника

```
Returns natural log of A (if e^R == A, returns R)
```

<a id="sym-1304562"></a>

## UKismetMathLibrary::Sqrt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 654 · prototype

```
UE_INL_API double UKismetMathLibrary::Sqrt(double A)
```

Комментарий исходника

```
Returns square root of A
```

<a id="sym-1304563"></a>

## UKismetMathLibrary::Square

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 658 · prototype

```
UE_INL_API double UKismetMathLibrary::Square(double A)
```

[Одноимённые определения макроса](macros.md#macro-1853)

Комментарий исходника

```
Returns square of A (A*A)
```

<a id="sym-1304564"></a>

## UKismetMathLibrary::RandomFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 662 · prototype

```
UE_INL_API double UKismetMathLibrary::RandomFloat()
```

Комментарий исходника

```
Returns a random float between 0 and 1
```

<a id="sym-1304565"></a>

## UKismetMathLibrary::RandomFloatInRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 666 · prototype

```
UE_INL_API double UKismetMathLibrary::RandomFloatInRange(double Min,double Max)
```

Комментарий исходника

```
Generate a random number between Min and Max
```

<a id="sym-1304566"></a>

## UKismetMathLibrary::GetPI

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 670 · prototype

```
UE_INL_API double UKismetMathLibrary::GetPI()
```

Комментарий исходника

```
Returns the value of PI
```

<a id="sym-1304567"></a>

## UKismetMathLibrary::GetTAU

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 674 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTAU()
```

Комментарий исходника

```
Returns the value of TAU (= 2 * PI)
```

<a id="sym-1304568"></a>

## UKismetMathLibrary::DegreesToRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 678 · prototype

```
UE_INL_API double UKismetMathLibrary::DegreesToRadians(double A)
```

Комментарий исходника

```
Returns radians value based on the input degrees
```

<a id="sym-1304569"></a>

## UKismetMathLibrary::RadiansToDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 682 · prototype

```
UE_INL_API double UKismetMathLibrary::RadiansToDegrees(double A)
```

Комментарий исходника

```
Returns degrees value based on the input radians
```

<a id="sym-1304570"></a>

## UKismetMathLibrary::DegSin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 686 · prototype

```
UE_INL_API double UKismetMathLibrary::DegSin(double A)
```

Комментарий исходника

```
Returns the sin of A (expects Degrees)
```

<a id="sym-1304571"></a>

## UKismetMathLibrary::DegAsin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 690 · prototype

```
UE_INL_API double UKismetMathLibrary::DegAsin(double A)
```

Комментарий исходника

```
Returns the inverse sin (arcsin) of A (result is in Degrees)
```

<a id="sym-1304572"></a>

## UKismetMathLibrary::DegCos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 694 · prototype

```
UE_INL_API double UKismetMathLibrary::DegCos(double A)
```

Комментарий исходника

```
Returns the cos of A (expects Degrees)
```

<a id="sym-1304573"></a>

## UKismetMathLibrary::DegAcos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 698 · prototype

```
UE_INL_API double UKismetMathLibrary::DegAcos(double A)
```

Комментарий исходника

```
Returns the inverse cos (arccos) of A (result is in Degrees)
```

<a id="sym-1304574"></a>

## UKismetMathLibrary::DegTan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 702 · prototype

```
UE_INL_API double UKismetMathLibrary::DegTan(double A)
```

Комментарий исходника

```
Returns the tan of A (expects Degrees)
```

<a id="sym-1304575"></a>

## UKismetMathLibrary::DegAtan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 706 · prototype

```
UE_INL_API double UKismetMathLibrary::DegAtan(double A)
```

Комментарий исходника

```
Returns the inverse tan (atan) (result is in Degrees)
```

<a id="sym-1304576"></a>

## UKismetMathLibrary::DegAtan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 710 · prototype

```
UE_INL_API double UKismetMathLibrary::DegAtan2(double Y,double X)
```

Комментарий исходника

```
Returns the inverse tan (atan2) of A/B (result is in Degrees)
```

<a id="sym-1304577"></a>

## UKismetMathLibrary::ClampAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 720 · prototype

```
UE_INL_API double UKismetMathLibrary::ClampAngle(double AngleDegrees,double MinAngleDegrees,double MaxAngleDegrees)
```

Комментарий исходника

```
Clamps an arbitrary angle to be between the given angles.  Will clamp to nearest boundary.

@param MinAngleDegrees	"from" angle that defines the beginning of the range of valid angles (sweeping clockwise)
@param MaxAngleDegrees	"to" angle that defines the end of the range of valid angles
@return Returns clamped angle in the range -180..180.
```

<a id="sym-1304578"></a>

## UKismetMathLibrary::FMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 724 · prototype

```
UE_INL_API double UKismetMathLibrary::FMin(double A,double B)
```

Комментарий исходника

```
Returns the minimum value of A and B
```

<a id="sym-1304579"></a>

## UKismetMathLibrary::FMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 728 · prototype

```
UE_INL_API double UKismetMathLibrary::FMax(double A,double B)
```

Комментарий исходника

```
Returns the maximum value of A and B
```

<a id="sym-1304580"></a>

## UKismetMathLibrary::FClamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 732 · prototype

```
UE_INL_API double UKismetMathLibrary::FClamp(double Value,double Min,double Max)
```

Комментарий исходника

```
Returns Value clamped between A and B (inclusive)
```

<a id="sym-1304581"></a>

## UKismetMathLibrary::FWrap

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 736 · prototype

```
UE_INL_API double UKismetMathLibrary::FWrap(double Value,double Min,double Max)
```

Комментарий исходника

```
Returns Value wrapped from A and B (inclusive)
```

<a id="sym-1304582"></a>

## UKismetMathLibrary::SafeDivide

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 740 · prototype

```
double UKismetMathLibrary::SafeDivide(double A,double B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330335)

Комментарий исходника

```
This functions returns 0 if B (the denominator) is zero
```

<a id="sym-1304583"></a>

## UKismetMathLibrary::MaxOfIntArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 744 · prototype

```
void UKismetMathLibrary::MaxOfIntArray(const TArray<int32> & IntArray,int32 & IndexOfMaxValue,int32 & MaxValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330336)

Комментарий исходника

```
Returns max of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304584"></a>

## UKismetMathLibrary::MinOfIntArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 748 · prototype

```
void UKismetMathLibrary::MinOfIntArray(const TArray<int32> & IntArray,int32 & IndexOfMinValue,int32 & MinValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330337)

Комментарий исходника

```
Returns min of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304585"></a>

## UKismetMathLibrary::MedianOfIntArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 752 · prototype

```
void UKismetMathLibrary::MedianOfIntArray(TArray<int32> IntArray,float & MedianValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330338)

Комментарий исходника

```
Returns median of all array entries. Returns value of 0 if the supplied array is empty.
```

<a id="sym-1304586"></a>

## UKismetMathLibrary::AverageOfIntArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 756 · prototype

```
void UKismetMathLibrary::AverageOfIntArray(const TArray<int32> & IntArray,float & AverageValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330339)

Комментарий исходника

```
Returns average of all array entries. Returns value of 0 if the supplied array is empty.
```

<a id="sym-1304587"></a>

## UKismetMathLibrary::MaxOfFloatArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 760 · prototype

```
void UKismetMathLibrary::MaxOfFloatArray(const TArray<float> & FloatArray,int32 & IndexOfMaxValue,float & MaxValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330340)

Комментарий исходника

```
Returns max of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304588"></a>

## UKismetMathLibrary::MinOfFloatArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 764 · prototype

```
void UKismetMathLibrary::MinOfFloatArray(const TArray<float> & FloatArray,int32 & IndexOfMinValue,float & MinValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330341)

Комментарий исходника

```
Returns min of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304589"></a>

## UKismetMathLibrary::MaxOfByteArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 768 · prototype

```
void UKismetMathLibrary::MaxOfByteArray(const TArray<uint8> & ByteArray,int32 & IndexOfMaxValue,uint8 & MaxValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330342)

Комментарий исходника

```
Returns max of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304590"></a>

## UKismetMathLibrary::MinOfByteArray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 772 · prototype

```
void UKismetMathLibrary::MinOfByteArray(const TArray<uint8> & ByteArray,int32 & IndexOfMinValue,uint8 & MinValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330343)

Комментарий исходника

```
Returns min of all array entries and the index at which it was found. Returns value of 0 and index of -1 if the supplied array is empty.
```

<a id="sym-1304591"></a>

## UKismetMathLibrary::Lerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 776 · prototype

```
UE_INL_API double UKismetMathLibrary::Lerp(double A,double B,double Alpha)
```

Комментарий исходника

```
Linearly interpolates between A and B based on Alpha (100% of A when Alpha=0 and 100% of B when Alpha=1)
```

<a id="sym-1304592"></a>

## UKismetMathLibrary::Ease

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 780 · prototype

```
double UKismetMathLibrary::Ease(double A,double B,double Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,double BlendExp=2,int32 Steps=2)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330344)

Комментарий исходника

```
Easing between A and B using a specified easing function
```

<a id="sym-1304593"></a>

## UKismetMathLibrary::Round

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 784 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Round(double A)
```

Комментарий исходника

```
Rounds A to the nearest integer (e.g., -1.6 becomes -2 and 1.6 becomes 2)
```

<a id="sym-1304594"></a>

## UKismetMathLibrary::FFloor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 788 · prototype

```
UE_INL_API int32 UKismetMathLibrary::FFloor(double A)
```

Комментарий исходника

```
Rounds A down towards negative infinity / down to the previous integer (e.g., -1.6 becomes -2 and 1.6 becomes 1)
```

<a id="sym-1304595"></a>

## UKismetMathLibrary::FTrunc

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 792 · prototype

```
UE_INL_API int32 UKismetMathLibrary::FTrunc(double A)
```

Комментарий исходника

```
Rounds A towards zero, truncating the fractional part (e.g., -1.6 becomes -1 and 1.6 becomes 1)
```

<a id="sym-1304596"></a>

## UKismetMathLibrary::FCeil

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 796 · prototype

```
UE_INL_API int32 UKismetMathLibrary::FCeil(double A)
```

Комментарий исходника

```
Rounds A up towards positive infinity / up to the next integer (e.g., -1.6 becomes -1 and 1.6 becomes 2)
```

<a id="sym-1304597"></a>

## UKismetMathLibrary::Round64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 800 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Round64(double A)
```

Комментарий исходника

```
Rounds A to the nearest integer (e.g., -1.6 becomes -2 and 1.6 becomes 2)
```

<a id="sym-1304598"></a>

## UKismetMathLibrary::FFloor64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 804 · prototype

```
UE_INL_API int64 UKismetMathLibrary::FFloor64(double A)
```

Комментарий исходника

```
Rounds A down towards negative infinity / down to the previous integer (e.g., -1.6 becomes -2 and 1.6 becomes 1)
```

<a id="sym-1304599"></a>

## UKismetMathLibrary::FTrunc64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 808 · prototype

```
UE_INL_API int64 UKismetMathLibrary::FTrunc64(double A)
```

Комментарий исходника

```
Rounds A towards zero, truncating the fractional part (e.g., -1.6 becomes -1 and 1.6 becomes 1)
```

<a id="sym-1304600"></a>

## UKismetMathLibrary::FCeil64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 812 · prototype

```
UE_INL_API int64 UKismetMathLibrary::FCeil64(double A)
```

Комментарий исходника

```
Rounds A up towards positive infinity / up to the next integer (e.g., -1.6 becomes -1 and 1.6 becomes 2)
```

<a id="sym-1304601"></a>

## UKismetMathLibrary::FMod

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 816 · prototype

```
int32 UKismetMathLibrary::FMod(double Dividend,double Divisor,double & Remainder)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330327)

Комментарий исходника

```
Returns the number of times Divisor will go into Dividend (i.e., Dividend divided by Divisor), as well as the remainder
```

<a id="sym-1304602"></a>

## UKismetMathLibrary::FMod64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 820 · prototype

```
int64 UKismetMathLibrary::FMod64(double Dividend,double Divisor,double & Remainder)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330328)

Комментарий исходника

```
Returns the number of times Divisor will go into Dividend (i.e., Dividend divided by Divisor), as well as the remainder
```

<a id="sym-1304603"></a>

## UKismetMathLibrary::SignOfFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 824 · prototype

```
UE_INL_API double UKismetMathLibrary::SignOfFloat(double A)
```

Комментарий исходника

```
Sign (float, returns -1 if A < 0, 0 if A is zero, and +1 if A > 0)
```

<a id="sym-1304604"></a>

## UKismetMathLibrary::NormalizeToRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 828 · prototype

```
double UKismetMathLibrary::NormalizeToRange(double Value,double RangeMin,double RangeMax)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330329)

Комментарий исходника

```
Returns Value normalized to the given range.  (e.g. 20 normalized to the range 10->50 would result in 0.25)
```

<a id="sym-1304605"></a>

## UKismetMathLibrary::MapRangeUnclamped

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 832 · prototype

```
double UKismetMathLibrary::MapRangeUnclamped(double Value,double InRangeA,double InRangeB,double OutRangeA,double OutRangeB)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330330)

Комментарий исходника

```
Returns Value mapped from one range into another.  (e.g. 20 normalized from the range 10->50 to 20->40 would result in 25)
```

<a id="sym-1304606"></a>

## UKismetMathLibrary::MapRangeClamped

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 836 · prototype

```
double UKismetMathLibrary::MapRangeClamped(double Value,double InRangeA,double InRangeB,double OutRangeA,double OutRangeB)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330331)

Комментарий исходника

```
Returns Value mapped from one range into another where the Value is clamped to the Input Range.  (e.g. 0.5 normalized from the range 0->1 to 0->50 would result in 25)
```

<a id="sym-1304607"></a>

## UKismetMathLibrary::MultiplyByPi

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 840 · prototype

```
UE_INL_API double UKismetMathLibrary::MultiplyByPi(double Value)
```

Комментарий исходника

```
Multiplies the input value by pi.
```

<a id="sym-1304608"></a>

## UKismetMathLibrary::FInterpEaseInOut

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 844 · prototype

```
double UKismetMathLibrary::FInterpEaseInOut(double A,double B,double Alpha,double Exponent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330332)

Комментарий исходника

```
Interpolate between A and B, applying an ease in/out function.  Exp controls the degree of the curve.
```

<a id="sym-1304609"></a>

## UKismetMathLibrary::GetRuntimeFloatCurveValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 858 · prototype

```
float UKismetMathLibrary::GetRuntimeFloatCurveValue(const FRuntimeFloatCurve & Curve,const float InTime,const float InDefaultValue=0.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330333)

Комментарий исходника

```
Evaluate this runtime float curve at the specified time 

@param Curve				The runtime float curve to evaluate
@param InTime				The time at which to evaluate the curve
@param InDefaultValue		The default value which should be used if the curve cannot be evaluated at the given time.

@return					The curve's value at the given time.

@see FRichCurve::Eval
```

<a id="sym-1304610"></a>

## UKismetMathLibrary::MakePulsatingValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 870 · prototype

```
float UKismetMathLibrary::MakePulsatingValue(float InCurrentTime,float InPulsesPerSecond=1.0f,float InPhase=0.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330334)

Комментарий исходника

```
Simple function to create a pulsating scalar value

@param  InCurrentTime  Current absolute time
@param  InPulsesPerSecond  How many full pulses per second?
@param  InPhase  Optional phase amount, between 0.0 and 1.0 (to synchronize pulses)

@return  Pulsating value (0.0-1.0)
```

<a id="sym-1304611"></a>

## UKismetMathLibrary::FixedTurn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 882 · prototype

```
UE_INL_API float UKismetMathLibrary::FixedTurn(float InCurrent,float InDesired,float InDeltaRate)
```

Комментарий исходника

```
Returns a new rotation component value

@param InCurrent is the current rotation value
@param InDesired is the desired rotation value
@param InDeltaRate is the rotation amount to apply

@return a new rotation component value clamped in the range (-360,360)
```

<a id="sym-1304612"></a>

## UKismetMathLibrary::IntPoint_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 891 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_Zero()
```

Комментарий исходника

```
Zero Int Point (0, 0)
```

<a id="sym-1304613"></a>

## UKismetMathLibrary::IntPoint_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 895 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_One()
```

Комментарий исходника

```
One Int Point (1, 1)
```

<a id="sym-1304614"></a>

## UKismetMathLibrary::IntPoint_Up

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 899 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_Up()
```

Комментарий исходника

```
Up Int Point (0, -1)
```

<a id="sym-1304615"></a>

## UKismetMathLibrary::IntPoint_Left

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 903 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_Left()
```

Комментарий исходника

```
Left Int Point (-1, 0)
```

<a id="sym-1304616"></a>

## UKismetMathLibrary::IntPoint_Right

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 907 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_Right()
```

Комментарий исходника

```
Right Int Point (1, 0)
```

<a id="sym-1304617"></a>

## UKismetMathLibrary::IntPoint_Down

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 911 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::IntPoint_Down()
```

Комментарий исходника

```
Down Int Point (0, 1)
```

<a id="sym-1304618"></a>

## UKismetMathLibrary::Conv_IntPointToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 919 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Conv_IntPointToVector2D(FIntPoint InIntPoint)
```

Комментарий исходника

```
Converts an IntPoint to a Vector2D
```

<a id="sym-1304619"></a>

## UKismetMathLibrary::Add_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 923 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Add_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns IntPoint A added by B
```

<a id="sym-1304620"></a>

## UKismetMathLibrary::Add_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 927 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Add_IntPointInt(FIntPoint A,int32 B)
```

Комментарий исходника

```
Addition (A - B)
```

<a id="sym-1304621"></a>

## UKismetMathLibrary::Subtract_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 931 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Subtract_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns IntPoint A subtracted by B
```

<a id="sym-1304622"></a>

## UKismetMathLibrary::Subtract_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 935 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Subtract_IntPointInt(FIntPoint A,int32 B)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304623"></a>

## UKismetMathLibrary::Multiply_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 939 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Multiply_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns IntPoint A multiplied by B
```

<a id="sym-1304624"></a>

## UKismetMathLibrary::Multiply_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 943 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Multiply_IntPointInt(FIntPoint A,int32 B)
```

Комментарий исходника

```
Multiplication (A * B)
```

<a id="sym-1304625"></a>

## UKismetMathLibrary::Divide_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 947 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Divide_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns IntPoint A divided by B
```

<a id="sym-1304626"></a>

## UKismetMathLibrary::Divide_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 951 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Divide_IntPointInt(FIntPoint A,int32 B)
```

Комментарий исходника

```
Division (A * B)
```

<a id="sym-1304627"></a>

## UKismetMathLibrary::Equal_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 955 · prototype

```
UE_INL_API bool UKismetMathLibrary::Equal_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns true if IntPoint A is equal to IntPoint B (A == B)
```

<a id="sym-1304628"></a>

## UKismetMathLibrary::NotEqual_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 959 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Комментарий исходника

```
Returns true if IntPoint A is NOT equal to IntPoint B (A != B)
```

<a id="sym-1304629"></a>

## UKismetMathLibrary::Vector2D_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 967 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector2D_One()
```

Комментарий исходника

```
2D one vector constant (1,1)
```

<a id="sym-1304630"></a>

## UKismetMathLibrary::Vector2D_Unit45Deg

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 971 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector2D_Unit45Deg()
```

Комментарий исходника

```
2D unit vector constant along the 45 degree angle or symmetrical positive axes (sqrt(.5),sqrt(.5)) or (.707,.707). https://en.wikipedia.org/wiki/Unit_vector
```

<a id="sym-1304631"></a>

## UKismetMathLibrary::Vector2D_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 975 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector2D_Zero()
```

Комментарий исходника

```
2D zero vector constant (0,0)
```

<a id="sym-1304632"></a>

## UKismetMathLibrary::MakeVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 984 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::MakeVector2D(double X,double Y)
```

Комментарий исходника

```
Makes a 2d vector {X, Y}
```

<a id="sym-1304633"></a>

## UKismetMathLibrary::BreakVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 988 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakVector2D(FVector2D InVec,double & X,double & Y)
```

Комментарий исходника

```
Breaks a 2D vector apart into X, Y.
```

<a id="sym-1304634"></a>

## UKismetMathLibrary::Conv_Vector2DToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 992 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_Vector2DToVector(FVector2D InVector2D,float Z=0)
```

Комментарий исходника

```
Converts a Vector2D to a Vector
```

<a id="sym-1304635"></a>

## UKismetMathLibrary::Conv_Vector2DToIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 996 · prototype

```
UE_INL_API FIntPoint UKismetMathLibrary::Conv_Vector2DToIntPoint(FVector2D InVector2D)
```

Комментарий исходника

```
Converts a Vector2D to an IntPoint
```

<a id="sym-1304636"></a>

## UKismetMathLibrary::Add_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1000 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Add_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns addition of Vector A and Vector B (A + B)
```

<a id="sym-1304637"></a>

## UKismetMathLibrary::Add_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1004 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Add_Vector2DFloat(FVector2D A,double B)
```

Комментарий исходника

```
Returns Vector A added by B
```

<a id="sym-1304638"></a>

## UKismetMathLibrary::Subtract_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1008 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Subtract_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns subtraction of Vector B from Vector A (A - B)
```

<a id="sym-1304639"></a>

## UKismetMathLibrary::Subtract_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1012 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Subtract_Vector2DFloat(FVector2D A,double B)
```

Комментарий исходника

```
Returns Vector A subtracted by B
```

<a id="sym-1304640"></a>

## UKismetMathLibrary::Multiply_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1016 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Multiply_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Element-wise Vector multiplication (Result = {A.x*B.x, A.y*B.y})
```

<a id="sym-1304641"></a>

## UKismetMathLibrary::Multiply_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1020 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Multiply_Vector2DFloat(FVector2D A,double B)
```

Комментарий исходника

```
Returns Vector A scaled by B
```

<a id="sym-1304642"></a>

## UKismetMathLibrary::Divide_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1024 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Divide_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Element-wise Vector divide (Result = {A.x/B.x, A.y/B.y})
```

<a id="sym-1304643"></a>

## UKismetMathLibrary::Divide_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1028 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Divide_Vector2DFloat(FVector2D A,double B=1.f)
```

Комментарий исходника

```
Returns Vector A divided by B
```

<a id="sym-1304644"></a>

## UKismetMathLibrary::EqualExactly_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1032 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualExactly_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns true if vector A is equal to vector B (A == B)
```

<a id="sym-1304645"></a>

## UKismetMathLibrary::EqualEqual_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1036 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_Vector2DVector2D(FVector2D A,FVector2D B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector2D A is equal to vector2D B (A == B) within a specified error tolerance
```

<a id="sym-1304646"></a>

## UKismetMathLibrary::NotEqualExactly_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1040 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqualExactly_Vector2DVector2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns true if vector2D A is not equal to vector2D B (A != B) within a specified error tolerance
```

<a id="sym-1304647"></a>

## UKismetMathLibrary::NotEqual_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1044 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_Vector2DVector2D(FVector2D A,FVector2D B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector2D A is not equal to vector2D B (A != B) within a specified error tolerance
```

<a id="sym-1304648"></a>

## UKismetMathLibrary::Negated2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1048 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Negated2D(const FVector2D & A)
```

Комментарий исходника

```
Gets a negated copy of the vector.
```

<a id="sym-1304649"></a>

## UKismetMathLibrary::Set2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1057 · prototype

```
UE_INL_API void UKismetMathLibrary::Set2D(FVector2D & A,double X,double Y)
```

Комментарий исходника

```
Set the values of the vector directly.

@param InX New X coordinate.
@param InY New Y coordinate.
```

<a id="sym-1304650"></a>

## UKismetMathLibrary::ClampAxes2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1064 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::ClampAxes2D(FVector2D A,double MinAxisVal,double MaxAxisVal)
```

Комментарий исходника

```
Creates a copy of this vector with both axes clamped to the given range.
@return New vector with clamped axes.
```

<a id="sym-1304651"></a>

## UKismetMathLibrary::CrossProduct2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1068 · prototype

```
UE_INL_API double UKismetMathLibrary::CrossProduct2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns the cross product of two 2d vectors - see  http://mathworld.wolfram.com/CrossProduct.html
```

<a id="sym-1304652"></a>

## UKismetMathLibrary::Distance2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1078 · prototype

```
UE_INL_API double UKismetMathLibrary::Distance2D(FVector2D V1,FVector2D V2)
```

Комментарий исходника

```
Distance between two 2D points.

@param V1 The first point.
@param V2 The second point.
@return The distance between two 2D points.
```

<a id="sym-1304653"></a>

## UKismetMathLibrary::DistanceSquared2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1088 · prototype

```
UE_INL_API double UKismetMathLibrary::DistanceSquared2D(FVector2D V1,FVector2D V2)
```

Комментарий исходника

```
Squared distance between two 2D points.

@param V1 The first point.
@param V2 The second point.
@return The squared distance between two 2D points.
```

<a id="sym-1304654"></a>

## UKismetMathLibrary::DotProduct2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1092 · prototype

```
UE_INL_API double UKismetMathLibrary::DotProduct2D(FVector2D A,FVector2D B)
```

Комментарий исходника

```
Returns the dot product of two 2d vectors - see http://mathworld.wolfram.com/DotProduct.html
```

<a id="sym-1304655"></a>

## UKismetMathLibrary::GetAbs2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1100 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::GetAbs2D(FVector2D A)
```

Комментарий исходника

```
Get a copy of this vector with absolute value of each component.

@return A copy of this vector with absolute value of each component.
```

<a id="sym-1304656"></a>

## UKismetMathLibrary::GetAbsMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1108 · prototype

```
UE_INL_API double UKismetMathLibrary::GetAbsMax2D(FVector2D A)
```

Комментарий исходника

```
Get the maximum absolute value of the vector's components.

@return The maximum absolute value of the vector's components.
```

<a id="sym-1304657"></a>

## UKismetMathLibrary::GetMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1116 · prototype

```
UE_INL_API double UKismetMathLibrary::GetMax2D(FVector2D A)
```

Комментарий исходника

```
Get the maximum value of the vector's components.

@return The maximum value of the vector's components.
```

<a id="sym-1304658"></a>

## UKismetMathLibrary::GetMin2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1124 · prototype

```
UE_INL_API double UKismetMathLibrary::GetMin2D(FVector2D A)
```

Комментарий исходника

```
Get the minimum value of the vector's components.

@return The minimum value of the vector's components.
```

<a id="sym-1304659"></a>

## UKismetMathLibrary::GetRotated2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1133 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::GetRotated2D(FVector2D A,float AngleDeg)
```

Комментарий исходника

```
Rotates around axis (0,0,1)

@param AngleDeg Angle to rotate (in degrees)
@return Rotated Vector
```

<a id="sym-1304660"></a>

## UKismetMathLibrary::IsNearlyZero2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1142 · prototype

```
UE_INL_API bool UKismetMathLibrary::IsNearlyZero2D(const FVector2D & A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether vector is near to zero within a specified tolerance.

@param Tolerance Error tolerance.
@return true if vector is in tolerance to zero, otherwise false.
```

<a id="sym-1304661"></a>

## UKismetMathLibrary::IsZero2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1150 · prototype

```
UE_INL_API bool UKismetMathLibrary::IsZero2D(const FVector2D & A)
```

Комментарий исходника

```
Checks whether all components of the vector are exactly zero.

@return true if vector is exactly zero, otherwise false.
```

<a id="sym-1304662"></a>

## UKismetMathLibrary::Vector2DInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1162 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector2DInterpTo(FVector2D Current,FVector2D Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target based on distance from Current position, giving a nice smooth feeling when tracking a position.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated position
```

<a id="sym-1304663"></a>

## UKismetMathLibrary::Vector2DInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1174 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector2DInterpTo_Constant(FVector2D Current,FVector2D Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target at a constant rate.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed
@return		New interpolated position
```

<a id="sym-1304664"></a>

## UKismetMathLibrary::NormalSafe2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1184 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::NormalSafe2D(FVector2D A,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Gets a normalized copy of the vector, checking it is safe to do so based on the length.
Returns zero vector if vector length is too small to safely normalize.

@param Tolerance Minimum squared length of vector for normalization.
@return A normalized copy of the vector if safe, (0,0) otherwise.
```

<a id="sym-1304665"></a>

## UKismetMathLibrary::Normal2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1188 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Normal2D(FVector2D A)
```

Комментарий исходника

```
Returns a unit normal version of the 2D vector
```

<a id="sym-1304666"></a>

## UKismetMathLibrary::Normalize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1197 · prototype

```
UE_INL_API void UKismetMathLibrary::Normalize2D(FVector2D & A,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Normalize this vector in-place if it is large enough, set it to (0,0) otherwise.

@param Tolerance Minimum squared length of vector for normalization.
@see NormalSafe2D()
```

<a id="sym-1304667"></a>

## UKismetMathLibrary::Spherical2DToUnitCartesian

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1201 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Spherical2DToUnitCartesian(FVector2D A)
```

Комментарий исходника

```
Converts spherical coordinates on the unit sphere into a Cartesian unit length vector.
```

<a id="sym-1304668"></a>

## UKismetMathLibrary::ToDirectionAndLength2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1210 · prototype

```
UE_INL_API void UKismetMathLibrary::ToDirectionAndLength2D(FVector2D A,FVector2D & OutDir,double & OutLength)
```

Комментарий исходника

```
Util to convert this vector into a unit direction vector and its original length.

@param OutDir Reference passed in to store unit direction vector.
@param OutLength Reference passed in to store length of the vector.
```

<a id="sym-1304669"></a>

## UKismetMathLibrary::ToRounded2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1218 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::ToRounded2D(FVector2D A)
```

Комментарий исходника

```
Get this vector as a vector where each component has been rounded to the nearest int.

@return New FVector2D from this vector that is rounded.
```

<a id="sym-1304670"></a>

## UKismetMathLibrary::ToSign2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1227 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::ToSign2D(FVector2D A)
```

Комментарий исходника

```
Get a copy of the vector as sign only.
Each component is set to +1 or -1, with the sign of zero treated as +1.

@return A copy of the vector with each component set to +1 or -1
```

<a id="sym-1304671"></a>

## UKismetMathLibrary::VSize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1231 · prototype

```
UE_INL_API double UKismetMathLibrary::VSize2D(FVector2D A)
```

Комментарий исходника

```
Returns the length of a 2D Vector.
```

<a id="sym-1304672"></a>

## UKismetMathLibrary::VSize2DSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1235 · prototype

```
UE_INL_API double UKismetMathLibrary::VSize2DSquared(FVector2D A)
```

Комментарий исходника

```
Returns the squared length of a 2D Vector.
```

<a id="sym-1304673"></a>

## UKismetMathLibrary::Vector_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1244 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Zero()
```

Комментарий исходника

```
3D vector zero constant (0,0,0)
```

<a id="sym-1304674"></a>

## UKismetMathLibrary::Vector_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1248 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_One()
```

Комментарий исходника

```
3D vector one constant (1,1,1)
```

<a id="sym-1304675"></a>

## UKismetMathLibrary::Vector_Forward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1252 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Forward()
```

Комментарий исходника

```
3D vector Unreal forward direction constant (1,0,0)
```

<a id="sym-1304676"></a>

## UKismetMathLibrary::Vector_Backward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1256 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Backward()
```

Комментарий исходника

```
3D vector Unreal backward direction constant (-1,0,0)
```

<a id="sym-1304677"></a>

## UKismetMathLibrary::Vector_Up

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1260 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Up()
```

Комментарий исходника

```
3D vector Unreal up direction constant (0,0,1)
```

<a id="sym-1304678"></a>

## UKismetMathLibrary::Vector_Down

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1264 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Down()
```

Комментарий исходника

```
3D vector Unreal down direction constant (0,0,-1)
```

<a id="sym-1304679"></a>

## UKismetMathLibrary::Vector_Right

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1268 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Right()
```

Комментарий исходника

```
3D vector Unreal right direction constant (0,1,0)
```

<a id="sym-1304680"></a>

## UKismetMathLibrary::Vector_Left

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1272 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Left()
```

Комментарий исходника

```
3D vector Unreal left direction constant (0,-1,0)
```

<a id="sym-1304681"></a>

## UKismetMathLibrary::MakeVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1280 · prototype

```
UE_INL_API FVector UKismetMathLibrary::MakeVector(double X,double Y,double Z)
```

Комментарий исходника

```
Makes a vector {X, Y, Z}
```

<a id="sym-1304682"></a>

## UKismetMathLibrary::CreateVectorFromYawPitch

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1284 · prototype

```
FVector UKismetMathLibrary::CreateVectorFromYawPitch(float Yaw,float Pitch,float Length=1.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330398)

Комментарий исходника

```
Creates a directional vector from rotation values {Pitch, Yaw} supplied in degrees with specified Length
```

<a id="sym-1304683"></a>

## UKismetMathLibrary::Vector_Assign

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1292 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector_Assign(FVector & A,const FVector & InVector)
```

Комментарий исходника

```
Assign the values of the supplied vector.

@param InVector Vector to copy values from.
```

<a id="sym-1304684"></a>

## UKismetMathLibrary::Vector_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1302 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector_Set(FVector & A,double X,double Y,double Z)
```

Комментарий исходника

```
Set the values of the vector directly.

@param InX New X coordinate.
@param InY New Y coordinate.
@param InZ New Z coordinate.
```

<a id="sym-1304685"></a>

## UKismetMathLibrary::BreakVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1306 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakVector(FVector InVec,double & X,double & Y,double & Z)
```

Комментарий исходника

```
Breaks a vector apart into X, Y, Z
```

<a id="sym-1304686"></a>

## UKismetMathLibrary::Conv_VectorToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1310 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Conv_VectorToLinearColor(FVector InVec)
```

Комментарий исходника

```
Converts a vector to LinearColor
```

<a id="sym-1304687"></a>

## UKismetMathLibrary::Conv_VectorToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1314 · prototype

```
FTransform UKismetMathLibrary::Conv_VectorToTransform(FVector InLocation)
```

Комментарий исходника

```
Converts a vector to a transform. Uses vector as location
```

<a id="sym-1304688"></a>

## UKismetMathLibrary::Conv_VectorToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1318 · prototype

```
FVector2D UKismetMathLibrary::Conv_VectorToVector2D(FVector InVector)
```

Комментарий исходника

```
Converts a Vector to a Vector2D using the Vector's (X, Y) coordinates
```

<a id="sym-1304689"></a>

## UKismetMathLibrary::Conv_VectorToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1327 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Conv_VectorToRotator(FVector InVec)
```

Комментарий исходника

```
Return the FRotator orientation corresponding to the direction in which the vector points.
Sets Yaw and Pitch to the proper numbers, and sets Roll to zero because the roll can't be determined from a vector.

@return FRotator from the Vector's direction, without any roll.
```

<a id="sym-1304690"></a>

## UKismetMathLibrary::RotatorFromAxisAndAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1331 · prototype

```
FRotator UKismetMathLibrary::RotatorFromAxisAndAngle(FVector Axis,float Angle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330369)

Комментарий исходника

```
Create a rotation from an axis and supplied angle (in degrees)
```

<a id="sym-1304691"></a>

## UKismetMathLibrary::Conv_VectorToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1343 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Conv_VectorToQuaternion(FVector InVec)
```

Комментарий исходника

```
Return the Quaternion orientation corresponding to the direction in which the vector points.
Similar to the FRotator version, returns a result without roll such that it preserves the up vector.

@note If you don't care about preserving the up vector and just want the most direct rotation, you can use the faster
'FindBetweenVectors(ForwardVector, YourVector)' or 'FindBetweenNormals(...)' if you know the vector is of unit length.

@return Quaternion from the Vector's direction, without any roll.
```

<a id="sym-1304692"></a>

## UKismetMathLibrary::Vector_SlerpVectorToDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1354 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_SlerpVectorToDirection(FVector Vector,FVector Direction,double Alpha)
```

Комментарий исходника

```
Interpolate from a vector to the direction of another vector along a spherical path.

@param Vector Vector we interpolate from
@param Direction Target direction we interpolate to
@param Alpha interpolation amount, usually between 0-1
@return Vector after interpolating between Vector and Direction along a spherical path. The magnitude will remain the length of the starting vector.
```

<a id="sym-1304693"></a>

## UKismetMathLibrary::Vector_SlerpNormals

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1365 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_SlerpNormals(FVector NormalA,FVector NormalB,double Alpha)
```

Комментарий исходника

```
Interpolate from normalized vector A to normalized vector B along a spherical path.

@param NormalA Start direction of interpolation, must be normalized.
@param NormalB End target direction of interpolation, must be normalized.
@param Alpha interpolation amount, usually between 0-1
@return Vector after interpolating between A and B along a spherical path.
```

<a id="sym-1304694"></a>

## UKismetMathLibrary::Add_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1369 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Add_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Vector addition
```

<a id="sym-1304695"></a>

## UKismetMathLibrary::Add_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1373 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Add_VectorFloat(FVector A,double B)
```

Комментарий исходника

```
Adds a float to each component of a vector
```

<a id="sym-1304696"></a>

## UKismetMathLibrary::Add_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1377 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Add_VectorInt(FVector A,int32 B)
```

Комментарий исходника

```
Adds an integer to each component of a vector
```

<a id="sym-1304697"></a>

## UKismetMathLibrary::Subtract_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1381 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Subtract_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Vector subtraction
```

<a id="sym-1304698"></a>

## UKismetMathLibrary::Subtract_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1385 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Subtract_VectorFloat(FVector A,double B)
```

Комментарий исходника

```
Subtracts a float from each component of a vector
```

<a id="sym-1304699"></a>

## UKismetMathLibrary::Subtract_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1389 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Subtract_VectorInt(FVector A,int32 B)
```

Комментарий исходника

```
Subtracts an integer from each component of a vector
```

<a id="sym-1304700"></a>

## UKismetMathLibrary::Multiply_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1393 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Multiply_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Element-wise Vector multiplication (Result = {A.x*B.x, A.y*B.y, A.z*B.z})
```

<a id="sym-1304701"></a>

## UKismetMathLibrary::Multiply_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1397 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Multiply_VectorFloat(FVector A,double B)
```

Комментарий исходника

```
Scales Vector A by B
```

<a id="sym-1304702"></a>

## UKismetMathLibrary::Multiply_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1401 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Multiply_VectorInt(FVector A,int32 B)
```

Комментарий исходника

```
Scales Vector A by B
```

<a id="sym-1304703"></a>

## UKismetMathLibrary::Divide_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1405 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Divide_VectorVector(FVector A,FVector B=FVector (1.f,1.f,1.f))
```

Комментарий исходника

```
Element-wise Vector division (Result = {A.x/B.x, A.y/B.y, A.z/B.z})
```

<a id="sym-1304704"></a>

## UKismetMathLibrary::Divide_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1409 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Divide_VectorFloat(FVector A,double B=1.f)
```

Комментарий исходника

```
Vector divide by a float
```

<a id="sym-1304705"></a>

## UKismetMathLibrary::Divide_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1413 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Divide_VectorInt(FVector A,int32 B=1)
```

Комментарий исходника

```
Vector divide by an integer
```

<a id="sym-1304706"></a>

## UKismetMathLibrary::NegateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1417 · prototype

```
UE_INL_API FVector UKismetMathLibrary::NegateVector(FVector A)
```

Комментарий исходника

```
Negate a vector.
```

<a id="sym-1304707"></a>

## UKismetMathLibrary::EqualExactly_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1421 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualExactly_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Returns true if vector A is equal to vector B (A == B)
```

<a id="sym-1304708"></a>

## UKismetMathLibrary::EqualEqual_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1425 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_VectorVector(FVector A,FVector B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector A is equal to vector B (A == B) within a specified error tolerance
```

<a id="sym-1304709"></a>

## UKismetMathLibrary::NotEqualExactly_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1429 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqualExactly_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Returns true if vector A is not equal to vector B (A != B)
```

<a id="sym-1304710"></a>

## UKismetMathLibrary::NotEqual_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1433 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_VectorVector(FVector A,FVector B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector A is not equal to vector B (A != B) within a specified error tolerance
```

<a id="sym-1304711"></a>

## UKismetMathLibrary::Dot_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1437 · prototype

```
UE_INL_API double UKismetMathLibrary::Dot_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Returns the dot product of two 3d vectors - see http://mathworld.wolfram.com/DotProduct.html
```

<a id="sym-1304712"></a>

## UKismetMathLibrary::Cross_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1441 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Cross_VectorVector(FVector A,FVector B)
```

Комментарий исходника

```
Returns the cross product of two 3d vectors - see http://mathworld.wolfram.com/CrossProduct.html
```

<a id="sym-1304713"></a>

## UKismetMathLibrary::GreaterGreater_VectorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1445 · prototype

```
UE_INL_API FVector UKismetMathLibrary::GreaterGreater_VectorRotator(FVector A,FRotator B)
```

Комментарий исходника

```
Returns result of vector A rotated by Rotator B
```

<a id="sym-1304714"></a>

## UKismetMathLibrary::RotateAngleAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1449 · prototype

```
FVector UKismetMathLibrary::RotateAngleAxis(FVector InVect,float AngleDeg,FVector Axis)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330347)

Комментарий исходника

```
Returns result of vector A rotated by AngleDeg around Axis
```

<a id="sym-1304715"></a>

## UKismetMathLibrary::LessLess_VectorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1453 · prototype

```
UE_INL_API FVector UKismetMathLibrary::LessLess_VectorRotator(FVector A,FRotator B)
```

Комментарий исходника

```
Returns result of vector A rotated by the inverse of Rotator B
```

<a id="sym-1304716"></a>

## UKismetMathLibrary::Vector_UnwindEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1457 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector_UnwindEuler(FVector & A)
```

Комментарий исходника

```
When this vector contains Euler angles (degrees), ensure that angles are between +/-180
```

<a id="sym-1304717"></a>

## UKismetMathLibrary::ClampVectorSize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1461 · prototype

```
UE_INL_API FVector UKismetMathLibrary::ClampVectorSize(FVector A,double Min,double Max)
```

Комментарий исходника

```
Create a copy of this vector, with its magnitude/size/length clamped between Min and Max.
```

<a id="sym-1304718"></a>

## UKismetMathLibrary::Vector_ClampSize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1465 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ClampSize2D(FVector A,double Min,double Max)
```

Комментарий исходника

```
Create a copy of this vector, with the 2D magnitude/size/length clamped between Min and Max. Z is unchanged.
```

<a id="sym-1304719"></a>

## UKismetMathLibrary::Vector_ClampSizeMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1469 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ClampSizeMax(FVector A,double Max)
```

Комментарий исходника

```
Create a copy of this vector, with its maximum magnitude/size/length clamped to MaxSize.
```

<a id="sym-1304720"></a>

## UKismetMathLibrary::Vector_ClampSizeMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1473 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ClampSizeMax2D(FVector A,double Max)
```

Комментарий исходника

```
Create a copy of this vector, with the maximum 2D magnitude/size/length clamped to MaxSize. Z is unchanged.
```

<a id="sym-1304721"></a>

## UKismetMathLibrary::GetMinElement

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1477 · prototype

```
UE_INL_API double UKismetMathLibrary::GetMinElement(FVector A)
```

Комментарий исходника

```
Find the minimum element (X, Y or Z) of a vector
```

<a id="sym-1304722"></a>

## UKismetMathLibrary::GetMaxElement

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1481 · prototype

```
UE_INL_API double UKismetMathLibrary::GetMaxElement(FVector A)
```

Комментарий исходника

```
Find the maximum element (X, Y or Z) of a vector
```

<a id="sym-1304723"></a>

## UKismetMathLibrary::Vector_GetAbsMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1485 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_GetAbsMax(FVector A)
```

Комментарий исходника

```
Find the maximum absolute element (abs(X), abs(Y) or abs(Z)) of a vector
```

<a id="sym-1304724"></a>

## UKismetMathLibrary::Vector_GetAbsMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1489 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_GetAbsMin(FVector A)
```

Комментарий исходника

```
Find the minimum absolute element (abs(X), abs(Y) or abs(Z)) of a vector
```

<a id="sym-1304725"></a>

## UKismetMathLibrary::Vector_GetAbs

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1497 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_GetAbs(FVector A)
```

Комментарий исходника

```
Get a copy of this vector with absolute value of each component.

@return A copy of this vector with absolute value of each component.
```

<a id="sym-1304726"></a>

## UKismetMathLibrary::Vector_ComponentMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1501 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ComponentMin(FVector A,FVector B)
```

Комментарий исходника

```
Find the minimum elements (X, Y and Z) between the two vector's components
```

<a id="sym-1304727"></a>

## UKismetMathLibrary::Vector_ComponentMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1505 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ComponentMax(FVector A,FVector B)
```

Комментарий исходника

```
Find the maximum elements (X, Y and Z) between the two vector's components
```

<a id="sym-1304728"></a>

## UKismetMathLibrary::Vector_GetSignVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1514 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_GetSignVector(FVector A)
```

Комментарий исходника

```
Get a copy of the vector as sign only.
Each component is set to +1 or -1, with the sign of zero treated as +1.

@param A copy of the vector with each component set to +1 or -1
```

<a id="sym-1304729"></a>

## UKismetMathLibrary::Vector_GetProjection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1522 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_GetProjection(FVector A)
```

Комментарий исходника

```
Projects 2D components of vector based on Z.

@return Projected version of vector based on Z.
```

<a id="sym-1304730"></a>

## UKismetMathLibrary::Vector_HeadingAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1530 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_HeadingAngle(FVector A)
```

Комментарий исходника

```
Convert a direction vector into a 'heading' angle.

@return 'Heading' angle between +/-PI radians. 0 is pointing down +X.
```

<a id="sym-1304731"></a>

## UKismetMathLibrary::Vector_CosineAngle2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1539 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_CosineAngle2D(FVector A,FVector B)
```

Комментарий исходника

```
Returns the cosine of the angle between this vector and another projected onto the XY plane (no Z).

@param B the other vector to find the 2D cosine of the angle with.
@return The cosine.
```

<a id="sym-1304732"></a>

## UKismetMathLibrary::Vector_ToRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1547 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ToRadians(FVector A)
```

Комментарий исходника

```
Converts a vector containing degree values to a vector containing radian values.

@return Vector containing radian values
```

<a id="sym-1304733"></a>

## UKismetMathLibrary::Vector_ToDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1555 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ToDegrees(FVector A)
```

Комментарий исходника

```
Converts a vector containing radian values to a vector containing degree values.

@return Vector  containing degree values
```

<a id="sym-1304734"></a>

## UKismetMathLibrary::Vector_UnitCartesianToSpherical

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1562 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Vector_UnitCartesianToSpherical(FVector A)
```

Комментарий исходника

```
Converts a Cartesian unit vector into spherical coordinates on the unit sphere.
@return Output Theta will be in the range [0, PI], and output Phi will be in the range [-PI, PI].
```

<a id="sym-1304735"></a>

## UKismetMathLibrary::GetDirectionUnitVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1566 · prototype

```
UE_INL_API FVector UKismetMathLibrary::GetDirectionUnitVector(FVector From,FVector To)
```

Комментарий исходника

```
Find the unit direction vector from one position to another or (0,0,0) if positions are the same.
```

<a id="sym-1304736"></a>

## UKismetMathLibrary::GetYawPitchFromVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1570 · prototype

```
void UKismetMathLibrary::GetYawPitchFromVector(FVector InVec,float & Yaw,float & Pitch)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330399)

Комментарий исходника

```
Breaks a vector apart into Yaw, Pitch rotation values given in degrees. (non-clamped)
```

<a id="sym-1304737"></a>

## UKismetMathLibrary::GetAzimuthAndElevation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1575 · prototype

```
void UKismetMathLibrary::GetAzimuthAndElevation(FVector InDirection,const FTransform & ReferenceFrame,float & Azimuth,float & Elevation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330400)

Комментарий исходника

```
Breaks a direction vector apart into Azimuth (Yaw) and Elevation (Pitch) rotation values given in degrees. (non-clamped)
Relative to the provided reference frame (an Actor's WorldTransform for example)
```

<a id="sym-1304738"></a>

## UKismetMathLibrary::GetVectorArrayAverage

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1579 · prototype

```
FVector UKismetMathLibrary::GetVectorArrayAverage(const TArray<FVector> & Vectors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330361)

Комментарий исходника

```
Find the average of an array of vectors
```

<a id="sym-1304739"></a>

## UKismetMathLibrary::FTruncVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1583 · prototype

```
UE_INL_API FIntVector UKismetMathLibrary::FTruncVector(const FVector & InVector)
```

Комментарий исходника

```
Rounds A to an integer with truncation towards zero for each element in a vector.  (e.g. -1.7 truncated to -1, 2.8 truncated to 2)
```

<a id="sym-1304740"></a>

## UKismetMathLibrary::FTruncVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1587 · prototype

```
UE_INL_API FIntVector2 UKismetMathLibrary::FTruncVector2D(const FVector2D & InVector2D)
```

Комментарий исходника

```
Rounds A to an integer with truncation towards zero for each element in a vector2D.  (e.g. -1.7 truncated to -1, 2.8 truncated to 2)
```

<a id="sym-1304741"></a>

## UKismetMathLibrary::Vector_Distance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1597 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_Distance(FVector V1,FVector V2)
```

Комментарий исходника

```
Distance between two points.

@param V1 The first point.
@param V2 The second point.
@return The distance between two points.
```

<a id="sym-1304742"></a>

## UKismetMathLibrary::Vector_DistanceSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1607 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_DistanceSquared(FVector V1,FVector V2)
```

Комментарий исходника

```
Squared distance between two points.

@param V1 The first point.
@param V2 The second point.
@return The squared distance between two points.
```

<a id="sym-1304743"></a>

## UKismetMathLibrary::Vector_Distance2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1617 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_Distance2D(FVector V1,FVector V2)
```

Комментарий исходника

```
Euclidean distance between two points in the XY plane (ignoring Z).

@param V1 The first point.
@param V2 The second point.
@return The distance between two points in the XY plane.
```

<a id="sym-1304744"></a>

## UKismetMathLibrary::Vector_Distance2DSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1627 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector_Distance2DSquared(FVector V1,FVector V2)
```

Комментарий исходника

```
Squared euclidean distance between two points in the XY plane (ignoring Z).

@param V1 The first point.
@param V2 The second point.
@return The distance between two points in the XY plane.
```

<a id="sym-1304745"></a>

## UKismetMathLibrary::VSize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1631 · prototype

```
UE_INL_API double UKismetMathLibrary::VSize(FVector A)
```

Комментарий исходника

```
Returns the length of the vector
```

<a id="sym-1304746"></a>

## UKismetMathLibrary::VSizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1635 · prototype

```
UE_INL_API double UKismetMathLibrary::VSizeSquared(FVector A)
```

Комментарий исходника

```
Returns the squared length of the vector
```

<a id="sym-1304747"></a>

## UKismetMathLibrary::VSizeXY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1639 · prototype

```
UE_INL_API double UKismetMathLibrary::VSizeXY(FVector A)
```

Комментарий исходника

```
Returns the length of the vector's XY components.
```

<a id="sym-1304748"></a>

## UKismetMathLibrary::VSizeXYSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1643 · prototype

```
UE_INL_API double UKismetMathLibrary::VSizeXYSquared(FVector A)
```

Комментарий исходника

```
Returns the squared length of the vector's XY components.
```

<a id="sym-1304749"></a>

## UKismetMathLibrary::Vector_IsNearlyZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1652 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsNearlyZero(const FVector & A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether vector is near to zero within a specified tolerance.

@param Tolerance Error tolerance.
@return true if vector is in tolerance to zero, otherwise false.
```

<a id="sym-1304750"></a>

## UKismetMathLibrary::Vector_IsZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1660 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsZero(const FVector & A)
```

Комментарий исходника

```
Checks whether all components of the vector are exactly zero.

@return true if vector is exactly zero, otherwise false.
```

<a id="sym-1304751"></a>

## UKismetMathLibrary::Vector_IsNAN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1668 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsNAN(const FVector & A)
```

Комментарий исходника

```
Determines if any component is not a number (NAN)

@return true if one or more components is NAN, otherwise false.
```

<a id="sym-1304752"></a>

## UKismetMathLibrary::Vector_IsUniform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1677 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsUniform(const FVector & A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether all components of this vector are the same, within a tolerance.

@param Tolerance Error tolerance.
@return true if the vectors are equal within tolerance limits, false otherwise.
```

<a id="sym-1304753"></a>

## UKismetMathLibrary::Vector_IsUnit

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1685 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsUnit(const FVector & A,float SquaredLenthTolerance=1.e-4f)
```

Комментарий исходника

```
Determines if vector is normalized / unit (length 1) within specified squared tolerance.

@return true if unit, false otherwise.
```

<a id="sym-1304754"></a>

## UKismetMathLibrary::Vector_IsNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1693 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector_IsNormal(const FVector & A)
```

Комментарий исходника

```
Determines if vector is normalized / unit (length 1).

@return true if normalized, false otherwise.
```

<a id="sym-1304755"></a>

## UKismetMathLibrary::Normal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1703 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Normal(FVector A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Gets a normalized unit copy of the vector, ensuring it is safe to do so based on the length.
Returns zero vector if vector length is too small to safely normalize.

@param Tolerance Minimum squared vector length.
@return A normalized copy if safe, (0,0,0) otherwise.
```

<a id="sym-1304756"></a>

## UKismetMathLibrary::Vector_Normal2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1713 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Normal2D(FVector A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Gets a normalized unit copy of the 2D components of the vector, ensuring it is safe to do so. Z is set to zero. 
Returns zero vector if vector length is too small to normalize.

@param Tolerance Minimum squared vector length.
@return Normalized copy if safe, (0,0,0) otherwise.
```

<a id="sym-1304757"></a>

## UKismetMathLibrary::Vector_NormalUnsafe

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1721 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_NormalUnsafe(const FVector & A)
```

Комментарий исходника

```
Calculates normalized unit version of vector without checking for zero length.

@return Normalized version of vector.
```

<a id="sym-1304758"></a>

## UKismetMathLibrary::Vector_Normalize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1729 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector_Normalize(FVector & A,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Normalize this vector in-place if it is large enough or set it to (0,0,0) otherwise.

@param Tolerance Minimum squared length of vector for normalization.
```

<a id="sym-1304759"></a>

## UKismetMathLibrary::VLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1733 · prototype

```
UE_INL_API FVector UKismetMathLibrary::VLerp(FVector A,FVector B,float Alpha)
```

Комментарий исходника

```
Linearly interpolates between A and B based on Alpha (100% of A when Alpha=0 and 100% of B when Alpha=1)
```

<a id="sym-1304760"></a>

## UKismetMathLibrary::VEase

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1737 · prototype

```
FVector UKismetMathLibrary::VEase(FVector A,FVector B,float Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp=2,int32 Steps=2)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330348)

Комментарий исходника

```
Easing between A and B using a specified easing function
```

<a id="sym-1304761"></a>

## UKismetMathLibrary::VInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1749 · prototype

```
UE_INL_API FVector UKismetMathLibrary::VInterpTo(FVector Current,FVector Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target based on distance from Current position, giving a nice smooth feeling when tracking a position.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated position
```

<a id="sym-1304762"></a>

## UKismetMathLibrary::VInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1761 · prototype

```
UE_INL_API FVector UKismetMathLibrary::VInterpTo_Constant(FVector Current,FVector Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target at a constant rate.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed
@return		New interpolated position
```

<a id="sym-1304763"></a>

## UKismetMathLibrary::VectorSpringInterp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1780 · prototype

```
FVector UKismetMathLibrary::VectorSpringInterp(FVector Current,FVector Target,FVectorSpringState & SpringState,float Stiffness,float CriticalDampingFactor,float DeltaTime,float Mass=1.f,float TargetVelocityAmount=1.f,bool bClamp=false,FVector MinValue=FVector (-1.f),FVector MaxValue=FVector (1.f),bool bInitializeFromTarget=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330349)

Комментарий исходника

```
Uses a simple spring model to interpolate a vector from Current to Target.

@param Current               Current value
@param Target                Target value
@param SpringState           Data related to spring model (velocity, error, etc..) - Create a unique variable per spring
@param Stiffness             How stiff the spring model is (more stiffness means more oscillation around the target value)
@param CriticalDampingFactor How much damping to apply to the spring (0 means no damping, 1 means critically damped which means no oscillation)
@param DeltaTime             Time difference since the last update
@param Mass                  Multiplier that acts like mass on a spring
@param TargetVelocityAmount  If 1 then the target velocity will be calculated and used, which results following the target more closely/without lag. Values down to zero (recommended when using this to smooth data) will progressively disable this effect.
@param bClamp                Whether to use the Min/Max values to clamp the motion
@param MinValue              Clamps the minimum output value and cancels the velocity if it reaches this limit
@param MaxValue              Clamps the maximum output value and cancels the velocity if it reaches this limit
@param bInitializeFromTarget If set then the current value will be set from the target on the first update
```

<a id="sym-1304764"></a>

## UKismetMathLibrary::QuaternionSpringInterp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1800 · prototype

```
FQuat UKismetMathLibrary::QuaternionSpringInterp(FQuat Current,FQuat Target,FQuaternionSpringState & SpringState,float Stiffness,float CriticalDampingFactor,float DeltaTime,float Mass=1.f,float TargetVelocityAmount=1.f,bool bInitializeFromTarget=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330350)

Комментарий исходника

```
Uses a simple spring model to interpolate a quaternion from Current to Target.

@param Current               Current value
@param Target                Target value
@param SpringState           Data related to spring model (velocity, error, etc..) - Create a unique variable per spring
@param Stiffness             How stiff the spring model is (more stiffness means more oscillation around the target value)
@param CriticalDampingFactor How much damping to apply to the spring (0 means no damping, 1 means critically damped which means no oscillation)
@param DeltaTime             Time difference since the last update
@param Mass                  Multiplier that acts like mass on a spring
@param TargetVelocityAmount  If 1 then the target velocity will be calculated and used, which results following the target more closely/without lag. Values down to zero (recommended when using this to smooth data) will progressively disable this effect.
@param bInitializeFromTarget If set then the current value will be set from the target on the first update
```

<a id="sym-1304765"></a>

## UKismetMathLibrary::Vector_Reciprocal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1812 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_Reciprocal(const FVector & A)
```

Комментарий исходника

```
Gets the reciprocal of this vector, avoiding division by zero.
Zero components are set to BIG_NUMBER.

@return Reciprocal of this vector.
```

<a id="sym-1304766"></a>

## UKismetMathLibrary::GetReflectionVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1824 · prototype

```
UE_INL_API FVector UKismetMathLibrary::GetReflectionVector(FVector Direction,FVector SurfaceNormal)
```

Комментарий исходника

```
Given a direction vector and a surface normal, returns the vector reflected across the surface normal.
Produces a result like shining a laser at a mirror!

@param Direction Direction vector the ray is coming from.
@param SurfaceNormal A normal of the surface the ray should be reflected on.

@returns Reflected vector.
```

<a id="sym-1304767"></a>

## UKismetMathLibrary::MirrorVectorByNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1836 · prototype

```
UE_INL_API FVector UKismetMathLibrary::MirrorVectorByNormal(FVector InVect,FVector InNormal)
```

Комментарий исходника

```
Given a direction vector and a surface normal, returns the vector reflected across the surface normal.
Produces a result like shining a laser at a mirror!

@param InVect Direction vector the ray is coming from.
@param InNormal A normal of the surface the ray should be reflected on.

@returns Reflected vector.
```

<a id="sym-1304768"></a>

## UKismetMathLibrary::Vector_MirrorByPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1845 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_MirrorByPlane(FVector A,const FPlane & InPlane)
```

Комментарий исходника

```
Mirrors a vector about a plane.

@param Plane Plane to mirror about.
@return Mirrored vector.
```

<a id="sym-1304769"></a>

## UKismetMathLibrary::Vector_SnappedToGrid

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1854 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_SnappedToGrid(FVector InVect,float InGridSize)
```

Комментарий исходника

```
Gets a copy of this vector snapped to a grid.

@param InGridSize Grid dimension / step.
@return A copy of this vector snapped to a grid.
```

<a id="sym-1304770"></a>

## UKismetMathLibrary::Vector_BoundedToCube

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1863 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_BoundedToCube(FVector InVect,float InRadius)
```

Комментарий исходника

```
Get a copy of this vector, clamped inside of an axis aligned cube centered at the origin.

@param InRadius Half size of the cube (or radius of sphere circumscribed in the cube).
@return A copy of this vector, bound by cube.
```

<a id="sym-1304771"></a>

## UKismetMathLibrary::Vector_AddBounded

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1872 · prototype

```
void UKismetMathLibrary::Vector_AddBounded(FVector & A,FVector InAddVect,float InRadius)
```

Комментарий исходника

```
Add a vector to this and clamp the result to an axis aligned cube centered at the origin.

@param InAddVect Vector to add.
@param InRadius Half size of the cube.
```

<a id="sym-1304772"></a>

## UKismetMathLibrary::Vector_BoundedToBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1876 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_BoundedToBox(FVector InVect,FVector InBoxMin,FVector InBoxMax)
```

Комментарий исходника

```
Get a copy of this vector, clamped inside of the specified axis aligned cube.
```

<a id="sym-1304773"></a>

## UKismetMathLibrary::Vector_ProjectOnToNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1885 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Vector_ProjectOnToNormal(FVector V,FVector InNormal)
```

Комментарий исходника

```
Gets a copy of this vector projected onto the input vector, which is assumed to be unit length.

@param  InNormal Vector to project onto (assumed to be unit length).
@return Projected vector.
```

<a id="sym-1304774"></a>

## UKismetMathLibrary::ProjectVectorOnToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1896 · prototype

```
UE_INL_API FVector UKismetMathLibrary::ProjectVectorOnToVector(FVector V,FVector Target)
```

Комментарий исходника

```
Projects one vector (V) onto another (Target) and returns the projected vector.
If Target is nearly zero in length, returns the zero vector.

@param  V Vector to project.
@param  Target Vector on which we are projecting.
@return V projected on to Target.
```

<a id="sym-1304775"></a>

## UKismetMathLibrary::ProjectPointOnToPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1907 · prototype

```
UE_INL_API FVector UKismetMathLibrary::ProjectPointOnToPlane(FVector Point,FVector PlaneBase,FVector PlaneNormal)
```

Комментарий исходника

```
Projects/snaps a point onto a plane defined by a point on the plane and a plane normal.

@param  Point Point to project onto the plane.
@param  PlaneBase A point on the plane.
@param  PlaneNormal Normal of the plane.
@return Point projected onto the plane.
```

<a id="sym-1304776"></a>

## UKismetMathLibrary::ProjectVectorOnToPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1917 · prototype

```
UE_INL_API FVector UKismetMathLibrary::ProjectVectorOnToPlane(FVector V,FVector PlaneNormal)
```

Комментарий исходника

```
Projects a vector onto a plane defined by a normalized vector (PlaneNormal).

@param  V Vector to project onto the plane.
@param  PlaneNormal Normal of the plane.
@return Vector projected onto the plane.
```

<a id="sym-1304777"></a>

## UKismetMathLibrary::FindNearestPointsOnLineSegments

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1930 · prototype

```
UE_INL_API void UKismetMathLibrary::FindNearestPointsOnLineSegments(FVector Segment1Start,FVector Segment1End,FVector Segment2Start,FVector Segment2End,FVector & Segment1Point,FVector & Segment2Point)
```

Комментарий исходника

```
Find closest points between 2 segments.

@param	Segment1Start	Start of the 1st segment.
@param	Segment1End		End of the 1st segment.
@param	Segment2Start	Start of the 2nd segment.
@param	Segment2End		End of the 2nd segment.
@param	Segment1Point	Closest point on segment 1 to segment 2.
@param	Segment2Point	Closest point on segment 2 to segment 1.
```

<a id="sym-1304778"></a>

## UKismetMathLibrary::FindClosestPointOnSegment

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1941 · prototype

```
UE_INL_API FVector UKismetMathLibrary::FindClosestPointOnSegment(FVector Point,FVector SegmentStart,FVector SegmentEnd)
```

Комментарий исходника

```
Find the closest point on a segment to a given point.

@param Point			Point for which we find the closest point on the segment.
@param SegmentStart	Start of the segment.
@param SegmentEnd	End of the segment.
@return The closest point on the segment to the given point.
```

<a id="sym-1304779"></a>

## UKismetMathLibrary::FindClosestPointOnLine

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1952 · prototype

```
FVector UKismetMathLibrary::FindClosestPointOnLine(FVector Point,FVector LineOrigin,FVector LineDirection)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330360)

Комментарий исходника

```
Find the closest point on an infinite line to a given point.

@param Point			Point for which we find the closest point on the line.
@param LineOrigin	Point of reference on the line.
@param LineDirection Direction of the line. Not required to be normalized.
@return The closest point on the line to the given point.
```

<a id="sym-1304780"></a>

## UKismetMathLibrary::GetPointDistanceToSegment

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1963 · prototype

```
UE_INL_API float UKismetMathLibrary::GetPointDistanceToSegment(FVector Point,FVector SegmentStart,FVector SegmentEnd)
```

Комментарий исходника

```
Find the distance from a point to the closest point on a segment.

@param Point			Point for which we find the distance to the closest point on the segment.
@param SegmentStart	Start of the segment.
@param SegmentEnd		End of the segment.
@return The distance from the given point to the closest point on the segment.
```

<a id="sym-1304781"></a>

## UKismetMathLibrary::GetPointDistanceToLine

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1974 · prototype

```
UE_INL_API float UKismetMathLibrary::GetPointDistanceToLine(FVector Point,FVector LineOrigin,FVector LineDirection)
```

Комментарий исходника

```
Find the distance from a point to the closest point on an infinite line.

@param Point			Point for which we find the distance to the closest point on the line.
@param LineOrigin		Point of reference on the line.
@param LineDirection	Direction of the line. Not required to be normalized.
@return The distance from the given point to the closest point on the line.
```

<a id="sym-1304782"></a>

## UKismetMathLibrary::RandomUnitVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1978 · prototype

```
FVector UKismetMathLibrary::RandomUnitVector()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330357)

Комментарий исходника

```
Returns a random vector with length of 1
```

<a id="sym-1304783"></a>

## UKismetMathLibrary::RandomPointInBoundingBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1982 · prototype

```
UE_INL_API FVector UKismetMathLibrary::RandomPointInBoundingBox(const FVector Center,const FVector HalfSize)
```

Комментарий исходника

```
Returns a random point within the specified bounding box using the first vector as an origin and the second as the box extents.
```

<a id="sym-1304784"></a>

## UKismetMathLibrary::RandomPointInBoundingBox_Box

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1986 · prototype

```
UE_INL_API FVector UKismetMathLibrary::RandomPointInBoundingBox_Box(const FBox Box)
```

Комментарий исходника

```
Returns a random point within the specified bounding box.
```

<a id="sym-1304785"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 1994 · prototype

```
UE_INL_API FVector UKismetMathLibrary::RandomUnitVectorInConeInRadians(FVector ConeDir,float ConeHalfAngleInRadians)
```

Комментарий исходника

```
Returns a random vector with length of 1, within the specified cone, with uniform random distribution.
@param ConeDir					The base "center" direction of the cone.
@param ConeHalfAngleInRadians	The half-angle of the cone (from ConeDir to edge), in radians.
```

<a id="sym-1304786"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2002 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInConeInDegrees(FVector ConeDir,float ConeHalfAngleInDegrees)
```

AST · строки 2002–2005

```
2004 Возвращает RandomUnitVectorInConeInRadians(ConeDir, FMath::DegreesToRadians(ConeHalfAngleInDegrees))
```

<a id="sym-1304787"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2015 · prototype

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadians(FVector ConeDir,float MaxYawInRadians,float MaxPitchInRadians)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330358)

Комментарий исходника

```
Returns a random vector with length of 1, within the specified cone, with uniform random distribution.
The shape of the cone can be modified according to the yaw and pitch angles.

@param MaxYawInRadians	The yaw angle of the cone (from ConeDir to horizontal edge), in radians.
@param MaxPitchInRadians	The pitch angle of the cone (from ConeDir to vertical edge), in radians.
```

<a id="sym-1304788"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2025 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInDegrees(FVector ConeDir,float MaxYawInDegrees,float MaxPitchInDegrees)
```

AST · строки 2025–2028

```
2027 Возвращает RandomUnitVectorInEllipticalConeInRadians(ConeDir, FMath::DegreesToRadians(MaxYawInDegrees), FMath::DegreesToRadians(MaxPitchInDegrees))
```

<a id="sym-1304789"></a>

## UKismetMathLibrary::Vector4_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2037 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_Zero()
```

Комментарий исходника

```
4D vector zero constant (0,0,0)
```

<a id="sym-1304790"></a>

## UKismetMathLibrary::MakeVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2045 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::MakeVector4(double X,double Y,double Z,double W)
```

Комментарий исходника

```
Makes a 4D vector {X, Y, Z, W}
```

<a id="sym-1304791"></a>

## UKismetMathLibrary::BreakVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2049 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakVector4(const FVector4 & InVec,double & X,double & Y,double & Z,double & W)
```

Комментарий исходника

```
Breaks a 4D vector apart into X, Y, Z, W.
```

<a id="sym-1304792"></a>

## UKismetMathLibrary::Conv_Vector4ToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2053 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_Vector4ToVector(const FVector4 & InVector4)
```

Комментарий исходника

```
Converts a Vector4 to a Vector (dropping the W element)
```

<a id="sym-1304793"></a>

## UKismetMathLibrary::Conv_Vector4ToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2062 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Conv_Vector4ToRotator(const FVector4 & InVec)
```

Комментарий исходника

```
Return the FRotator orientation corresponding to the direction in which the vector points.
Sets Yaw and Pitch to the proper numbers, and sets Roll to zero because the roll can't be determined from a vector.

@return FRotator from the Vector's direction, without any roll.
```

<a id="sym-1304794"></a>

## UKismetMathLibrary::Conv_Vector4ToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2074 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Conv_Vector4ToQuaternion(const FVector4 & InVec)
```

Комментарий исходника

```
Return the Quaternion orientation corresponding to the direction in which the vector points.
Similar to the FRotator version, returns a result without roll such that it preserves the up vector.

@note If you don't care about preserving the up vector and just want the most direct rotation, you can use the faster
'FindBetweenVectors(ForwardVector, YourVector)' or 'FindBetweenNormals(...)' if you know the vector is of unit length.

@return Quaternion from the Vector's direction, without any roll.
```

<a id="sym-1304795"></a>

## UKismetMathLibrary::Add_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2078 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Add_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns addition of Vector A and Vector B (A + B)
```

<a id="sym-1304796"></a>

## UKismetMathLibrary::Subtract_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2082 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Subtract_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns subtraction of Vector B from Vector A (A - B)
```

<a id="sym-1304797"></a>

## UKismetMathLibrary::Multiply_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2086 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Multiply_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Element-wise Vector multiplication (Result = {A.x*B.x, A.y*B.y, A.z*B.z, A.w*B.w})
```

<a id="sym-1304798"></a>

## UKismetMathLibrary::Divide_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2090 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Divide_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Element-wise Vector divide (Result = {A.x/B.x, A.y/B.y, A.z/B.z, A.w/B.w})
```

<a id="sym-1304799"></a>

## UKismetMathLibrary::EqualExactly_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2094 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualExactly_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns true if vector A is equal to vector B (A == B)
```

<a id="sym-1304800"></a>

## UKismetMathLibrary::EqualEqual_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2098 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_Vector4Vector4(const FVector4 & A,const FVector4 & B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector A is equal to vector B (A == B) within a specified error tolerance
```

<a id="sym-1304801"></a>

## UKismetMathLibrary::NotEqualExactly_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2102 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqualExactly_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns true if vector A is not equal to vector B (A != B) within a specified error tolerance
```

<a id="sym-1304802"></a>

## UKismetMathLibrary::NotEqual_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2106 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_Vector4Vector4(const FVector4 & A,const FVector4 & B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if vector A is not equal to vector B (A != B) within a specified error tolerance
```

<a id="sym-1304803"></a>

## UKismetMathLibrary::Vector4_Negated

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2110 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_Negated(const FVector4 & A)
```

Комментарий исходника

```
Gets a negated copy of the vector. Equivalent to -Vector for scripts.
```

<a id="sym-1304804"></a>

## UKismetMathLibrary::Vector4_Assign

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2118 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector4_Assign(FVector4 & A,const FVector4 & InVector)
```

Комментарий исходника

```
Assign the values of the supplied vector.

@param InVector Vector to copy values from.
```

<a id="sym-1304805"></a>

## UKismetMathLibrary::Vector4_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2129 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector4_Set(FVector4 & A,double X,double Y,double Z,double W)
```

Комментарий исходника

```
Set the values of the vector directly.

@param InX New X coordinate.
@param InY New Y coordinate.
@param InZ New Z coordinate.
@param InW New W coordinate.
```

<a id="sym-1304806"></a>

## UKismetMathLibrary::Vector4_CrossProduct3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2133 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_CrossProduct3(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns the cross product of two vectors - see  http://mathworld.wolfram.com/CrossProduct.html
```

<a id="sym-1304807"></a>

## UKismetMathLibrary::Vector4_DotProduct

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2137 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_DotProduct(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns the dot product of two vectors - see http://mathworld.wolfram.com/DotProduct.html
```

<a id="sym-1304808"></a>

## UKismetMathLibrary::Vector4_DotProduct3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2141 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_DotProduct3(const FVector4 & A,const FVector4 & B)
```

Комментарий исходника

```
Returns the dot product of two vectors - see http://mathworld.wolfram.com/DotProduct.html The W element is ignored.
```

<a id="sym-1304809"></a>

## UKismetMathLibrary::Vector4_IsNAN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2149 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector4_IsNAN(const FVector4 & A)
```

Комментарий исходника

```
Determines if any component is not a number (NAN)

@return true if one or more components is NAN, otherwise false.
```

<a id="sym-1304810"></a>

## UKismetMathLibrary::Vector4_IsNearlyZero3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2158 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector4_IsNearlyZero3(const FVector4 & A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether vector is near to zero within a specified tolerance. The W element is ignored.

@param Tolerance Error tolerance.
@return true if vector is in tolerance to zero, otherwise false.
```

<a id="sym-1304811"></a>

## UKismetMathLibrary::Vector4_IsZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2166 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector4_IsZero(const FVector4 & A)
```

Комментарий исходника

```
Checks whether all components of the vector are exactly zero.

@return true if vector is exactly zero, otherwise false.
```

<a id="sym-1304812"></a>

## UKismetMathLibrary::Vector4_Size

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2170 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_Size(const FVector4 & A)
```

Комментарий исходника

```
Returns the length of the vector.
```

<a id="sym-1304813"></a>

## UKismetMathLibrary::Vector4_SizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2174 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_SizeSquared(const FVector4 & A)
```

Комментарий исходника

```
Returns the squared length of the vector.
```

<a id="sym-1304814"></a>

## UKismetMathLibrary::Vector4_Size3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2178 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_Size3(const FVector4 & A)
```

Комментарий исходника

```
Returns the length of the vector. The W element is ignored.
```

<a id="sym-1304815"></a>

## UKismetMathLibrary::Vector4_SizeSquared3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2182 · prototype

```
UE_INL_API double UKismetMathLibrary::Vector4_SizeSquared3(const FVector4 & A)
```

Комментарий исходника

```
Returns the squared length of the vector. The W element is ignored.
```

<a id="sym-1304816"></a>

## UKismetMathLibrary::Vector4_IsUnit3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2190 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector4_IsUnit3(const FVector4 & A,float SquaredLenthTolerance=1.e-4f)
```

Комментарий исходника

```
Determines if vector is normalized / unit (length 1) within specified squared tolerance. The W element is ignored.

@return true if unit, false otherwise.
```

<a id="sym-1304817"></a>

## UKismetMathLibrary::Vector4_IsNormal3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2198 · prototype

```
UE_INL_API bool UKismetMathLibrary::Vector4_IsNormal3(const FVector4 & A)
```

Комментарий исходника

```
Determines if vector is normalized / unit (length 1). The W element is ignored.

@return true if normalized, false otherwise.
```

<a id="sym-1304818"></a>

## UKismetMathLibrary::Vector4_Normal3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2208 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_Normal3(const FVector4 & A,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Gets a normalized unit copy of the vector, ensuring it is safe to do so based on the length. The W element is ignored and the returned vector has W=0.
Returns zero vector if vector length is too small to safely normalize.

@param Tolerance Minimum squared vector length.
@return A normalized copy if safe, (0,0,0) otherwise.
```

<a id="sym-1304819"></a>

## UKismetMathLibrary::Vector4_NormalUnsafe3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2216 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_NormalUnsafe3(const FVector4 & A)
```

Комментарий исходника

```
Calculates normalized unit version of vector without checking for zero length. The W element is ignored and the returned vector has W=0.

@return Normalized version of vector.
```

<a id="sym-1304820"></a>

## UKismetMathLibrary::Vector4_Normalize3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2224 · prototype

```
UE_INL_API void UKismetMathLibrary::Vector4_Normalize3(FVector4 & A,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Normalize this vector in-place if it is large enough or set it to (0,0,0,0) otherwise. The W element is ignored and the returned vector has W=0.

@param Tolerance Minimum squared length of vector for normalization.
```

<a id="sym-1304821"></a>

## UKismetMathLibrary::Vector4_MirrorByVector3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2237 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Vector4_MirrorByVector3(const FVector4 & Direction,const FVector4 & SurfaceNormal)
```

Комментарий исходника

```
Given a direction vector and a surface normal, returns the vector reflected across the surface normal.
Produces a result like shining a laser at a mirror!
The W element is ignored.

@param Direction Direction vector the ray is coming from.
@param SurfaceNormal A normal of the surface the ray should be reflected on.

@returns Reflected vector.
```

<a id="sym-1304822"></a>

## UKismetMathLibrary::TransformVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2245 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::TransformVector4(const FMatrix & Matrix,const FVector4 & Vec4)
```

Комментарий исходника

```
Transform the input vector4 by a provided matrix4x4 and returns the resulting vector4.

@return Transformed vector4.
```

<a id="sym-1304823"></a>

## UKismetMathLibrary::MakeRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2253 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotator(float Roll,float Pitch,float Yaw)
```

Комментарий исходника

```
Makes a rotator {Roll, Pitch, Yaw} from rotation values supplied in degrees
```

<a id="sym-1304824"></a>

## UKismetMathLibrary::MakeRotFromX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2260 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromX(const FVector & X)
```

Комментарий исходника

```
Builds a rotator given only a XAxis. Y and Z are unspecified but will be orthonormal. XAxis need not be normalized.
```

<a id="sym-1304825"></a>

## UKismetMathLibrary::MakeRotFromY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2264 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromY(const FVector & Y)
```

Комментарий исходника

```
Builds a rotation matrix given only a YAxis. X and Z are unspecified but will be orthonormal. YAxis need not be normalized.
```

<a id="sym-1304826"></a>

## UKismetMathLibrary::MakeRotFromZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2268 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromZ(const FVector & Z)
```

Комментарий исходника

```
Builds a rotation matrix given only a ZAxis. X and Y are unspecified but will be orthonormal. ZAxis need not be normalized.
```

<a id="sym-1304827"></a>

## UKismetMathLibrary::MakeRotFromXY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2272 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromXY(const FVector & X,const FVector & Y)
```

Комментарий исходника

```
Builds a matrix with given X and Y axes. X will remain fixed, Y may be changed minimally to enforce orthogonality. Z will be computed. Inputs need not be normalized.
```

<a id="sym-1304828"></a>

## UKismetMathLibrary::MakeRotFromXZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2276 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromXZ(const FVector & X,const FVector & Z)
```

Комментарий исходника

```
Builds a matrix with given X and Z axes. X will remain fixed, Z may be changed minimally to enforce orthogonality. Y will be computed. Inputs need not be normalized.
```

<a id="sym-1304829"></a>

## UKismetMathLibrary::MakeRotFromYX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2280 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromYX(const FVector & Y,const FVector & X)
```

Комментарий исходника

```
Builds a matrix with given Y and X axes. Y will remain fixed, X may be changed minimally to enforce orthogonality. Z will be computed. Inputs need not be normalized.
```

<a id="sym-1304830"></a>

## UKismetMathLibrary::MakeRotFromYZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2284 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromYZ(const FVector & Y,const FVector & Z)
```

Комментарий исходника

```
Builds a matrix with given Y and Z axes. Y will remain fixed, Z may be changed minimally to enforce orthogonality. X will be computed. Inputs need not be normalized.
```

<a id="sym-1304831"></a>

## UKismetMathLibrary::MakeRotFromZX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2288 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromZX(const FVector & Z,const FVector & X)
```

Комментарий исходника

```
Builds a matrix with given Z and X axes. Z will remain fixed, X may be changed minimally to enforce orthogonality. Y will be computed. Inputs need not be normalized.
```

<a id="sym-1304832"></a>

## UKismetMathLibrary::MakeRotFromZY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2292 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::MakeRotFromZY(const FVector & Z,const FVector & Y)
```

Комментарий исходника

```
Builds a matrix with given Z and Y axes. Z will remain fixed, Y may be changed minimally to enforce orthogonality. X will be computed. Inputs need not be normalized.
```

<a id="sym-1304833"></a>

## UKismetMathLibrary::MakeRotationFromAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2296 · prototype

```
FRotator UKismetMathLibrary::MakeRotationFromAxes(FVector Forward,FVector Right,FVector Up)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330402)

Комментарий исходника

```
Build a reference frame from three axes
```

<a id="sym-1304834"></a>

## UKismetMathLibrary::FindLookAtRotation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2300 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::FindLookAtRotation(const FVector & Start,const FVector & Target)
```

Комментарий исходника

```
Find a rotation for an object at Start location to point at Target location.
```

<a id="sym-1304835"></a>

## UKismetMathLibrary::FindRelativeLookAtRotation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2307 · prototype

```
FRotator UKismetMathLibrary::FindRelativeLookAtRotation(const FTransform & StartTransform,const FVector & TargetLocation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330403)

Комментарий исходника

```
Find a local rotation (range of [-180, 180]) for an object with StartTransform to point at TargetLocation. 
Useful for getting LookAt Azimuth or Pawn Aim Offset.
```

<a id="sym-1304836"></a>

## UKismetMathLibrary::BreakRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2311 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakRotator(FRotator InRot,float & Roll,float & Pitch,float & Yaw)
```

Комментарий исходника

```
Breaks apart a rotator into {Roll, Pitch, Yaw} angles in degrees
```

<a id="sym-1304837"></a>

## UKismetMathLibrary::BreakRotIntoAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2319 · prototype

```
void UKismetMathLibrary::BreakRotIntoAxes(const FRotator & InRot,FVector & X,FVector & Y,FVector & Z)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330401)

Комментарий исходника

```
Breaks apart a rotator into its component axes
```

<a id="sym-1304838"></a>

## UKismetMathLibrary::EqualEqual_RotatorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2323 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_RotatorRotator(FRotator A,FRotator B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if rotator A is equal to rotator B (A == B) within a specified error tolerance
```

<a id="sym-1304839"></a>

## UKismetMathLibrary::NotEqual_RotatorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2327 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_RotatorRotator(FRotator A,FRotator B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if rotator A is not equal to rotator B (A != B) within a specified error tolerance
```

<a id="sym-1304840"></a>

## UKismetMathLibrary::Multiply_RotatorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2331 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Multiply_RotatorFloat(FRotator A,float B)
```

Комментарий исходника

```
Returns rotator representing rotator A scaled by B
```

<a id="sym-1304841"></a>

## UKismetMathLibrary::Multiply_RotatorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2335 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Multiply_RotatorInt(FRotator A,int32 B)
```

Комментарий исходника

```
Returns rotator representing rotator A scaled by B
```

<a id="sym-1304842"></a>

## UKismetMathLibrary::ComposeRotators

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2339 · prototype

```
FRotator UKismetMathLibrary::ComposeRotators(FRotator A,FRotator B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330364)

Комментарий исходника

```
Combine 2 rotations to give you the resulting rotation of first applying A, then B.
```

<a id="sym-1304843"></a>

## UKismetMathLibrary::NegateRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2343 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::NegateRotator(FRotator A)
```

Комментарий исходника

```
Negate a rotator
```

<a id="sym-1304844"></a>

## UKismetMathLibrary::GetForwardVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2347 · prototype

```
FVector UKismetMathLibrary::GetForwardVector(FRotator InRot)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330395)

Комментарий исходника

```
Rotate the world forward vector by the given rotation
```

<a id="sym-1304845"></a>

## UKismetMathLibrary::GetRightVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2351 · prototype

```
FVector UKismetMathLibrary::GetRightVector(FRotator InRot)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330396)

Комментарий исходника

```
Rotate the world right vector by the given rotation
```

<a id="sym-1304846"></a>

## UKismetMathLibrary::GetUpVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2355 · prototype

```
FVector UKismetMathLibrary::GetUpVector(FRotator InRot)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330397)

Комментарий исходника

```
Rotate the world up vector by the given rotation
```

<a id="sym-1304847"></a>

## UKismetMathLibrary::Conv_RotatorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2359 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_RotatorToVector(FRotator InRot)
```

Комментарий исходника

```
Get the X direction vector after this rotation
```

<a id="sym-1304848"></a>

## UKismetMathLibrary::Conv_RotatorToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2363 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::Conv_RotatorToTransform(const FRotator & InRotator)
```

Комментарий исходника

```
Converts Rotator to Transform
```

<a id="sym-1304849"></a>

## UKismetMathLibrary::GetAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2367 · prototype

```
void UKismetMathLibrary::GetAxes(FRotator A,FVector & X,FVector & Y,FVector & Z)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330365)

Комментарий исходника

```
Get the reference frame direction vectors (axes) described by this rotation
```

<a id="sym-1304850"></a>

## UKismetMathLibrary::RandomRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2371 · prototype

```
FRotator UKismetMathLibrary::RandomRotator(bool bRoll=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330359)

Комментарий исходника

```
Generates a random rotation, with optional random roll.
```

<a id="sym-1304851"></a>

## UKismetMathLibrary::RLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2375 · prototype

```
FRotator UKismetMathLibrary::RLerp(FRotator A,FRotator B,float Alpha,bool bShortestPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330366)

Комментарий исходника

```
Linearly interpolates between A and B based on Alpha (100% of A when Alpha=0 and 100% of B when Alpha=1)
```

<a id="sym-1304852"></a>

## UKismetMathLibrary::REase

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2379 · prototype

```
FRotator UKismetMathLibrary::REase(FRotator A,FRotator B,float Alpha,bool bShortestPath,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp=2,int32 Steps=2)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330367)

Комментарий исходника

```
Easing between A and B using a specified easing function
```

<a id="sym-1304853"></a>

## UKismetMathLibrary::NormalizedDeltaRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2383 · prototype

```
FRotator UKismetMathLibrary::NormalizedDeltaRotator(FRotator A,FRotator B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330368)

Комментарий исходника

```
Normalized A-B
```

<a id="sym-1304854"></a>

## UKismetMathLibrary::ClampAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2392 · prototype

```
float UKismetMathLibrary::ClampAxis(float Angle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330370)

Комментарий исходника

```
Clamps an angle to the range of [0, 360].

@param Angle The angle to clamp.
@return The clamped angle.
```

<a id="sym-1304855"></a>

## UKismetMathLibrary::NormalizeAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2401 · prototype

```
float UKismetMathLibrary::NormalizeAxis(float Angle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330371)

Комментарий исходника

```
Clamps an angle to the range of [-180, 180].

@param Angle The Angle to clamp.
@return The clamped angle.
```

<a id="sym-1304856"></a>

## UKismetMathLibrary::Conv_MatrixToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2412 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::Conv_MatrixToTransform(const FMatrix & InMatrix)
```

Комментарий исходника

```
Converts a Matrix to a Transform 
(Assumes Matrix represents a transform)
```

<a id="sym-1304857"></a>

## UKismetMathLibrary::Conv_MatrixToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2418 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Conv_MatrixToRotator(const FMatrix & InMatrix)
```

Комментарий исходника

```
Converts a Matrix to a Rotator 
(Assumes Matrix represents a transform)
```

<a id="sym-1304858"></a>

## UKismetMathLibrary::Matrix_GetOrigin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2427 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_GetOrigin(const FMatrix & InMatrix)
```

Комментарий исходника

```
Get the origin of the co-ordinate system
(Assumes Matrix represents a transform)

@return co-ordinate system origin
```

<a id="sym-1304859"></a>

## UKismetMathLibrary::Matrix_Identity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2431 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_Identity()
```

Комментарий исходника

```
Identity matrix
```

<a id="sym-1304860"></a>

## UKismetMathLibrary::Multiply_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2440 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Multiply_MatrixMatrix(const FMatrix & A,const FMatrix & B)
```

Комментарий исходника

```
Gets the result of multiplying a Matrix to this.

@param Other The matrix to multiply this by.
@return The result of multiplication.
```

<a id="sym-1304861"></a>

## UKismetMathLibrary::Add_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2449 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Add_MatrixMatrix(const FMatrix & A,const FMatrix & B)
```

Комментарий исходника

```
Gets the result of adding a matrix to this.

@param Other The Matrix to add.
@return The result of addition.
```

<a id="sym-1304862"></a>

## UKismetMathLibrary::Multiply_MatrixFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2456 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Multiply_MatrixFloat(const FMatrix & A,double B)
```

Комментарий исходника

```
Multiplies all values of the matrix by a float.
If your Matrix represents a Transform that you wish to scale you should use Apply Scale instead
```

<a id="sym-1304863"></a>

## UKismetMathLibrary::EqualEqual_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2466 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_MatrixMatrix(const FMatrix & A,const FMatrix & B,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether another Matrix is equal to this, within specified tolerance.

@param Other The other Matrix.
@param Tolerance Error Tolerance.
@return true if two Matrix are equal, within specified tolerance, otherwise false.
```

<a id="sym-1304864"></a>

## UKismetMathLibrary::NotEqual_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2475 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_MatrixMatrix(const FMatrix & A,const FMatrix & B,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether another Matrix is not equal to this, within specified tolerance.

@param Other The other Matrix.
@return true if two Matrix are not equal, within specified tolerance, otherwise false.
```

<a id="sym-1304865"></a>

## UKismetMathLibrary::Matrix_TransformVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2482 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Matrix_TransformVector4(const FMatrix & M,FVector4 V)
```

Комментарий исходника

```
Transform a vector by the matrix.
(Assumes Matrix represents a transform)
```

<a id="sym-1304866"></a>

## UKismetMathLibrary::Matrix_TransformPosition

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2488 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Matrix_TransformPosition(const FMatrix & M,FVector V)
```

Комментарий исходника

```
Transform a location - will take into account translation part of the FMatrix.
(Assumes Matrix represents a transform)
```

<a id="sym-1304867"></a>

## UKismetMathLibrary::Matrix_InverseTransformPosition

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2494 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_InverseTransformPosition(const FMatrix & M,FVector V)
```

Комментарий исходника

```
Inverts the matrix and then transforms V - correctly handles scaling in this matrix.
(Assumes Matrix represents a transform)
```

<a id="sym-1304868"></a>

## UKismetMathLibrary::Matrix_TransformVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2502 · prototype

```
UE_INL_API FVector4 UKismetMathLibrary::Matrix_TransformVector(const FMatrix & M,FVector V)
```

Комментарий исходника

```
Transform a direction vector - will not take into account translation part of the FMatrix.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT.
(Assumes Matrix represents a transform)
```

<a id="sym-1304869"></a>

## UKismetMathLibrary::Matrix_InverseTransformVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2510 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_InverseTransformVector(const FMatrix & M,FVector V)
```

Комментарий исходника

```
Transform a direction vector by the inverse of this matrix - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
(Assumes Matrix represents a transform)
```

<a id="sym-1304870"></a>

## UKismetMathLibrary::Matrix_GetTransposed

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2514 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_GetTransposed(const FMatrix & M)
```

Комментарий исходника

```
Transpose.
```

<a id="sym-1304871"></a>

## UKismetMathLibrary::Matrix_GetDeterminant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2518 · prototype

```
UE_INL_API float UKismetMathLibrary::Matrix_GetDeterminant(const FMatrix & M)
```

Комментарий исходника

```
@return determinant of this matrix.
```

<a id="sym-1304872"></a>

## UKismetMathLibrary::Matrix_GetRotDeterminant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2524 · prototype

```
UE_INL_API float UKismetMathLibrary::Matrix_GetRotDeterminant(const FMatrix & M)
```

Комментарий исходника

```
@return the determinant of rotation 3x3 matrix 
(Assumes Top Left 3x3 Submatrix represents a Rotation)
```

<a id="sym-1304873"></a>

## UKismetMathLibrary::Matrix_GetInverse

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2528 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_GetInverse(const FMatrix & M)
```

Комментарий исходника

```
Get the inverse of the Matrix. Handles nil matrices.
```

<a id="sym-1304874"></a>

## UKismetMathLibrary::Matrix_GetTransposeAdjoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2532 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_GetTransposeAdjoint(const FMatrix & M)
```

Комментарий исходника

```
Get the Transose Adjoint of the Matrix.
```

<a id="sym-1304875"></a>

## UKismetMathLibrary::Matrix_RemoveScaling

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2538 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_RemoveScaling(FMatrix & M,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Remove any scaling from this matrix (ie magnitude of each row is 1) with error Tolerance
(Assumes Matrix represents a transform)
```

<a id="sym-1304876"></a>

## UKismetMathLibrary::Matrix_GetMatrixWithoutScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2544 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_GetMatrixWithoutScale(const FMatrix & M,float Tolerance=1.e-8f)
```

Комментарий исходника

```
Returns matrix after RemoveScaling with error Tolerance
(Assumes Matrix represents a transform)
```

<a id="sym-1304877"></a>

## UKismetMathLibrary::Matrix_GetScaleVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2550 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_GetScaleVector(const FMatrix & M,float Tolerance=1.e-8f)
```

Комментарий исходника

```
return a 3D scale vector calculated from this matrix (where each component is the magnitude of a row vector) with error Tolerance.
(Assumes Matrix represents a transform)
```

<a id="sym-1304878"></a>

## UKismetMathLibrary::Matrix_RemoveTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2556 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_RemoveTranslation(const FMatrix & M)
```

Комментарий исходника

```
Remove any translation from this matrix
(Assumes Matrix represents a transform)
```

<a id="sym-1304879"></a>

## UKismetMathLibrary::Matrix_ConcatenateTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2562 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_ConcatenateTranslation(const FMatrix & M,FVector Translation)
```

Комментарий исходника

```
Returns a matrix with an additional translation concatenated.
(Assumes Matrix represents a transform)
```

<a id="sym-1304880"></a>

## UKismetMathLibrary::Matrix_ContainsNaN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2566 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_ContainsNaN(const FMatrix & M)
```

Комментарий исходника

```
Returns true if any element of this matrix is NaN
```

<a id="sym-1304881"></a>

## UKismetMathLibrary::Matrix_ScaleTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2572 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_ScaleTranslation(const FMatrix & M,FVector Scale3D)
```

Комментарий исходника

```
Scale the translation part of the matrix by the supplied vector.
(Assumes Matrix represents a transform)
```

<a id="sym-1304882"></a>

## UKismetMathLibrary::Matrix_GetMaximumAxisScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2578 · prototype

```
UE_INL_API float UKismetMathLibrary::Matrix_GetMaximumAxisScale(const FMatrix & M)
```

Комментарий исходника

```
@return the maximum magnitude of any row of the matrix.
(Assumes Matrix represents a transform)
```

<a id="sym-1304883"></a>

## UKismetMathLibrary::Matrix_ApplyScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2584 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_ApplyScale(const FMatrix & M,float Scale)
```

Комментарий исходника

```
Apply Scale to this matrix
(Assumes Matrix represents a transform)
```

<a id="sym-1304884"></a>

## UKismetMathLibrary::Matrix_GetScaledAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2594 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_GetScaledAxis(const FMatrix & M,TEnumAsByte<EAxis::Type> Axis)
```

Комментарий исходника

```
get axis of this matrix scaled by the scale of the matrix
(Assumes Matrix represents a transform)

@param i index into the axis of the matrix
@ return vector of the axis
```

<a id="sym-1304885"></a>

## UKismetMathLibrary::Matrix_GetScaledAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2605 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_GetScaledAxes(const FMatrix & M,FVector & X,FVector & Y,FVector & Z)
```

Комментарий исходника

```
get axes of this matrix scaled by the scale of the matrix
(Assumes Matrix represents a transform)

@param X axes returned to this param
@param Y axes returned to this param
@param Z axes returned to this param
```

<a id="sym-1304886"></a>

## UKismetMathLibrary::Matrix_GetUnitAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2615 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_GetUnitAxis(const FMatrix & M,TEnumAsByte<EAxis::Type> Axis)
```

Комментарий исходника

```
get unit length axis of this matrix
(Assumes Matrix represents a transform)

@param i index into the axis of the matrix
@return vector of the axis
```

<a id="sym-1304887"></a>

## UKismetMathLibrary::Matrix_GetUnitAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2626 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_GetUnitAxes(const FMatrix & M,FVector & X,FVector & Y,FVector & Z)
```

Комментарий исходника

```
get unit length axes of this matrix
(Assumes Matrix represents a transform)

@param X axes returned to this param
@param Y axes returned to this param
@param Z axes returned to this param
```

<a id="sym-1304888"></a>

## UKismetMathLibrary::Matrix_SetAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2636 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_SetAxis(FMatrix & M,TEnumAsByte<EAxis::Type> Axis,FVector AxisVector)
```

Комментарий исходника

```
set an axis of this matrix
(Assumes Matrix represents a transform)

@param i index into the axis of the matrix
@param Axis vector of the axis
```

<a id="sym-1304889"></a>

## UKismetMathLibrary::Matrix_SetOrigin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2642 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_SetOrigin(FMatrix & M,FVector NewOrigin)
```

Комментарий исходника

```
Set the origin of the coordinate system to the given vector
(Assumes Matrix represents a transform)
```

<a id="sym-1304890"></a>

## UKismetMathLibrary::Matrix_GetColumn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2651 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Matrix_GetColumn(const FMatrix & M,TEnumAsByte<EMatrixColumns::Type> Column)
```

Комментарий исходника

```
get a column of this matrix

@param i index into the column of the matrix
@return vector of the column
```

<a id="sym-1304891"></a>

## UKismetMathLibrary::Matrix_SetColumn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2654 · prototype

```
UE_INL_API void UKismetMathLibrary::Matrix_SetColumn(FMatrix & M,TEnumAsByte<EMatrixColumns::Type> Column,FVector Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1304892"></a>

## UKismetMathLibrary::Matrix_GetRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2662 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Matrix_GetRotator(const FMatrix & M)
```

Комментарий исходника

```
Get the rotator representation of this matrix
(Assumes Matrix represents a transform)
@return rotator representation of this matrix
```

<a id="sym-1304893"></a>

## UKismetMathLibrary::Matrix_ToQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2671 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Matrix_ToQuat(const FMatrix & M)
```

Комментарий исходника

```
Transform a rotation matrix into a quaternion.
(Assumes Matrix represents a transform)

@warning rotation part will need to be unit length for this to be right!
```

<a id="sym-1304894"></a>

## UKismetMathLibrary::Matrix_GetFrustumNearPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2680 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumNearPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the near plane of the Frustum of this matrix 
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the near plane of the Frustum of this matrix
```

<a id="sym-1304895"></a>

## UKismetMathLibrary::Matrix_GetFrustumFarPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2687 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumFarPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the far plane of the Frustum of this matrix
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the far plane of the Frustum of this matrix
```

<a id="sym-1304896"></a>

## UKismetMathLibrary::Matrix_GetFrustumLeftPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2694 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumLeftPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the left plane of the Frustum of this matrix
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the left plane of the Frustum of this matrix
```

<a id="sym-1304897"></a>

## UKismetMathLibrary::Matrix_GetFrustumRightPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2701 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumRightPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the right plane of the Frustum of this matrix
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the right plane of the Frustum of this matrix
```

<a id="sym-1304898"></a>

## UKismetMathLibrary::Matrix_GetFrustumTopPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2708 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumTopPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the top plane of the Frustum of this matrix
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the top plane of the Frustum of this matrix
```

<a id="sym-1304899"></a>

## UKismetMathLibrary::Matrix_GetFrustumBottomPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2715 · prototype

```
UE_INL_API bool UKismetMathLibrary::Matrix_GetFrustumBottomPlane(const FMatrix & M,FPlane & OutPlane)
```

Комментарий исходника

```
Get the bottom plane of the Frustum of this matrix
(Assumes Matrix represents a View Projection Matrix)
@param OutPlane the bottom plane of the Frustum of this matrix
```

<a id="sym-1304900"></a>

## UKismetMathLibrary::Matrix_Mirror

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2722 · prototype

```
UE_INL_API FMatrix UKismetMathLibrary::Matrix_Mirror(const FMatrix & M,TEnumAsByte<EAxis::Type> MirrorAxis,TEnumAsByte<EAxis::Type> FlipAxis)
```

Комментарий исходника

```
Utility for mirroring this transform across a certain plane, and flipping one of the axis as well.
(Assumes Matrix represents a transform)
```

<a id="sym-1304901"></a>

## UKismetMathLibrary::Quat_Identity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2730 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Identity()
```

Комментарий исходника

```
Identity quaternion constant
```

<a id="sym-1304902"></a>

## UKismetMathLibrary::EqualEqual_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2738 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_QuatQuat(const FQuat & A,const FQuat & B,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if Quaternion A is equal to Quaternion B (A == B) within a specified error tolerance
```

<a id="sym-1304903"></a>

## UKismetMathLibrary::NotEqual_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2742 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_QuatQuat(const FQuat & A,const FQuat & B,float ErrorTolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if Quat A is not equal to Quat B (A != B) within a specified error tolerance
```

<a id="sym-1304904"></a>

## UKismetMathLibrary::Add_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2746 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Add_QuatQuat(const FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Returns addition of Vector A and Vector B (A + B)
```

<a id="sym-1304905"></a>

## UKismetMathLibrary::Subtract_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2750 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Subtract_QuatQuat(const FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Returns subtraction of Vector B from Vector A (A - B)
```

<a id="sym-1304906"></a>

## UKismetMathLibrary::MakeQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2754 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::MakeQuat(float X,float Y,float Z,float W)
```

Комментарий исходника

```
Makes a quat {X, Y, Z, W}
```

<a id="sym-1304907"></a>

## UKismetMathLibrary::BreakQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2758 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakQuat(const FQuat & InQuat,float & X,float & Y,float & Z,float & W)
```

Комментарий исходника

```
Breaks a quat apart into X, Y, Z, W
```

<a id="sym-1304908"></a>

## UKismetMathLibrary::Multiply_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2770 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Multiply_QuatQuat(const FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Gets the result of multiplying two quaternions (A * B).

Order matters when composing quaternions: C = A * B will yield a quaternion C that logically
first applies B then A to any subsequent transformation (right first, then left).

@param B The Quaternion to multiply by.
@return The result of multiplication (A * B).
```

<a id="sym-1304909"></a>

## UKismetMathLibrary::Quat_IsIdentity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2780 · prototype

```
UE_INL_API bool UKismetMathLibrary::Quat_IsIdentity(const FQuat & Q,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Checks whether this Quaternion is an Identity Quaternion.
Assumes Quaternion tested is normalized.

@param Tolerance Error tolerance for comparison with Identity Quaternion.
@return true if Quaternion is a normalized Identity Quaternion.
```

<a id="sym-1304910"></a>

## UKismetMathLibrary::Quat_IsNormalized

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2784 · prototype

```
UE_INL_API bool UKismetMathLibrary::Quat_IsNormalized(const FQuat & Q)
```

Комментарий исходника

```
Return true if this quaternion is normalized
```

<a id="sym-1304911"></a>

## UKismetMathLibrary::Quat_IsFinite

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2788 · prototype

```
UE_INL_API bool UKismetMathLibrary::Quat_IsFinite(const FQuat & Q)
```

Комментарий исходника

```
Determine if all the values  are finite (not NaN nor Inf) in this Quat.
```

<a id="sym-1304912"></a>

## UKismetMathLibrary::Quat_IsNonFinite

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2792 · prototype

```
UE_INL_API bool UKismetMathLibrary::Quat_IsNonFinite(const FQuat & Q)
```

Комментарий исходника

```
Determine if there are any non-finite values (NaN or Inf) in this Quat.
```

<a id="sym-1304913"></a>

## UKismetMathLibrary::Quat_AngularDistance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2801 · prototype

```
UE_INL_API float UKismetMathLibrary::Quat_AngularDistance(const FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Find the angular distance/difference between two rotation quaternions.

@param B Quaternion to find angle distance to
@return angular distance in radians
```

<a id="sym-1304914"></a>

## UKismetMathLibrary::Quat_EnforceShortestArcWith

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2805 · prototype

```
UE_INL_API void UKismetMathLibrary::Quat_EnforceShortestArcWith(FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Modify the quaternion to ensure that the delta between it and B represents the shortest possible rotation angle.
```

<a id="sym-1304915"></a>

## UKismetMathLibrary::Quat_GetShortestArcWith

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2809 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_GetShortestArcWith(const FQuat & A,const FQuat & B)
```

Комментарий исходника

```
Returns the version of this quaternion that represents the shortest rotation angle to the other quaternion
```

<a id="sym-1304916"></a>

## UKismetMathLibrary::Quat_Euler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2813 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_Euler(const FQuat & Q)
```

Комментарий исходника

```
Convert a Quaternion into floating-point Euler angles (in degrees).
```

<a id="sym-1304917"></a>

## UKismetMathLibrary::Quat_Exp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2821 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Exp(const FQuat & Q)
```

Комментарий исходника

```
Used in combination with Log().
Assumes a quaternion with W=0 and V=theta*v (where |v| = 1).
Exp(q) = (sin(theta)*v, cos(theta))
```

<a id="sym-1304918"></a>

## UKismetMathLibrary::Quat_GetAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2825 · prototype

```
UE_INL_API float UKismetMathLibrary::Quat_GetAngle(const FQuat & Q)
```

Комментарий исходника

```
Get the angle of this quaternion in radians
```

<a id="sym-1304919"></a>

## UKismetMathLibrary::Quat_GetAxisX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2829 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_GetAxisX(const FQuat & Q)
```

Комментарий исходника

```
Get the forward direction (X axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304920"></a>

## UKismetMathLibrary::Quat_GetAxisY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2833 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_GetAxisY(const FQuat & Q)
```

Комментарий исходника

```
Get the right direction (Y axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304921"></a>

## UKismetMathLibrary::Quat_GetAxisZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2837 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_GetAxisZ(const FQuat & Q)
```

Комментарий исходника

```
Get the up direction (Z axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304922"></a>

## UKismetMathLibrary::Quat_VectorForward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2841 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_VectorForward(const FQuat & Q)
```

Комментарий исходника

```
Get the forward direction (X axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304923"></a>

## UKismetMathLibrary::Quat_VectorRight

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2845 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_VectorRight(const FQuat & Q)
```

Комментарий исходника

```
Get the right direction (Y axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304924"></a>

## UKismetMathLibrary::Quat_VectorUp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2849 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_VectorUp(const FQuat & Q)
```

Комментарий исходника

```
Get the up direction (Z axis) after it has been rotated by this Quaternion.
```

<a id="sym-1304925"></a>

## UKismetMathLibrary::Quat_Normalize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2858 · prototype

```
UE_INL_API void UKismetMathLibrary::Quat_Normalize(FQuat & Q,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Normalize this quaternion if it is large enough as compared to the supplied tolerance.
If it is too small then set it to the identity quaternion.

@param Tolerance Minimum squared length of quaternion for normalization.
```

<a id="sym-1304926"></a>

## UKismetMathLibrary::Quat_Normalized

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2867 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Normalized(const FQuat & Q,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Get a normalized copy of this quaternion.
If it is too small, returns an identity quaternion.

@param Tolerance Minimum squared length of quaternion for normalization.
```

<a id="sym-1304927"></a>

## UKismetMathLibrary::Quat_GetRotationAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2875 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_GetRotationAxis(const FQuat & Q)
```

Комментарий исходника

```
Get the axis of rotation of the Quaternion.
This is the axis around which rotation occurs to transform the canonical coordinate system to the target orientation.
For the identity Quaternion which has no such rotation, FVector(1,0,0) is returned.
```

<a id="sym-1304928"></a>

## UKismetMathLibrary::Quat_Inversed

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2879 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Inversed(const FQuat & Q)
```

Комментарий исходника

```
Return an inversed copy of this quaternion.
```

<a id="sym-1304929"></a>

## UKismetMathLibrary::Quat_Log

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2883 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Log(const FQuat & Q)
```

Комментарий исходника

```
Quaternion with W=0 and V=theta*v. Used in combination with Exp().
```

<a id="sym-1304930"></a>

## UKismetMathLibrary::Quat_SetComponents

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2887 · prototype

```
UE_INL_API void UKismetMathLibrary::Quat_SetComponents(FQuat & Q,float X,float Y,float Z,float W)
```

Комментарий исходника

```
Set X, Y, Z, W components of Quaternion.
```

<a id="sym-1304931"></a>

## UKismetMathLibrary::Quat_SetFromEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2896 · prototype

```
UE_INL_API void UKismetMathLibrary::Quat_SetFromEuler(FQuat & Q,const FVector & Euler)
```

Комментарий исходника

```
Convert a vector of floating-point Euler angles (in degrees) into a Quaternion.

@param Q Quaternion to update
@param Euler the Euler angles
```

<a id="sym-1304932"></a>

## UKismetMathLibrary::Quat_MakeFromEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2905 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_MakeFromEuler(const FVector & Euler)
```

Комментарий исходника

```
Convert a vector of floating-point Euler angles (in degrees) into a Quaternion.

@param Euler the Euler angles
@return constructed Quat
```

<a id="sym-1304933"></a>

## UKismetMathLibrary::Quat_Rotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2909 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::Quat_Rotator(const FQuat & Q)
```

Комментарий исходника

```
Converts to Rotator representation of this Quaternion.
```

<a id="sym-1304934"></a>

## UKismetMathLibrary::Conv_RotatorToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2913 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Conv_RotatorToQuaternion(FRotator InRot)
```

Комментарий исходника

```
Converts to Quaternion representation of this Rotator.
```

<a id="sym-1304935"></a>

## UKismetMathLibrary::Quat_ToRotationVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2921 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_ToRotationVector(const FQuat & Q)
```

Комментарий исходника

```
Get the rotation vector corresponding to this quaternion. 
The direction of the vector represents the rotation axis, 
and the magnitude the angle in degrees.
```

<a id="sym-1304936"></a>

## UKismetMathLibrary::Quat_MakeFromRotationVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2929 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_MakeFromRotationVector(const FVector & V)
```

Комментарий исходника

```
Constructs a quaternion corresponding to the rotation vector. 
The direction of the vector represents the rotation axis, 
and the magnitude the angle in degrees.
```

<a id="sym-1304937"></a>

## UKismetMathLibrary::Quat_Size

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2937 · prototype

```
UE_INL_API float UKismetMathLibrary::Quat_Size(const FQuat & Q)
```

Комментарий исходника

```
Get the length of the quaternion.

@return The length of the quaternion.
```

<a id="sym-1304938"></a>

## UKismetMathLibrary::Quat_SizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2945 · prototype

```
UE_INL_API float UKismetMathLibrary::Quat_SizeSquared(const FQuat & Q)
```

Комментарий исходника

```
Get the squared length of the quaternion.

@return The squared length of the quaternion.
```

<a id="sym-1304939"></a>

## UKismetMathLibrary::Quat_RotateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2954 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_RotateVector(const FQuat & Q,const FVector & V)
```

Комментарий исходника

```
Rotate a vector by this quaternion.

@param V the vector to be rotated
@return vector after rotation
```

<a id="sym-1304940"></a>

## UKismetMathLibrary::Quat_UnrotateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2963 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Quat_UnrotateVector(const FQuat & Q,const FVector & V)
```

Комментарий исходника

```
Rotate a vector by the inverse of this quaternion.

@param V the vector to be rotated
@return vector after rotation by the inverse of this quaternion.
```

<a id="sym-1304941"></a>

## UKismetMathLibrary::Quat_Slerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2974 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_Slerp(const FQuat & A,const FQuat & B,double Alpha)
```

Комментарий исходника

```
Spherical interpolation between Quaternions. Result is normalized.

@param A The starting quat we interp from
@param B The target quat we interp to
@param Alpha The interpolation amount, usually 0 to 1.
@return Quat after spherical interpolation
```

<a id="sym-1304942"></a>

## UKismetMathLibrary::Quat_FindBetweenVectors

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2984 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_FindBetweenVectors(FVector Start,FVector End)
```

Комментарий исходника

```
Generates the 'smallest' (geodesic) rotation around a sphere between two vectors of arbitrary length.

@param Start Vector the rotation starts from
@param End Vector the rotation ends at
@return Quat that will rotate from Start to End
```

<a id="sym-1304943"></a>

## UKismetMathLibrary::Quat_FindBetweenNormals

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 2994 · prototype

```
UE_INL_API FQuat UKismetMathLibrary::Quat_FindBetweenNormals(FVector StartNormal,FVector EndNormal)
```

Комментарий исходника

```
Generates the 'smallest' (geodesic) rotation around a sphere between two normals (assumed to be unit length).

@param Start Normalized vector the rotation starts from
@param End Normalized vector the rotation ends at
@return Quat that will rotate from Start to End
```

<a id="sym-1304944"></a>

## UKismetMathLibrary::LinearColor_White

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3002 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_White()
```

Комментарий исходника

```
White linear color
```

<a id="sym-1304945"></a>

## UKismetMathLibrary::LinearColor_Gray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3006 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Gray()
```

Комментарий исходника

```
Grey linear color
```

<a id="sym-1304946"></a>

## UKismetMathLibrary::LinearColor_Black

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3010 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Black()
```

Комментарий исходника

```
Black linear color
```

<a id="sym-1304947"></a>

## UKismetMathLibrary::LinearColor_Red

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3014 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Red()
```

Комментарий исходника

```
Red linear color
```

<a id="sym-1304948"></a>

## UKismetMathLibrary::LinearColor_Green

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3018 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Green()
```

Комментарий исходника

```
Green linear color
```

<a id="sym-1304949"></a>

## UKismetMathLibrary::LinearColor_Blue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3022 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Blue()
```

Комментарий исходника

```
Blue linear color
```

<a id="sym-1304950"></a>

## UKismetMathLibrary::LinearColor_Yellow

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3026 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Yellow()
```

Комментарий исходника

```
Yellow linear color
```

<a id="sym-1304951"></a>

## UKismetMathLibrary::LinearColor_Transparent

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3030 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Transparent()
```

Комментарий исходника

```
Transparent linear color - black with 0 opacity/alpha
```

<a id="sym-1304952"></a>

## UKismetMathLibrary::MakeColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3039 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::MakeColor(float R,float G,float B,float A=1.0f)
```

Комментарий исходника

```
Make a color from individual color components (RGB space)
```

<a id="sym-1304953"></a>

## UKismetMathLibrary::BreakColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3043 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakColor(FLinearColor InColor,float & R,float & G,float & B,float & A)
```

Комментарий исходника

```
Breaks apart a color into individual RGB components (as well as alpha)
```

<a id="sym-1304954"></a>

## UKismetMathLibrary::LinearColor_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3047 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_Set(FLinearColor & InOutColor,FLinearColor InColor)
```

Комментарий исходника

```
Assign contents of InColor
```

<a id="sym-1304955"></a>

## UKismetMathLibrary::LinearColor_SetRGBA

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3051 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetRGBA(FLinearColor & InOutColor,float R,float G,float B,float A=1.0f)
```

Комментарий исходника

```
Assign individual linear RGBA components.
```

<a id="sym-1304956"></a>

## UKismetMathLibrary::LinearColor_SetFromHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3055 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetFromHSV(FLinearColor & InOutColor,float H,float S,float V,float A=1.0f)
```

Комментарий исходника

```
Assigns an HSV color to a linear space RGB color
```

<a id="sym-1304957"></a>

## UKismetMathLibrary::LinearColor_SetFromSRGB

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3062 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetFromSRGB(FLinearColor & InOutColor,const FColor & InSRGB)
```

Комментарий исходника

```
Assigns an FColor coming from an observed sRGB output, into a linear color.
@param InSRGB The sRGB color that needs to be converted into linear space.
```

<a id="sym-1304958"></a>

## UKismetMathLibrary::LinearColor_SetFromPow22

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3069 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetFromPow22(FLinearColor & InOutColor,const FColor & InColor)
```

Комментарий исходника

```
Assigns an FColor coming from an observed Pow(1/2.2) output, into a linear color.
@param InColor The Pow(1/2.2) color that needs to be converted into linear space.
```

<a id="sym-1304959"></a>

## UKismetMathLibrary::LinearColor_SetTemperature

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3073 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetTemperature(FLinearColor & InOutColor,float InTemperature)
```

Комментарий исходника

```
Converts temperature in Kelvins of a black body radiator to RGB chromaticity.
```

<a id="sym-1304960"></a>

## UKismetMathLibrary::LinearColor_SetRandomHue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3077 · prototype

```
UE_INL_API void UKismetMathLibrary::LinearColor_SetRandomHue(FLinearColor & InOutColor)
```

Комментарий исходника

```
Sets to a random color. Choses a quite nice color based on a random hue.
```

<a id="sym-1304961"></a>

## UKismetMathLibrary::Conv_DoubleToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3081 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Conv_DoubleToLinearColor(double InDouble)
```

Комментарий исходника

```
Converts a float into a LinearColor, where each RGB element is that float
```

<a id="sym-1304962"></a>

## UKismetMathLibrary::HSVToRGB

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3085 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::HSVToRGB(float H,float S,float V,float A=1.0f)
```

Комментарий исходника

```
Make a color from individual color components (HSV space; Hue is [0..360) while Saturation and Value are 0..1)
```

<a id="sym-1304963"></a>

## UKismetMathLibrary::HSVToRGB_Vector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3089 · prototype

```
UE_INL_API void UKismetMathLibrary::HSVToRGB_Vector(FLinearColor HSV,FLinearColor & RGB)
```

Комментарий исходника

```
Converts a HSV linear color (where H is in R (0..360), S is in G (0..1), and V is in B (0..1)) to RGB
```

<a id="sym-1304964"></a>

## UKismetMathLibrary::HSVToRGBLinear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3093 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::HSVToRGBLinear(FLinearColor HSV)
```

Комментарий исходника

```
Converts a HSV linear color (where H is in R, S is in G, and V is in B) to linear RGB
```

<a id="sym-1304965"></a>

## UKismetMathLibrary::RGBToHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3097 · prototype

```
UE_INL_API void UKismetMathLibrary::RGBToHSV(FLinearColor InColor,float & H,float & S,float & V,float & A)
```

Комментарий исходника

```
Breaks apart a color into individual HSV components (as well as alpha) (Hue is [0..360) while Saturation and Value are 0..1)
```

<a id="sym-1304966"></a>

## UKismetMathLibrary::RGBToHSV_Vector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3101 · prototype

```
UE_INL_API void UKismetMathLibrary::RGBToHSV_Vector(FLinearColor RGB,FLinearColor & HSV)
```

Комментарий исходника

```
Converts a RGB linear color to HSV (where H is in R (0..360), S is in G (0..1), and V is in B (0..1))
```

<a id="sym-1304967"></a>

## UKismetMathLibrary::RGBLinearToHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3105 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::RGBLinearToHSV(FLinearColor RGB)
```

Комментарий исходника

```
Converts a RGB linear color to HSV (where H is in R, S is in G, and V is in B)
```

<a id="sym-1304968"></a>

## UKismetMathLibrary::Conv_LinearColorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3109 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_LinearColorToVector(FLinearColor InLinearColor)
```

Комментарий исходника

```
Converts a LinearColor to a vector
```

<a id="sym-1304969"></a>

## UKismetMathLibrary::LinearColor_ToRGBE

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3113 · prototype

```
UE_INL_API FColor UKismetMathLibrary::LinearColor_ToRGBE(FLinearColor InLinearColor)
```

Комментарий исходника

```
Converts from linear to 8-bit RGBE as outlined in Gregory Ward's Real Pixels article, Graphics Gems II, page 80.
```

<a id="sym-1304970"></a>

## UKismetMathLibrary::Conv_LinearColorToColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3117 · prototype

```
UE_INL_API FColor UKismetMathLibrary::Conv_LinearColorToColor(FLinearColor InLinearColor,bool InUseSRGB=true)
```

Комментарий исходника

```
Quantizes the linear color and returns the result as a FColor with optional sRGB conversion and quality as goal.
```

<a id="sym-1304971"></a>

## UKismetMathLibrary::LinearColor_Quantize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3121 · prototype

```
UE_INL_API FColor UKismetMathLibrary::LinearColor_Quantize(FLinearColor InColor)
```

Комментарий исходника

```
Quantizes the linear color and returns the result as an 8-bit color.  This bypasses the SRGB conversion.
```

<a id="sym-1304972"></a>

## UKismetMathLibrary::LinearColor_QuantizeRound

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3125 · prototype

```
UE_INL_API FColor UKismetMathLibrary::LinearColor_QuantizeRound(FLinearColor InColor)
```

Комментарий исходника

```
Quantizes the linear color with rounding and returns the result as an 8-bit color.  This bypasses the SRGB conversion.
```

<a id="sym-1304973"></a>

## UKismetMathLibrary::LinearColor_Desaturated

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3134 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_Desaturated(FLinearColor InColor,float InDesaturation)
```

Комментарий исходника

```
Returns a desaturated color, with 0 meaning no desaturation and 1 == full desaturation

@param	Desaturation	Desaturation factor in range [0..1]
@return	Desaturated color
```

<a id="sym-1304974"></a>

## UKismetMathLibrary::LinearColor_Distance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3138 · prototype

```
UE_INL_API float UKismetMathLibrary::LinearColor_Distance(FLinearColor C1,FLinearColor C2)
```

Комментарий исходника

```
Euclidean distance between two color points.
```

<a id="sym-1304975"></a>

## UKismetMathLibrary::LinearColor_ToNewOpacity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3142 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColor_ToNewOpacity(FLinearColor InColor,float InOpacity)
```

Комментарий исходника

```
Returns a copy of this color using the specified opacity/alpha.
```

<a id="sym-1304976"></a>

## UKismetMathLibrary::LinearColor_GetLuminance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3146 · prototype

```
UE_INL_API float UKismetMathLibrary::LinearColor_GetLuminance(FLinearColor InColor)
```

Комментарий исходника

```
Returns the perceived brightness of a color on a display taking into account the impact on the human eye per color channel: green > red > blue.
```

<a id="sym-1304977"></a>

## UKismetMathLibrary::LinearColor_GetMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3154 · prototype

```
UE_INL_API float UKismetMathLibrary::LinearColor_GetMax(FLinearColor InColor)
```

Комментарий исходника

```
Returns the maximum color channel value in this color structure

@return The maximum color channel value
```

<a id="sym-1304978"></a>

## UKismetMathLibrary::LinearColor_GetMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3162 · prototype

```
UE_INL_API float UKismetMathLibrary::LinearColor_GetMin(FLinearColor InColor)
```

Комментарий исходника

```
Returns the minimum color channel value in this color structure

@return The minimum color channel value
```

<a id="sym-1304979"></a>

## UKismetMathLibrary::CInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3174 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::CInterpTo(FLinearColor Current,FLinearColor Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Interpolate Linear Color from Current to Target. Scaled by distance to Target, so it has a strong start speed and ease out.

@param		Current			Current Color
@param		Target			Target Color
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated Color
```

<a id="sym-1304980"></a>

## UKismetMathLibrary::LinearColorLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3178 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColorLerp(FLinearColor A,FLinearColor B,float Alpha)
```

Комментарий исходника

```
Linearly interpolates between A and B based on Alpha (100% of A when Alpha=0 and 100% of B when Alpha=1)
```

<a id="sym-1304981"></a>

## UKismetMathLibrary::LinearColorLerpUsingHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3190 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::LinearColorLerpUsingHSV(FLinearColor A,FLinearColor B,float Alpha)
```

Комментарий исходника

```
Linearly interpolates between two colors by the specified Alpha amount (100% of A when Alpha=0 and 100% of B when Alpha=1).  The interpolation is performed in HSV color space taking the shortest path to the new color's hue.  This can give better results than a normal lerp, but is much more expensive.  The incoming colors are in RGB space, and the output color will be RGB.  The alpha value will also be interpolated.

@param	A		The color and alpha to interpolate from as linear RGBA
@param	B		The color and alpha to interpolate to as linear RGBA
@param	Alpha	Scalar interpolation amount (usually between 0.0 and 1.0 inclusive)

@return	The interpolated color in linear RGB space along with the interpolated alpha value
```

<a id="sym-1304982"></a>

## UKismetMathLibrary::LinearColor_IsNearEqual

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3194 · prototype

```
UE_INL_API bool UKismetMathLibrary::LinearColor_IsNearEqual(FLinearColor A,FLinearColor B,float Tolerance=1.e-4f)
```

Комментарий исходника

```
Returns true if linear color A is equal to linear color B (A == B) within a specified error tolerance
```

<a id="sym-1304983"></a>

## UKismetMathLibrary::EqualEqual_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3198 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Returns true if linear color A is equal to linear color B (A == B) within a specified error tolerance
```

<a id="sym-1304984"></a>

## UKismetMathLibrary::NotEqual_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3202 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Returns true if linear color A is not equal to linear color B (A != B) within a specified error tolerance
```

<a id="sym-1304985"></a>

## UKismetMathLibrary::Add_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3206 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Add_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Element-wise addition of two linear colors (R+R, G+G, B+B, A+A)
```

<a id="sym-1304986"></a>

## UKismetMathLibrary::Subtract_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3210 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Subtract_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Element-wise subtraction of two linear colors (R-R, G-G, B-B, A-A)
```

<a id="sym-1304987"></a>

## UKismetMathLibrary::Multiply_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3214 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Multiply_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Element-wise multiplication of two linear colors (R*R, G*G, B*B, A*A)
```

<a id="sym-1304988"></a>

## UKismetMathLibrary::Multiply_LinearColorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3218 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Multiply_LinearColorFloat(FLinearColor A,float B)
```

Комментарий исходника

```
Element-wise multiplication of a linear color by a float (F*R, F*G, F*B, F*A)
```

<a id="sym-1304989"></a>

## UKismetMathLibrary::Divide_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3222 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Divide_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Комментарий исходника

```
Element-wise multiplication of two linear colors (R/R, G/G, B/B, A/A)
```

<a id="sym-1304990"></a>

## UKismetMathLibrary::ToHex_LinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3226 · prototype

```
UE_INL_API FString UKismetMathLibrary::ToHex_LinearColor(FLinearColor InColor)
```

Комментарий исходника

```
Converts this color value to a hexadecimal string. The format of the string is RRGGBBAA.
```

<a id="sym-1304991"></a>

## UKismetMathLibrary::MakePlaneFromPointAndNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3240 · prototype

```
FPlane UKismetMathLibrary::MakePlaneFromPointAndNormal(FVector Point,FVector Normal)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330379)

Комментарий исходника

```
Creates a plane with a facing direction of Normal at the given Point

@param Point	A point on the plane
@param Normal  The Normal of the plane at Point
@return Plane instance
```

<a id="sym-1304992"></a>

## UKismetMathLibrary::MakeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3249 · prototype

```
FDateTime UKismetMathLibrary::MakeDateTime(int32 Year,int32 Month,int32 Day,int32 Hour=0,int32 Minute=0,int32 Second=0,int32 Millisecond=0)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330380)

Комментарий исходника

```
Makes a DateTime struct
```

<a id="sym-1304993"></a>

## UKismetMathLibrary::BreakDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3253 · prototype

```
void UKismetMathLibrary::BreakDateTime(FDateTime InDateTime,int32 & Year,int32 & Month,int32 & Day,int32 & Hour,int32 & Minute,int32 & Second,int32 & Millisecond)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330381)

Комментарий исходника

```
Breaks a DateTime into its components
```

<a id="sym-1304994"></a>

## UKismetMathLibrary::Add_DateTimeTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3257 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::Add_DateTimeTimespan(FDateTime A,FTimespan B)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304995"></a>

## UKismetMathLibrary::Subtract_DateTimeTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3261 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::Subtract_DateTimeTimespan(FDateTime A,FTimespan B)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304996"></a>

## UKismetMathLibrary::Add_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3265 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::Add_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1304997"></a>

## UKismetMathLibrary::Subtract_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3269 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::Subtract_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1304998"></a>

## UKismetMathLibrary::EqualEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3273 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1304999"></a>

## UKismetMathLibrary::NotEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3277 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1305000"></a>

## UKismetMathLibrary::Greater_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3281 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

