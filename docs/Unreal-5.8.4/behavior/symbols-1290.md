# Записи 1289001–1290000

[По модулям](README.md) · [Предыдущий том](symbols-1289.md) · [Следующий том](symbols-1291.md)

<a id="sym-1289001"></a>

## USkyAtmosphereComponent::SetMultiScatteringFactor

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 196 · prototype

```
void USkyAtmosphereComponent::SetMultiScatteringFactor(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:61 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , MultiScatteringFactor)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MultiScatteringFactor. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289002"></a>

## USkyAtmosphereComponent::SetRayleighScatteringScale

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 199 · prototype

```
void USkyAtmosphereComponent::SetRayleighScatteringScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:62 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , RayleighScatteringScale)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от RayleighScatteringScale. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289003"></a>

## USkyAtmosphereComponent::SetRayleighScattering

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 201 · prototype

```
void USkyAtmosphereComponent::SetRayleighScattering(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:63 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , RayleighScattering)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от RayleighScattering. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289004"></a>

## USkyAtmosphereComponent::SetRayleighExponentialDistribution

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 203 · prototype

```
void USkyAtmosphereComponent::SetRayleighExponentialDistribution(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:64 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , RayleighExponentialDistribution)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от RayleighExponentialDistribution. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289005"></a>

## USkyAtmosphereComponent::SetMieScatteringScale

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 206 · prototype

```
void USkyAtmosphereComponent::SetMieScatteringScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:65 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , MieScatteringScale)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieScatteringScale. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289006"></a>

## USkyAtmosphereComponent::SetMieScattering

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 208 · prototype

```
void USkyAtmosphereComponent::SetMieScattering(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:66 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , MieScattering)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieScattering. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289007"></a>

## USkyAtmosphereComponent::SetMieAbsorptionScale

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 210 · prototype

```
void USkyAtmosphereComponent::SetMieAbsorptionScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:67 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , MieAbsorptionScale)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieAbsorptionScale. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289008"></a>

## USkyAtmosphereComponent::SetMieAbsorption

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 212 · prototype

```
void USkyAtmosphereComponent::SetMieAbsorption(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:68 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , MieAbsorption)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieAbsorption. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289009"></a>

## USkyAtmosphereComponent::SetMieAnisotropy

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 214 · prototype

```
void USkyAtmosphereComponent::SetMieAnisotropy(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:69 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , MieAnisotropy)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieAnisotropy. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289010"></a>

## USkyAtmosphereComponent::SetMieExponentialDistribution

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 216 · prototype

```
void USkyAtmosphereComponent::SetMieExponentialDistribution(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:70 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , MieExponentialDistribution)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от MieExponentialDistribution. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289011"></a>

## USkyAtmosphereComponent::SetOtherAbsorptionScale

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 219 · prototype

```
void USkyAtmosphereComponent::SetOtherAbsorptionScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:71 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , OtherAbsorptionScale)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от OtherAbsorptionScale. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289012"></a>

## USkyAtmosphereComponent::SetOtherAbsorption

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 221 · prototype

```
void USkyAtmosphereComponent::SetOtherAbsorption(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:72 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , OtherAbsorption)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от OtherAbsorption. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289013"></a>

## USkyAtmosphereComponent::SetSkyLuminanceFactor

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 224 · prototype

```
void USkyAtmosphereComponent::SetSkyLuminanceFactor(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:73 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , SkyLuminanceFactor)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от SkyLuminanceFactor. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289014"></a>

## USkyAtmosphereComponent::SetSkyAndAerialPerspectiveLuminanceFactor

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 226 · prototype

```
void USkyAtmosphereComponent::SetSkyAndAerialPerspectiveLuminanceFactor(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:74 Элемент списка — USKYATMOSPHERE_VARIABLE(FLinearColor, , , , SkyAndAerialPerspectiveLuminanceFactor)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от SkyAndAerialPerspectiveLuminanceFactor. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289015"></a>

## USkyAtmosphereComponent::SetAerialPespectiveViewDistanceScale

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 228 · prototype

```
void USkyAtmosphereComponent::SetAerialPespectiveViewDistanceScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:75 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , AerialPespectiveViewDistanceScale)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от AerialPespectiveViewDistanceScale. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289016"></a>

## USkyAtmosphereComponent::SetAerialPerspectiveStartDepth

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 230 · prototype

```
void USkyAtmosphereComponent::SetAerialPerspectiveStartDepth(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:76 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , AerialPerspectiveStartDepth)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от AerialPerspectiveStartDepth. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289017"></a>

## USkyAtmosphereComponent::SetHeightFogContribution

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 232 · prototype

```
void USkyAtmosphereComponent::SetHeightFogContribution(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:77 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , HeightFogContribution)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от HeightFogContribution. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289018"></a>

## USkyAtmosphereComponent::SetTransmittanceMinLightElevationAngle

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 235 · prototype

```
void USkyAtmosphereComponent::SetTransmittanceMinLightElevationAngle(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:78 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , TransmittanceMinLightElevationAngle)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от TransmittanceMinLightElevationAngle. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289019"></a>

## USkyAtmosphereComponent::SetHoldout

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 238 · prototype

```
void USkyAtmosphereComponent::SetHoldout(bool bNewHoldout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1289020"></a>

## USkyAtmosphereComponent::SetRenderInMainPass

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 241 · prototype

```
void USkyAtmosphereComponent::SetRenderInMainPass(bool bValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322929)

<a id="sym-1289021"></a>

## USkyAtmosphereComponent::GetAtmosphereTransmitanceOnGroundAtPlanetTop

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 244 · prototype

```
FLinearColor USkyAtmosphereComponent::GetAtmosphereTransmitanceOnGroundAtPlanetTop(UDirectionalLightComponent * DirectionalLight)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322930)

<a id="sym-1289022"></a>

## USkyAtmosphereComponent::GetAtmosphericLightToMatchIlluminanceOnGround

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 249 · prototype

```
float USkyAtmosphereComponent::GetAtmosphericLightToMatchIlluminanceOnGround(FVector LightDirection=FVector (0.0f,0.0f,1.0f),float IlluminanceOnGround=1.0)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322931)

Комментарий исходника

```
This function can be used for instance in order to evaluate a directional atmospheric light outer space illuminance for a desired illuminance on ground given a direction.
This is given for the position at the top of the virtual planet. Plus the output outer space illuminance into the light intensity.
```

<a id="sym-1289023"></a>

## USkyAtmosphereComponent::SetPositionToMatchDeprecatedAtmosphericFog

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 252 · prototype

```
void USkyAtmosphereComponent::SetPositionToMatchDeprecatedAtmosphericFog()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322925)

Комментарий исходника

```
This is used to position the SkyAtmosphere similarly to the deprecated AtmosphericFog component
```

<a id="sym-1289024"></a>

## USkyAtmosphereComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 256 · prototype

```
void USkyAtmosphereComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322910)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289025"></a>

## USkyAtmosphereComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 257 · prototype

```
void USkyAtmosphereComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322911)

<a id="sym-1289026"></a>

## USkyAtmosphereComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 258 · prototype

```
void USkyAtmosphereComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322912)

<a id="sym-1289027"></a>

## USkyAtmosphereComponent::Serialize

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 264 · prototype

```
void USkyAtmosphereComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322919)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1289028"></a>

## USkyAtmosphereComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 266 · prototype

```
void USkyAtmosphereComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322918)

<a id="sym-1289029"></a>

## USkyAtmosphereComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 272 · prototype

```
void USkyAtmosphereComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322917)

<a id="sym-1289030"></a>

## USkyAtmosphereComponent::GetStaticLightingBuiltGuid

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 276 · function

```
FGuid USkyAtmosphereComponent::GetStaticLightingBuiltGuid() const
```

AST · строки 276–276

```
276 Возвращает bStaticLightingBuiltGUID
```

<a id="sym-1289031"></a>

## USkyAtmosphereComponent::GetOverrideLightStatus

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 278 · prototype

```
void USkyAtmosphereComponent::GetOverrideLightStatus(bool * OverrideAtmosphericLight,FVector * OverrideAtmosphericLightDirection) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322924)

<a id="sym-1289032"></a>

## USkyAtmosphereComponent::ValidateStaticLightingGUIDs

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 296 · prototype

```
void USkyAtmosphereComponent::ValidateStaticLightingGUIDs()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322914)

Комментарий исходника

```
Validate static lighting GUIDs and update as appropriate.
```

<a id="sym-1289033"></a>

## USkyAtmosphereComponent::UpdateStaticLightingGUIDs

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 300 · prototype

```
void USkyAtmosphereComponent::UpdateStaticLightingGUIDs()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322915)

Комментарий исходника

```
Update static lighting GUIDs.
```

<a id="sym-1289034"></a>

## USkyAtmosphereComponent::SendRenderTransformCommand

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 302 · prototype

```
void USkyAtmosphereComponent::SendRenderTransformCommand()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322908)

<a id="sym-1289035"></a>

## USkyAtmosphereComponent::SetDummyStaticLightingGUIDs

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 313 · prototype

```
void USkyAtmosphereComponent::SetDummyStaticLightingGUIDs()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322916)

Комментарий исходника

```
Sets a dummy, known static lighting GUID to avoid cook non-determinism
when a map contains the deprecated AtmosphericFogComponent.
```

<a id="sym-1289036"></a>

## ASkyAtmosphere::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 332 · function

```
bool ASkyAtmosphere::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 332–332

```
332 Возвращает true
```

<a id="sym-1289037"></a>

## ASkyAtmosphere::GetComponent

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 347 · function

```
USkyAtmosphereComponent * ASkyAtmosphere::GetComponent() const
```

AST · строки 347–347

```
347 Возвращает SkyAtmosphereComponent
```

<a id="sym-1289038"></a>

## FSkyTextureCubeResource::FSkyTextureCubeResource

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 29 · function

```
FSkyTextureCubeResource::FSkyTextureCubeResource()
```

AST · строки 29–35

```
29 Инициализирует — : Size(0), NumMips(0), Format(PF_Unknown), TextureCubeRHI(NULL), NumRefs(0)
35 Пустое тело функции.
```

<a id="sym-1289039"></a>

## FSkyTextureCubeResource::~FSkyTextureCubeResource

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 37 · function

```
FSkyTextureCubeResource::~FSkyTextureCubeResource()
```

Передаёт управление check с аргументами NumRefs == 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает check(NumRefs == 0)
```

<a id="sym-1289040"></a>

## FSkyTextureCubeResource::SetupParameters

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 39 · function

```
void FSkyTextureCubeResource::SetupParameters(int32 InSize,int32 InNumMips,EPixelFormat InFormat)
```

AST · строки 39–44

```
41 Записывает в Size значение InSize
42 Записывает в NumMips значение InNumMips
43 Записывает в Format значение InFormat
```

<a id="sym-1289041"></a>

## FSkyTextureCubeResource::InitRHI

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 46 · prototype

```
void FSkyTextureCubeResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322941)

<a id="sym-1289042"></a>

## FSkyTextureCubeResource::ReleaseRHI

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 48 · function

```
void FSkyTextureCubeResource::ReleaseRHI()
```

AST · строки 48–52

```
50 Вызывает TextureCubeRHI.SafeRelease()
51 Вызывает FTexture::ReleaseRHI()
```

<a id="sym-1289043"></a>

## FSkyTextureCubeResource::GetSizeX

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 54 · function

```
uint32 FSkyTextureCubeResource::GetSizeX() const
```

AST · строки 54–57

```
56 Возвращает Size
```

<a id="sym-1289044"></a>

## FSkyTextureCubeResource::GetSizeY

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 61 · function

```
uint32 FSkyTextureCubeResource::GetSizeY() const
```

AST · строки 61–64

```
63 Возвращает Size
```

<a id="sym-1289045"></a>

## FSkyTextureCubeResource::AddRef

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 67 · function

```
void FSkyTextureCubeResource::AddRef()
```

AST · строки 67–71

```
69 Вызывает check( IsInGameThread() )
70 Операция — NumRefs++
```

<a id="sym-1289046"></a>

## FSkyTextureCubeResource::Release

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 73 · prototype

```
void FSkyTextureCubeResource::Release()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322942)

<a id="sym-1289047"></a>

## USkyLightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 208 · prototype

```
class:FSkyLightSceneProxy * USkyLightComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322950)

<a id="sym-1289048"></a>

## USkyLightComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 211 · prototype

```
void USkyLightComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322955)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1289049"></a>

## USkyLightComponent::PostLoad

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 212 · prototype

```
void USkyLightComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322956)

<a id="sym-1289050"></a>

## USkyLightComponent::PreEditChange

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 214 · prototype

```
void USkyLightComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322965)

<a id="sym-1289051"></a>

## USkyLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 215 · prototype

```
void USkyLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322966)

<a id="sym-1289052"></a>

## USkyLightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 216 · prototype

```
bool USkyLightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322967)

<a id="sym-1289053"></a>

## USkyLightComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 217 · prototype

```
void USkyLightComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322968)

<a id="sym-1289054"></a>

## USkyLightComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 219 · prototype

```
void USkyLightComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322969)

<a id="sym-1289055"></a>

## USkyLightComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 220 · prototype

```
bool USkyLightComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322970)

<a id="sym-1289056"></a>

## USkyLightComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 223 · prototype

```
TStructOnScope<FActorComponentInstanceData> USkyLightComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322971)

<a id="sym-1289057"></a>

## USkyLightComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 224 · prototype

```
void USkyLightComponent::ApplyComponentInstanceData(struct FPrecomputedSkyLightInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322972)

<a id="sym-1289058"></a>

## USkyLightComponent::HasSkyCapturesToUpdate

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 227 · prototype

```
bool USkyLightComponent::HasSkyCapturesToUpdate()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322975)

Комментарий исходника

```
Called each tick to recapture and queued sky captures.
```

<a id="sym-1289059"></a>

## USkyLightComponent::UpdateSkyCaptureContents

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 228 · prototype

```
void USkyLightComponent::UpdateSkyCaptureContents(UWorld * WorldToUpdate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322976)

<a id="sym-1289060"></a>

## USkyLightComponent::UpdateSkyCaptureContentsArray

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 229 · prototype

```
void USkyLightComponent::UpdateSkyCaptureContentsArray(UWorld * WorldToUpdate,TArray<USkyLightComponent * > & ComponentArray,bool bBlendSources)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322973)

<a id="sym-1289061"></a>

## USkyLightComponent::CaptureEmissiveRadianceEnvironmentCubeMap

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 232 · prototype

```
void USkyLightComponent::CaptureEmissiveRadianceEnvironmentCubeMap(FSHVectorRGB3 & OutIrradianceMap,TArray<FFloat16Color> & OutRadianceMap) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322978)

Комментарий исходника

```
Computes a radiance map using only emissive contribution from the sky light.
```

<a id="sym-1289062"></a>

## USkyLightComponent::SetIntensity

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 235 · prototype

```
void USkyLightComponent::SetIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322979)

<a id="sym-1289063"></a>

## USkyLightComponent::SetIndirectLightingIntensity

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 238 · prototype

```
void USkyLightComponent::SetIndirectLightingIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322980)

<a id="sym-1289064"></a>

## USkyLightComponent::SetVolumetricScatteringIntensity

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 241 · prototype

```
void USkyLightComponent::SetVolumetricScatteringIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322981)

<a id="sym-1289065"></a>

## USkyLightComponent::SetLightColor

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 245 · prototype

```
void USkyLightComponent::SetLightColor(FLinearColor NewLightColor)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322982)

Комментарий исходника

```
Set color of the light
```

<a id="sym-1289066"></a>

## USkyLightComponent::SetCubemap

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 249 · prototype

```
void USkyLightComponent::SetCubemap(UTextureCube * NewCubemap)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322983)

Комментарий исходника

```
Sets the cubemap used when SourceType is set to SpecifiedCubemap, and causes a skylight update on the next tick.
```

<a id="sym-1289067"></a>

## USkyLightComponent::SetSourceCubemapAngle

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 253 · prototype

```
void USkyLightComponent::SetSourceCubemapAngle(float NewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322984)

Комментарий исходника

```
Sets the angle of the cubemap used when SourceType is set to SpecifiedCubemap and it is non static. It will cause the skylight to update on the next tick.
```

<a id="sym-1289068"></a>

## USkyLightComponent::SetCubemapBlend

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 262 · prototype

```
void USkyLightComponent::SetCubemapBlend(UTextureCube * SourceCubemap,UTextureCube * DestinationCubemap,float InBlendFraction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322985)

Комментарий исходника

```
Creates sky lighting from a blend between two cubemaps, which is only valid when SourceType is set to SpecifiedCubemap. 
This can be used to seamlessly transition sky lighting between different times of day.
The caller should continue to update the blend until BlendFraction is 0 or 1 to reduce rendering cost.
The caller is responsible for avoiding pops due to changing the source or destination.
```

<a id="sym-1289069"></a>

## USkyLightComponent::SetLowerHemisphereColor

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 265 · prototype

```
void USkyLightComponent::SetLowerHemisphereColor(const FLinearColor & InLowerHemisphereColor)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322987)

<a id="sym-1289070"></a>

## USkyLightComponent::SetOcclusionTint

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 268 · prototype

```
void USkyLightComponent::SetOcclusionTint(const FColor & InTint)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322988)

<a id="sym-1289071"></a>

## USkyLightComponent::SetOcclusionContrast

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 271 · prototype

```
void USkyLightComponent::SetOcclusionContrast(float InOcclusionContrast)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322989)

<a id="sym-1289072"></a>

## USkyLightComponent::SetOcclusionExponent

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 274 · prototype

```
void USkyLightComponent::SetOcclusionExponent(float InOcclusionExponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322990)

<a id="sym-1289073"></a>

## USkyLightComponent::SetMinOcclusion

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 277 · prototype

```
void USkyLightComponent::SetMinOcclusion(float InMinOcclusion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322991)

<a id="sym-1289074"></a>

## USkyLightComponent::SetRealTimeCapture

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 280 · prototype

```
void USkyLightComponent::SetRealTimeCapture(bool bInRealTimeCapture)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322992)

<a id="sym-1289075"></a>

## USkyLightComponent::OnVisibilityChanged

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 283 · prototype

```
void USkyLightComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322996)

<a id="sym-1289076"></a>

## USkyLightComponent::SetCaptureIsDirty

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 288 · prototype

```
void USkyLightComponent::SetCaptureIsDirty()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322951)

Комментарий исходника

```
Indicates that the capture needs to recapture the scene, adds it to the recapture queue.
```

<a id="sym-1289077"></a>

## USkyLightComponent::SetBlendDestinationCaptureIsDirty

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 289 · prototype

```
void USkyLightComponent::SetBlendDestinationCaptureIsDirty()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322953)

<a id="sym-1289078"></a>

## USkyLightComponent::SanitizeCubemapSize

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 290 · prototype

```
void USkyLightComponent::SanitizeCubemapSize()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322952)

<a id="sym-1289079"></a>

## USkyLightComponent::IsOcclusionSupported

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 293 · prototype

```
bool USkyLightComponent::IsOcclusionSupported() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322993)

Комментарий исходника

```
Whether sky occlusion is supported by current feature level
```

<a id="sym-1289080"></a>

## USkyLightComponent::SetRealTimeCaptureEnabled

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 295 · prototype

```
void USkyLightComponent::SetRealTimeCaptureEnabled(bool bNewRealTimeCaptureEnabled)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322995)

<a id="sym-1289081"></a>

## USkyLightComponent::IsRealTimeCaptureEnabled

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 296 · prototype

```
bool USkyLightComponent::IsRealTimeCaptureEnabled() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322994)

<a id="sym-1289082"></a>

## USkyLightComponent::RecaptureSky

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 304 · prototype

```
void USkyLightComponent::RecaptureSky()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322997)

Комментарий исходника

```
Recaptures the scene for the skylight. 
This is useful for making sure the sky light is up to date after changing something in the world that it would capture.
Warning: this is very costly and will definitely cause a hitch.
```

<a id="sym-1289083"></a>

## USkyLightComponent::Serialize

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 306 · prototype

```
void USkyLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322998)

<a id="sym-1289084"></a>

## USkyLightComponent::GetProcessedSkyTexture

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 308 · function

```
const FTexture * USkyLightComponent::GetProcessedSkyTexture() const
```

AST · строки 308–308

```
308 Возвращает ProcessedSkyTexture
```

<a id="sym-1289085"></a>

## USkyLightComponent::GetIrradianceEnvironmentMap

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 309 · function

```
FSHVectorRGB3 USkyLightComponent::GetIrradianceEnvironmentMap()
```

AST · строки 309–309

```
309 Возвращает IrradianceEnvironmentMap
```

<a id="sym-1289086"></a>

## USkyLightComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 362 · prototype

```
void USkyLightComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322954)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1289087"></a>

## USkyLightComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 363 · prototype

```
void USkyLightComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322961)

<a id="sym-1289088"></a>

## USkyLightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 364 · prototype

```
void USkyLightComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322963)

<a id="sym-1289089"></a>

## USkyLightComponent::UpdateLimitedRenderingStateFast

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 367 · prototype

```
void USkyLightComponent::UpdateLimitedRenderingStateFast()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322957)

<a id="sym-1289090"></a>

## USkyLightComponent::UpdateOcclusionRenderingStateFast

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 368 · prototype

```
void USkyLightComponent::UpdateOcclusionRenderingStateFast()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322959)

<a id="sym-1289091"></a>

## FPrecomputedSkyLightInstanceData::FPrecomputedSkyLightInstanceData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 380 · prototype

```
FPrecomputedSkyLightInstanceData::FPrecomputedSkyLightInstanceData()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289092"></a>

## FPrecomputedSkyLightInstanceData::FPrecomputedSkyLightInstanceData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 381 · function

```
FPrecomputedSkyLightInstanceData::FPrecomputedSkyLightInstanceData(const USkyLightComponent * SourceComponent)
```

AST · строки 381–383

```
382 Инициализирует — : FSceneComponentInstanceData(SourceComponent)
383 Пустое тело функции.
```

<a id="sym-1289093"></a>

## FPrecomputedSkyLightInstanceData::~FPrecomputedSkyLightInstanceData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 384 · prototype

```
FPrecomputedSkyLightInstanceData::~FPrecomputedSkyLightInstanceData()
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289094"></a>

## FPrecomputedSkyLightInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 386 · function

```
bool FPrecomputedSkyLightInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 386–389

```
388 Возвращает true
```

<a id="sym-1289095"></a>

## FPrecomputedSkyLightInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/SkyLightComponent.h, строка 391 · function

```
void FPrecomputedSkyLightInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 391–395

```
393 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
394 Вызывает CastChecked<USkyLightComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1289096"></a>

## USphereComponent::SetSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 33 · prototype

```
void USphereComponent::SetSphereRadius(float InSphereRadius,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323007)

Комментарий исходника

```
Change the sphere radius. This is the unscaled radius, before component scale is applied.
@param	InSphereRadius: the new sphere radius
@param	bUpdateOverlaps: if true and this shape is registered and collides, updates touching array for owner actor.
```

<a id="sym-1289097"></a>

## USphereComponent::GetScaledSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 37 · prototype

```
float USphereComponent::GetScaledSphereRadius() const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289108)

Комментарий исходника

```
@return the radius of the sphere, with component scale applied.
```

<a id="sym-1289098"></a>

## USphereComponent::GetUnscaledSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 41 · prototype

```
float USphereComponent::GetUnscaledSphereRadius() const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289109)

Комментарий исходника

```
@return the radius of the sphere, ignoring component scale.
```

<a id="sym-1289099"></a>

## USphereComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 44 · prototype

```
FPrimitiveSceneProxy * USphereComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323009)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1289100"></a>

## USphereComponent::IsZeroExtent

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 45 · prototype

```
bool USphereComponent::IsZeroExtent() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323008)

<a id="sym-1289101"></a>

## USphereComponent::GetCollisionShape

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 46 · prototype

```
struct:FCollisionShape USphereComponent::GetCollisionShape(float Inflation=0.0f) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323016)

<a id="sym-1289102"></a>

## USphereComponent::AreSymmetricRotations

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 47 · prototype

```
bool USphereComponent::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323017)

<a id="sym-1289103"></a>

## USphereComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 51 · prototype

```
FBoxSphereBounds USphereComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323003)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1289104"></a>

## USphereComponent::CalcBoundingCylinder

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 52 · prototype

```
void USphereComponent::CalcBoundingCylinder(float & CylinderRadius,float & CylinderHalfHeight) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323004)

<a id="sym-1289105"></a>

## USphereComponent::UpdateBodySetup

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 56 · prototype

```
void USphereComponent::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323006)

Комментарий исходника

```
~ Begin UShapeComponent Interface
```

<a id="sym-1289106"></a>

## USphereComponent::GetShapeScale

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 62 · prototype

```
float USphereComponent::GetShapeScale() const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289110)

Комментарий исходника

```
Get the scale used by this shape. This is a uniform scale that is the minimum of any non-uniform scaling.
@return the scale used by this shape.
```

<a id="sym-1289107"></a>

## USphereComponent::InitSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 65 · function

```
void USphereComponent::InitSphereRadius(float InSphereRadius)
```

Выполняет присваивание SphereRadius из InSphereRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в SphereRadius значение InSphereRadius
```

<a id="sym-1289108"></a>

## USphereComponent::GetScaledSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 71 · function

```
float USphereComponent::GetScaledSphereRadius() const
```

AST · строки 71–74

```
73 Возвращает SphereRadius * GetShapeScale()
```

<a id="sym-1289109"></a>

## USphereComponent::GetUnscaledSphereRadius

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 76 · function

```
float USphereComponent::GetUnscaledSphereRadius() const
```

AST · строки 76–79

```
78 Возвращает SphereRadius
```

<a id="sym-1289110"></a>

## USphereComponent::GetShapeScale

Source/Runtime/Engine/Classes/Components/SphereComponent.h, строка 81 · function

```
float USphereComponent::GetShapeScale() const
```

AST · строки 81–84

```
83 Возвращает GetComponentTransform().GetMinimumAxisScale()
```

<a id="sym-1289111"></a>

## USphereReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/SphereReflectionCaptureComponent.h, строка 29 · prototype

```
void USphereReflectionCaptureComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321952)

<a id="sym-1289112"></a>

## USphereReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Classes/Components/SphereReflectionCaptureComponent.h, строка 31 · function

```
float USphereReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

AST · строки 31–34

```
33 Возвращает InfluenceRadius
```

<a id="sym-1289113"></a>

## USphereReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SphereReflectionCaptureComponent.h, строка 38 · prototype

```
void USphereReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321953)

<a id="sym-1289114"></a>

## USplineMetadata::InsertPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 63 · prototype

```
void USplineMetadata::InsertPoint(int32 Index,float t,bool bClosedLoop)
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289115"></a>

## USplineMetadata::UpdatePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 65 · prototype

```
void USplineMetadata::UpdatePoint(int32 Index,float t,bool bClosedLoop)
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289116"></a>

## USplineMetadata::AddPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 66 · prototype

```
void USplineMetadata::AddPoint(float InputKey)
```

Явное объявление · строки 66–66

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289117"></a>

## USplineMetadata::RemovePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 67 · prototype

```
void USplineMetadata::RemovePoint(int32 Index)
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289118"></a>

## USplineMetadata::DuplicatePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 68 · prototype

```
void USplineMetadata::DuplicatePoint(int32 Index)
```

Явное объявление · строки 68–68

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289119"></a>

## USplineMetadata::CopyPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 69 · prototype

```
void USplineMetadata::CopyPoint(const USplineMetadata * FromSplineMetadata,int32 FromIndex,int32 ToIndex)
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289120"></a>

## USplineMetadata::Reset

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 70 · prototype

```
void USplineMetadata::Reset(int32 NumPoints)
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289121"></a>

## USplineMetadata::Fixup

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 71 · prototype

```
void USplineMetadata::Fixup(int32 NumPoints,USplineComponent * SplineComp)
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1289122"></a>

## FSplineCurves::FromSplineInterface

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 79 · prototype

```
FSplineCurves FSplineCurves::FromSplineInterface(const FSpline & InProxy)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323039)

<a id="sym-1289123"></a>

## FSplineCurves::operator ==

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 105 · function

```
bool FSplineCurves::operator ==(const FSplineCurves & Other) const
```

AST · строки 105–108

```
107 Возвращает Position == Other.Position && Rotation == Other.Rotation && Scale == Other.Scale
```

<a id="sym-1289124"></a>

## FSplineCurves::operator !=

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 110 · function

```
bool FSplineCurves::operator !=(const FSplineCurves & Other) const
```

AST · строки 110–113

```
112 Возвращает !(*this == Other)
```

<a id="sym-1289125"></a>

## FSplineCurves::UpdateSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 124 · prototype

```
void FSplineCurves::UpdateSpline(bool bClosedLoop=false,bool bStationaryEndpoints=false,int32 ReparamStepsPerSegment=10,bool bLoopPositionOverride=false,float LoopPosition=0.0f,const FVector & Scale3D=FVector (1.0f))
```

[Разбор связанной реализации](symbols-1324.md#sym-1323040)

Комментарий исходника

```
Update the spline's internal data according to the passed-in params 
@param	bClosedLoop				Whether the spline is to be considered as a closed loop.
@param	bStationaryEndpoints	Whether the endpoints of the spline are considered stationary when traversing the spline at non-constant velocity.  Essentially this sets the endpoints' tangents to zero vectors.
@param	ReparamStepsPerSegment	Number of steps per spline segment to place in the reparameterization table
@param	bLoopPositionOverride	Whether to override the loop position with LoopPosition
@param	LoopPosition			The loop position to use instead of the last key
@param	Scale3D					The world scale to override
```

<a id="sym-1289126"></a>

## FSplineCurves::GetSegmentLength

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 127 · prototype

```
float FSplineCurves::GetSegmentLength(const int32 Index,const float Param,bool bClosedLoop=false,const FVector & Scale3D=FVector (1.0f)) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323043)

Комментарий исходника

```
Returns the length of the specified spline segment up to the parametric value given
```

<a id="sym-1289127"></a>

## FSplineCurves::GetSplineLength

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 130 · prototype

```
float FSplineCurves::GetSplineLength() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323120)

Комментарий исходника

```
Returns total length along this spline
```

<a id="sym-1289128"></a>

## FSplinePositionLinearApproximation::FSplinePositionLinearApproximation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 136 · function

```
FSplinePositionLinearApproximation::FSplinePositionLinearApproximation(const FVector & InPosition,float InSplineParam)
```

AST · строки 136–139

```
137 Инициализирует — : Position(InPosition) , SplineParam(InSplineParam)
139 Пустое тело функции.
```

<a id="sym-1289129"></a>

## FSplinePositionLinearApproximation::Build

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 147 · prototype

```
void FSplinePositionLinearApproximation::Build(const FSplineCurves & InCurves,TArray<FSplinePositionLinearApproximation> & OutPoints,float InDensity=0.5f)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323216)

Комментарий исходника

```
Build a linear approximation to the passed-in spline curves.
@param	InCurves	The curves to approximate
@param	OutPoints	The array of points to fill as a linear approximation
@param	InDensity	Scalar applied to determine how many points are generated in the approximation. 1.0 = one point per distance unit.
```

<a id="sym-1289130"></a>

## FSplinePoint::FSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 183 · function

```
FSplinePoint::FSplinePoint()
```

AST · строки 183–185

```
184 Инициализирует — : InputKey(0.0f), Position(0.0f), ArriveTangent(0.0f), LeaveTangent(0.0f), Rotation(0.0f), Scale(1.0f), Type(ESplinePointType::Curve)
185 Пустое тело функции.
```

<a id="sym-1289131"></a>

## FSplinePoint::FSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 188 · function

```
FSplinePoint::FSplinePoint(float InInputKey,const FVector & InPosition)
```

AST · строки 188–190

```
189 Инициализирует — : InputKey(InInputKey), Position(InPosition), ArriveTangent(0.0f), LeaveTangent(0.0f), Rotation(0.0f), Scale(1.0f), Type(ESplinePointType::Curve)
190 Пустое тело функции.
```

<a id="sym-1289132"></a>

## FSplinePoint::FSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 193 · function

```
FSplinePoint::FSplinePoint(float InInputKey,const FVector & InPosition,ESplinePointType::Type InType,const FRotator & InRotation=FRotator (0.0f),const FVector & InScale=FVector (1.0f))
```

AST · строки 193–195

```
194 Инициализирует — : InputKey(InInputKey), Position(InPosition), ArriveTangent(0.0f), LeaveTangent(0.0f), Rotation(InRotation), Scale(InScale), Type(InType)
195 Пустое тело функции.
```

<a id="sym-1289133"></a>

## FSplinePoint::FSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 198 · function

```
FSplinePoint::FSplinePoint(float InInputKey,const FVector & InPosition,const FVector & InArriveTangent,const FVector & InLeaveTangent,const FRotator & InRotation=FRotator (0.0f),const FVector & InScale=FVector (1.0f),ESplinePointType::Type InType=ESplinePointType::CurveCustomTangent)
```

AST · строки 198–206

```
205 Инициализирует — : InputKey(InInputKey), Position(InPosition), ArriveTangent(InArriveTangent), LeaveTangent(InLeaveTangent), Rotation(InRotation), Scale(InScale), Type(InType)
206 Пустое тело функции.
```

<a id="sym-1289134"></a>

## USplineComponent::GetSplinePropertyName

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 226 · prototype

```
FName USplineComponent::GetSplinePropertyName()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323025)

Комментарий исходника

```
Return the name of the authoritative spline property.
```

<a id="sym-1289135"></a>

## USplineComponent::GetSplinePropertyNames

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 229 · prototype

```
TSet<FName> USplineComponent::GetSplinePropertyNames()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323026)

Комментарий исходника

```
Return the set of names of the backing spline properties.
```

<a id="sym-1289136"></a>

## USplineComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 355 · prototype

```
USplineComponent::DECLARE_MULTICAST_DELEGATE_OneParam(DeselectedInEditorDelegate,TObjectPtr<USplineComponent>)
```

Явное объявление · строки 355–355

```
Объявляет многоадресный делегат. Аргументы объявления — (DeselectedInEditorDelegate,TObjectPtr<USplineComponent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1289137"></a>

## USplineComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 360 · prototype

```
void USplineComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323032)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1289138"></a>

## USplineComponent::Serialize

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 361 · prototype

```
void USplineComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323035)

<a id="sym-1289139"></a>

## USplineComponent::PostLoad

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 362 · prototype

```
void USplineComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323037)

<a id="sym-1289140"></a>

## USplineComponent::OnRegister

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 363 · prototype

```
void USplineComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323038)

<a id="sym-1289141"></a>

## USplineComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 364 · prototype

```
bool USplineComponent::GetIgnoreBoundsForEditorFocus() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323199)

<a id="sym-1289142"></a>

## USplineComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 366 · prototype

```
void USplineComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323212)

<a id="sym-1289143"></a>

## USplineComponent::PostTransacted

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 367 · prototype

```
void USplineComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323213)

<a id="sym-1289144"></a>

## USplineComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 372 · prototype

```
TStructOnScope<FActorComponentInstanceData> USplineComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323200)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289145"></a>

## USplineComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 377 · prototype

```
void USplineComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323174)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1289146"></a>

## USplineComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 378 · prototype

```
FPrimitiveSceneProxy * USplineComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323175)

<a id="sym-1289147"></a>

## USplineComponent::PushSelectionToProxy

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 382 · prototype

```
void USplineComponent::PushSelectionToProxy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323195)

<a id="sym-1289148"></a>

## USplineComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 387 · prototype

```
FBoxSphereBounds USplineComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323198)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1289149"></a>

## USplineComponent::Draw

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 391 · prototype

```
void USplineComponent::Draw(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FInterpCurveVector & SplineInfo,const FMatrix & LocalToWorld,const FLinearColor & LineColor,uint8 DepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323196)

Комментарий исходника

```
Helper function to draw a vector curve
```

<a id="sym-1289150"></a>

## USplineComponent::GetSplineCurves

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 395 · prototype

```
FSplineCurves USplineComponent::GetSplineCurves() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323201)

Комментарий исходника

```
Safe for caching spline data in the legacy format. Will auto convert data if necessary.
```

<a id="sym-1289151"></a>

## USplineComponent::GetSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 396 · prototype

```
FSpline USplineComponent::GetSpline() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323202)

<a id="sym-1289152"></a>

## USplineComponent::SetSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 397 · prototype

```
void USplineComponent::SetSpline(const FSpline & InSpline)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323203)

<a id="sym-1289153"></a>

## USplineComponent::SetSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 398 · prototype

```
void USplineComponent::SetSpline(const FSplineCurves & InSplineCurves)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323204)

<a id="sym-1289154"></a>

## USplineComponent::GetOnSplineChanged

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 401 · function

```
USplineComponent::GetOnSplineChanged()
```

Границы Ctags · строки 401–401

```
401 Возвращает OnSplineChanged
```

<a id="sym-1289155"></a>

## USplineComponent::GetOnSplineUpdated

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 404 · function

```
USplineComponent::GetOnSplineUpdated()
```

Границы Ctags · строки 404–404

```
404 Возвращает OnSplineUpdated
```

<a id="sym-1289156"></a>

## USplineComponent::GetOnSplineDisplayChanged

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 407 · function

```
USplineComponent::GetOnSplineDisplayChanged()
```

Границы Ctags · строки 407–407

```
407 Возвращает OnSplineDisplayChanged
```

<a id="sym-1289157"></a>

## USplineComponent::GetVersion

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 409 · prototype

```
int32 USplineComponent::GetVersion() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323205)

<a id="sym-1289158"></a>

## USplineComponent::GetSplinePointsPosition

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 410 · prototype

```
const FInterpCurveVector & USplineComponent::GetSplinePointsPosition() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323206)

<a id="sym-1289159"></a>

## USplineComponent::GetSplinePointsRotation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 411 · prototype

```
const FInterpCurveQuat & USplineComponent::GetSplinePointsRotation() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323207)

<a id="sym-1289160"></a>

## USplineComponent::GetSplinePointsScale

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 412 · prototype

```
const FInterpCurveVector & USplineComponent::GetSplinePointsScale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323208)

<a id="sym-1289161"></a>

## USplineComponent::GetSplinePointsMetadata

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 414 · function

```
USplineMetadata * USplineComponent::GetSplinePointsMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 414–414

```
414 Возвращает nullptr
```

<a id="sym-1289162"></a>

## USplineComponent::GetSplinePointsMetadata

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 415 · function

```
const USplineMetadata * USplineComponent::GetSplinePointsMetadata() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 415–415

```
415 Возвращает nullptr
```

<a id="sym-1289163"></a>

## USplineComponent::GetEnabledSplinePointTypes

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 418 · prototype

```
TArray<ESplinePointType::Type> USplineComponent::GetEnabledSplinePointTypes() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323209)

Комментарий исходника

```
Get the enabled Spline Point types for this spline component.
```

<a id="sym-1289164"></a>

## USplineComponent::AllowsSpinePointLocationEditing

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 421 · function

```
bool USplineComponent::AllowsSpinePointLocationEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 421–421

```
421 Возвращает true
```

<a id="sym-1289165"></a>

## USplineComponent::AllowsSplinePointRotationEditing

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 423 · function

```
bool USplineComponent::AllowsSplinePointRotationEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 423–423

```
423 Возвращает true
```

<a id="sym-1289166"></a>

## USplineComponent::AllowsSplinePointScaleEditing

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 425 · function

```
bool USplineComponent::AllowsSplinePointScaleEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 425–425

```
425 Возвращает true
```

<a id="sym-1289167"></a>

## USplineComponent::AllowsSplinePointArriveTangentEditing

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 427 · function

```
bool USplineComponent::AllowsSplinePointArriveTangentEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–427

```
427 Возвращает true
```

<a id="sym-1289168"></a>

## USplineComponent::AllowsSplinePointLeaveTangentEditing

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 429 · function

```
bool USplineComponent::AllowsSplinePointLeaveTangentEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 429–429

```
429 Возвращает true
```

<a id="sym-1289169"></a>

## USplineComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 431 · prototype

```
void USplineComponent::ApplyComponentInstanceData(struct FSplineInstanceData * ComponentInstanceData,const bool bPostUCS)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323210)

<a id="sym-1289170"></a>

## USplineComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 432 · prototype

```
void USplineComponent::ApplyComponentInstanceData(struct FSplineComponentInstanceData * ComponentInstanceData,const bool bPostUCS)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323211)

<a id="sym-1289171"></a>

## USplineComponent::ResetToDefault

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 435 · prototype

```
void USplineComponent::ResetToDefault()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323028)

Комментарий исходника

```
Reset the spline to its default shape (a spline of two points)
```

<a id="sym-1289172"></a>

## USplineComponent::CanResetToDefault

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 436 · prototype

```
bool USplineComponent::CanResetToDefault() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323029)

<a id="sym-1289173"></a>

## USplineComponent::GetDefaultSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 437 · prototype

```
FSpline USplineComponent::GetDefaultSpline()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323030)

<a id="sym-1289174"></a>

## USplineComponent::UpdateSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 441 · prototype

```
void USplineComponent::UpdateSpline()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323041)

Комментарий исходника

```
Update the spline tangents and SplineReparamTable
```

<a id="sym-1289175"></a>

## USplineComponent::SetOverrideConstructionScript

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 445 · prototype

```
void USplineComponent::SetOverrideConstructionScript(bool InOverride)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323042)

Комментарий исходника

```
Set the spline to be edited outside of the construction script
```

<a id="sym-1289176"></a>

## USplineComponent::GetLocationAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 449 · prototype

```
FVector USplineComponent::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323046)

Комментарий исходника

```
Get location along spline at the provided input key value
```

<a id="sym-1289177"></a>

## USplineComponent::GetTangentAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 453 · prototype

```
FVector USplineComponent::GetTangentAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323047)

Комментарий исходника

```
Get tangent along spline at the provided input key value
```

<a id="sym-1289178"></a>

## USplineComponent::GetDirectionAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 457 · prototype

```
FVector USplineComponent::GetDirectionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323048)

Комментарий исходника

```
Get unit direction along spline at the provided input key value
```

<a id="sym-1289179"></a>

## USplineComponent::GetRotationAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 461 · prototype

```
FRotator USplineComponent::GetRotationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323049)

Комментарий исходника

```
Get rotator corresponding to rotation along spline at the provided input key value
```

<a id="sym-1289180"></a>

## USplineComponent::GetQuaternionAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 464 · prototype

```
FQuat USplineComponent::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323050)

Комментарий исходника

```
Get quaternion corresponding to rotation along spline at the provided input key value
```

<a id="sym-1289181"></a>

## USplineComponent::GetUpVectorAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 468 · prototype

```
FVector USplineComponent::GetUpVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323051)

Комментарий исходника

```
Get up vector at the provided input key value
```

<a id="sym-1289182"></a>

## USplineComponent::GetRightVectorAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 472 · prototype

```
FVector USplineComponent::GetRightVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323052)

Комментарий исходника

```
Get right vector at the provided input key value
```

<a id="sym-1289183"></a>

## USplineComponent::GetTransformAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 476 · prototype

```
FTransform USplineComponent::GetTransformAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323053)

Комментарий исходника

```
Get transform at the provided input key value
```

<a id="sym-1289184"></a>

## USplineComponent::GetRollAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 480 · prototype

```
float USplineComponent::GetRollAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323054)

Комментарий исходника

```
Get roll in degrees at the provided input key value
```

<a id="sym-1289185"></a>

## USplineComponent::GetScaleAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 484 · prototype

```
FVector USplineComponent::GetScaleAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323055)

Комментарий исходника

```
Get scale at the provided input key value
```

<a id="sym-1289186"></a>

## USplineComponent::GetDistanceAlongSplineAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 488 · prototype

```
float USplineComponent::GetDistanceAlongSplineAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323056)

Комментарий исходника

```
Get distance along the spline at the provided input key value
```

<a id="sym-1289187"></a>

## USplineComponent::GetDistanceAlongSplineAtLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 492 · prototype

```
float USplineComponent::GetDistanceAlongSplineAtLocation(const FVector & InLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323057)

Комментарий исходника

```
Get distance along the spline at closest point of the provided input location
```

<a id="sym-1289188"></a>

## USplineComponent::SetUnselectedSplineSegmentColor

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 496 · prototype

```
void USplineComponent::SetUnselectedSplineSegmentColor(const FLinearColor & SegmentColor)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323080)

Комментарий исходника

```
Specify unselected spline component segment color in the editor
```

<a id="sym-1289189"></a>

## USplineComponent::SetSelectedSplineSegmentColor

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 500 · prototype

```
void USplineComponent::SetSelectedSplineSegmentColor(const FLinearColor & SegmentColor)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323081)

Комментарий исходника

```
Specify selected spline component segment color in the editor
```

<a id="sym-1289190"></a>

## USplineComponent::SetTangentColor

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 504 · prototype

```
void USplineComponent::SetTangentColor(const FLinearColor & TangentColor)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323082)

Комментарий исходника

```
Specify selected spline component segment color in the editor
```

<a id="sym-1289191"></a>

## USplineComponent::SetDrawDebug

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 508 · prototype

```
void USplineComponent::SetDrawDebug(bool bShow)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323083)

Комментарий исходника

```
Specify whether this spline should be rendered when the Editor/Game spline show flag is set
```

<a id="sym-1289192"></a>

## USplineComponent::SetClosedLoop

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 512 · prototype

```
void USplineComponent::SetClosedLoop(bool bInClosedLoop,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323077)

Комментарий исходника

```
Specify whether the spline is a closed loop or not. The loop position will be at 1.0 after the last point's input key
```

<a id="sym-1289193"></a>

## USplineComponent::SetClosedLoopAtPosition

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 516 · prototype

```
void USplineComponent::SetClosedLoopAtPosition(bool bInClosedLoop,float Key,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323078)

Комментарий исходника

```
Specify whether the spline is a closed loop or not, and if so, the input key corresponding to the loop point
```

<a id="sym-1289194"></a>

## USplineComponent::IsClosedLoop

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 520 · prototype

```
bool USplineComponent::IsClosedLoop() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323079)

Комментарий исходника

```
Check whether the spline is a closed loop or not
```

<a id="sym-1289195"></a>

## USplineComponent::ClearSplinePoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 524 · prototype

```
void USplineComponent::ClearSplinePoints(bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323084)

Комментарий исходника

```
Clears all the points in the spline
```

<a id="sym-1289196"></a>

## USplineComponent::AddPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 528 · prototype

```
void USplineComponent::AddPoint(const FSplinePoint & Point,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323086)

Комментарий исходника

```
Adds an FSplinePoint to the spline. This contains its input key, position, tangent, rotation and scale.
```

<a id="sym-1289197"></a>

## USplineComponent::AddPoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 532 · prototype

```
void USplineComponent::AddPoints(const TArray<FSplinePoint> & Points,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323087)

Комментарий исходника

```
Adds an array of FSplinePoints to the spline.
```

<a id="sym-1289198"></a>

## USplineComponent::AddSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 536 · prototype

```
void USplineComponent::AddSplinePoint(const FVector & Position,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323088)

Комментарий исходника

```
Adds a point to the spline
```

<a id="sym-1289199"></a>

## USplineComponent::AddSplinePointAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 540 · prototype

```
void USplineComponent::AddSplinePointAtIndex(const FVector & Position,int32 Index,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323089)

Комментарий исходника

```
Adds a point to the spline at the specified index
```

<a id="sym-1289200"></a>

## USplineComponent::RemoveSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 544 · prototype

```
void USplineComponent::RemoveSplinePoint(int32 Index,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323090)

Комментарий исходника

```
Removes point at specified index from the spline
```

<a id="sym-1289201"></a>

## USplineComponent::AddSplineWorldPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 548 · prototype

```
void USplineComponent::AddSplineWorldPoint(const FVector & Position)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289334)

Комментарий исходника

```
Adds a world space point to the spline
```

<a id="sym-1289202"></a>

## USplineComponent::AddSplineLocalPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 552 · prototype

```
void USplineComponent::AddSplineLocalPoint(const FVector & Position)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289335)

Комментарий исходника

```
Adds a local space point to the spline
```

<a id="sym-1289203"></a>

## USplineComponent::SetSplinePoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 556 · prototype

```
void USplineComponent::SetSplinePoints(const TArray<FVector> & Points,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323091)

Комментарий исходника

```
Sets the spline to an array of points
```

<a id="sym-1289204"></a>

## USplineComponent::SetSplineWorldPoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 560 · prototype

```
void USplineComponent::SetSplineWorldPoints(const TArray<FVector> & Points)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289336)

Комментарий исходника

```
Sets the spline to an array of world space points
```

<a id="sym-1289205"></a>

## USplineComponent::SetSplineLocalPoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 564 · prototype

```
void USplineComponent::SetSplineLocalPoints(const TArray<FVector> & Points)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289337)

Комментарий исходника

```
Sets the spline to an array of local space points
```

<a id="sym-1289206"></a>

## USplineComponent::SetLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 568 · prototype

```
void USplineComponent::SetLocationAtSplinePoint(int32 PointIndex,const FVector & InLocation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323092)

Комментарий исходника

```
Move an existing point to a new location
```

<a id="sym-1289207"></a>

## USplineComponent::SetWorldLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 572 · prototype

```
void USplineComponent::SetWorldLocationAtSplinePoint(int32 PointIndex,const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289338)

Комментарий исходника

```
Move an existing point to a new world location
```

<a id="sym-1289208"></a>

## USplineComponent::SetTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 576 · prototype

```
void USplineComponent::SetTangentAtSplinePoint(int32 PointIndex,const FVector & InTangent,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323093)

Комментарий исходника

```
Specify the tangent at a given spline point
```

<a id="sym-1289209"></a>

## USplineComponent::SetTangentsAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 580 · prototype

```
void USplineComponent::SetTangentsAtSplinePoint(int32 PointIndex,const FVector & InArriveTangent,const FVector & InLeaveTangent,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323094)

Комментарий исходника

```
Specify the tangents at a given spline point
```

<a id="sym-1289210"></a>

## USplineComponent::SetUpVectorAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 584 · prototype

```
void USplineComponent::SetUpVectorAtSplinePoint(int32 PointIndex,const FVector & InUpVector,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323095)

Комментарий исходника

```
Specify the up vector at a given spline point
```

<a id="sym-1289211"></a>

## USplineComponent::SetRotationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 588 · prototype

```
void USplineComponent::SetRotationAtSplinePoint(int32 PointIndex,const FRotator & InRotation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323096)

Комментарий исходника

```
Set the rotation of an existing spline point. This also aligns tangents with the forward vector of the rotation.
```

<a id="sym-1289212"></a>

## USplineComponent::SetQuaternionAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 589 · prototype

```
void USplineComponent::SetQuaternionAtSplinePoint(int32 PointIndex,const FQuat & InQuaternion,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323097)

<a id="sym-1289213"></a>

## USplineComponent::SetScaleAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 593 · prototype

```
void USplineComponent::SetScaleAtSplinePoint(int32 PointIndex,const FVector & InScaleVector,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323098)

Комментарий исходника

```
Set the scale at a given spline point
```

<a id="sym-1289214"></a>

## USplineComponent::GetSplinePointType

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 597 · prototype

```
ESplinePointType::Type USplineComponent::GetSplinePointType(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323099)

Комментарий исходника

```
Get the type of a spline point
```

<a id="sym-1289215"></a>

## USplineComponent::SetSplinePointType

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 601 · prototype

```
void USplineComponent::SetSplinePointType(int32 PointIndex,ESplinePointType::Type Type,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323100)

Комментарий исходника

```
Specify the type of a spline point
```

<a id="sym-1289216"></a>

## USplineComponent::GetNumberOfSplinePoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 605 · prototype

```
int32 USplineComponent::GetNumberOfSplinePoints() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323101)

Комментарий исходника

```
Get the number of points that make up this spline
```

<a id="sym-1289217"></a>

## USplineComponent::GetNumberOfSplineSegments

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 609 · prototype

```
int32 USplineComponent::GetNumberOfSplineSegments() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323102)

Комментарий исходника

```
Get the number of segments that make up this spline
```

<a id="sym-1289218"></a>

## USplineComponent::GetInputKeyValueAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 613 · prototype

```
float USplineComponent::GetInputKeyValueAtSplinePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323103)

Комментарий исходника

```
Get the input key of the control point of the spline at the specified index.
```

<a id="sym-1289219"></a>

## USplineComponent::SetInputKeyValueAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 617 · prototype

```
void USplineComponent::SetInputKeyValueAtSplinePoint(int32 PointIndex,float InputKey,bool bUpdateSpline=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323104)

Комментарий исходника

```
Set the input key of the control point of the spline at the specified index.
```

<a id="sym-1289220"></a>

## USplineComponent::GetSplinePointAt

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 621 · prototype

```
FSplinePoint USplineComponent::GetSplinePointAt(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323105)

Комментарий исходника

```
Gets the spline point of the spline at the specified index
```

<a id="sym-1289221"></a>

## USplineComponent::GetLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 625 · prototype

```
FVector USplineComponent::GetLocationAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323106)

Комментарий исходника

```
Get the location at spline point
```

<a id="sym-1289222"></a>

## USplineComponent::GetWorldLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 629 · prototype

```
FVector USplineComponent::GetWorldLocationAtSplinePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289339)

Комментарий исходника

```
Get the world location at spline point
```

<a id="sym-1289223"></a>

## USplineComponent::GetDirectionAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 633 · prototype

```
FVector USplineComponent::GetDirectionAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323107)

Комментарий исходника

```
Get the direction at spline point
```

<a id="sym-1289224"></a>

## USplineComponent::GetTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 637 · prototype

```
FVector USplineComponent::GetTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323108)

Комментарий исходника

```
Get the tangent at spline point. This fetches the Leave tangent of the point.
```

<a id="sym-1289225"></a>

## USplineComponent::GetArriveTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 641 · prototype

```
FVector USplineComponent::GetArriveTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323109)

Комментарий исходника

```
Get the arrive tangent at spline point
```

<a id="sym-1289226"></a>

## USplineComponent::GetLeaveTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 645 · prototype

```
FVector USplineComponent::GetLeaveTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323110)

Комментарий исходника

```
Get the leave tangent at spline point
```

<a id="sym-1289227"></a>

## USplineComponent::GetQuaternionAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 648 · prototype

```
FQuat USplineComponent::GetQuaternionAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323111)

Комментарий исходника

```
Get the rotation at spline point as a quaternion
```

<a id="sym-1289228"></a>

## USplineComponent::GetRotationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 652 · prototype

```
FRotator USplineComponent::GetRotationAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323112)

Комментарий исходника

```
Get the rotation at spline point as a rotator
```

<a id="sym-1289229"></a>

## USplineComponent::GetUpVectorAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 656 · prototype

```
FVector USplineComponent::GetUpVectorAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323113)

Комментарий исходника

```
Get the up vector at spline point
```

<a id="sym-1289230"></a>

## USplineComponent::GetRightVectorAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 660 · prototype

```
FVector USplineComponent::GetRightVectorAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323114)

Комментарий исходника

```
Get the right vector at spline point
```

<a id="sym-1289231"></a>

## USplineComponent::GetRollAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 664 · prototype

```
float USplineComponent::GetRollAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323115)

Комментарий исходника

```
Get the amount of roll at spline point, in degrees
```

<a id="sym-1289232"></a>

## USplineComponent::GetScaleAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 668 · prototype

```
FVector USplineComponent::GetScaleAtSplinePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323116)

Комментарий исходника

```
Get the scale at spline point
```

<a id="sym-1289233"></a>

## USplineComponent::GetTransformAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 672 · prototype

```
FTransform USplineComponent::GetTransformAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323117)

Комментарий исходника

```
Get the transform at spline point
```

<a id="sym-1289234"></a>

## USplineComponent::GetLocationAndTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 676 · prototype

```
void USplineComponent::GetLocationAndTangentAtSplinePoint(int32 PointIndex,FVector & Location,FVector & Tangent,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323118)

Комментарий исходника

```
Get location and tangent at a spline point
```

<a id="sym-1289235"></a>

## USplineComponent::GetLocalLocationAndTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 680 · prototype

```
void USplineComponent::GetLocalLocationAndTangentAtSplinePoint(int32 PointIndex,FVector & LocalLocation,FVector & LocalTangent) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289340)

Комментарий исходника

```
Get local location and tangent at a spline point
```

<a id="sym-1289236"></a>

## USplineComponent::GetDistanceAlongSplineAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 684 · prototype

```
float USplineComponent::GetDistanceAlongSplineAtSplinePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323119)

Комментарий исходника

```
Get the distance along the spline at the spline point
```

<a id="sym-1289237"></a>

## USplineComponent::GetFloatPropertyAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 688 · prototype

```
float USplineComponent::GetFloatPropertyAtSplinePoint(int32 Index,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323172)

Комментарий исходника

```
Get a metadata property float value along the spline at spline point
```

<a id="sym-1289238"></a>

## USplineComponent::GetVectorPropertyAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 692 · prototype

```
FVector USplineComponent::GetVectorPropertyAtSplinePoint(int32 Index,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323173)

Комментарий исходника

```
Get a metadata property vector value along the spline at spline point
```

<a id="sym-1289239"></a>

## USplineComponent::GetSplineLength

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 696 · prototype

```
float USplineComponent::GetSplineLength() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323121)

Комментарий исходника

```
Returns total length along this spline
```

<a id="sym-1289240"></a>

## USplineComponent::SetDefaultUpVector

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 700 · prototype

```
void USplineComponent::SetDefaultUpVector(const FVector & UpVector,ESplineCoordinateSpace::Type CoordinateSpace)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323122)

Комментарий исходника

```
Sets the default up vector used by this spline
```

<a id="sym-1289241"></a>

## USplineComponent::GetDefaultUpVector

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 704 · prototype

```
FVector USplineComponent::GetDefaultUpVector(ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323123)

Комментарий исходника

```
Gets the default up vector used by this spline
```

<a id="sym-1289242"></a>

## USplineComponent::GetInputKeyValueAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 708 · prototype

```
float USplineComponent::GetInputKeyValueAtTime(float Time) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323125)

Комментарий исходника

```
Convert a time value (in the range [0, Duration]) to an input key.
```

<a id="sym-1289243"></a>

## USplineComponent::GetInputKeyAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 714 · prototype

```
float USplineComponent::GetInputKeyAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323124)

Комментарий исходника

```
This method has been deprecated because it was incorrectly returning the input key at time. To maintain the same behavior,
 replace it with GetTimeAtDistanceAlongSpline. To actually get the input key, instead call GetInputKeyValueAtDistanceAlongSpline.
```

<a id="sym-1289244"></a>

## USplineComponent::GetInputKeyValueAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 719 · prototype

```
float USplineComponent::GetInputKeyValueAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323126)

Комментарий исходника

```
Given a distance along the length of this spline, return the corresponding input key at that point 
with a fractional component between the current input key and the next as a percentage.
```

<a id="sym-1289245"></a>

## USplineComponent::GetTimeAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 723 · prototype

```
float USplineComponent::GetTimeAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323127)

Комментарий исходника

```
Given a distance along the length of this spline, return the corresponding time at that point
```

<a id="sym-1289246"></a>

## USplineComponent::GetLocationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 727 · prototype

```
FVector USplineComponent::GetLocationAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323128)

Комментарий исходника

```
Given a distance along the length of this spline, return the point in space where this puts you
```

<a id="sym-1289247"></a>

## USplineComponent::GetWorldLocationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 731 · prototype

```
FVector USplineComponent::GetWorldLocationAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289341)

Комментарий исходника

```
Given a distance along the length of this spline, return the point in world space where this puts you
```

<a id="sym-1289248"></a>

## USplineComponent::GetDirectionAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 735 · prototype

```
FVector USplineComponent::GetDirectionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323130)

Комментарий исходника

```
Given a distance along the length of this spline, return a unit direction vector of the spline tangent there.
```

<a id="sym-1289249"></a>

## USplineComponent::GetWorldDirectionAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 739 · prototype

```
FVector USplineComponent::GetWorldDirectionAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289342)

Комментарий исходника

```
Given a distance along the length of this spline, return a unit direction vector of the spline tangent there, in world space.
```

<a id="sym-1289250"></a>

## USplineComponent::GetTangentAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 743 · prototype

```
FVector USplineComponent::GetTangentAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323129)

Комментарий исходника

```
Given a distance along the length of this spline, return the tangent vector of the spline there.
```

<a id="sym-1289251"></a>

## USplineComponent::GetWorldTangentAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 747 · prototype

```
FVector USplineComponent::GetWorldTangentAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289343)

Комментарий исходника

```
Given a distance along the length of this spline, return the tangent vector of the spline there, in world space.
```

<a id="sym-1289252"></a>

## USplineComponent::GetQuaternionAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 750 · prototype

```
FQuat USplineComponent::GetQuaternionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323131)

Комментарий исходника

```
Given a distance along the length of this spline, return a quaternion corresponding to the spline's rotation there.
```

<a id="sym-1289253"></a>

## USplineComponent::GetRotationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 754 · prototype

```
FRotator USplineComponent::GetRotationAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323132)

Комментарий исходника

```
Given a distance along the length of this spline, return a rotation corresponding to the spline's rotation there.
```

<a id="sym-1289254"></a>

## USplineComponent::GetWorldRotationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 758 · prototype

```
FRotator USplineComponent::GetWorldRotationAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289344)

Комментарий исходника

```
Given a distance along the length of this spline, return a rotation corresponding to the spline's rotation there, in world space.
```

<a id="sym-1289255"></a>

## USplineComponent::GetUpVectorAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 762 · prototype

```
FVector USplineComponent::GetUpVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323133)

Комментарий исходника

```
Given a distance along the length of this spline, return a unit direction vector corresponding to the spline's up vector there.
```

<a id="sym-1289256"></a>

## USplineComponent::GetRightVectorAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 766 · prototype

```
FVector USplineComponent::GetRightVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323134)

Комментарий исходника

```
Given a distance along the length of this spline, return a unit direction vector corresponding to the spline's right vector there.
```

<a id="sym-1289257"></a>

## USplineComponent::GetRollAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 770 · prototype

```
float USplineComponent::GetRollAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323135)

Комментарий исходника

```
Given a distance along the length of this spline, return the spline's roll there, in degrees.
```

<a id="sym-1289258"></a>

## USplineComponent::GetScaleAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 774 · prototype

```
FVector USplineComponent::GetScaleAtDistanceAlongSpline(float Distance) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323136)

Комментарий исходника

```
Given a distance along the length of this spline, return the spline's scale there.
```

<a id="sym-1289259"></a>

## USplineComponent::GetTransformAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 778 · prototype

```
FTransform USplineComponent::GetTransformAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323137)

Комментарий исходника

```
Given a distance along the length of this spline, return an FTransform corresponding to that point on the spline.
```

<a id="sym-1289260"></a>

## USplineComponent::GetLocationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 782 · prototype

```
FVector USplineComponent::GetLocationAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323138)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the point in space where this puts you
```

<a id="sym-1289261"></a>

## USplineComponent::GetWorldLocationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 786 · prototype

```
FVector USplineComponent::GetWorldLocationAtTime(float Time,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289345)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the point in space where this puts you
```

<a id="sym-1289262"></a>

## USplineComponent::GetDirectionAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 790 · prototype

```
FVector USplineComponent::GetDirectionAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323139)

Комментарий исходника

```
Given a time from 0 to the spline duration, return a unit direction vector of the spline tangent there.
```

<a id="sym-1289263"></a>

## USplineComponent::GetWorldDirectionAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 794 · prototype

```
FVector USplineComponent::GetWorldDirectionAtTime(float Time,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289346)

Комментарий исходника

```
Given a time from 0 to the spline duration, return a unit direction vector of the spline tangent there.
```

<a id="sym-1289264"></a>

## USplineComponent::GetTangentAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 798 · prototype

```
FVector USplineComponent::GetTangentAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323140)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's tangent there.
```

<a id="sym-1289265"></a>

## USplineComponent::GetQuaternionAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 801 · prototype

```
FQuat USplineComponent::GetQuaternionAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323142)

Комментарий исходника

```
Given a time from 0 to the spline duration, return a quaternion corresponding to the spline's rotation there.
```

<a id="sym-1289266"></a>

## USplineComponent::GetRotationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 805 · prototype

```
FRotator USplineComponent::GetRotationAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323141)

Комментарий исходника

```
Given a time from 0 to the spline duration, return a rotation corresponding to the spline's position and direction there.
```

<a id="sym-1289267"></a>

## USplineComponent::GetWorldRotationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 809 · prototype

```
FRotator USplineComponent::GetWorldRotationAtTime(float Time,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1290.md#sym-1289347)

Комментарий исходника

```
Given a time from 0 to the spline duration, return a rotation corresponding to the spline's position and direction there, in world space.
```

<a id="sym-1289268"></a>

## USplineComponent::GetUpVectorAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 813 · prototype

```
FVector USplineComponent::GetUpVectorAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323143)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's up vector there.
```

<a id="sym-1289269"></a>

## USplineComponent::GetRightVectorAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 817 · prototype

```
FVector USplineComponent::GetRightVectorAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323144)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's right vector there.
```

<a id="sym-1289270"></a>

## USplineComponent::GetTransformAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 821 · prototype

```
FTransform USplineComponent::GetTransformAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323146)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's transform at the corresponding position.
```

<a id="sym-1289271"></a>

## USplineComponent::GetRollAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 825 · prototype

```
float USplineComponent::GetRollAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323145)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's roll there, in degrees.
```

<a id="sym-1289272"></a>

## USplineComponent::GetScaleAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 829 · prototype

```
FVector USplineComponent::GetScaleAtTime(float Time,bool bUseConstantVelocity=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323147)

Комментарий исходника

```
Given a time from 0 to the spline duration, return the spline's scale there.
```

<a id="sym-1289273"></a>

## USplineComponent::FindInputKeyClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 833 · prototype

```
float USplineComponent::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323148)

Комментарий исходника

```
Given a location, in world space, return the input key closest to that location.
```

<a id="sym-1289274"></a>

## USplineComponent::FindInputKeyOnSegmentClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 837 · prototype

```
float USplineComponent::FindInputKeyOnSegmentClosestToWorldLocation(const FVector & WorldLocation,int32 Index) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323149)

Комментарий исходника

```
Given a location, in world space, return the input key closest to that location on the specified segment.
```

<a id="sym-1289275"></a>

## USplineComponent::FindLocationClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 841 · prototype

```
FVector USplineComponent::FindLocationClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323150)

Комментарий исходника

```
Given a location, in world space, return the point on the curve that is closest to the location.
```

<a id="sym-1289276"></a>

## USplineComponent::FindDirectionClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 845 · prototype

```
FVector USplineComponent::FindDirectionClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323151)

Комментарий исходника

```
Given a location, in world space, return a unit direction vector of the spline tangent closest to the location.
```

<a id="sym-1289277"></a>

## USplineComponent::FindTangentClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 849 · prototype

```
FVector USplineComponent::FindTangentClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323152)

Комментарий исходника

```
Given a location, in world space, return the tangent vector of the spline closest to the location.
```

<a id="sym-1289278"></a>

## USplineComponent::FindQuaternionClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 852 · prototype

```
FQuat USplineComponent::FindQuaternionClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323153)

Комментарий исходника

```
Given a location, in world space, return a quaternion corresponding to the spline's rotation closest to the location.
```

<a id="sym-1289279"></a>

## USplineComponent::FindRotationClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 856 · prototype

```
FRotator USplineComponent::FindRotationClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323154)

Комментарий исходника

```
Given a location, in world space, return rotation corresponding to the spline's rotation closest to the location.
```

<a id="sym-1289280"></a>

## USplineComponent::FindUpVectorClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 860 · prototype

```
FVector USplineComponent::FindUpVectorClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323155)

Комментарий исходника

```
Given a location, in world space, return a unit direction vector corresponding to the spline's up vector closest to the location.
```

<a id="sym-1289281"></a>

## USplineComponent::FindRightVectorClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 864 · prototype

```
FVector USplineComponent::FindRightVectorClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323156)

Комментарий исходника

```
Given a location, in world space, return a unit direction vector corresponding to the spline's right vector closest to the location.
```

<a id="sym-1289282"></a>

## USplineComponent::FindRollClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 868 · prototype

```
float USplineComponent::FindRollClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323157)

Комментарий исходника

```
Given a location, in world space, return the spline's roll closest to the location, in degrees.
```

<a id="sym-1289283"></a>

## USplineComponent::FindScaleClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 872 · prototype

```
FVector USplineComponent::FindScaleClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323158)

Комментарий исходника

```
Given a location, in world space, return the spline's scale closest to the location.
```

<a id="sym-1289284"></a>

## USplineComponent::FindTransformClosestToWorldLocation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 876 · prototype

```
FTransform USplineComponent::FindTransformClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323159)

Комментарий исходника

```
Given a location, in world space, return an FTransform closest to that location.
```

<a id="sym-1289285"></a>

## USplineComponent::DivideSplineIntoPolylineRecursive

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 880 · prototype

```
bool USplineComponent::DivideSplineIntoPolylineRecursive(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323163)

Комментарий исходника

```
Given a threshold, recursively sub-divides the spline section until the list of segments (polyline) matches the spline shape. Note: Prefer ConvertSplineToPolyline_InDistanceRange
```

<a id="sym-1289286"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveWithDistances

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 884 · prototype

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveWithDistances(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323160)

Комментарий исходника

```
Given a threshold, recursively sub-divides the spline section until the list of segments (polyline) matches the spline shape. Note: Prefer ConvertSplineToPolyline_InDistanceRange
```

<a id="sym-1289287"></a>

## USplineComponent::ConvertSplineSegmentToPolyLine

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 888 · prototype

```
bool USplineComponent::ConvertSplineSegmentToPolyLine(int32 SplinePointStartIndex,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323164)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the spline segment that, treated as a list of segments (polyline), matches the spline shape.
```

<a id="sym-1289288"></a>

## USplineComponent::ConvertSplineToPolyLine

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 892 · prototype

```
bool USplineComponent::ConvertSplineToPolyLine(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323165)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the spline that, treated as a list of segments (polyline), matches the spline shape.
```

<a id="sym-1289289"></a>

## USplineComponent::ConvertSplineToPolyLineWithDistances

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 896 · prototype

```
bool USplineComponent::ConvertSplineToPolyLineWithDistances(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323166)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the spline that, treated as a list of segments (polyline), matches the spline shape. Also fills a list of corresponding distances along the spline for each point.
```

<a id="sym-1289290"></a>

## USplineComponent::ConvertSplineToPolyline_InDistanceRange

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 900 · prototype

```
bool USplineComponent::ConvertSplineToPolyline_InDistanceRange(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,float StartDistAlongSpline,float EndDistAlongSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline,bool bAllowWrappingIfClosed=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323167)

Комментарий исходника

```
Given a threshold and a start and end distance range, returns a list of vertices along the spline that, treated as a list of segments (polyline), matches the spline shape in that range. Also fills a list of corresponding distances along the spline for each point.
```

<a id="sym-1289291"></a>

## USplineComponent::ConvertSplineToPolyline_InTimeRange

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 904 · prototype

```
bool USplineComponent::ConvertSplineToPolyline_InTimeRange(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,float StartTimeAlongSpline,float EndTimeAlongSpline,bool bUseConstantVelocity,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline,bool bAllowWrappingIfClosed=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323169)

Комментарий исходника

```
Given a threshold and start and end time range, returns a list of vertices along the spline that, treated as a list of segments (polyline), matches the spline shape in that range. Also fills a list of corresponding distances along the spline for each point.
```

<a id="sym-1289292"></a>

## USplineComponent::SupportsAttributes

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 912 · prototype

```
bool USplineComponent::SupportsAttributes() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323068)

Комментарий исходника

```
@return True if this component currently supports arbitrary attribute channels, false otherwise.
```

<a id="sym-1289293"></a>

## USplineComponent::RemovePropertyChannel

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 919 · prototype

```
bool USplineComponent::RemovePropertyChannel(FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323069)

Комментарий исходника

```
Remove an attribute channel.
@param PropertyName The name of the channel to remove.
```

<a id="sym-1289294"></a>

## USplineComponent::GetNumberOfPropertyValues

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 927 · prototype

```
int32 USplineComponent::GetNumberOfPropertyValues(FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323058)

Комментарий исходника

```
Get the number of attribute values in a specified attribute channel.
@param PropertyName The name of the attribute channel.
@return The number of attribute values in the specified channel.
```

<a id="sym-1289295"></a>

## USplineComponent::GetFloatPropertyChannels

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 933 · prototype

```
TArray<FName> USplineComponent::GetFloatPropertyChannels() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323059)

Комментарий исходника

```
@return An array of all float attribute channel names.
```

<a id="sym-1289296"></a>

## USplineComponent::CreateFloatPropertyChannel

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 940 · prototype

```
void USplineComponent::CreateFloatPropertyChannel(FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323070)

Комментарий исходника

```
Create a float attribute channel.
@param PropertyName The desired name of the new attribute channel.
```

<a id="sym-1289297"></a>

## USplineComponent::GetFloatPropertyAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 949 · prototype

```
float USplineComponent::GetFloatPropertyAtSplineInputKey(float InKey,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323071)

Комментарий исходника

```
Get a float attribute value by parameter.
@param InKey The parameter to use when evaluating the specified attribute channel.
@param PropertyName The name of the attribute channel to evaluate.
@return The attribute value.
```

<a id="sym-1289298"></a>

## USplineComponent::AddFloatPropertyAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 959 · prototype

```
int32 USplineComponent::AddFloatPropertyAtSplineInputKey(float InKey,float Value,FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323072)

Комментарий исходника

```
Add a float attribute value by parameter.
@param InKey The desired attribute parameter.
@param Value The desired attribute value.
@param PropertyName The name of the attribute channel that will contain the new attribute value.
@return The index of the new attribute.
```

<a id="sym-1289299"></a>

## USplineComponent::GetFloatPropertyInputKeyAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 968 · prototype

```
float USplineComponent::GetFloatPropertyInputKeyAtIndex(int32 Index,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323073)

Комментарий исходника

```
Get a float attribute parameter by index.
@param Index The index of the specified attribute.
@param PropertyName The name of the attribute channel containing the specified attribute.
@return The attribute parameter.
```

<a id="sym-1289300"></a>

## USplineComponent::SetFloatPropertyInputKeyAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 978 · prototype

```
int32 USplineComponent::SetFloatPropertyInputKeyAtIndex(int32 Index,float InKey,FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323074)

Комментарий исходника

```
Set a float attribute parameter by index.
@param Index The index of the specified attribute.
@param InKey The desired attribute parameter.
@param PropertyName The name of the attribute channel containing the specified attribute.
@return The index of the specified attribute after changing the attribute parameter (it can change).
```

<a id="sym-1289301"></a>

## USplineComponent::GetFloatPropertyAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 987 · prototype

```
float USplineComponent::GetFloatPropertyAtIndex(int32 Index,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323075)

Комментарий исходника

```
Get a float attribute value by index.
@param Index The index of the specified attribute.
@param PropertyName The name of the attribute channel containing the specified attribute.
@return The attribute value.
```

<a id="sym-1289302"></a>

## USplineComponent::SetFloatPropertyAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 996 · prototype

```
void USplineComponent::SetFloatPropertyAtIndex(int32 Index,float Value,FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323076)

Комментарий исходника

```
Set a float attribute value by index.
@param Index The index of the specified attribute.
@param Value The desired attribute value.
@param PropertyName The name of the attribute channel containing the specified attribute.
```

<a id="sym-1289303"></a>

## USplineComponent::RemovePropertyAtIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1004 · prototype

```
void USplineComponent::RemovePropertyAtIndex(int32 Index,FName PropertyName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323067)

Комментарий исходника

```
Remove an attribute value by index.
@param Index The index of the specified attribute.
@param PropertyName The name of the attribute channel containing the specified attribute.
```

<a id="sym-1289304"></a>

## USplineComponent::GetSplinePointsPosition

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1007 · function

```
FInterpCurveVector & USplineComponent::GetSplinePointsPosition()
```

Границы Ctags · строки 1007–1007

```
1007 Возвращает WarninglessSplineCurves().Position
```

<a id="sym-1289305"></a>

## USplineComponent::GetSplinePointsRotation

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1008 · function

```
FInterpCurveQuat & USplineComponent::GetSplinePointsRotation()
```

Границы Ctags · строки 1008–1008

```
1008 Возвращает WarninglessSplineCurves().Rotation
```

<a id="sym-1289306"></a>

## USplineComponent::GetSplinePointsScale

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1009 · function

```
FInterpCurveVector & USplineComponent::GetSplinePointsScale()
```

Границы Ctags · строки 1009–1009

```
1009 Возвращает WarninglessSplineCurves().Scale
```

<a id="sym-1289307"></a>

## USplineComponent::SynchronizeSplines

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1014 · function

```
void USplineComponent::SynchronizeSplines()
```

AST · строки 1014–1014

```
1014 Пустое тело функции.
```

<a id="sym-1289308"></a>

## USplineComponent::PopulateFromLegacy

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1017 · function

```
void USplineComponent::PopulateFromLegacy()
```

AST · строки 1017–1017

```
1017 Пустое тело функции.
```

<a id="sym-1289309"></a>

## USplineComponent::SetFloatPropertyAtSplineInputKey

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1021 · function

```
int32 USplineComponent::SetFloatPropertyAtSplineInputKey(float InKey,float Value,FName PropertyName) const
```

AST · строки 1021–1021

```
1021 Возвращает INDEX_NONE
```

<a id="sym-1289310"></a>

## USplineComponent::GetSegmentLength

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1026 · prototype

```
float USplineComponent::GetSegmentLength(const int32 Index,const float Param=1.0f) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323044)

Комментарий исходника

```
Returns the length of the specified spline segment up to the parametric value given
```

<a id="sym-1289311"></a>

## USplineComponent::ShouldUseSplineCurves

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1040 · prototype

```
bool USplineComponent::ShouldUseSplineCurves() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323214)

Комментарий исходника

```
Whether or not FSplineCurves is the authoritative data. If false, we assume Spline is implemented as FTangentSpline.
```

<a id="sym-1289312"></a>

## USplineComponent::GetInputKeyRange

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1043 · prototype

```
UE::Geometry::FInterval1f USplineComponent::GetInputKeyRange() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323215)

Комментарий исходника

```
Returns an interval representing the full range of valid input keys, or an empty interval if the spline is empty.
```

<a id="sym-1289313"></a>

## USplineComponent::GetClampedIndex

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1053 · function

```
int32 USplineComponent::GetClampedIndex(int32 Index) const
```

AST · строки 1053–1057

```
1056 Возвращает FMath::Clamp(bClosedLoop && Index == GetNumberOfSplinePoints() ? 0 : Index, 0, GetNumberOfSplinePoints() - 1)
```

<a id="sym-1289314"></a>

## USplineComponent::WarninglessSplineCurves

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1065 · function

```
FSplineCurves & USplineComponent::WarninglessSplineCurves()
```

Границы Ctags с фрагментами · строки 1065–1070

```
1067 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SplineCurves;
1069 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1289315"></a>

## USplineComponent::WarninglessSplineCurves

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1073 · function

```
const FSplineCurves & USplineComponent::WarninglessSplineCurves() const
```

Границы Ctags с фрагментами · строки 1073–1078

```
1075 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SplineCurves;
1077 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1289316"></a>

## USplineComponent::Validate

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1084 · prototype

```
bool USplineComponent::Validate() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323022)

Комментарий исходника

```
Checks for consistency between Spline and SplineCurves.
```

<a id="sym-1289317"></a>

## USplineComponent::SetDefaultSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1087 · prototype

```
void USplineComponent::SetDefaultSpline()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323031)

Комментарий исходника

```
Set the SplineCurves with the default shape i.e. a spline of two points (Used by default constructor)
```

<a id="sym-1289318"></a>

## USplineComponent::GetSegmentParamFromLength

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1090 · prototype

```
float USplineComponent::GetSegmentParamFromLength(const int32 Index,const float Length,const float SegmentLength) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323045)

Комментарий исходника

```
Returns the parametric value t which would result in a spline segment of the given length between S(0)...S(t)
```

<a id="sym-1289319"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveWithDistancesHelper

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1093 · prototype

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveWithDistancesHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323161)

Комментарий исходника

```
Internal helper function called by ConvertSplineSegmentToPolyLine -- assumes the input is within a half-segment, so testing the distance to midpoint will be an accurate guide to subdivision
```

<a id="sym-1289320"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveHelper

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1095 · prototype

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323162)

Комментарий исходника

```
Internal helper function called by ConvertSplineSegmentToPolyLine -- assumes the input is within a half-segment, so testing the distance to midpoint will be an accurate guide to subdivision
```

<a id="sym-1289321"></a>

## FSplineInstanceData::FSplineInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1113 · function

```
FSplineInstanceData::FSplineInstanceData()
```

AST · строки 1113–1115

```
1114 Инициализирует — : bSplineHasBeenEdited(false)
1115 Пустое тело функции.
```

<a id="sym-1289322"></a>

## FSplineInstanceData::FSplineInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1116 · function

```
FSplineInstanceData::FSplineInstanceData(const USplineComponent * SourceComponent)
```

AST · строки 1116–1119

```
1117 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , bSplineHasBeenEdited(false)
1119 Пустое тело функции.
```

<a id="sym-1289323"></a>

## FSplineInstanceData::~FSplineInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1120 · prototype

```
FSplineInstanceData::~FSplineInstanceData()
```

Явное объявление · строки 1120–1120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289324"></a>

## FSplineInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1122 · function

```
bool FSplineInstanceData::ContainsData() const
```

AST · строки 1122–1125

```
1124 Возвращает Super::ContainsData() || bSplineHasBeenEdited
```

<a id="sym-1289325"></a>

## FSplineInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1127 · function

```
void FSplineInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 1127–1131

```
1129 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
1130 Вызывает CastChecked<USplineComponent>(Component)->ApplyComponentInstanceData(this, (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript))
```

<a id="sym-1289326"></a>

## FSplineComponentInstanceData::FSplineComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1152 · function

```
FSplineComponentInstanceData::FSplineComponentInstanceData()
```

AST · строки 1152–1154

```
1153 Инициализирует — : bSplineHasBeenEdited(false)
1154 Пустое тело функции.
```

<a id="sym-1289327"></a>

## FSplineComponentInstanceData::FSplineComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1155 · function

```
FSplineComponentInstanceData::FSplineComponentInstanceData(const USplineComponent * SourceComponent)
```

AST · строки 1155–1158

```
1156 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , bSplineHasBeenEdited(false)
1158 Пустое тело функции.
```

<a id="sym-1289328"></a>

## FSplineComponentInstanceData::FSplineComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1159 · function

```
FSplineComponentInstanceData::FSplineComponentInstanceData(const USplineComponent * SourceComponent,const FSpline & SourceSpline)
```

AST · строки 1159–1163

```
1160 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , bSplineHasBeenEdited(false) , Spline(SourceSpline)
1163 Пустое тело функции.
```

<a id="sym-1289329"></a>

## FSplineComponentInstanceData::~FSplineComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1164 · prototype

```
FSplineComponentInstanceData::~FSplineComponentInstanceData()
```

Явное объявление · строки 1164–1164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289330"></a>

## FSplineComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1166 · function

```
bool FSplineComponentInstanceData::ContainsData() const
```

AST · строки 1166–1169

```
1168 Возвращает Super::ContainsData() || bSplineHasBeenEdited
```

<a id="sym-1289331"></a>

## FSplineComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1171 · function

```
void FSplineComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 1171–1175

```
1173 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
1174 Вызывает CastChecked<USplineComponent>(Component)->ApplyComponentInstanceData(this, (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript))
```

<a id="sym-1289332"></a>

## ConvertSplinePointTypeToInterpCurveMode

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1190 · prototype

```
EInterpCurveMode ConvertSplinePointTypeToInterpCurveMode(ESplinePointType::Type SplinePointType)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323033)

<a id="sym-1289333"></a>

## ConvertInterpCurveModeToSplinePointType

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1191 · prototype

```
ESplinePointType::Type ConvertInterpCurveModeToSplinePointType(EInterpCurveMode InterpCurveMode)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323034)

<a id="sym-1289334"></a>

## USplineComponent::AddSplineWorldPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1194 · function

```
void USplineComponent::AddSplineWorldPoint(const FVector & Position)
```

Передаёт управление AddSplinePoint с аргументами Position, ESplineCoordinateSpace::World. Сам вызов записан как отдельная инструкция.

AST · строки 1194–1194

```
1194 Вызывает AddSplinePoint(Position, ESplineCoordinateSpace::World)
```

<a id="sym-1289335"></a>

## USplineComponent::AddSplineLocalPoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1195 · function

```
void USplineComponent::AddSplineLocalPoint(const FVector & Position)
```

Передаёт управление AddSplinePoint с аргументами Position, ESplineCoordinateSpace::Local. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1195

```
1195 Вызывает AddSplinePoint(Position, ESplineCoordinateSpace::Local)
```

<a id="sym-1289336"></a>

## USplineComponent::SetSplineWorldPoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1196 · function

```
void USplineComponent::SetSplineWorldPoints(const TArray<FVector> & Points)
```

Передаёт управление SetSplinePoints с аргументами Points, ESplineCoordinateSpace::World. Сам вызов записан как отдельная инструкция.

AST · строки 1196–1196

```
1196 Вызывает SetSplinePoints(Points, ESplineCoordinateSpace::World)
```

<a id="sym-1289337"></a>

## USplineComponent::SetSplineLocalPoints

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1197 · function

```
void USplineComponent::SetSplineLocalPoints(const TArray<FVector> & Points)
```

Передаёт управление SetSplinePoints с аргументами Points, ESplineCoordinateSpace::Local. Сам вызов записан как отдельная инструкция.

AST · строки 1197–1197

```
1197 Вызывает SetSplinePoints(Points, ESplineCoordinateSpace::Local)
```

<a id="sym-1289338"></a>

## USplineComponent::SetWorldLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1198 · function

```
void USplineComponent::SetWorldLocationAtSplinePoint(int32 PointIndex,const FVector & InLocation)
```

Передаёт управление SetLocationAtSplinePoint с аргументами PointIndex, InLocation, ESplineCoordinateSpace::World. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1198

```
1198 Вызывает SetLocationAtSplinePoint(PointIndex, InLocation, ESplineCoordinateSpace::World)
```

<a id="sym-1289339"></a>

## USplineComponent::GetWorldLocationAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1199 · function

```
FVector USplineComponent::GetWorldLocationAtSplinePoint(int32 PointIndex) const
```

Возвращает результат GetLocationAtSplinePoint с аргументами PointIndex, ESplineCoordinateSpace::World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1199–1199

```
1199 Возвращает GetLocationAtSplinePoint(PointIndex, ESplineCoordinateSpace::World)
```

<a id="sym-1289340"></a>

## USplineComponent::GetLocalLocationAndTangentAtSplinePoint

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1200 · function

```
void USplineComponent::GetLocalLocationAndTangentAtSplinePoint(int32 PointIndex,FVector & LocalLocation,FVector & LocalTangent) const
```

Передаёт управление GetLocationAndTangentAtSplinePoint с аргументами PointIndex, LocalLocation, LocalTangent, ESplineCoordinateSpace::Local. Сам вызов записан как отдельная инструкция.

AST · строки 1200–1200

```
1200 Вызывает GetLocationAndTangentAtSplinePoint(PointIndex, LocalLocation, LocalTangent, ESplineCoordinateSpace::Local)
```

<a id="sym-1289341"></a>

## USplineComponent::GetWorldLocationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1201 · function

```
FVector USplineComponent::GetWorldLocationAtDistanceAlongSpline(float Distance) const
```

Возвращает результат GetLocationAtDistanceAlongSpline с аргументами Distance, ESplineCoordinateSpace::World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1201

```
1201 Возвращает GetLocationAtDistanceAlongSpline(Distance, ESplineCoordinateSpace::World)
```

<a id="sym-1289342"></a>

## USplineComponent::GetWorldDirectionAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1202 · function

```
FVector USplineComponent::GetWorldDirectionAtDistanceAlongSpline(float Distance) const
```

Возвращает результат GetDirectionAtDistanceAlongSpline с аргументами Distance, ESplineCoordinateSpace::World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1202

```
1202 Возвращает GetDirectionAtDistanceAlongSpline(Distance, ESplineCoordinateSpace::World)
```

<a id="sym-1289343"></a>

## USplineComponent::GetWorldTangentAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1203 · function

```
FVector USplineComponent::GetWorldTangentAtDistanceAlongSpline(float Distance) const
```

Возвращает результат GetTangentAtDistanceAlongSpline с аргументами Distance, ESplineCoordinateSpace::World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1203

```
1203 Возвращает GetTangentAtDistanceAlongSpline(Distance, ESplineCoordinateSpace::World)
```

<a id="sym-1289344"></a>

## USplineComponent::GetWorldRotationAtDistanceAlongSpline

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1204 · function

```
FRotator USplineComponent::GetWorldRotationAtDistanceAlongSpline(float Distance) const
```

Возвращает результат GetRotationAtDistanceAlongSpline с аргументами Distance, ESplineCoordinateSpace::World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1204

```
1204 Возвращает GetRotationAtDistanceAlongSpline(Distance, ESplineCoordinateSpace::World)
```

<a id="sym-1289345"></a>

## USplineComponent::GetWorldLocationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1205 · function

```
FVector USplineComponent::GetWorldLocationAtTime(float Time,bool bUseConstantVelocity) const
```

Возвращает результат GetLocationAtTime с аргументами Time, ESplineCoordinateSpace::World, bUseConstantVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1205

```
1205 Возвращает GetLocationAtTime(Time, ESplineCoordinateSpace::World, bUseConstantVelocity)
```

<a id="sym-1289346"></a>

## USplineComponent::GetWorldDirectionAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1206 · function

```
FVector USplineComponent::GetWorldDirectionAtTime(float Time,bool bUseConstantVelocity) const
```

Возвращает результат GetDirectionAtTime с аргументами Time, ESplineCoordinateSpace::World, bUseConstantVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1206

```
1206 Возвращает GetDirectionAtTime(Time, ESplineCoordinateSpace::World, bUseConstantVelocity)
```

<a id="sym-1289347"></a>

## USplineComponent::GetWorldRotationAtTime

Source/Runtime/Engine/Classes/Components/SplineComponent.h, строка 1207 · function

```
FRotator USplineComponent::GetWorldRotationAtTime(float Time,bool bUseConstantVelocity) const
```

Возвращает результат GetRotationAtTime с аргументами Time, ESplineCoordinateSpace::World, bUseConstantVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1207

```
1207 Возвращает GetRotationAtTime(Time, ESplineCoordinateSpace::World, bUseConstantVelocity)
```

<a id="sym-1289348"></a>

## PackSplineMeshParams

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 21 · prototype

```
void PackSplineMeshParams(const FSplineMeshShaderParams & Params,const TArrayView<FVector4f> & Output)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323220)

Комментарий исходника

```
Helper for packing spline mesh shader parameters into a float4 buffer
```

<a id="sym-1289349"></a>

## UE::SplineMesh::RealToFloatChecked

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 36 · prototype

```
float UE::SplineMesh::RealToFloatChecked(const double Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323217)

<a id="sym-1289350"></a>

## FSplineMeshParams::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 46 · prototype

```
FSplineMeshParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289351"></a>

## FSplineMeshParams::FSplineMeshParams

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 97 · function

```
FSplineMeshParams::FSplineMeshParams()
```

AST · строки 97–110

```
98 Инициализирует — : StartPos(ForceInit) , StartTangent(ForceInit) , StartScale(ForceInit) , StartRoll(0) , EndRoll(0) , StartOffset(ForceInit) , EndPos(ForceInit) , EndScale(ForceInit) , EndTangent(ForceInit) , EndOffset(ForceInit) , NaniteClusterBoundsScale(1.0f)
109 Пустое тело функции.
```

<a id="sym-1289352"></a>

## USplineMeshComponent::InitVertexFactory

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 191 · prototype

```
void USplineMeshComponent::InitVertexFactory(int32 InLODIndex,FColorVertexBuffer * InOverrideColorVertexBuffer)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323230)

<a id="sym-1289353"></a>

## USplineMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 194 · prototype

```
void USplineMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323269)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1289354"></a>

## USplineMeshComponent::IsRelevantForSplinePartitioning

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 196 · prototype

```
bool USplineMeshComponent::IsRelevantForSplinePartitioning() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323270)

<a id="sym-1289355"></a>

## USplineMeshComponent::GetHLODLayerForSplinePartitioning

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 197 · prototype

```
UHLODLayer * USplineMeshComponent::GetHLODLayerForSplinePartitioning() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323271)

<a id="sym-1289356"></a>

## USplineMeshComponent::IsEditorOnly

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 198 · prototype

```
bool USplineMeshComponent::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323272)

<a id="sym-1289357"></a>

## USplineMeshComponent::Modify

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 199 · prototype

```
bool USplineMeshComponent::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323273)

<a id="sym-1289358"></a>

## USplineMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 200 · prototype

```
void USplineMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323305)

<a id="sym-1289359"></a>

## USplineMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 205 · prototype

```
TStructOnScope<FActorComponentInstanceData> USplineMeshComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323299)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289360"></a>

## USplineMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 208 · prototype

```
void USplineMeshComponent::ApplyComponentInstanceData(struct FSplineMeshInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323300)

<a id="sym-1289361"></a>

## USplineMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 211 · prototype

```
FBoxSphereBounds USplineMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323277)

Комментарий исходника

```
Begin USceneComponent Interface
```

<a id="sym-1289362"></a>

## USplineMeshComponent::GetSocketTransform

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 212 · prototype

```
FTransform USplineMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323283)

<a id="sym-1289363"></a>

## USplineMeshComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 213 · prototype

```
void USplineMeshComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323278)

<a id="sym-1289364"></a>

## USplineMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 218 · prototype

```
void USplineMeshComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323293)

<a id="sym-1289365"></a>

## USplineMeshComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 223 · function

```
bool USplineMeshComponent::AllowsAsyncPhysicsStateCreation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–223

```
223 Возвращает false
```

<a id="sym-1289366"></a>

## USplineMeshComponent::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 224 · function

```
bool USplineMeshComponent::AllowsAsyncPhysicsStateDestruction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–224

```
224 Возвращает false
```

<a id="sym-1289367"></a>

## USplineMeshComponent::ComputeRatioAlongSpline

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 226 · prototype

```
float USplineMeshComponent::ComputeRatioAlongSpline(float DistanceAlong) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323279)

<a id="sym-1289368"></a>

## USplineMeshComponent::ComputeVisualMeshSplineTRange

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 229 · prototype

```
void USplineMeshComponent::ComputeVisualMeshSplineTRange(float & MinT,float & MaxT) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323280)

Комментарий исходника

```
Returns the normalized range on the spline where the visual mesh is located taking custom range into account.
```

<a id="sym-1289369"></a>

## USplineMeshComponent::ComputeDistortedBounds

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 241 · prototype

```
FBox USplineMeshComponent::ComputeDistortedBounds(const FTransform & InLocalToWorld,const FBoxSphereBounds & InMeshBounds,const FBoxSphereBounds * InBoundsToDistort=nullptr) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323281)

Комментарий исходника

```
Computes the bounding box, in world space, for a given bounding box distorted by the spline in local space.
By default this method uses the provided mesh bounds that were used to define the spline range [0,1] so all points are expected
to stay in that range. In case the bounds to deform are overriden by the optional parameter then linear extrapolation
will be applied at the beginning and at the end of the spline for the exceeding part.
@param InLocalToWorld Transformation to apply to the computed bounds to convert them from local space to world space.
@param InMeshBounds Bounds of the static mesh that get distorted by the spline.
@param InBoundsToDistort Optional bounds to distort instead of using the mesh bounds.
@return Bounds, in world space, of the provided bounds distorted by the spline.
```

<a id="sym-1289370"></a>

## USplineMeshComponent::SupportsDefaultCollision

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 244 · prototype

```
bool USplineMeshComponent::SupportsDefaultCollision()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323282)

<a id="sym-1289371"></a>

## USplineMeshComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 245 · prototype

```
class:UBodySetup * USplineMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323294)

<a id="sym-1289372"></a>

## USplineMeshComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 246 · prototype

```
class:UBodySetup * USplineMeshComponent::GetBodySetup() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323295)

<a id="sym-1289373"></a>

## USplineMeshComponent::ShouldRenderSelected

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 248 · function

```
bool USplineMeshComponent::ShouldRenderSelected() const
```

AST · строки 248–251

```
250 Возвращает Super::ShouldRenderSelected() || bSelected
```

<a id="sym-1289374"></a>

## USplineMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 253 · prototype

```
bool USplineMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323296)

<a id="sym-1289375"></a>

## USplineMeshComponent::GetVirtualTextureMainPassMaxDrawDistance

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 254 · function

```
float USplineMeshComponent::GetVirtualTextureMainPassMaxDrawDistance() const
```

AST · строки 254–254

```
254 Возвращает VirtualTextureMainPassMaxDrawDistance
```

<a id="sym-1289376"></a>

## USplineMeshComponent::AllocateStaticLightingMesh

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 259 · prototype

```
class:FStaticMeshStaticLightingMesh * USplineMeshComponent::AllocateStaticLightingMesh(int32 LODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323303)

<a id="sym-1289377"></a>

## USplineMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 261 · prototype

```
FPrimitiveSceneProxy * USplineMeshComponent::CreateStaticMeshSceneProxy(::Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1289378"></a>

## USplineMeshComponent::GetPhysicsTriMeshData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 266 · prototype

```
bool USplineMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323287)

<a id="sym-1289379"></a>

## USplineMeshComponent::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 267 · prototype

```
bool USplineMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323288)

<a id="sym-1289380"></a>

## USplineMeshComponent::WantsNegXTriMesh

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 268 · function

```
bool USplineMeshComponent::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-1289381"></a>

## USplineMeshComponent::GetMeshId

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 269 · prototype

```
void USplineMeshComponent::GetMeshId(FString & OutMeshId)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323291)

<a id="sym-1289382"></a>

## USplineMeshComponent::GetMeshId

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 270 · prototype

```
void USplineMeshComponent::GetMeshId(FString & OutMeshId) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323292)

<a id="sym-1289383"></a>

## USplineMeshComponent::GetTriMeshSizeEstimates

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 271 · prototype

```
bool USplineMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323289)

<a id="sym-1289384"></a>

## USplineMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 275 · prototype

```
FBox USplineMeshComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323290)

Комментарий исходника

```
~ Begin INavRelevantInterface
```

<a id="sym-1289385"></a>

## USplineMeshComponent::CalculateShaderParams

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 279 · prototype

```
FSplineMeshShaderParams USplineMeshComponent::CalculateShaderParams() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323265)

Комментарий исходника

```
Generates FSplineMeshShaderParams for the current state of the component
```

<a id="sym-1289386"></a>

## USplineMeshComponent::UpdateRenderStateAndCollision

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 282 · prototype

```
void USplineMeshComponent::UpdateRenderStateAndCollision()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323266)

Комментарий исходника

```
Called to notify render thread and possibly collision of a change in spline params or mesh
```

<a id="sym-1289387"></a>

## USplineMeshComponent::UpdateMesh

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 286 · prototype

```
void USplineMeshComponent::UpdateMesh()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323263)

Комментарий исходника

```
Update the collision and render state on the spline mesh following changes to its geometry
```

<a id="sym-1289388"></a>

## USplineMeshComponent::UpdateMesh_Concurrent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 289 · prototype

```
void USplineMeshComponent::UpdateMesh_Concurrent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323264)

Комментарий исходника

```
Same as UpdateMesh, but does not wait until the end of frame and can be used in non-game threads
```

<a id="sym-1289389"></a>

## USplineMeshComponent::GetStartPosition

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 293 · prototype

```
FVector USplineMeshComponent::GetStartPosition() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323231)

Комментарий исходника

```
Get the start position of spline in local space
```

<a id="sym-1289390"></a>

## USplineMeshComponent::SetStartPosition

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 297 · prototype

```
void USplineMeshComponent::SetStartPosition(FVector StartPos,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323232)

Комментарий исходника

```
Set the start position of spline in local space
```

<a id="sym-1289391"></a>

## USplineMeshComponent::GetStartTangent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 301 · prototype

```
FVector USplineMeshComponent::GetStartTangent() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323233)

Комментарий исходника

```
Get the start tangent vector of spline in local space
```

<a id="sym-1289392"></a>

## USplineMeshComponent::SetStartTangent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 305 · prototype

```
void USplineMeshComponent::SetStartTangent(FVector StartTangent,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323234)

Комментарий исходника

```
Set the start tangent vector of spline in local space
```

<a id="sym-1289393"></a>

## USplineMeshComponent::GetEndPosition

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 309 · prototype

```
FVector USplineMeshComponent::GetEndPosition() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323235)

Комментарий исходника

```
Get the end position of spline in local space
```

<a id="sym-1289394"></a>

## USplineMeshComponent::SetEndPosition

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 313 · prototype

```
void USplineMeshComponent::SetEndPosition(FVector EndPos,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323236)

Комментарий исходника

```
Set the end position of spline in local space
```

<a id="sym-1289395"></a>

## USplineMeshComponent::GetEndTangent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 317 · prototype

```
FVector USplineMeshComponent::GetEndTangent() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323237)

Комментарий исходника

```
Get the end tangent vector of spline in local space
```

<a id="sym-1289396"></a>

## USplineMeshComponent::SetEndTangent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 321 · prototype

```
void USplineMeshComponent::SetEndTangent(FVector EndTangent,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323238)

Комментарий исходника

```
Set the end tangent vector of spline in local space
```

<a id="sym-1289397"></a>

## USplineMeshComponent::SetStartAndEnd

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 325 · prototype

```
void USplineMeshComponent::SetStartAndEnd(FVector StartPos,FVector StartTangent,FVector EndPos,FVector EndTangent,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323239)

Комментарий исходника

```
Set the start and end, position and tangent, all in local space
```

<a id="sym-1289398"></a>

## USplineMeshComponent::GetStartScale

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 329 · prototype

```
FVector2D USplineMeshComponent::GetStartScale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323240)

Комментарий исходника

```
Get the start scaling
```

<a id="sym-1289399"></a>

## USplineMeshComponent::SetStartScale

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 333 · prototype

```
void USplineMeshComponent::SetStartScale(FVector2D StartScale=FVector2D (1,1),bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323241)

Комментарий исходника

```
Set the start scaling
```

<a id="sym-1289400"></a>

## USplineMeshComponent::GetStartRoll

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 337 · prototype

```
float USplineMeshComponent::GetStartRoll() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323242)

Комментарий исходника

```
Get the start roll, in radians
```

<a id="sym-1289401"></a>

## USplineMeshComponent::SetStartRoll

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 341 · prototype

```
void USplineMeshComponent::SetStartRoll(float StartRoll,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323243)

Комментарий исходника

```
Set the start roll, in radians
```

<a id="sym-1289402"></a>

## USplineMeshComponent::SetStartRollDegrees

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 345 · prototype

```
void USplineMeshComponent::SetStartRollDegrees(float StartRollDegrees,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323244)

Комментарий исходника

```
Set the start roll in degrees
```

<a id="sym-1289403"></a>

## USplineMeshComponent::GetStartOffset

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 349 · prototype

```
FVector2D USplineMeshComponent::GetStartOffset() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323245)

Комментарий исходника

```
Get the start offset
```

<a id="sym-1289404"></a>

## USplineMeshComponent::SetStartOffset

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 353 · prototype

```
void USplineMeshComponent::SetStartOffset(FVector2D StartOffset,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323246)

Комментарий исходника

```
Set the start offset
```

<a id="sym-1289405"></a>

## USplineMeshComponent::GetEndScale

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 357 · prototype

```
FVector2D USplineMeshComponent::GetEndScale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323247)

Комментарий исходника

```
Get the end scaling
```

<a id="sym-1289406"></a>

## USplineMeshComponent::SetEndScale

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 361 · prototype

```
void USplineMeshComponent::SetEndScale(FVector2D EndScale=FVector2D (1,1),bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323248)

Комментарий исходника

```
Set the end scaling
```

<a id="sym-1289407"></a>

## USplineMeshComponent::GetEndRoll

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 365 · prototype

```
float USplineMeshComponent::GetEndRoll() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323249)

Комментарий исходника

```
Get the end roll, in radians
```

<a id="sym-1289408"></a>

## USplineMeshComponent::SetEndRoll

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 369 · prototype

```
void USplineMeshComponent::SetEndRoll(float EndRoll,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323250)

Комментарий исходника

```
Set the end roll, in radians
```

<a id="sym-1289409"></a>

## USplineMeshComponent::SetEndRollDegrees

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 373 · prototype

```
void USplineMeshComponent::SetEndRollDegrees(float EndRollDegrees,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323251)

Комментарий исходника

```
Set the end roll in degrees
```

<a id="sym-1289410"></a>

## USplineMeshComponent::GetEndOffset

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 377 · prototype

```
FVector2D USplineMeshComponent::GetEndOffset() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323252)

Комментарий исходника

```
Get the end offset
```

<a id="sym-1289411"></a>

## USplineMeshComponent::SetEndOffset

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 381 · prototype

```
void USplineMeshComponent::SetEndOffset(FVector2D EndOffset,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323253)

Комментарий исходника

```
Set the end offset
```

<a id="sym-1289412"></a>

## USplineMeshComponent::GetForwardAxis

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 385 · prototype

```
ESplineMeshAxis::Type USplineMeshComponent::GetForwardAxis() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323254)

Комментарий исходника

```
Get the forward axis
```

<a id="sym-1289413"></a>

## USplineMeshComponent::SetForwardAxis

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 389 · prototype

```
void USplineMeshComponent::SetForwardAxis(ESplineMeshAxis::Type InForwardAxis,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323255)

Комментарий исходника

```
Set the forward axis
```

<a id="sym-1289414"></a>

## USplineMeshComponent::GetSplineUpDir

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 393 · prototype

```
FVector USplineMeshComponent::GetSplineUpDir() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323256)

Комментарий исходника

```
Get the spline up direction
```

<a id="sym-1289415"></a>

## USplineMeshComponent::SetSplineUpDir

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 397 · prototype

```
void USplineMeshComponent::SetSplineUpDir(const FVector & InSplineUpDir,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323257)

Комментарий исходника

```
Set the spline up direction
```

<a id="sym-1289416"></a>

## USplineMeshComponent::GetBoundaryMin

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 401 · prototype

```
float USplineMeshComponent::GetBoundaryMin() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323258)

Комментарий исходника

```
Get the boundary min
```

<a id="sym-1289417"></a>

## USplineMeshComponent::SetBoundaryMin

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 405 · prototype

```
void USplineMeshComponent::SetBoundaryMin(float InBoundaryMin,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323259)

Комментарий исходника

```
Set the boundary min
```

<a id="sym-1289418"></a>

## USplineMeshComponent::GetBoundaryMax

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 409 · prototype

```
float USplineMeshComponent::GetBoundaryMax() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323260)

Комментарий исходника

```
Get the boundary max
```

<a id="sym-1289419"></a>

## USplineMeshComponent::SetBoundaryMax

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 413 · prototype

```
void USplineMeshComponent::SetBoundaryMax(float InBoundaryMax,bool bUpdateMesh=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323261)

Комментарий исходника

```
Set the boundary max
```

<a id="sym-1289420"></a>

## USplineMeshComponent::SetbNeverNeedsCookedCollisionData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 416 · prototype

```
void USplineMeshComponent::SetbNeverNeedsCookedCollisionData(bool bInValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323262)

Комментарий исходника

```
Setter for bNeverNeedsCookedCollisionData
```

<a id="sym-1289421"></a>

## USplineMeshComponent::GetbNeverNeedsCookedCollisionData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 419 · function

```
bool USplineMeshComponent::GetbNeverNeedsCookedCollisionData() const
```

AST · строки 419–419

```
419 Возвращает bNeverNeedsCookedCollisionData
```

<a id="sym-1289422"></a>

## USplineMeshComponent::DestroyBodySetup

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 422 · prototype

```
void USplineMeshComponent::DestroyBodySetup()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323297)

Комментарий исходника

```
Destroys the body setup, used to clear collision if the mesh goes missing
```

<a id="sym-1289423"></a>

## USplineMeshComponent::RecreateCollision

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 424 · prototype

```
void USplineMeshComponent::RecreateCollision()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323298)

Комментарий исходника

```
Builds collision for the spline mesh (if collision is enabled)
```

<a id="sym-1289424"></a>

## USplineMeshComponent::CalcSliceTransform

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 429 · prototype

```
FTransform USplineMeshComponent::CalcSliceTransform(const float DistanceAlong) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323284)

Комментарий исходника

```
Calculates the spline transform, including roll, scale, and offset along the spline at a specified distance
```

<a id="sym-1289425"></a>

## USplineMeshComponent::CalcSliceTransformAtSplineOffset

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 435 · prototype

```
FTransform USplineMeshComponent::CalcSliceTransformAtSplineOffset(const float Alpha,const float MinT=0.f,const float MaxT=1.0f) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323285)

Комментарий исходника

```
Calculates the spline transform, including roll, scale, and offset along the spline at a specified alpha interpolation parameter along the spline
@Note:  This is mirrored to Lightmass::CalcSliceTransform() and LocalVertexShader.usf.  If you update one of these, please update them all!
```

<a id="sym-1289426"></a>

## USplineMeshComponent::PropagateSplineDeformationToMesh

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 438 · prototype

```
void USplineMeshComponent::PropagateSplineDeformationToMesh(FMeshDescription & InOutMeshDescription) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323286)

Комментарий исходника

```
Propagates deformation along spline to mesh data
```

<a id="sym-1289427"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 440 · prototype

```
const double & USplineMeshComponent::GetAxisValueRef(const FVector3d & InVector,ESplineMeshAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289441)

<a id="sym-1289428"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 441 · prototype

```
double & USplineMeshComponent::GetAxisValueRef(FVector3d & InVector,ESplineMeshAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289442)

<a id="sym-1289429"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 443 · prototype

```
const float & USplineMeshComponent::GetAxisValueRef(const FVector3f & InVector,ESplineMeshAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289443)

<a id="sym-1289430"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 444 · prototype

```
float & USplineMeshComponent::GetAxisValueRef(FVector3f & InVector,ESplineMeshAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289444)

<a id="sym-1289431"></a>

## USplineMeshComponent::GetAxisMask

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 447 · prototype

```
FVector USplineMeshComponent::GetAxisMask(ESplineMeshAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1290.md#sym-1289445)

Комментарий исходника

```
Returns a vector which, when componentwise-multiplied by another vector, will zero all the components not corresponding to the supplied ESplineMeshAxis
```

<a id="sym-1289432"></a>

## USplineMeshComponent::ShouldRenderNaniteSplineMeshes

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 448 · prototype

```
bool USplineMeshComponent::ShouldRenderNaniteSplineMeshes()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323219)

<a id="sym-1289433"></a>

## USplineMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 450 · prototype

```
float USplineMeshComponent::GetTextureStreamingTransformScale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323304)

<a id="sym-1289434"></a>

## USplineMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 452 · prototype

```
void USplineMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323274)

<a id="sym-1289435"></a>

## USplineMeshComponent::UpdateRenderStateAndCollision_Internal

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 455 · prototype

```
void USplineMeshComponent::UpdateRenderStateAndCollision_Internal(bool bConcurrent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323267)

<a id="sym-1289436"></a>

## FSplineMeshInstanceData::FSplineMeshInstanceData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 464 · prototype

```
FSplineMeshInstanceData::FSplineMeshInstanceData()
```

Явное объявление · строки 464–464

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289437"></a>

## FSplineMeshInstanceData::FSplineMeshInstanceData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 465 · prototype

```
FSplineMeshInstanceData::FSplineMeshInstanceData(const USplineMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323223)

<a id="sym-1289438"></a>

## FSplineMeshInstanceData::~FSplineMeshInstanceData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 467 · prototype

```
FSplineMeshInstanceData::~FSplineMeshInstanceData()
```

Явное объявление · строки 467–467

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289439"></a>

## FSplineMeshInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 469 · function

```
bool FSplineMeshInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–472

```
471 Возвращает true
```

<a id="sym-1289440"></a>

## FSplineMeshInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 474 · function

```
void FSplineMeshInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 474–478

```
476 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
477 Вызывает CastChecked<USplineMeshComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1289441"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 493 · function

```
const double & USplineMeshComponent::GetAxisValueRef(const FVector3d & InVector,ESplineMeshAxis::Type InAxis)
```

Границы Ctags · строки 493–507

```
495 Выбор ветви — switch (InAxis)
497   Ветка ESplineMeshAxis::X
498     Возвращает InVector.X
499   Ветка ESplineMeshAxis::Y
500     Возвращает InVector.Y
501   Ветка ESplineMeshAxis::Z
502     Возвращает InVector.Z
503   Ветка default
504     Вызывает check(0)
505     Возвращает InVector.Z
```

<a id="sym-1289442"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 509 · function

```
double & USplineMeshComponent::GetAxisValueRef(FVector3d & InVector,ESplineMeshAxis::Type InAxis)
```

Границы Ctags · строки 509–523

```
511 Выбор ветви — switch (InAxis)
513   Ветка ESplineMeshAxis::X
514     Возвращает InVector.X
515   Ветка ESplineMeshAxis::Y
516     Возвращает InVector.Y
517   Ветка ESplineMeshAxis::Z
518     Возвращает InVector.Z
519   Ветка default
520     Вызывает check(0)
521     Возвращает InVector.Z
```

<a id="sym-1289443"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 526 · function

```
const float & USplineMeshComponent::GetAxisValueRef(const FVector3f & InVector,ESplineMeshAxis::Type InAxis)
```

Границы Ctags · строки 526–540

```
528 Выбор ветви — switch (InAxis)
530   Ветка ESplineMeshAxis::X
531     Возвращает InVector.X
532   Ветка ESplineMeshAxis::Y
533     Возвращает InVector.Y
534   Ветка ESplineMeshAxis::Z
535     Возвращает InVector.Z
536   Ветка default
537     Вызывает check(0)
538     Возвращает InVector.Z
```

<a id="sym-1289444"></a>

## USplineMeshComponent::GetAxisValueRef

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 542 · function

```
float & USplineMeshComponent::GetAxisValueRef(FVector3f & InVector,ESplineMeshAxis::Type InAxis)
```

Границы Ctags · строки 542–556

```
544 Выбор ветви — switch (InAxis)
546   Ветка ESplineMeshAxis::X
547     Возвращает InVector.X
548   Ветка ESplineMeshAxis::Y
549     Возвращает InVector.Y
550   Ветка ESplineMeshAxis::Z
551     Возвращает InVector.Z
552   Ветка default
553     Вызывает check(0)
554     Возвращает InVector.Z
```

<a id="sym-1289445"></a>

## USplineMeshComponent::GetAxisMask

Source/Runtime/Engine/Classes/Components/SplineMeshComponent.h, строка 558 · function

```
FVector USplineMeshComponent::GetAxisMask(ESplineMeshAxis::Type InAxis)
```

AST · строки 558–572

```
560 Выбор ветви — switch (InAxis)
562   Ветка ESplineMeshAxis::X
563     Возвращает FVector(0, 1, 1)
564   Ветка ESplineMeshAxis::Y
565     Возвращает FVector(1, 0, 1)
566   Ветка ESplineMeshAxis::Z
567     Возвращает FVector(1, 1, 0)
568   Ветка default
569     Вызывает check(0)
570     Возвращает FVector::ZeroVector
```

<a id="sym-1289446"></a>

## USpotLightComponent::SetInnerConeAngle

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 30 · prototype

```
void USpotLightComponent::SetInnerConeAngle(float NewInnerConeAngle)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323311)

<a id="sym-1289447"></a>

## USpotLightComponent::SetOuterConeAngle

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 33 · prototype

```
void USpotLightComponent::SetOuterConeAngle(float NewOuterConeAngle)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323312)

<a id="sym-1289448"></a>

## USpotLightComponent::GetBoundingSphere

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 36 · prototype

```
FSphere USpotLightComponent::GetBoundingSphere() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323319)

Комментарий исходника

```
ULightComponent interface.
```

<a id="sym-1289449"></a>

## USpotLightComponent::AffectsBounds

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 37 · prototype

```
bool USpotLightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323320)

<a id="sym-1289450"></a>

## USpotLightComponent::GetLightType

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 38 · prototype

```
ELightComponentType USpotLightComponent::GetLightType() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323321)

<a id="sym-1289451"></a>

## USpotLightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 39 · prototype

```
FLightSceneProxy * USpotLightComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323317)

<a id="sym-1289452"></a>

## USpotLightComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 40 · prototype

```
void USpotLightComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323318)

<a id="sym-1289453"></a>

## USpotLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 42 · prototype

```
float USpotLightComponent::ComputeLightBrightness() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323313)

<a id="sym-1289454"></a>

## USpotLightComponent::SetLightBrightness

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 44 · prototype

```
void USpotLightComponent::SetLightBrightness(float InBrightness)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323314)

<a id="sym-1289455"></a>

## USpotLightComponent::GetStreamingBounds

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 45 · prototype

```
FBox USpotLightComponent::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323315)

<a id="sym-1289456"></a>

## USpotLightComponent::GetClampedConeAngles

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 48 · prototype

```
FVector2f USpotLightComponent::GetClampedConeAngles(float InInnerConeAngle,float InOuterConeAngle)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323307)

<a id="sym-1289457"></a>

## USpotLightComponent::GetClampedConeAngles

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 49 · prototype

```
FVector2f USpotLightComponent::GetClampedConeAngles() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323308)

<a id="sym-1289458"></a>

## USpotLightComponent::GetHalfConeAngle

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 50 · prototype

```
float USpotLightComponent::GetHalfConeAngle() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323309)

<a id="sym-1289459"></a>

## USpotLightComponent::GetCosHalfConeAngle

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 51 · prototype

```
float USpotLightComponent::GetCosHalfConeAngle() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323310)

<a id="sym-1289460"></a>

## USpotLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 54 · prototype

```
void USpotLightComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323322)

<a id="sym-1289461"></a>

## USpotLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 57 · function

```
FSpotLightSceneProxyDesc USpotLightComponent::BuildSceneProxyDesc(const USpotLightComponent & InLightComponent)
```

AST · строки 57–62

```
59 Объявляет — FSpotLightSceneProxyDesc ProxyDesc;
60 Вызывает BuildSceneProxyDesc(InLightComponent, ProxyDesc)
61 Возвращает ProxyDesc
```

<a id="sym-1289462"></a>

## USpotLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/SpotLightComponent.h, строка 66 · prototype

```
void USpotLightComponent::BuildSceneProxyDesc(const USpotLightComponent & InLightComponent,FSpotLightSceneProxyDesc & OutProxyDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323323)

<a id="sym-1289463"></a>

## FPaintedVertex::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 59 · prototype

```
FPaintedVertex::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289464"></a>

## FPaintedVertex::FPaintedVertex

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 70 · function

```
FPaintedVertex::FPaintedVertex()
```

AST · строки 70–74

```
71 Инициализирует — : Position(ForceInit) , Color(ForceInit)
73 Пустое тело функции.
```

<a id="sym-1289465"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 76 · function

```
FArchive & operator <<(FArchive & Ar,FPaintedVertex & PaintedVertex)
```

Границы Ctags · строки 76–93

```
78 Операция — Ar << PaintedVertex.Position
80 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IncreaseNormalPrecision)
82   Объявляет — FDeprecatedSerializedPackedNormal Temp;
83   Операция — Ar << Temp
84   Записывает в PaintedVertex.Normal значение Temp
86 Иначе
88   Операция — Ar << PaintedVertex.Normal
91 Операция — Ar << PaintedVertex.Color
92 Возвращает Ar
```

<a id="sym-1289466"></a>

## UStaticMeshComponent::SetStaticMeshInternal

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 135 · prototype

```
void UStaticMeshComponent::SetStaticMeshInternal(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323418)

<a id="sym-1289467"></a>

## UStaticMeshComponent::NotifyIfStaticMeshChanged

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 141 · prototype

```
void UStaticMeshComponent::NotifyIfStaticMeshChanged()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323348)

<a id="sym-1289468"></a>

## UStaticMeshComponent::GetMemberNameChecked_StaticMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 149 · function

```
const FName UStaticMeshComponent::GetMemberNameChecked_StaticMesh()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMeshComponent, StaticMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, StaticMesh)
```

<a id="sym-1289469"></a>

## UStaticMeshComponent::OnRep_StaticMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 152 · prototype

```
void UStaticMeshComponent::OnRep_StaticMesh(UStaticMesh * OldStaticMesh)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323333)

<a id="sym-1289470"></a>

## UStaticMeshComponent::GetNanitePixelProgrammableDistance

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 414 · function

```
float UStaticMeshComponent::GetNanitePixelProgrammableDistance() const
```

AST · строки 414–417

```
416 Возвращает NanitePixelProgrammableDistance
```

<a id="sym-1289471"></a>

## UStaticMeshComponent::~UStaticMeshComponent

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 446 · prototype

```
UStaticMeshComponent::~UStaticMeshComponent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323331)

<a id="sym-1289472"></a>

## UStaticMeshComponent::SetStaticMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 450 · prototype

```
bool UStaticMeshComponent::SetStaticMesh(UStaticMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323420)

Комментарий исходника

```
Change the StaticMesh used by this instance.
```

<a id="sym-1289473"></a>

## UStaticMeshComponent::GetStaticMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 453 · function

```
TObjectPtr<UStaticMesh> UStaticMeshComponent::GetStaticMesh() const
```

AST · строки 453–463

```
455 Ветка препроцессора — #if WITH_EDITOR
457   Если (KnownStaticMesh != StaticMesh)
459     Вызывает OutdatedKnownStaticMeshDetected()
462 Возвращает StaticMesh
```

<a id="sym-1289474"></a>

## UStaticMeshComponent::GetNaniteResources

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 465 · prototype

```
const Nanite::FResources * UStaticMeshComponent::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323421)

<a id="sym-1289475"></a>

## UStaticMeshComponent::HasValidNaniteData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 470 · prototype

```
bool UStaticMeshComponent::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323422)

Комментарий исходника

```
Returns true if the component has valid Nanite render data.
```

<a id="sym-1289476"></a>

## UStaticMeshComponent::UseNaniteOverrideMaterials

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 473 · prototype

```
bool UStaticMeshComponent::UseNaniteOverrideMaterials() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323424)

Комментарий исходника

```
Determines if we use the nanite overrides from any materials
```

<a id="sym-1289477"></a>

## UStaticMeshComponent::SetForcedLodModel

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 476 · prototype

```
void UStaticMeshComponent::SetForcedLodModel(int32 NewForcedLodModel)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323425)

<a id="sym-1289478"></a>

## UStaticMeshComponent::SetDistanceFieldSelfShadowBias

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 480 · prototype

```
void UStaticMeshComponent::SetDistanceFieldSelfShadowBias(float NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323426)

Комментарий исходника

```
Sets the component's DistanceFieldSelfShadowBias.  bOverrideDistanceFieldSelfShadowBias must be enabled for this to have an effect.
```

<a id="sym-1289479"></a>

## UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 483 · prototype

```
void UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing(bool NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323428)

<a id="sym-1289480"></a>

## UStaticMeshComponent::SetEvaluateWorldPositionOffset

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 486 · prototype

```
void UStaticMeshComponent::SetEvaluateWorldPositionOffset(bool NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323430)

<a id="sym-1289481"></a>

## UStaticMeshComponent::SetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 489 · prototype

```
void UStaticMeshComponent::SetWorldPositionOffsetDisableDistance(int32 NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323431)

<a id="sym-1289482"></a>

## UStaticMeshComponent::GetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 491 · function

```
int32 UStaticMeshComponent::GetWorldPositionOffsetDisableDistance() const
```

AST · строки 491–494

```
493 Возвращает WorldPositionOffsetDisableDistance
```

<a id="sym-1289483"></a>

## UStaticMeshComponent::EvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 496 · function

```
bool UStaticMeshComponent::EvaluateWorldPositionOffsetInRayTracing() const
```

AST · строки 496–499

```
498 Возвращает bEvaluateWorldPositionOffsetInRayTracing
```

<a id="sym-1289484"></a>

## UStaticMeshComponent::GetInitialEvaluateWorldPositionOffset

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 503 · function

```
bool UStaticMeshComponent::GetInitialEvaluateWorldPositionOffset()
```

AST · строки 503–503

```
503 Возвращает bInitialEvaluateWorldPositionOffset
```

<a id="sym-1289485"></a>

## UStaticMeshComponent::UpdateInitialEvaluateWorldPositionOffset

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 509 · function

```
void UStaticMeshComponent::UpdateInitialEvaluateWorldPositionOffset()
```

Выполняет присваивание bInitialEvaluateWorldPositionOffset из bEvaluateWorldPositionOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–509

```
509 Записывает в bInitialEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
```

<a id="sym-1289486"></a>

## UStaticMeshComponent::GetLocalBounds

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 515 · prototype

```
void UStaticMeshComponent::GetLocalBounds(FVector & Min,FVector & Max) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323434)

Комментарий исходника

```
Get Local bounds
```

<a id="sym-1289487"></a>

## UStaticMeshComponent::SetReverseCulling

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 521 · prototype

```
void UStaticMeshComponent::SetReverseCulling(bool ReverseCulling)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323432)

Комментарий исходника

```
Set forced reverse culling
```

<a id="sym-1289488"></a>

## UStaticMeshComponent::SetForceDisableNanite

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 525 · prototype

```
void UStaticMeshComponent::SetForceDisableNanite(bool bInForceDisableNanite)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323433)

Комментарий исходника

```
Force disabling of Nanite rendering. When true, Will swap to the the fallback mesh instead.
```

<a id="sym-1289489"></a>

## UStaticMeshComponent::SetCollisionProfileName

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 527 · prototype

```
void UStaticMeshComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323435)

<a id="sym-1289490"></a>

## UStaticMeshComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 532 · prototype

```
void UStaticMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323394)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1289491"></a>

## UStaticMeshComponent::ExportCustomProperties

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 533 · prototype

```
void UStaticMeshComponent::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323395)

<a id="sym-1289492"></a>

## UStaticMeshComponent::ImportCustomProperties

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 534 · prototype

```
void UStaticMeshComponent::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323396)

<a id="sym-1289493"></a>

## UStaticMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 535 · prototype

```
void UStaticMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323338)

<a id="sym-1289494"></a>

## UStaticMeshComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 536 · prototype

```
void UStaticMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323341)

<a id="sym-1289495"></a>

## UStaticMeshComponent::PostReinitProperties

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 537 · prototype

```
void UStaticMeshComponent::PostReinitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323340)

<a id="sym-1289496"></a>

## UStaticMeshComponent::PostApplyToComponent

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 538 · prototype

```
void UStaticMeshComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323339)

<a id="sym-1289497"></a>

## UStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 540 · prototype

```
void UStaticMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323398)

<a id="sym-1289498"></a>

## UStaticMeshComponent::PreEditUndo

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 541 · prototype

```
void UStaticMeshComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323397)

<a id="sym-1289499"></a>

## UStaticMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 542 · prototype

```
void UStaticMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323400)

<a id="sym-1289500"></a>

## UStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 543 · prototype

```
void UStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323399)

<a id="sym-1289501"></a>

## UStaticMeshComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 544 · prototype

```
bool UStaticMeshComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323401)

<a id="sym-1289502"></a>

## UStaticMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 545 · prototype

```
void UStaticMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323402)

<a id="sym-1289503"></a>

## UStaticMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 546 · prototype

```
bool UStaticMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323403)

<a id="sym-1289504"></a>

## UStaticMeshComponent::PostDuplicate

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 547 · prototype

```
void UStaticMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323352)

<a id="sym-1289505"></a>

## UStaticMeshComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 548 · prototype

```
void UStaticMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323353)

<a id="sym-1289506"></a>

## UStaticMeshComponent::InitializeComponent

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 549 · prototype

```
void UStaticMeshComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323350)

<a id="sym-1289507"></a>

## UStaticMeshComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 550 · prototype

```
void UStaticMeshComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323478)

<a id="sym-1289508"></a>

## UStaticMeshComponent::PreSave

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 553 · prototype

```
void UStaticMeshComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323343)

<a id="sym-1289509"></a>

## UStaticMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 555 · prototype

```
void UStaticMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323411)

<a id="sym-1289510"></a>

## UStaticMeshComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 556 · prototype

```
bool UStaticMeshComponent::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323412)

<a id="sym-1289511"></a>

## UStaticMeshComponent::AreNativePropertiesIdenticalTo

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 557 · prototype

```
bool UStaticMeshComponent::AreNativePropertiesIdenticalTo(UObject * Other) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323342)

<a id="sym-1289512"></a>

## UStaticMeshComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 558 · prototype

```
FString UStaticMeshComponent::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323336)

<a id="sym-1289513"></a>

## UStaticMeshComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 559 · prototype

```
void UStaticMeshComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323337)

<a id="sym-1289514"></a>

## UStaticMeshComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 564 · prototype

```
bool UStaticMeshComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323455)

<a id="sym-1289515"></a>

## UStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 566 · prototype

```
FBoxSphereBounds UStaticMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323345)

<a id="sym-1289516"></a>

## UStaticMeshComponent::HasAnySockets

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 567 · prototype

```
bool UStaticMeshComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323334)

<a id="sym-1289517"></a>

## UStaticMeshComponent::QuerySupportedSockets

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 568 · prototype

```
void UStaticMeshComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323335)

<a id="sym-1289518"></a>

## UStaticMeshComponent::GetSocketTransform

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 569 · prototype

```
FTransform UStaticMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323380)

<a id="sym-1289519"></a>

## UStaticMeshComponent::DoesSocketExist

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 570 · prototype

```
bool UStaticMeshComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323376)

<a id="sym-1289520"></a>

## UStaticMeshComponent::ShouldCollideWhenPlacing

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 571 · function

```
bool UStaticMeshComponent::ShouldCollideWhenPlacing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–576

```
575 Возвращает false
```

<a id="sym-1289521"></a>

## UStaticMeshComponent::ShouldRenderSelected

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 578 · prototype

```
bool UStaticMeshComponent::ShouldRenderSelected() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323378)

<a id="sym-1289522"></a>

## UStaticMeshComponent::OnRegister

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 584 · prototype

```
void UStaticMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323354)

<a id="sym-1289523"></a>

## UStaticMeshComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 585 · prototype

```
void UStaticMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323355)

<a id="sym-1289524"></a>

## UStaticMeshComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 586 · prototype

```
void UStaticMeshComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323357)

<a id="sym-1289525"></a>

## UStaticMeshComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 587 · prototype

```
bool UStaticMeshComponent::RequiresGameThreadEndOfFrameRecreate() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323358)

<a id="sym-1289526"></a>

## UStaticMeshComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 588 · prototype

```
void UStaticMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323359)

<a id="sym-1289527"></a>

## UStaticMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 589 · prototype

```
void UStaticMeshComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323360)

<a id="sym-1289528"></a>

## UStaticMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 590 · prototype

```
void UStaticMeshComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323361)

<a id="sym-1289529"></a>

## UStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 591 · prototype

```
void UStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323362)

<a id="sym-1289530"></a>

## UStaticMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 592 · prototype

```
bool UStaticMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323414)

<a id="sym-1289531"></a>

## UStaticMeshComponent::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 593 · prototype

```
bool UStaticMeshComponent::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323413)

<a id="sym-1289532"></a>

## UStaticMeshComponent::ShouldIncrementalPreRegister

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 594 · prototype

```
bool UStaticMeshComponent::ShouldIncrementalPreRegister(UWorld * WorldContext) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323415)

<a id="sym-1289533"></a>

## UStaticMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 603 · prototype

```
void UStaticMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323419)

Комментарий исходника

```
Get all default LOD sections overlay materials used by a mesh.

The implementer must add all LOD sections and set them to null if there is no value.
We need all sections in case they are all active we wont add the global mesh MaterialOverlay in GetUseMaterials or GetMaterialRelevance.
```

<a id="sym-1289534"></a>

## UStaticMeshComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 607 · prototype

```
bool UStaticMeshComponent::AllowsAsyncPhysicsStateCreation() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323416)

<a id="sym-1289535"></a>

## UStaticMeshComponent::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 608 · prototype

```
bool UStaticMeshComponent::AllowsAsyncPhysicsStateDestruction() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323417)

<a id="sym-1289536"></a>

## UStaticMeshComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 609 · prototype

```
void UStaticMeshComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323356)

<a id="sym-1289537"></a>

## UStaticMeshComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 610 · prototype

```
void UStaticMeshComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354262)

<a id="sym-1289538"></a>

## UStaticMeshComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 611 · prototype

```
UObject const * UStaticMeshComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354263)

<a id="sym-1289539"></a>

## UStaticMeshComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 613 · prototype

```
void UStaticMeshComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323344)

<a id="sym-1289540"></a>

## UStaticMeshComponent::IsCompiling

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 614 · prototype

```
bool UStaticMeshComponent::IsCompiling() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323377)

<a id="sym-1289541"></a>

## UStaticMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 616 · prototype

```
TStructOnScope<FActorComponentInstanceData> UStaticMeshComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323457)

<a id="sym-1289542"></a>

## UStaticMeshComponent::IsHLODRelevant

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 617 · prototype

```
bool UStaticMeshComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323459)

<a id="sym-1289543"></a>

## UStaticMeshComponent::ComputeHLODHash

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 619 · prototype

```
void UStaticMeshComponent::ComputeHLODHash(class FHLODHashBuilder & HashBuilder) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323460)

<a id="sym-1289544"></a>

## UStaticMeshComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 624 · prototype

```
int32 UStaticMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323446)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1289545"></a>

## UStaticMeshComponent::GetStaticLightingInfo

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 626 · prototype

```
void UStaticMeshComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354255)

<a id="sym-1289546"></a>

## UStaticMeshComponent::AddMapBuildDataGUIDs

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 627 · prototype

```
void UStaticMeshComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354256)

<a id="sym-1289547"></a>

## UStaticMeshComponent::GetEmissiveBoost

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 629 · prototype

```
float UStaticMeshComponent::GetEmissiveBoost(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354259)

<a id="sym-1289548"></a>

## UStaticMeshComponent::GetDiffuseBoost

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 630 · prototype

```
float UStaticMeshComponent::GetDiffuseBoost(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354260)

<a id="sym-1289549"></a>

## UStaticMeshComponent::GetShadowIndirectOnly

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 631 · function

```
bool UStaticMeshComponent::GetShadowIndirectOnly() const
```

AST · строки 631–634

```
633 Возвращает LightmassSettings.bShadowIndirectOnly
```

<a id="sym-1289550"></a>

## UStaticMeshComponent::GetStaticLightingType

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 635 · prototype

```
ELightMapInteractionType UStaticMeshComponent::GetStaticLightingType() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354257)

<a id="sym-1289551"></a>

## UStaticMeshComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 636 · prototype

```
bool UStaticMeshComponent::IsPrecomputedLightingValid() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354258)

<a id="sym-1289552"></a>

## UStaticMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 639 · prototype

```
float UStaticMeshComponent::GetTextureStreamingTransformScale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323369)

Комментарий исходника

```
Get the scale comming form the component, when computing StreamingTexture data. Used to support instanced meshes.
```

<a id="sym-1289553"></a>

## UStaticMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 641 · prototype

```
bool UStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323364)

Комментарий исходника

```
Get material, UV density and bounds for a given material index.
```

<a id="sym-1289554"></a>

## UStaticMeshComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 643 · prototype

```
bool UStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323367)

Комментарий исходника

```
Build the data to compute accuracte StreaminTexture data.
```

<a id="sym-1289555"></a>

## UStaticMeshComponent::GetStreamableNaniteAsset

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 644 · prototype

```
UStreamableRenderAsset * UStaticMeshComponent::GetStreamableNaniteAsset() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323370)

<a id="sym-1289556"></a>

## UStaticMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 646 · prototype

```
void UStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323371)

Комментарий исходника

```
Get the StreaminTexture data.
```

<a id="sym-1289557"></a>

## UStaticMeshComponent::GetUsedTextures

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 647 · prototype

```
void UStaticMeshComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323372)

<a id="sym-1289558"></a>

## UStaticMeshComponent::RemapActorTextureStreamingBuiltDataToLevel

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 649 · prototype

```
bool UStaticMeshComponent::RemapActorTextureStreamingBuiltDataToLevel(const class UActorTextureStreamingBuildDataComponent * InActorTextureBuildData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323365)

<a id="sym-1289559"></a>

## UStaticMeshComponent::ComputeHashTextureStreamingBuiltData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 650 · prototype

```
uint32 UStaticMeshComponent::ComputeHashTextureStreamingBuiltData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323366)

<a id="sym-1289560"></a>

## UStaticMeshComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 653 · prototype

```
class:UBodySetup * UStaticMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323373)

<a id="sym-1289561"></a>

## UStaticMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 654 · prototype

```
bool UStaticMeshComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323374)

<a id="sym-1289562"></a>

## UStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 655 · prototype

```
FPrimitiveSceneProxy * UStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354352)

<a id="sym-1289563"></a>

## UStaticMeshComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 656 · prototype

```
bool UStaticMeshComponent::ShouldRecreateProxyOnUpdateTransform() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354353)

<a id="sym-1289564"></a>

## UStaticMeshComponent::UsesOnlyUnlitMaterials

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 657 · prototype

```
bool UStaticMeshComponent::UsesOnlyUnlitMaterials() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323436)

<a id="sym-1289565"></a>

## UStaticMeshComponent::GetLightMapResolution

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 658 · prototype

```
bool UStaticMeshComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323437)

<a id="sym-1289566"></a>

## UStaticMeshComponent::GetStaticLightMapResolution

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 659 · prototype

```
int32 UStaticMeshComponent::GetStaticLightMapResolution() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323439)

<a id="sym-1289567"></a>

## UStaticMeshComponent::HasValidSettingsForStaticLighting

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 661 · prototype

```
bool UStaticMeshComponent::HasValidSettingsForStaticLighting(bool bOverlookInvalidComponents) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323440)

Комментарий исходника

```
Returns true if the component is static AND has the right static mesh setup to support lightmaps.
```

<a id="sym-1289568"></a>

## UStaticMeshComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 663 · prototype

```
void UStaticMeshComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323444)

<a id="sym-1289569"></a>

## UStaticMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 664 · prototype

```
void UStaticMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323454)

<a id="sym-1289570"></a>

## UStaticMeshComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 665 · prototype

```
UMaterialInterface * UStaticMeshComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323451)

<a id="sym-1289571"></a>

## UStaticMeshComponent::GetEditorMaterial

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 667 · prototype

```
UMaterialInterface * UStaticMeshComponent::GetEditorMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323453)

<a id="sym-1289572"></a>

## UStaticMeshComponent::GetMaterialIndex

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 669 · prototype

```
int32 UStaticMeshComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323447)

<a id="sym-1289573"></a>

## UStaticMeshComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 670 · prototype

```
UMaterialInterface * UStaticMeshComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323462)

<a id="sym-1289574"></a>

## UStaticMeshComponent::GetMaterialSlotNames

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 671 · prototype

```
TArray<FName> UStaticMeshComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323448)

<a id="sym-1289575"></a>

## UStaticMeshComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 672 · prototype

```
bool UStaticMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323449)

<a id="sym-1289576"></a>

## UStaticMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 674 · prototype

```
bool UStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323461)

<a id="sym-1289577"></a>

## UStaticMeshComponent::IsShown

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 676 · prototype

```
bool UStaticMeshComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323477)

<a id="sym-1289578"></a>

## UStaticMeshComponent::OnMeshRebuild

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 678 · prototype

```
void UStaticMeshComponent::OnMeshRebuild(bool bRenderDataChanged)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323483)

<a id="sym-1289579"></a>

## UStaticMeshComponent::PreStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 679 · prototype

```
void UStaticMeshComponent::PreStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323479)

<a id="sym-1289580"></a>

## UStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 680 · prototype

```
void UStaticMeshComponent::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323480)

<a id="sym-1289581"></a>

## UStaticMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 681 · prototype

```
bool UStaticMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323484)

<a id="sym-1289582"></a>

## UStaticMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 682 · prototype

```
bool UStaticMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323485)

<a id="sym-1289583"></a>

## UStaticMeshComponent::GetStreamingScale

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 684 · function

```
float UStaticMeshComponent::GetStreamingScale() const
```

AST · строки 684–684

```
684 Возвращает GetComponentTransform().GetMaximumAxisScale()
```

<a id="sym-1289584"></a>

## UStaticMeshComponent::SupportsWorldPositionOffsetVelocity

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 685 · function

```
bool UStaticMeshComponent::SupportsWorldPositionOffsetVelocity() const
```

AST · строки 685–685

```
685 Возвращает bWorldPositionOffsetWritesVelocity
```

<a id="sym-1289585"></a>

## UStaticMeshComponent::GetPrimitiveStats

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 686 · prototype

```
void UStaticMeshComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323500)

<a id="sym-1289586"></a>

## UStaticMeshComponent::CreateMeshHitProxy

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 688 · prototype

```
HHitProxy * UStaticMeshComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354316)

<a id="sym-1289587"></a>

## UStaticMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 693 · prototype

```
void UStaticMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323463)

Комментарий исходника

```
~ Begin UMeshComponent Interface
```

<a id="sym-1289588"></a>

## UStaticMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 694 · prototype

```
void UStaticMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323464)

<a id="sym-1289589"></a>

## UStaticMeshComponent::PrestreamMeshLODs

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 695 · prototype

```
bool UStaticMeshComponent::PrestreamMeshLODs(float Seconds)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323465)

<a id="sym-1289590"></a>

## UStaticMeshComponent::GetMeshPaintTexture

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 696 · prototype

```
UTexture * UStaticMeshComponent::GetMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323466)

<a id="sym-1289591"></a>

## UStaticMeshComponent::SetMeshPaintTexture

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 697 · prototype

```
void UStaticMeshComponent::SetMeshPaintTexture(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323467)

<a id="sym-1289592"></a>

## UStaticMeshComponent::SetMeshPaintTextureOverride

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 698 · prototype

```
void UStaticMeshComponent::SetMeshPaintTextureOverride(UTexture * OverrideTexture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323468)

<a id="sym-1289593"></a>

## UStaticMeshComponent::GetMeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 699 · prototype

```
int32 UStaticMeshComponent::GetMeshPaintTextureCoordinateIndex() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323469)

<a id="sym-1289594"></a>

## UStaticMeshComponent::IsNavigationRelevant

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 703 · prototype

```
bool UStaticMeshComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323473)

Комментарий исходника

```
~ Begin INavRelevantInterface Interface.
```

<a id="sym-1289595"></a>

## UStaticMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 704 · prototype

```
FBox UStaticMeshComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323474)

<a id="sym-1289596"></a>

## UStaticMeshComponent::GetNavigationData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 705 · prototype

```
void UStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323475)

<a id="sym-1289597"></a>

## UStaticMeshComponent::UsesTextureLightmaps

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 715 · prototype

```
bool UStaticMeshComponent::UsesTextureLightmaps(int32 InWidth,int32 InHeight) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323441)

Комментарий исходника

```
Returns true if the component uses texture lightmaps

@param	InWidth		[in]	The width of the light/shadow map
@param	InHeight	[in]	The width of the light/shadow map

@return	bool				true if texture lightmaps are used, false if not
```

<a id="sym-1289598"></a>

## UStaticMeshComponent::HasLightmapTextureCoordinates

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 720 · prototype

```
bool UStaticMeshComponent::HasLightmapTextureCoordinates() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323442)

Комментарий исходника

```
Returns true if the static mesh the component uses has valid lightmap texture coordinates
```

<a id="sym-1289599"></a>

## UStaticMeshComponent::GetTextureLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 730 · prototype

```
void UStaticMeshComponent::GetTextureLightAndShadowMapMemoryUsage(int32 InWidth,int32 InHeight,int32 & OutLightMapMemoryUsage,int32 & OutShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323443)

Комментарий исходника

```
Get the memory used for texture-based light and shadow maps of the given width and height

@param	InWidth						The desired width of the light/shadow map
@param	InHeight					The desired height of the light/shadow map
@param	OutLightMapMemoryUsage		The resulting lightmap memory used
@param	OutShadowMapMemoryUsage		The resulting shadowmap memory used
```

<a id="sym-1289600"></a>

## UStaticMeshComponent::GetEstimatedLightMapResolution

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 739 · prototype

```
void UStaticMeshComponent::GetEstimatedLightMapResolution(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323438)

Комментарий исходника

```
Returns the lightmap resolution used for this primitive instance in the case of it supporting texture light/ shadow maps.
This will return the value assuming the primitive will be automatically switched to use texture mapping.

@param Width	[out]	Width of light/shadow map
@param Height	[out]	Height of light/shadow map
```

<a id="sym-1289601"></a>

## UStaticMeshComponent::GetEstimatedLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 757 · prototype

```
bool UStaticMeshComponent::GetEstimatedLightAndShadowMapMemoryUsage(int32 & TextureLightMapMemoryUsage,int32 & TextureShadowMapMemoryUsage,int32 & VertexLightMapMemoryUsage,int32 & VertexShadowMapMemoryUsage,int32 & StaticLightingResolution,bool & bIsUsingTextureMapping,bool & bHasLightmapTexCoords) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323445)

Комментарий исходника

```
Returns the light and shadow map memory for this primite in its out variables.

Shadow map memory usage is per light whereof lightmap data is independent of number of lights, assuming at least one.

@param [out]	TextureLightMapMemoryUsage		Estimated memory usage in bytes for light map texel data
@param [out]	TextureShadowMapMemoryUsage		Estimated memory usage in bytes for shadow map texel data
@param [out]	VertexLightMapMemoryUsage		Estimated memory usage in bytes for light map vertex data
@param [out]	VertexShadowMapMemoryUsage		Estimated memory usage in bytes for shadow map vertex data
@param [out]	StaticLightingResolution		The StaticLightingResolution used for Texture estimates
@param [out]	bIsUsingTextureMapping			Set to true if the mesh is using texture mapping currently; false if vertex
@param [out]	bHasLightmapTexCoords			Set to true if the mesh has the proper UV channels

@return			bool							true if the mesh has static lighting; false if not
```

<a id="sym-1289602"></a>

## UStaticMeshComponent::RequiresOverrideVertexColorsFixup

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 768 · prototype

```
bool UStaticMeshComponent::RequiresOverrideVertexColorsFixup()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323381)

Комментарий исходника

```
Determines whether any of the component's LODs require override vertex color fixups

@return	true if any LODs require override vertex color fixups
```

<a id="sym-1289603"></a>

## UStaticMeshComponent::FixupOverrideColorsIfNecessary

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 775 · prototype

```
bool UStaticMeshComponent::FixupOverrideColorsIfNecessary(bool bRebuildingStaticMesh=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323388)

Комментарий исходника

```
Update the vertex override colors if necessary (i.e. vertices from source mesh have changed from override colors)
@param bRebuildingStaticMesh	true if we are rebuilding the static mesh used by this component
@returns true if any fixup was performed.
```

<a id="sym-1289604"></a>

## UStaticMeshComponent::CachePaintedDataIfNecessary

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 778 · prototype

```
void UStaticMeshComponent::CachePaintedDataIfNecessary()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323387)

Комментарий исходника

```
Save off the data painted on to this mesh per LOD if necessary
```

<a id="sym-1289605"></a>

## UStaticMeshComponent::CopyInstanceVertexColorsIfCompatible

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 784 · prototype

```
void UStaticMeshComponent::CopyInstanceVertexColorsIfCompatible(const UStaticMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323386)

Комментарий исходника

```
Copies instance vertex colors from the SourceComponent into this component
@param SourceComponent The component to copy vertex colors from
```

<a id="sym-1289606"></a>

## UStaticMeshComponent::IsStaticMeshFirstPersonRelevant

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 788 · function

```
bool UStaticMeshComponent::IsStaticMeshFirstPersonRelevant() const
```

Результат определяет оператор != для левого операнда FirstPersonPrimitiveType и правого операнда EFirstPersonPrimitiveType::None.

AST · строки 788–788

```
788 Возвращает FirstPersonPrimitiveType != EFirstPersonPrimitiveType::None
```

<a id="sym-1289607"></a>

## UStaticMeshComponent::RemoveInstanceVertexColorsFromLOD

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 794 · prototype

```
void UStaticMeshComponent::RemoveInstanceVertexColorsFromLOD(int32 LODToRemoveColorsFrom)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323384)

Комментарий исходника

```
Removes instance vertex colors from the specified LOD
@param LODToRemoveColorsFrom Index of the LOD to remove instance colors from
```

<a id="sym-1289608"></a>

## UStaticMeshComponent::RemoveInstanceVertexColors

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 800 · prototype

```
void UStaticMeshComponent::RemoveInstanceVertexColors()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323385)

Комментарий исходника

```
Removes instance vertex colors from all LODs
```

<a id="sym-1289609"></a>

## UStaticMeshComponent::SetSectionPreview

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 808 · prototype

```
void UStaticMeshComponent::SetSectionPreview(int32 InSectionIndexPreview)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323382)

Комментарий исходника

```
Sets the value of the SectionIndexPreview flag and reattaches the component as necessary.
@param	InSectionIndexPreview		New value of SectionIndexPreview.
```

<a id="sym-1289610"></a>

## UStaticMeshComponent::SetMaterialPreview

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 814 · prototype

```
void UStaticMeshComponent::SetMaterialPreview(int32 InMaterialIndexPreview)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323383)

Комментарий исходника

```
Sets the value of the MaterialIndexPreview flag and reattaches the component as necessary.
@param	InMaterialIndexPreview		New value of MaterialIndexPreview.
```

<a id="sym-1289611"></a>

## UStaticMeshComponent::UpdateCollisionFromStaticMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 818 · prototype

```
void UStaticMeshComponent::UpdateCollisionFromStaticMesh()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323410)

Комментарий исходника

```
Sets the BodyInstance to use the mesh's body setup for external collision information
```

<a id="sym-1289612"></a>

## UStaticMeshComponent::SupportsDefaultCollision

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 821 · prototype

```
bool UStaticMeshComponent::SupportsDefaultCollision()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323407)

Комментарий исходника

```
Whether or not the component supports default collision from its static mesh asset
```

<a id="sym-1289613"></a>

## UStaticMeshComponent::SupportsDitheredLODTransitions

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 824 · prototype

```
bool UStaticMeshComponent::SupportsDitheredLODTransitions(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323408)

<a id="sym-1289614"></a>

## UStaticMeshComponent::SupportsDitheredLODTransitions

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 827 · prototype

```
bool UStaticMeshComponent::SupportsDitheredLODTransitions(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323409)

Комментарий исходника

```
Whether we can support dithered LOD transitions (default behavior checks all materials). Used for HISMC LOD.
```

<a id="sym-1289615"></a>

## UStaticMeshComponent::GetNaniteAuditMaterial

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 829 · prototype

```
UMaterialInterface * UStaticMeshComponent::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323452)

<a id="sym-1289616"></a>

## UStaticMeshComponent::CanMeshPaintVertexColors

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 832 · prototype

```
bool UStaticMeshComponent::CanMeshPaintVertexColors() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323471)

Комментарий исходника

```
Returns true if mesh vertex color painting is supported on this component.
```

<a id="sym-1289617"></a>

## UStaticMeshComponent::CanMeshPaintTextureColors

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 834 · prototype

```
bool UStaticMeshComponent::CanMeshPaintTextureColors() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323472)

Комментарий исходника

```
Returns true if mesh texture color painting is supported on this component.
```

<a id="sym-1289618"></a>

## UStaticMeshComponent::GetMeshPaintTextureResolution

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 836 · prototype

```
int32 UStaticMeshComponent::GetMeshPaintTextureResolution() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323470)

Комментарий исходника

```
Returns the size to use when creating a mesh paint texture on this component.
```

<a id="sym-1289619"></a>

## UStaticMeshComponent::IsReverseCulling

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 838 · function

```
bool UStaticMeshComponent::IsReverseCulling() const
```

AST · строки 838–838

```
838 Возвращает bReverseCulling
```

<a id="sym-1289620"></a>

## UStaticMeshComponent::IsDisallowNanite

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 839 · function

```
bool UStaticMeshComponent::IsDisallowNanite() const
```

AST · строки 839–839

```
839 Возвращает bDisallowNanite
```

<a id="sym-1289621"></a>

## UStaticMeshComponent::IsForceDisableNanite

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 840 · function

```
bool UStaticMeshComponent::IsForceDisableNanite() const
```

AST · строки 840–840

```
840 Возвращает bForceDisableNanite
```

<a id="sym-1289622"></a>

## UStaticMeshComponent::IsForceNaniteForMasked

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 841 · function

```
bool UStaticMeshComponent::IsForceNaniteForMasked() const
```

AST · строки 841–841

```
841 Возвращает bForceNaniteForMasked
```

<a id="sym-1289623"></a>

## UStaticMeshComponent::GetForcedLodModel

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 842 · function

```
int32 UStaticMeshComponent::GetForcedLodModel() const
```

AST · строки 842–842

```
842 Возвращает ForcedLodModel
```

<a id="sym-1289624"></a>

## UStaticMeshComponent::GetOverrideMinLOD

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 843 · function

```
bool UStaticMeshComponent::GetOverrideMinLOD() const
```

AST · строки 843–843

```
843 Возвращает bOverrideMinLOD
```

<a id="sym-1289625"></a>

## UStaticMeshComponent::GetMinLOD

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 844 · function

```
int32 UStaticMeshComponent::GetMinLOD() const
```

AST · строки 844–844

```
844 Возвращает MinLOD
```

<a id="sym-1289626"></a>

## UStaticMeshComponent::GetForceNaniteForMasked

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 845 · function

```
bool UStaticMeshComponent::GetForceNaniteForMasked() const
```

AST · строки 845–845

```
845 Возвращает bForceNaniteForMasked
```

<a id="sym-1289627"></a>

## UStaticMeshComponent::IsDisplayNaniteFallbackMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 848 · function

```
bool UStaticMeshComponent::IsDisplayNaniteFallbackMesh() const
```

AST · строки 848–848

```
848 Возвращает bDisplayNaniteFallbackMesh
```

<a id="sym-1289628"></a>

## UStaticMeshComponent::UpdateMaterialCacheTextures

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 851 · prototype

```
void UStaticMeshComponent::UpdateMaterialCacheTextures()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323405)

<a id="sym-1289629"></a>

## UStaticMeshComponent::ReleaseMaterialCacheTextures

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 852 · prototype

```
void UStaticMeshComponent::ReleaseMaterialCacheTextures()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323404)

<a id="sym-1289630"></a>

## UStaticMeshComponent::GetMaterialCacheVirtualTexture

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 853 · prototype

```
UMaterialCacheVirtualTexture * UStaticMeshComponent::GetMaterialCacheVirtualTexture(FGuid TagGuid) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323406)

<a id="sym-1289631"></a>

## UStaticMeshComponent::InitResources

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 857 · prototype

```
void UStaticMeshComponent::InitResources()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323389)

Комментарий исходника

```
Initializes the resources used by the static mesh component.
```

<a id="sym-1289632"></a>

## UStaticMeshComponent::PrivateFixupOverrideColors

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 861 · prototype

```
void UStaticMeshComponent::PrivateFixupOverrideColors()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323392)

Комментарий исходника

```
Update the vertex override colors
```

<a id="sym-1289633"></a>

## UStaticMeshComponent::OutdatedKnownStaticMeshDetected

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 864 · prototype

```
void UStaticMeshComponent::OutdatedKnownStaticMeshDetected() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323349)

Комментарий исходника

```
Called when the StaticMesh property gets overwritten without us knowing about it
```

<a id="sym-1289634"></a>

## UStaticMeshComponent::ClearStreamingTextureData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 867 · prototype

```
void UStaticMeshComponent::ClearStreamingTextureData()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323368)

Комментарий исходника

```
Clears texture streaming data.
```

<a id="sym-1289635"></a>

## UStaticMeshComponent::UseNaniteOverrideMaterials

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 870 · prototype

```
bool UStaticMeshComponent::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323423)

<a id="sym-1289636"></a>

## UStaticMeshComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 872 · prototype

```
UMaterialInterface * UStaticMeshComponent::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323450)

<a id="sym-1289637"></a>

## UStaticMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 876 · prototype

```
void UStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323391)

Комментарий исходника

```
Collect all the PSO precache data used by the static mesh component
```

<a id="sym-1289638"></a>

## UStaticMeshComponent::CollectPSOPrecacheDataImpl

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 879 · prototype

```
void UStaticMeshComponent::CollectPSOPrecacheDataImpl(const FVertexFactoryType * VFType,const FPSOPrecacheParams & BasePrecachePSOParams,GetPSOVertexElementsFn GetVertexElements,FMaterialInterfacePSOPrecacheParamsList & OutParams) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323390)

<a id="sym-1289639"></a>

## UStaticMeshComponent::SupportsStaticLighting

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 882 · function

```
bool UStaticMeshComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 882–885

```
884 Возвращает true
```

<a id="sym-1289640"></a>

## UStaticMeshComponent::ShouldCreateNaniteProxy

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 887 · prototype

```
bool UStaticMeshComponent::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials=nullptr) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354350)

<a id="sym-1289641"></a>

## UStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 890 · prototype

```
FPrimitiveSceneProxy * UStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354351)

Комментарий исходника

```
Overload this in child implementations that wish to extend Static Mesh or Nanite scene proxy implementations
```

<a id="sym-1289642"></a>

## UStaticMeshComponent::ShouldExportAsObstacle

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 892 · prototype

```
bool UStaticMeshComponent::ShouldExportAsObstacle(const UNavCollisionBase & InNavCollision) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323476)

<a id="sym-1289643"></a>

## UStaticMeshComponent::ReleaseResources

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 896 · prototype

```
void UStaticMeshComponent::ReleaseResources()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323393)

<a id="sym-1289644"></a>

## UStaticMeshComponent::AllocateStaticLightingMesh

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 899 · prototype

```
FStaticMeshStaticLightingMesh * UStaticMeshComponent::AllocateStaticLightingMesh(int32 LODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354261)

Комментарий исходника

```
Allocates an implementation of FStaticLightingMesh that will handle static lighting for this component
```

<a id="sym-1289645"></a>

## UStaticMeshComponent::SetLODDataCount

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 902 · prototype

```
bool UStaticMeshComponent::SetLODDataCount(const uint32 MinSize,const uint32 MaxSize)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354295)

Комментарий исходника

```
Add or remove elements to have the size in the specified range. Reconstructs elements if MaxSize<MinSize. Returns true if an element was added or removed.
```

<a id="sym-1289646"></a>

## UStaticMeshComponent::SetStaticLightingMapping

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 914 · prototype

```
bool UStaticMeshComponent::SetStaticLightingMapping(bool bTextureMapping,int32 ResolutionToUse)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354264)

Комментарий исходника

```
Switches the static mesh component to use either Texture or Vertex static lighting.

@param	bTextureMapping		If true, set the component to use texture light mapping.
							If false, set it to use vertex light mapping.
@param	ResolutionToUse		If != 0, set the resolution to the given value.

@return	bool				true if successfully set; false if not
							If false, set it to use vertex light mapping.
```

<a id="sym-1289647"></a>

## UStaticMeshComponent::GetSocketByName

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 921 · prototype

```
UStaticMeshSocket const * UStaticMeshComponent::GetSocketByName(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323379)

Комментарий исходника

```
Returns the named socket on the static mesh component.

@return UStaticMeshSocket of named socket on the static mesh component. None if not found.
```

<a id="sym-1289648"></a>

## UStaticMeshComponent::GetWireframeColor

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 924 · prototype

```
FColor UStaticMeshComponent::GetWireframeColor() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323375)

Комментарий исходника

```
Returns the wireframe color to use for this component.
```

<a id="sym-1289649"></a>

## UStaticMeshComponent::GetBlueprintCreatedComponentIndex

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 927 · prototype

```
int32 UStaticMeshComponent::GetBlueprintCreatedComponentIndex() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323456)

Комментарий исходника

```
Get this components index in its parents blueprint created components array (used for matching instance data)
```

<a id="sym-1289650"></a>

## UStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 929 · prototype

```
void UStaticMeshComponent::ApplyComponentInstanceData(struct FStaticMeshComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323458)

<a id="sym-1289651"></a>

## UStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 931 · prototype

```
void UStaticMeshComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323346)

<a id="sym-1289652"></a>

## UStaticMeshComponent::GetMeshMapBuildData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 933 · prototype

```
const FMeshMapBuildData * UStaticMeshComponent::GetMeshMapBuildData(const FStaticMeshComponentLODInfo & LODInfo,bool bCheckForResourceCluster=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323347)

<a id="sym-1289653"></a>

## UStaticMeshComponent::UpdateMapBuildDataId

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 935 · prototype

```
void UStaticMeshComponent::UpdateMapBuildDataId()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323488)

<a id="sym-1289654"></a>

## UStaticMeshComponent::UpdateStaticLightingData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 936 · prototype

```
void UStaticMeshComponent::UpdateStaticLightingData()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323487)

<a id="sym-1289655"></a>

## UStaticMeshComponent::DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 939 · prototype

```
UStaticMeshComponent::DECLARE_DELEGATE_RetVal(const Nanite::FResources *,FOnGetNaniteResources)
```

Явное объявление · строки 939–939

```
Объявляет одноадресный делегат. Аргументы объявления — (const Nanite::FResources *,FOnGetNaniteResources). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1289656"></a>

## UStaticMeshComponent::OnGetNaniteResources

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 940 · function

```
FOnGetNaniteResources & UStaticMeshComponent::OnGetNaniteResources()
```

Границы Ctags · строки 940–940

```
940 Возвращает OnGetNaniteResourcesEvent
```

<a id="sym-1289657"></a>

## UStaticMeshComponent::OnGetNaniteResources

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 941 · function

```
const FOnGetNaniteResources & UStaticMeshComponent::OnGetNaniteResources() const
```

Границы Ctags · строки 941–941

```
941 Возвращает OnGetNaniteResourcesEvent
```

<a id="sym-1289658"></a>

## UStaticMeshComponent::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 945 · prototype

```
UStaticMeshComponent::DECLARE_EVENT_OneParam(UStaticMeshComponent,FOnStaticMeshChanged,UStaticMeshComponent *)
```

Явное объявление · строки 945–945

```
Объявляет событие. Аргументы объявления — (UStaticMeshComponent,FOnStaticMeshChanged,UStaticMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1289659"></a>

## UStaticMeshComponent::OnStaticMeshChanged

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 946 · function

```
FOnStaticMeshChanged & UStaticMeshComponent::OnStaticMeshChanged()
```

Границы Ctags · строки 946–946

```
946 Возвращает OnStaticMeshChangedEvent
```

<a id="sym-1289660"></a>

## FStaticMeshVertexColorLODData::IsValid

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 980 · function

```
bool FStaticMeshVertexColorLODData::IsValid() const
```

AST · строки 980–983

```
982 Возвращает PaintedVertices.Num() > 0 && VertexBufferColors.Num() > 0
```

<a id="sym-1289661"></a>

## FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 991 · prototype

```
FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData()
```

Явное объявление · строки 991–991

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289662"></a>

## FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 992 · prototype

```
FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData(const UStaticMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323324)

<a id="sym-1289663"></a>

## FStaticMeshComponentInstanceData::~FStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 993 · prototype

```
FStaticMeshComponentInstanceData::~FStaticMeshComponentInstanceData()
```

Явное объявление · строки 993–993

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289664"></a>

## FStaticMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 995 · prototype

```
bool FStaticMeshComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323325)

<a id="sym-1289665"></a>

## FStaticMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 997 · prototype

```
void FStaticMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323326)

<a id="sym-1289666"></a>

## FStaticMeshComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 999 · prototype

```
void FStaticMeshComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323327)

<a id="sym-1289667"></a>

## FStaticMeshComponentInstanceData::AddVertexColorData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 1002 · prototype

```
void FStaticMeshComponentInstanceData::AddVertexColorData(const struct FStaticMeshComponentLODInfo & LODInfo,uint32 LODIndex)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323328)

Комментарий исходника

```
Add vertex color data for a specified LOD before RerunConstructionScripts is called
```

<a id="sym-1289668"></a>

## FStaticMeshComponentInstanceData::ApplyVertexColorData

Source/Runtime/Engine/Classes/Components/StaticMeshComponent.h, строка 1005 · prototype

```
bool FStaticMeshComponentInstanceData::ApplyVertexColorData(UStaticMeshComponent * StaticMeshComponent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323329)

Комментарий исходника

```
Re-apply vertex color data after RerunConstructionScripts is called
```

<a id="sym-1289669"></a>

## UEditorFlagCollector::GetFlagNames

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 60 · prototype

```
TArray<FName> UEditorFlagCollector::GetFlagNames()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323531)

<a id="sym-1289670"></a>

## UStereoLayerShape::ApplyShape

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 69 · prototype

```
void UStereoLayerShape::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323524)

<a id="sym-1289671"></a>

## UStereoLayerShape::DrawShapeVisualization

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 71 · prototype

```
void UStereoLayerShape::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323525)

<a id="sym-1289672"></a>

## UStereoLayerShape::MarkStereoLayerDirty

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 75 · prototype

```
void UStereoLayerShape::MarkStereoLayerDirty()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323519)

<a id="sym-1289673"></a>

## UStereoLayerShapeQuad::ApplyShape

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 88 · prototype

```
void UStereoLayerShapeQuad::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323523)

<a id="sym-1289674"></a>

## UStereoLayerShapeQuad::DrawShapeVisualization

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 90 · prototype

```
void UStereoLayerShapeQuad::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323526)

<a id="sym-1289675"></a>

## UStereoLayerShapeCylinder::UStereoLayerShapeCylinder

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 100 · function

```
UStereoLayerShapeCylinder::UStereoLayerShapeCylinder()
```

AST · строки 100–104

```
101 Инициализирует — : Radius(100) , OverlayArc(100) , Height(50)
104 Пустое тело функции.
```

<a id="sym-1289676"></a>

## UStereoLayerShapeCylinder::SetRadius

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 119 · prototype

```
void UStereoLayerShapeCylinder::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323514)

<a id="sym-1289677"></a>

## UStereoLayerShapeCylinder::SetOverlayArc

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 121 · prototype

```
void UStereoLayerShapeCylinder::SetOverlayArc(float InOverlayArc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323515)

<a id="sym-1289678"></a>

## UStereoLayerShapeCylinder::SetHeight

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 123 · prototype

```
void UStereoLayerShapeCylinder::SetHeight(int InHeight)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323516)

<a id="sym-1289679"></a>

## UStereoLayerShapeCylinder::ApplyShape

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 125 · prototype

```
void UStereoLayerShapeCylinder::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323520)

<a id="sym-1289680"></a>

## UStereoLayerShapeCylinder::DrawShapeVisualization

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 127 · prototype

```
void UStereoLayerShapeCylinder::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323527)

<a id="sym-1289681"></a>

## UStereoLayerShapeCubemap::ApplyShape

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 136 · prototype

```
void UStereoLayerShapeCubemap::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323521)

<a id="sym-1289682"></a>

## FEquirectProps::FEquirectProps

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 176 · function

```
FEquirectProps::FEquirectProps()
```

AST · строки 176–184

```
177 Инициализирует — : LeftUVRect(FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))) , RightUVRect(FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))) , LeftScale(FVector2D(1.0f, 1.0f)) , RightScale(FVector2D(1.0f, 1.0f)) , LeftBias(FVector2D(0.0f, 0.0f)) , RightBias(FVector2D(0.0f, 0.0f)) , Radius(0.0f)
184 Пустое тело функции.
```

<a id="sym-1289683"></a>

## FEquirectProps::FEquirectProps

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 186 · function

```
FEquirectProps::FEquirectProps(FBox2D InLeftUVRect,FBox2D InRightUVRect,FVector2D InLeftScale,FVector2D InRightScale,FVector2D InLeftBias,FVector2D InRightBias,float Radius)
```

AST · строки 186–194

```
187 Инициализирует — : LeftUVRect(InLeftUVRect) , RightUVRect(InRightUVRect) , LeftScale(InLeftScale) , RightScale(InRightScale) , LeftBias(InLeftBias) , RightBias(InRightBias) , Radius(Radius)
194 Пустое тело функции.
```

<a id="sym-1289684"></a>

## FEquirectProps::operator ==

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 202 · prototype

```
bool FEquirectProps::operator ==(const FEquirectProps & Other) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323530)

Комментарий исходника

```
Compares two FEquirectProps for equality.

@param Other The other FEquirectProps to compare with.
@return true if the are equal, false otherwise.
```

<a id="sym-1289685"></a>

## FEquirectProps::operator ==

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 210 · prototype

```
bool FEquirectProps::operator ==(const class UStereoLayerShapeEquirect & Other) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323529)

Комментарий исходника

```
Compares FEquirectProps with an UStereoLayerShapeEquirect

@param Other The UStereoLayerShapeEquirect to compare with.
@return true if the are equal, false otherwise.
```

<a id="sym-1289686"></a>

## UStereoLayerShapeEquirect::UStereoLayerShapeEquirect

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 219 · function

```
UStereoLayerShapeEquirect::UStereoLayerShapeEquirect()
```

AST · строки 219–227

```
220 Инициализирует — : LeftUVRect(FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))) , RightUVRect(FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))) , LeftScale(FVector2D(1.0f, 1.0f)) , RightScale(FVector2D(1.0f, 1.0f)) , LeftBias(FVector2D(0.0f, 0.0f)) , RightBias(FVector2D(0.0f, 0.0f)) , Radius(0.0)
227 Пустое тело функции.
```

<a id="sym-1289687"></a>

## UStereoLayerShapeEquirect::SetEquirectProps

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 266 · prototype

```
void UStereoLayerShapeEquirect::SetEquirectProps(FEquirectProps InScaleBiases)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323512)

Комментарий исходника

```
Set Equirect layer properties: UVRect, Scale, and Bias
@param	LeftScale: Scale for left eye
@param	LeftBias: Bias for left eye
@param	RightScale: Scale for right eye
@param	RightBias: Bias for right eye
@param	Radius: Sphere radius
```

<a id="sym-1289688"></a>

## UStereoLayerShapeEquirect::ApplyShape

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 268 · prototype

```
void UStereoLayerShapeEquirect::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323522)

<a id="sym-1289689"></a>

## UStereoLayerShapeEquirect::DrawShapeVisualization

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 270 · prototype

```
void UStereoLayerShapeEquirect::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323528)

<a id="sym-1289690"></a>

## UStereoLayerComponent::EndPlay

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 286 · prototype

```
void UStereoLayerComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323503)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1289691"></a>

## UStereoLayerComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 287 · prototype

```
void UStereoLayerComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323504)

<a id="sym-1289692"></a>

## UStereoLayerComponent::PostLoad

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 288 · prototype

```
void UStereoLayerComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323505)

<a id="sym-1289693"></a>

## UStereoLayerComponent::TickComponent

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 292 · prototype

```
void UStereoLayerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323506)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1289694"></a>

## UStereoLayerComponent::SetTexture

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 302 · prototype

```
void UStereoLayerComponent::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323507)

Комментарий исходника

```
Change the texture displayed on the stereo layer. 

If stereoscopic layer textures are supported on the platform and LeftTexture is set, this property controls the texture for the right eye.
@param	InTexture: new Texture2D
```

<a id="sym-1289695"></a>

## UStereoLayerComponent::SetLeftTexture

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 309 · prototype

```
void UStereoLayerComponent::SetLeftTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323508)

Комментарий исходника

```
Change the texture displayed on the stereo layer for left eye, if stereoscopic layer textures are supported on the platform.
@param	InTexture: new Texture2D
```

<a id="sym-1289696"></a>

## UStereoLayerComponent::GetTexture

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 313 · function

```
UTexture * UStereoLayerComponent::GetTexture() const
```

AST · строки 313–313

```
313 Возвращает Texture
```

<a id="sym-1289697"></a>

## UStereoLayerComponent::GetLeftTexture

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 317 · function

```
UTexture * UStereoLayerComponent::GetLeftTexture() const
```

AST · строки 317–317

```
317 Возвращает LeftTexture
```

<a id="sym-1289698"></a>

## UStereoLayerComponent::SetQuadSize

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 324 · prototype

```
void UStereoLayerComponent::SetQuadSize(FVector2D InQuadSize)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323509)

Комментарий исходника

```
Change the quad size. This is the unscaled height and width, before component scale is applied.
@param	InQuadSize: new quad size.
```

<a id="sym-1289699"></a>

## UStereoLayerComponent::GetQuadSize

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 328 · function

```
FVector2D UStereoLayerComponent::GetQuadSize() const
```

AST · строки 328–328

```
328 Возвращает QuadSize
```

<a id="sym-1289700"></a>

## UStereoLayerComponent::SetUVRect

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 335 · prototype

```
void UStereoLayerComponent::SetUVRect(FBox2D InUVRect)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323510)

Комментарий исходника

```
Change the UV coordinates mapped to the quad face
@param	InUVRect: Min and Max UV coordinates
```

<a id="sym-1289701"></a>

## UStereoLayerComponent::GetUVRect

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 339 · function

```
FBox2D UStereoLayerComponent::GetUVRect() const
```

AST · строки 339–339

```
339 Возвращает UVRect
```

<a id="sym-1289702"></a>

## UStereoLayerComponent::SetEquirectProps

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 350 · prototype

```
void UStereoLayerComponent::SetEquirectProps(FEquirectProps InEquirectProps)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323511)

Комментарий исходника

```
Set Equirect layer properties: UVRect, Scale, Bias and Radius.
@param	LeftScale: Scale for left eye
@param	LeftBias: Bias for left eye
@param	RightScale: Scale for right eye
@param	RightBias: Bias for right eye
@param	Radius: sphere radius
```

<a id="sym-1289703"></a>

## UStereoLayerComponent::SetPriority

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 357 · prototype

```
void UStereoLayerComponent::SetPriority(int32 InPriority)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323513)

Комментарий исходника

```
Change the layer's render priority, higher priorities render on top of lower priorities
@param	InPriority: Priority value
```

<a id="sym-1289704"></a>

## UStereoLayerComponent::GetPriority

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 361 · function

```
int32 UStereoLayerComponent::GetPriority() const
```

AST · строки 361–361

```
361 Возвращает Priority
```

<a id="sym-1289705"></a>

## UStereoLayerComponent::MarkTextureForUpdate

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 365 · prototype

```
void UStereoLayerComponent::MarkTextureForUpdate()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323517)

Комментарий исходника

```
Manually mark the stereo layer texture for updating
```

<a id="sym-1289706"></a>

## UStereoLayerComponent::MarkStereoLayerDirty

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 379 · prototype

```
void UStereoLayerComponent::MarkStereoLayerDirty()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323518)

<a id="sym-1289707"></a>

## UStereoLayerComponent::GetStereoLayerType

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 381 · function

```
EStereoLayerType UStereoLayerComponent::GetStereoLayerType() const
```

AST · строки 381–381

```
381 Возвращает StereoLayerType
```

<a id="sym-1289708"></a>

## UStereoLayerComponent::LayerRequiresTexture

Source/Runtime/Engine/Classes/Components/StereoLayerComponent.h, строка 426 · function

```
bool UStereoLayerComponent::LayerRequiresTexture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 426–426

```
426 Возвращает true
```

<a id="sym-1289709"></a>

## UTextRenderComponent::SetText

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 104 · prototype

```
void UTextRenderComponent::SetText(const FText & Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323609)

Комментарий исходника

```
Change the text value and signal the primitives to be rebuilt
```

<a id="sym-1289710"></a>

## UTextRenderComponent::K2_SetText

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 108 · prototype

```
void UTextRenderComponent::K2_SetText(const FText & Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323610)

Комментарий исходника

```
Change the text value and signal the primitives to be rebuilt
```

<a id="sym-1289711"></a>

## UTextRenderComponent::SetTextMaterial

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 112 · prototype

```
void UTextRenderComponent::SetTextMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323611)

Комментарий исходника

```
Change the text material and signal the primitives to be rebuilt
```

<a id="sym-1289712"></a>

## UTextRenderComponent::SetFont

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 116 · prototype

```
void UTextRenderComponent::SetFont(UFont * Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323612)

Комментарий исходника

```
Change the font and signal the primitives to be rebuilt
```

<a id="sym-1289713"></a>

## UTextRenderComponent::SetHorizontalAlignment

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 120 · prototype

```
void UTextRenderComponent::SetHorizontalAlignment(EHorizTextAligment Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323613)

Комментарий исходника

```
Change the horizontal alignment and signal the primitives to be rebuilt
```

<a id="sym-1289714"></a>

## UTextRenderComponent::SetVerticalAlignment

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 124 · prototype

```
void UTextRenderComponent::SetVerticalAlignment(EVerticalTextAligment Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323614)

Комментарий исходника

```
Change the vertical alignment and signal the primitives to be rebuilt
```

<a id="sym-1289715"></a>

## UTextRenderComponent::SetTextRenderColor

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 128 · prototype

```
void UTextRenderComponent::SetTextRenderColor(FColor Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323615)

Комментарий исходника

```
Change the text render color and signal the primitives to be rebuilt
```

<a id="sym-1289716"></a>

## UTextRenderComponent::SetXScale

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 132 · prototype

```
void UTextRenderComponent::SetXScale(float Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323616)

Комментарий исходника

```
Change the text X scale and signal the primitives to be rebuilt
```

<a id="sym-1289717"></a>

## UTextRenderComponent::SetYScale

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 136 · prototype

```
void UTextRenderComponent::SetYScale(float Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323617)

Комментарий исходника

```
Change the text Y scale and signal the primitives to be rebuilt
```

<a id="sym-1289718"></a>

## UTextRenderComponent::SetHorizSpacingAdjust

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 140 · prototype

```
void UTextRenderComponent::SetHorizSpacingAdjust(float Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323618)

Комментарий исходника

```
Change the text horizontal spacing adjustment and signal the primitives to be rebuilt
```

<a id="sym-1289719"></a>

## UTextRenderComponent::SetVertSpacingAdjust

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 144 · prototype

```
void UTextRenderComponent::SetVertSpacingAdjust(float Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323619)

Комментарий исходника

```
Change the text vertical spacing adjustment and signal the primitives to be rebuilt
```

<a id="sym-1289720"></a>

## UTextRenderComponent::SetWorldSize

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 148 · prototype

```
void UTextRenderComponent::SetWorldSize(float Value)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323620)

Комментарий исходника

```
Change the world size of the text and signal the primitives to be rebuilt
```

<a id="sym-1289721"></a>

## UTextRenderComponent::GetTextLocalSize

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 152 · prototype

```
FVector UTextRenderComponent::GetTextLocalSize() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323621)

Комментарий исходника

```
Get local size of text
```

<a id="sym-1289722"></a>

## UTextRenderComponent::GetTextWorldSize

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 156 · prototype

```
FVector UTextRenderComponent::GetTextWorldSize() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323622)

Комментарий исходника

```
Get world space size of text
```

<a id="sym-1289723"></a>

## UTextRenderComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 161 · prototype

```
FPrimitiveSceneProxy * UTextRenderComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323598)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1289724"></a>

## UTextRenderComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 162 · prototype

```
void UTextRenderComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323599)

<a id="sym-1289725"></a>

## UTextRenderComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 163 · prototype

```
int32 UTextRenderComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323600)

<a id="sym-1289726"></a>

## UTextRenderComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 164 · prototype

```
UMaterialInterface * UTextRenderComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323603)

<a id="sym-1289727"></a>

## UTextRenderComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 165 · prototype

```
bool UTextRenderComponent::ShouldRecreateProxyOnUpdateTransform() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323604)

<a id="sym-1289728"></a>

## UTextRenderComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 166 · prototype

```
void UTextRenderComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323602)

<a id="sym-1289729"></a>

## UTextRenderComponent::GetRenderMatrix

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 167 · prototype

```
FMatrix UTextRenderComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323608)

<a id="sym-1289730"></a>

## UTextRenderComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 172 · prototype

```
bool UTextRenderComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323601)

<a id="sym-1289731"></a>

## UTextRenderComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 174 · prototype

```
FBoxSphereBounds UTextRenderComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323605)

<a id="sym-1289732"></a>

## UTextRenderComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 176 · prototype

```
void UTextRenderComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323606)

Комментарий исходника

```
Note: this is required because GetRenderMatrix is overridden, and therefore the updated world-space bounds must be based on that (not the component transform)
```

<a id="sym-1289733"></a>

## UTextRenderComponent::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 180 · prototype

```
bool UTextRenderComponent::RequiresGameThreadEndOfFrameUpdates() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323607)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289734"></a>

## UTextRenderComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 181 · prototype

```
void UTextRenderComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323625)

<a id="sym-1289735"></a>

## UTextRenderComponent::PostLoad

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 185 · prototype

```
void UTextRenderComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323623)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1289736"></a>

## UTextRenderComponent::InitializeMIDCache

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 188 · prototype

```
void UTextRenderComponent::InitializeMIDCache()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323626)

<a id="sym-1289737"></a>

## UTextRenderComponent::ShutdownMIDCache

Source/Runtime/Engine/Classes/Components/TextRenderComponent.h, строка 189 · prototype

```
void UTextRenderComponent::ShutdownMIDCache()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323627)

<a id="sym-1289738"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnTimelineEvent)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1289739"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnTimelineFloat,float,Output)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineFloat,float,Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1289740"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 19 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnTimelineVector,FVector,Output)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineVector,FVector,Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1289741"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnTimelineLinearColor,FLinearColor,Output)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineLinearColor,FLinearColor,Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1289742"></a>

## DECLARE_DELEGATE

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 24 · prototype

```
DECLARE_DELEGATE(FOnTimelineEventStatic)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineEventStatic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1289743"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTimelineFloatStatic,float)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineFloatStatic,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1289744"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 28 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTimelineVectorStatic,FVector)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineVectorStatic,FVector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1289745"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTimelineLinearColorStatic,FLinearColor)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimelineLinearColorStatic,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1289746"></a>

## FTimelineEventEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 55 · prototype

```
FTimelineEventEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289747"></a>

## FTimelineEventEntry::FTimelineEventEntry

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 66 · function

```
FTimelineEventEntry::FTimelineEventEntry()
```

AST · строки 66–69

```
67 Инициализирует — : Time(0)
68 Пустое тело функции.
```

<a id="sym-1289748"></a>

## FTimelineVectorTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 77 · prototype

```
FTimelineVectorTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289749"></a>

## FTimelineVectorTrack::FTimelineVectorTrack

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 101 · function

```
FTimelineVectorTrack::FTimelineVectorTrack()
```

AST · строки 101–106

```
102 Инициализирует — : VectorCurve(NULL) , VectorPropertyName(NAME_None) , VectorProperty(NULL)
105 Пустое тело функции.
```

<a id="sym-1289750"></a>

## FTimelineFloatTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 114 · prototype

```
FTimelineFloatTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289751"></a>

## FTimelineFloatTrack::FTimelineFloatTrack

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 138 · function

```
FTimelineFloatTrack::FTimelineFloatTrack()
```

AST · строки 138–143

```
139 Инициализирует — : FloatCurve(NULL) , FloatPropertyName(NAME_None) , FloatProperty(NULL)
142 Пустое тело функции.
```

<a id="sym-1289752"></a>

## FTimelineLinearColorTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 152 · prototype

```
FTimelineLinearColorTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289753"></a>

## FTimelineLinearColorTrack::FTimelineLinearColorTrack

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 176 · function

```
FTimelineLinearColorTrack::FTimelineLinearColorTrack()
```

AST · строки 176–181

```
177 Инициализирует — : LinearColorCurve(NULL) , LinearColorPropertyName(NAME_None) , LinearColorProperty(NULL)
180 Пустое тело функции.
```

<a id="sym-1289754"></a>

## FTimeline::FTimeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 274 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTimeline::FTimeline()
```

AST · строки 274–286

```
275 Инициализирует — : LengthMode( TL_LastKeyFrame ) , bLooping( false ) , bReversePlayback( false ) , bPlaying_DEPRECATED ( false ) , PlayingStateTracker( 2 ) , Length( 5.f ) , PlayRate( 1.f ) , Position( 0.0f ) , PropertySetObject(nullptr) , DirectionProperty(nullptr)
285 Пустое тело функции.
```

<a id="sym-1289755"></a>

## FTimeline::~FTimeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 289 · prototype

```
FTimeline::~FTimeline()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289756"></a>

## FTimeline::FTimeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 290 · prototype

```
FTimeline::FTimeline(const FTimeline &)
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289757"></a>

## FTimeline::FTimeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 291 · prototype

```
FTimeline::FTimeline(FTimeline &&)
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289758"></a>

## FTimeline::operator =

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 292 · prototype

```
FTimeline & FTimeline::operator =(const FTimeline &)
```

Явное объявление · строки 292–292

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1289759"></a>

## FTimeline::operator =

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 293 · prototype

```
FTimeline & FTimeline::operator =(FTimeline &&)
```

Явное объявление · строки 293–293

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1289760"></a>

## FTimeline::GetTimelineDirectionEnum

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 298 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UEnum * FTimeline::GetTimelineDirectionEnum()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358082)

Комментарий исходника

```
Helper function to get to the timeline direction enum
```

<a id="sym-1289761"></a>

## FTimeline::Play

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 301 · prototype

```
void FTimeline::Play()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358083)

Комментарий исходника

```
Start playback of timeline
```

<a id="sym-1289762"></a>

## FTimeline::PlayFromStart

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 304 · prototype

```
void FTimeline::PlayFromStart()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358084)

Комментарий исходника

```
Start playback of timeline from the start
```

<a id="sym-1289763"></a>

## FTimeline::Reverse

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 307 · prototype

```
void FTimeline::Reverse()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358085)

Комментарий исходника

```
Start playback of timeline in reverse
```

<a id="sym-1289764"></a>

## FTimeline::ReverseFromEnd

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 310 · prototype

```
void FTimeline::ReverseFromEnd()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358086)

Комментарий исходника

```
Start playback of timeline in reverse from the end
```

<a id="sym-1289765"></a>

## FTimeline::Stop

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 313 · prototype

```
void FTimeline::Stop()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358087)

Комментарий исходника

```
Stop playback of timeline
```

<a id="sym-1289766"></a>

## FTimeline::IsPlaying

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 316 · prototype

```
bool FTimeline::IsPlaying() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358088)

Комментарий исходника

```
Get whether this timeline is playing or not.
```

<a id="sym-1289767"></a>

## FTimeline::IsReversing

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 319 · prototype

```
bool FTimeline::IsReversing() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358103)

Комментарий исходника

```
Get whether we are reversing or not
```

<a id="sym-1289768"></a>

## FTimeline::SetPlaybackPosition

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 322 · prototype

```
void FTimeline::SetPlaybackPosition(float NewPosition,bool bFireEvents,bool bFireUpdate=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358099)

Комментарий исходника

```
Jump to a position in the timeline. If bFireEvents is true, event functions will fire, otherwise will not.
```

<a id="sym-1289769"></a>

## FTimeline::GetPlaybackPosition

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 325 · prototype

```
float FTimeline::GetPlaybackPosition() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358100)

Комментарий исходника

```
Get the current playback position of the Timeline
```

<a id="sym-1289770"></a>

## FTimeline::SetLooping

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 328 · prototype

```
void FTimeline::SetLooping(bool bNewLooping)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358101)

Комментарий исходника

```
true means we whould loop, false means we should not.
```

<a id="sym-1289771"></a>

## FTimeline::IsLooping

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 331 · prototype

```
bool FTimeline::IsLooping() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358102)

Комментарий исходника

```
Get whether we are looping or not
```

<a id="sym-1289772"></a>

## FTimeline::SetPlayRate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 334 · prototype

```
void FTimeline::SetPlayRate(float NewRate)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358104)

Комментарий исходника

```
Sets the new play rate for this timeline
```

<a id="sym-1289773"></a>

## FTimeline::GetPlayRate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 337 · prototype

```
float FTimeline::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358105)

Комментарий исходника

```
Get the current play rate for this timeline
```

<a id="sym-1289774"></a>

## FTimeline::SetNewTime

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 340 · prototype

```
void FTimeline::SetNewTime(float NewTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358107)

Комментарий исходника

```
Set the new playback position time to use
```

<a id="sym-1289775"></a>

## FTimeline::GetTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 343 · prototype

```
float FTimeline::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358108)

Комментарий исходника

```
Get length of the timeline
```

<a id="sym-1289776"></a>

## FTimeline::GetScaledTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 346 · prototype

```
float FTimeline::GetScaledTimelineLength() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358109)

Комментарий исходника

```
Get length of the timeline divided by the play rate
```

<a id="sym-1289777"></a>

## FTimeline::SetTimelineLengthMode

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 349 · prototype

```
void FTimeline::SetTimelineLengthMode(ETimelineLengthMode NewMode)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358110)

Комментарий исходника

```
Sets the timeline length mode
```

<a id="sym-1289778"></a>

## FTimeline::SetTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 352 · prototype

```
void FTimeline::SetTimelineLength(float NewLength)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358111)

Комментарий исходника

```
Set the length of the timeline
```

<a id="sym-1289779"></a>

## FTimeline::SetFloatCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 355 · prototype

```
void FTimeline::SetFloatCurve(UCurveFloat * NewFloatCurve,FName FloatTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358096)

Комментарий исходника

```
Update a certain float track's curve
```

<a id="sym-1289780"></a>

## FTimeline::SetVectorCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 358 · prototype

```
void FTimeline::SetVectorCurve(UCurveVector * NewVectorCurve,FName VectorTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358097)

Комментарий исходника

```
Update a certain vector track's curve
```

<a id="sym-1289781"></a>

## FTimeline::SetLinearColorCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 361 · prototype

```
void FTimeline::SetLinearColorCurve(UCurveLinearColor * NewLinearColorCurve,FName LinearColorTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358098)

Комментарий исходника

```
Update a certain linear color track's curve
```

<a id="sym-1289782"></a>

## FTimeline::SetPropertySetObject

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 364 · prototype

```
void FTimeline::SetPropertySetObject(UObject * NewPropertySetObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358112)

Комментарий исходника

```
Optionally provide an object to automatically update properties on
```

<a id="sym-1289783"></a>

## FTimeline::SetTimelinePostUpdateFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 367 · prototype

```
void FTimeline::SetTimelinePostUpdateFunc(FOnTimelineEvent NewTimelinePostUpdateFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358113)

Комментарий исходника

```
Set the delegate to call after each timeline tick
```

<a id="sym-1289784"></a>

## FTimeline::SetTimelineFinishedFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 370 · prototype

```
void FTimeline::SetTimelineFinishedFunc(FOnTimelineEvent NewTimelineFinishedFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358114)

Комментарий исходника

```
Set the delegate to call when timeline is finished
```

<a id="sym-1289785"></a>

## FTimeline::SetTimelineFinishedFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 373 · prototype

```
void FTimeline::SetTimelineFinishedFunc(FOnTimelineEventStatic NewTimelineFinishedFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358115)

Комментарий исходника

```
Set the static delegate to call when timeline is finished
```

<a id="sym-1289786"></a>

## FTimeline::AddEvent

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 376 · prototype

```
void FTimeline::AddEvent(float Time,FOnTimelineEvent EventFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358089)

Комментарий исходника

```
Add a callback event to the timeline
```

<a id="sym-1289787"></a>

## FTimeline::AddInterpVector

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 379 · prototype

```
void FTimeline::AddInterpVector(UCurveVector * VectorCurve,FOnTimelineVector InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358090)

Комментарий исходника

```
Add a vector interpolation to the timeline
```

<a id="sym-1289788"></a>

## FTimeline::AddInterpVector

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 382 · prototype

```
void FTimeline::AddInterpVector(UCurveVector * VectorCurve,FOnTimelineVectorStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358091)

Комментарий исходника

```
Add a vector interpolation to the timeline. Use a non-serializeable delegate.
```

<a id="sym-1289789"></a>

## FTimeline::AddInterpFloat

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 385 · prototype

```
void FTimeline::AddInterpFloat(UCurveFloat * FloatCurve,FOnTimelineFloat InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358092)

Комментарий исходника

```
Add a float interpolation to the timeline
```

<a id="sym-1289790"></a>

## FTimeline::AddInterpFloat

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 388 · prototype

```
void FTimeline::AddInterpFloat(UCurveFloat * FloatCurve,FOnTimelineFloatStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358093)

Комментарий исходника

```
Add a float interpolation to the timeline. Use a non-serializeable delegate.
```

<a id="sym-1289791"></a>

## FTimeline::AddInterpLinearColor

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 391 · prototype

```
void FTimeline::AddInterpLinearColor(UCurveLinearColor * LinearColorCurve,FOnTimelineLinearColor InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358094)

Комментарий исходника

```
Add a linear color interpolation to the timeline
```

<a id="sym-1289792"></a>

## FTimeline::AddInterpLinearColor

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 394 · prototype

```
void FTimeline::AddInterpLinearColor(UCurveLinearColor * LinearColorCurve,FOnTimelineLinearColorStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358095)

Комментарий исходника

```
Add a linear color interpolation to the timeline. Use a non-serializeable delegate.
```

<a id="sym-1289793"></a>

## FTimeline::TickTimeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 398 · prototype

```
void FTimeline::TickTimeline(float DeltaTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358106)

Комментарий исходника

```
Advance the timeline, if playing, firing delegates
```

<a id="sym-1289794"></a>

## FTimeline::SetDirectionPropertyName

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 401 · prototype

```
void FTimeline::SetDirectionPropertyName(FName InDirectionPropertyName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358116)

Комментарий исходника

```
Set the delegate to call when timeline is finished
```

<a id="sym-1289795"></a>

## FTimeline::GetAllCurves

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 404 · prototype

```
void FTimeline::GetAllCurves(TSet<class UCurveBase * > & InOutCurves) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358119)

Комментарий исходника

```
Get all curves used by the Timeline
```

<a id="sym-1289796"></a>

## FTimeline::Serialize

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 406 · prototype

```
bool FTimeline::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358120)

<a id="sym-1289797"></a>

## FTimeline::PostSerialize

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 407 · prototype

```
void FTimeline::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358121)

<a id="sym-1289798"></a>

## FTimeline::GetLastKeyframeTime

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 411 · prototype

```
float FTimeline::GetLastKeyframeTime() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358117)

Комментарий исходника

```
Returns the time value of the last keyframe in any of the timeline's curves
```

<a id="sym-1289799"></a>

## FTimeline::ChangeMarkPlayingState

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 418 · prototype

```
void FTimeline::ChangeMarkPlayingState(const bool bIsPlaying)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358118)

Комментарий исходника

```
Mark the playing state as the given value

@param bIsPlaying	True if the timeline should be playing, false if it should be stopped.
```

<a id="sym-1289800"></a>

## UTimelineComponent::Play

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 455 · prototype

```
void UTimelineComponent::Play()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358127)

Комментарий исходника

```
Start playback of timeline
```

<a id="sym-1289801"></a>

## UTimelineComponent::PlayFromStart

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 459 · prototype

```
void UTimelineComponent::PlayFromStart()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358128)

Комментарий исходника

```
Start playback of timeline from the start
```

<a id="sym-1289802"></a>

## UTimelineComponent::Reverse

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 463 · prototype

```
void UTimelineComponent::Reverse()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358129)

Комментарий исходника

```
Start playback of timeline in reverse
```

<a id="sym-1289803"></a>

## UTimelineComponent::ReverseFromEnd

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 467 · prototype

```
void UTimelineComponent::ReverseFromEnd()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358130)

Комментарий исходника

```
Start playback of timeline in reverse from the end
```

<a id="sym-1289804"></a>

## UTimelineComponent::Stop

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 471 · prototype

```
void UTimelineComponent::Stop()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358131)

Комментарий исходника

```
Stop playback of timeline
```

<a id="sym-1289805"></a>

## UTimelineComponent::IsPlaying

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 475 · prototype

```
bool UTimelineComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358132)

Комментарий исходника

```
Get whether this timeline is playing or not.
```

<a id="sym-1289806"></a>

## UTimelineComponent::IsReversing

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 479 · prototype

```
bool UTimelineComponent::IsReversing() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358144)

Комментарий исходника

```
Get whether we are reversing or not
```

<a id="sym-1289807"></a>

## UTimelineComponent::SetPlaybackPosition

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 486 · prototype

```
void UTimelineComponent::SetPlaybackPosition(float NewPosition,bool bFireEvents,bool bFireUpdate=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358140)

Комментарий исходника

```
Jump to a position in the timeline. 
@param bFireEvents If true, event functions that are between current position and new playback position will fire. 
@param bFireUpdate If true, the update output exec will fire after setting the new playback position.
```

<a id="sym-1289808"></a>

## UTimelineComponent::GetPlaybackPosition

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 490 · prototype

```
float UTimelineComponent::GetPlaybackPosition() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358141)

Комментарий исходника

```
Get the current playback position of the Timeline
```

<a id="sym-1289809"></a>

## UTimelineComponent::SetLooping

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 494 · prototype

```
void UTimelineComponent::SetLooping(bool bNewLooping)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358142)

Комментарий исходника

```
true means we would loop, false means we should not.
```

<a id="sym-1289810"></a>

## UTimelineComponent::IsLooping

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 498 · prototype

```
bool UTimelineComponent::IsLooping() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358143)

Комментарий исходника

```
Get whether we are looping or not
```

<a id="sym-1289811"></a>

## UTimelineComponent::SetPlayRate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 502 · prototype

```
void UTimelineComponent::SetPlayRate(float NewRate)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358145)

Комментарий исходника

```
Sets the new play rate for this timeline
```

<a id="sym-1289812"></a>

## UTimelineComponent::GetPlayRate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 506 · prototype

```
float UTimelineComponent::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358146)

Комментарий исходника

```
Get the current play rate for this timeline
```

<a id="sym-1289813"></a>

## UTimelineComponent::SetNewTime

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 510 · prototype

```
void UTimelineComponent::SetNewTime(float NewTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358147)

Комментарий исходника

```
Set the new playback position time to use
```

<a id="sym-1289814"></a>

## UTimelineComponent::GetTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 514 · prototype

```
float UTimelineComponent::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358148)

Комментарий исходника

```
Get length of the timeline
```

<a id="sym-1289815"></a>

## UTimelineComponent::GetScaledTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 518 · prototype

```
float UTimelineComponent::GetScaledTimelineLength() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358149)

Комментарий исходника

```
Get length of the timeline divided by the play rate
```

<a id="sym-1289816"></a>

## UTimelineComponent::SetTimelineLength

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 522 · prototype

```
void UTimelineComponent::SetTimelineLength(float NewLength)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358150)

Комментарий исходника

```
Set length of the timeline
```

<a id="sym-1289817"></a>

## UTimelineComponent::SetTimelineLengthMode

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 526 · prototype

```
void UTimelineComponent::SetTimelineLengthMode(ETimelineLengthMode NewLengthMode)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358151)

Комментарий исходника

```
Sets the length mode of the timeline
```

<a id="sym-1289818"></a>

## UTimelineComponent::SetIgnoreTimeDilation

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 530 · prototype

```
void UTimelineComponent::SetIgnoreTimeDilation(bool bNewIgnoreTimeDilation)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358152)

Комментарий исходника

```
Set whether to ignore time dilation.
```

<a id="sym-1289819"></a>

## UTimelineComponent::GetIgnoreTimeDilation

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 534 · prototype

```
bool UTimelineComponent::GetIgnoreTimeDilation() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358153)

Комментарий исходника

```
Get whether to ignore time dilation.
```

<a id="sym-1289820"></a>

## UTimelineComponent::SetFloatCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 538 · prototype

```
void UTimelineComponent::SetFloatCurve(UCurveFloat * NewFloatCurve,FName FloatTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358154)

Комментарий исходника

```
Update a certain float track's curve
```

<a id="sym-1289821"></a>

## UTimelineComponent::SetVectorCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 542 · prototype

```
void UTimelineComponent::SetVectorCurve(UCurveVector * NewVectorCurve,FName VectorTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358155)

Комментарий исходника

```
Update a certain vector track's curve
```

<a id="sym-1289822"></a>

## UTimelineComponent::SetLinearColorCurve

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 546 · prototype

```
void UTimelineComponent::SetLinearColorCurve(UCurveLinearColor * NewLinearColorCurve,FName LinearColorTrackName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358156)

Комментарий исходника

```
Update a certain linear color track's curve
```

<a id="sym-1289823"></a>

## UTimelineComponent::OnRep_Timeline

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 549 · prototype

```
void UTimelineComponent::OnRep_Timeline(FTimeline & OldTimeline)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358167)

<a id="sym-1289824"></a>

## UTimelineComponent::TickComponent

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 552 · prototype

```
void UTimelineComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358123)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-1289825"></a>

## UTimelineComponent::Activate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 553 · prototype

```
void UTimelineComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358125)

<a id="sym-1289826"></a>

## UTimelineComponent::Deactivate

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 554 · prototype

```
void UTimelineComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358126)

<a id="sym-1289827"></a>

## UTimelineComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 555 · prototype

```
bool UTimelineComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358124)

<a id="sym-1289828"></a>

## UTimelineComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 559 · prototype

```
bool UTimelineComponent::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358170)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1289829"></a>

## UTimelineComponent::GetTimelineEventSignature

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 563 · prototype

```
UFunction * UTimelineComponent::GetTimelineEventSignature()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358162)

Комментарий исходника

```
Get the signature function for Timeline event functions
```

<a id="sym-1289830"></a>

## UTimelineComponent::GetTimelineFloatSignature

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 565 · prototype

```
UFunction * UTimelineComponent::GetTimelineFloatSignature()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358163)

Комментарий исходника

```
Get the signature function for Timeline float functions
```

<a id="sym-1289831"></a>

## UTimelineComponent::GetTimelineVectorSignature

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 567 · prototype

```
UFunction * UTimelineComponent::GetTimelineVectorSignature()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358164)

Комментарий исходника

```
Get the signature function for Timeline vector functions
```

<a id="sym-1289832"></a>

## UTimelineComponent::GetTimelineLinearColorSignature

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 569 · prototype

```
UFunction * UTimelineComponent::GetTimelineLinearColorSignature()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358165)

Комментарий исходника

```
Get the signature function for Timeline linear color functions
```

<a id="sym-1289833"></a>

## UTimelineComponent::GetTimelineSignatureForFunction

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 572 · prototype

```
ETimelineSigType UTimelineComponent::GetTimelineSignatureForFunction(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358161)

Комментарий исходника

```
Get the signature type for a specified function
```

<a id="sym-1289834"></a>

## UTimelineComponent::AddEvent

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 576 · prototype

```
void UTimelineComponent::AddEvent(float Time,FOnTimelineEvent EventFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358133)

Комментарий исходника

```
Add a callback event to the timeline
```

<a id="sym-1289835"></a>

## UTimelineComponent::AddInterpVector

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 580 · prototype

```
void UTimelineComponent::AddInterpVector(UCurveVector * VectorCurve,FOnTimelineVector InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358134)

Комментарий исходника

```
Add a vector interpolation to the timeline
```

<a id="sym-1289836"></a>

## UTimelineComponent::AddInterpVector

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 581 · prototype

```
void UTimelineComponent::AddInterpVector(UCurveVector * VectorCurve,FOnTimelineVectorStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358135)

<a id="sym-1289837"></a>

## UTimelineComponent::AddInterpFloat

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 585 · prototype

```
void UTimelineComponent::AddInterpFloat(UCurveFloat * FloatCurve,FOnTimelineFloat InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358136)

Комментарий исходника

```
Add a float interpolation to the timeline
```

<a id="sym-1289838"></a>

## UTimelineComponent::AddInterpFloat

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 586 · prototype

```
void UTimelineComponent::AddInterpFloat(UCurveFloat * FloatCurve,FOnTimelineFloatStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358137)

<a id="sym-1289839"></a>

## UTimelineComponent::AddInterpLinearColor

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 590 · prototype

```
void UTimelineComponent::AddInterpLinearColor(UCurveLinearColor * LinearColorCurve,FOnTimelineLinearColor InterpFunc,FName PropertyName=NAME_None,FName TrackName=NAME_None)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358138)

Комментарий исходника

```
Add a linear color interpolation to the timeline
```

<a id="sym-1289840"></a>

## UTimelineComponent::AddInterpLinearColor

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 591 · prototype

```
void UTimelineComponent::AddInterpLinearColor(UCurveLinearColor * LinearColorCurve,FOnTimelineLinearColorStatic InterpFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358139)

<a id="sym-1289841"></a>

## UTimelineComponent::SetPropertySetObject

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 594 · prototype

```
void UTimelineComponent::SetPropertySetObject(UObject * NewPropertySetObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358157)

Комментарий исходника

```
Optionally provide an object to automatically update properties on
```

<a id="sym-1289842"></a>

## UTimelineComponent::SetTimelinePostUpdateFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 598 · prototype

```
void UTimelineComponent::SetTimelinePostUpdateFunc(FOnTimelineEvent NewTimelinePostUpdateFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358158)

Комментарий исходника

```
Set the delegate to call after each timeline tick
```

<a id="sym-1289843"></a>

## UTimelineComponent::SetTimelineFinishedFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 602 · prototype

```
void UTimelineComponent::SetTimelineFinishedFunc(FOnTimelineEvent NewTimelineFinishedFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358159)

Комментарий исходника

```
Set the delegate to call when timeline is finished
```

<a id="sym-1289844"></a>

## UTimelineComponent::SetTimelineFinishedFunc

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 604 · prototype

```
void UTimelineComponent::SetTimelineFinishedFunc(FOnTimelineEventStatic NewTimelineFinishedFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358160)

Комментарий исходника

```
Set the static delegate to call when timeline is finished
```

<a id="sym-1289845"></a>

## UTimelineComponent::SetDirectionPropertyName

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 607 · prototype

```
void UTimelineComponent::SetDirectionPropertyName(FName DirectionPropertyName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358166)

Комментарий исходника

```
Set the delegate to call when timeline is finished
```

<a id="sym-1289846"></a>

## UTimelineComponent::GetAllCurves

Source/Runtime/Engine/Classes/Components/TimelineComponent.h, строка 610 · prototype

```
void UTimelineComponent::GetAllCurves(TSet<class UCurveBase * > & InOutCurves) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358169)

Комментарий исходника

```
Get all curves used by the Timeline
```

<a id="sym-1289847"></a>

## FUnregisterComponentContext::FUnregisterComponentContext

Source/Runtime/Engine/Classes/Components/UnregisterComponentContext.h, строка 12 · function

```
FUnregisterComponentContext::FUnregisterComponentContext(UWorld * InWorld)
```

AST · строки 12–15

```
13 Инициализирует — : World(InWorld) , Timeout(UE::FTimeout::AlwaysExpired())
15 Пустое тело функции.
```

<a id="sym-1289848"></a>

## FUnregisterComponentContext::SetIncrementalRemoveTimeout

Source/Runtime/Engine/Classes/Components/UnregisterComponentContext.h, строка 17 · function

```
FUnregisterComponentContext & FUnregisterComponentContext::SetIncrementalRemoveTimeout(const UE::FTimeout & InTimeout)
```

Границы Ctags · строки 17–21

```
19 Записывает в Timeout значение InTimeout
20 Возвращает *this
```

<a id="sym-1289849"></a>

## FUnregisterComponentContext::GetIncrementalRemoveTimeout

Source/Runtime/Engine/Classes/Components/UnregisterComponentContext.h, строка 23 · function

```
const UE::FTimeout & FUnregisterComponentContext::GetIncrementalRemoveTimeout() const
```

Границы Ctags · строки 23–26

```
25 Возвращает Timeout
```

<a id="sym-1289850"></a>

## UVectorFieldComponent::SetIntensity

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 43 · prototype

```
void UVectorFieldComponent::SetIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360308)

Комментарий исходника

```
Set the intensity of the vector field.
@param NewIntensity - The new intensity of the vector field.
```

<a id="sym-1289851"></a>

## UVectorFieldComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 55 · prototype

```
FPrimitiveSceneProxy * UVectorFieldComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360301)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1289852"></a>

## UVectorFieldComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 56 · prototype

```
FBoxSphereBounds UVectorFieldComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360302)

<a id="sym-1289853"></a>

## UVectorFieldComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 57 · prototype

```
void UVectorFieldComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360303)

<a id="sym-1289854"></a>

## UVectorFieldComponent::OnRegister

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 61 · prototype

```
void UVectorFieldComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360304)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289855"></a>

## UVectorFieldComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 62 · prototype

```
void UVectorFieldComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360305)

<a id="sym-1289856"></a>

## UVectorFieldComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 63 · prototype

```
void UVectorFieldComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360307)

<a id="sym-1289857"></a>

## UVectorFieldComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/VectorFieldComponent.h, строка 68 · prototype

```
void UVectorFieldComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360309)

<a id="sym-1289858"></a>

## UVolumetricCloudComponent::~UVolumetricCloudComponent

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 32 · prototype

```
UVolumetricCloudComponent::~UVolumetricCloudComponent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323629)

<a id="sym-1289859"></a>

## UVolumetricCloudComponent::SetLayerBottomAltitude

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 156 · prototype

```
void UVolumetricCloudComponent::SetLayerBottomAltitude(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:214 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, LayerBottomAltitude);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие LayerBottomAltitude от NewValue. Если оба условия выполнены, записывает NewValue в LayerBottomAltitude и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289860"></a>

## UVolumetricCloudComponent::SetLayerHeight

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 158 · prototype

```
void UVolumetricCloudComponent::SetLayerHeight(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:215 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, LayerHeight);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие LayerHeight от NewValue. Если оба условия выполнены, записывает NewValue в LayerHeight и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289861"></a>

## UVolumetricCloudComponent::SetTracingStartMaxDistance

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 160 · prototype

```
void UVolumetricCloudComponent::SetTracingStartMaxDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:216 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, TracingStartMaxDistance);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие TracingStartMaxDistance от NewValue. Если оба условия выполнены, записывает NewValue в TracingStartMaxDistance и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289862"></a>

## UVolumetricCloudComponent::SetTracingStartDistanceFromCamera

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 162 · prototype

```
void UVolumetricCloudComponent::SetTracingStartDistanceFromCamera(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:217 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, TracingStartDistanceFromCamera);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие TracingStartDistanceFromCamera от NewValue. Если оба условия выполнены, записывает NewValue в TracingStartDistanceFromCamera и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289863"></a>

## UVolumetricCloudComponent::SetTracingMaxDistance

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 164 · prototype

```
void UVolumetricCloudComponent::SetTracingMaxDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:218 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, TracingMaxDistance);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие TracingMaxDistance от NewValue. Если оба условия выполнены, записывает NewValue в TracingMaxDistance и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289864"></a>

## UVolumetricCloudComponent::SetPlanetRadius

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 166 · prototype

```
void UVolumetricCloudComponent::SetPlanetRadius(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:219 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, PlanetRadius);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие PlanetRadius от NewValue. Если оба условия выполнены, записывает NewValue в PlanetRadius и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289865"></a>

## UVolumetricCloudComponent::SetGroundAlbedo

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 168 · prototype

```
void UVolumetricCloudComponent::SetGroundAlbedo(FColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:220 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(FColor, GroundAlbedo);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие GroundAlbedo от NewValue. Если оба условия выполнены, записывает NewValue в GroundAlbedo и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289866"></a>

## UVolumetricCloudComponent::SetbUsePerSampleAtmosphericLightTransmittance

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 170 · prototype

```
void UVolumetricCloudComponent::SetbUsePerSampleAtmosphericLightTransmittance(bool NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:221 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(bool, bUsePerSampleAtmosphericLightTransmittance);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие bUsePerSampleAtmosphericLightTransmittance от NewValue. Если оба условия выполнены, записывает NewValue в bUsePerSampleAtmosphericLightTransmittance и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289867"></a>

## UVolumetricCloudComponent::SetSkyLightCloudBottomOcclusion

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 172 · prototype

```
void UVolumetricCloudComponent::SetSkyLightCloudBottomOcclusion(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:222 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, SkyLightCloudBottomOcclusion);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие SkyLightCloudBottomOcclusion от NewValue. Если оба условия выполнены, записывает NewValue в SkyLightCloudBottomOcclusion и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289868"></a>

## UVolumetricCloudComponent::SetViewSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 174 · prototype

```
void UVolumetricCloudComponent::SetViewSampleCountScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:223 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, ViewSampleCountScale);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие ViewSampleCountScale от NewValue. Если оба условия выполнены, записывает NewValue в ViewSampleCountScale и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289869"></a>

## UVolumetricCloudComponent::SetReflectionViewSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 176 · prototype

```
void UVolumetricCloudComponent::SetReflectionViewSampleCountScale(float NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323657)

<a id="sym-1289870"></a>

## UVolumetricCloudComponent::SetShadowViewSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 178 · prototype

```
void UVolumetricCloudComponent::SetShadowViewSampleCountScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:224 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, ShadowViewSampleCountScale);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие ShadowViewSampleCountScale от NewValue. Если оба условия выполнены, записывает NewValue в ShadowViewSampleCountScale и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289871"></a>

## UVolumetricCloudComponent::SetShadowReflectionViewSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 180 · prototype

```
void UVolumetricCloudComponent::SetShadowReflectionViewSampleCountScale(float NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323658)

<a id="sym-1289872"></a>

## UVolumetricCloudComponent::SetShadowTracingDistance

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 182 · prototype

```
void UVolumetricCloudComponent::SetShadowTracingDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:225 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, ShadowTracingDistance);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие ShadowTracingDistance от NewValue. Если оба условия выполнены, записывает NewValue в ShadowTracingDistance и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289873"></a>

## UVolumetricCloudComponent::SetStopTracingTransmittanceThreshold

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 184 · prototype

```
void UVolumetricCloudComponent::SetStopTracingTransmittanceThreshold(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строки 205–213

```
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:226 Элемент списка — CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float, StopTracingTransmittanceThreshold);
Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp:205–213 Проверяет AreDynamicDataChangesAllowed() и отличие StopTracingTransmittanceThreshold от NewValue. Если оба условия выполнены, записывает NewValue в StopTracingTransmittanceThreshold и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений.
```

<a id="sym-1289874"></a>

## UVolumetricCloudComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 186 · prototype

```
void UVolumetricCloudComponent::SetMaterial(UMaterialInterface * NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323653)

<a id="sym-1289875"></a>

## UVolumetricCloudComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 188 · function

```
UMaterialInterface * UVolumetricCloudComponent::GetMaterial() const
```

Возвращает результат MaterialLifetimePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает MaterialLifetimePtr.Get()
```

<a id="sym-1289876"></a>

## UVolumetricCloudComponent::SetReflectionSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 193 · prototype

```
void UVolumetricCloudComponent::SetReflectionSampleCountScale(float NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323659)

Комментарий исходника

```
Deprecated functions but still valid because they forward data correctly.
```

<a id="sym-1289877"></a>

## UVolumetricCloudComponent::SetShadowReflectionSampleCountScale

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 196 · prototype

```
void UVolumetricCloudComponent::SetShadowReflectionSampleCountScale(float NewValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323660)

<a id="sym-1289878"></a>

## UVolumetricCloudComponent::SetHoldout

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 199 · prototype

```
void UVolumetricCloudComponent::SetHoldout(bool bNewHoldout)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323654)

<a id="sym-1289879"></a>

## UVolumetricCloudComponent::SetRenderInMainPass

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 202 · prototype

```
void UVolumetricCloudComponent::SetRenderInMainPass(bool bValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323655)

<a id="sym-1289880"></a>

## UVolumetricCloudComponent::SetVisibleInRealTimeSkyCaptures

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 205 · prototype

```
void UVolumetricCloudComponent::SetVisibleInRealTimeSkyCaptures(bool bValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323656)

<a id="sym-1289881"></a>

## UVolumetricCloudComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 210 · prototype

```
void UVolumetricCloudComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323630)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289882"></a>

## UVolumetricCloudComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 211 · prototype

```
void UVolumetricCloudComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323631)

<a id="sym-1289883"></a>

## UVolumetricCloudComponent::OnRegister

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 212 · prototype

```
void UVolumetricCloudComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323638)

<a id="sym-1289884"></a>

## UVolumetricCloudComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 213 · prototype

```
void UVolumetricCloudComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323639)

<a id="sym-1289885"></a>

## UVolumetricCloudComponent::Serialize

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 219 · prototype

```
void UVolumetricCloudComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323636)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1289886"></a>

## UVolumetricCloudComponent::PostLoad

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 220 · prototype

```
void UVolumetricCloudComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323637)

<a id="sym-1289887"></a>

## UVolumetricCloudComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 222 · prototype

```
void UVolumetricCloudComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323635)

<a id="sym-1289888"></a>

## UVolumetricCloudComponent::OnCookEvent

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 223 · prototype

```
void UVolumetricCloudComponent::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323633)

<a id="sym-1289889"></a>

## UVolumetricCloudComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 229 · prototype

```
void UVolumetricCloudComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323634)

<a id="sym-1289890"></a>

## AVolumetricCloud::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h, строка 267 · function

```
bool AVolumetricCloud::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-1289891"></a>

## UWindDirectionalSourceComponent::SetStrength

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 57 · prototype

```
void UWindDirectionalSourceComponent::SetStrength(float InNewStrength)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360704)

Комментарий исходника

```
Sets the strength of the generated wind
```

<a id="sym-1289892"></a>

## UWindDirectionalSourceComponent::SetSpeed

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 61 · prototype

```
void UWindDirectionalSourceComponent::SetSpeed(float InNewSpeed)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360705)

Комментарий исходника

```
Sets the windspeed of the generated wind
```

<a id="sym-1289893"></a>

## UWindDirectionalSourceComponent::SetMinimumGustAmount

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 65 · prototype

```
void UWindDirectionalSourceComponent::SetMinimumGustAmount(float InNewMinGust)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360706)

Комментарий исходника

```
Set minimum deviation for wind gusts
```

<a id="sym-1289894"></a>

## UWindDirectionalSourceComponent::SetMaximumGustAmount

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 69 · prototype

```
void UWindDirectionalSourceComponent::SetMaximumGustAmount(float InNewMaxGust)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360707)

Комментарий исходника

```
Set maximum deviation for wind gusts
```

<a id="sym-1289895"></a>

## UWindDirectionalSourceComponent::SetRadius

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 73 · prototype

```
void UWindDirectionalSourceComponent::SetRadius(float InNewRadius)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360708)

Комментарий исходника

```
Set the effect radius for point wind
```

<a id="sym-1289896"></a>

## UWindDirectionalSourceComponent::SetWindType

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 77 · prototype

```
void UWindDirectionalSourceComponent::SetWindType(EWindSourceType InNewType)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360709)

Комментарий исходника

```
Set the type of wind generator to use
```

<a id="sym-1289897"></a>

## UWindDirectionalSourceComponent::GetWindParameters

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 80 · prototype

```
bool UWindDirectionalSourceComponent::GetWindParameters(const FVector & EvaluatePosition,FWindData & OutData,float & Weight) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360715)

Комментарий исходника

```
Calculate wind parameters from the data on this component, safe to call on game thread
```

<a id="sym-1289898"></a>

## UWindDirectionalSourceComponent::Activate

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 84 · prototype

```
void UWindDirectionalSourceComponent::Activate(bool bReset)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360702)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1289899"></a>

## UWindDirectionalSourceComponent::Deactivate

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 85 · prototype

```
void UWindDirectionalSourceComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360703)

<a id="sym-1289900"></a>

## UWindDirectionalSourceComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 86 · prototype

```
void UWindDirectionalSourceComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360710)

<a id="sym-1289901"></a>

## UWindDirectionalSourceComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 87 · prototype

```
void UWindDirectionalSourceComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360711)

<a id="sym-1289902"></a>

## UWindDirectionalSourceComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 88 · prototype

```
void UWindDirectionalSourceComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360712)

<a id="sym-1289903"></a>

## UWindDirectionalSourceComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 89 · prototype

```
void UWindDirectionalSourceComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360713)

<a id="sym-1289904"></a>

## UWindDirectionalSourceComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/WindDirectionalSourceComponent.h, строка 97 · prototype

```
FWindSourceSceneProxy * UWindDirectionalSourceComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360714)

Комментарий исходника

```
Creates a proxy to represent the primitive to the scene manager in the rendering thread.
@return The proxy object.
```

<a id="sym-1289905"></a>

## UWorldPartitionStreamingSourceComponent::OnRegister

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 20 · prototype

```
void UWorldPartitionStreamingSourceComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323664)

<a id="sym-1289906"></a>

## UWorldPartitionStreamingSourceComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 21 · prototype

```
void UWorldPartitionStreamingSourceComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323665)

<a id="sym-1289907"></a>

## UWorldPartitionStreamingSourceComponent::Serialize

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 23 · prototype

```
void UWorldPartitionStreamingSourceComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323666)

<a id="sym-1289908"></a>

## UWorldPartitionStreamingSourceComponent::PostLoad

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 24 · prototype

```
void UWorldPartitionStreamingSourceComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323667)

<a id="sym-1289909"></a>

## UWorldPartitionStreamingSourceComponent::EnableStreamingSource

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 28 · function

```
void UWorldPartitionStreamingSourceComponent::EnableStreamingSource()
```

Выполняет присваивание bStreamingSourceEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bStreamingSourceEnabled значение true
```

<a id="sym-1289910"></a>

## UWorldPartitionStreamingSourceComponent::DisableStreamingSource

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 32 · function

```
void UWorldPartitionStreamingSourceComponent::DisableStreamingSource()
```

Выполняет присваивание bStreamingSourceEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bStreamingSourceEnabled значение false
```

<a id="sym-1289911"></a>

## UWorldPartitionStreamingSourceComponent::IsStreamingSourceEnabled

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 36 · function

```
bool UWorldPartitionStreamingSourceComponent::IsStreamingSourceEnabled() const
```

AST · строки 36–36

```
36 Возвращает bStreamingSourceEnabled
```

<a id="sym-1289912"></a>

## UWorldPartitionStreamingSourceComponent::GetStreamingSource

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 39 · prototype

```
bool UWorldPartitionStreamingSourceComponent::GetStreamingSource(FWorldPartitionStreamingSource & OutStreamingSource) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323668)

Комментарий исходника

```
IWorldPartitionStreamingSourceProvider interface
```

<a id="sym-1289913"></a>

## UWorldPartitionStreamingSourceComponent::GetStreamingSourceOwner

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 40 · function

```
const UObject * UWorldPartitionStreamingSourceComponent::GetStreamingSourceOwner() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 40–40

```
40 Возвращает this
```

<a id="sym-1289914"></a>

## UWorldPartitionStreamingSourceComponent::IsStreamingCompleted

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 44 · prototype

```
bool UWorldPartitionStreamingSourceComponent::IsStreamingCompleted() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323669)

Комментарий исходника

```
Returns true if streaming is completed for this streaming source component.
```

<a id="sym-1289915"></a>

## UWorldPartitionStreamingSourceComponent::DrawVisualization

Source/Runtime/Engine/Classes/Components/WorldPartitionStreamingSourceComponent.h, строка 47 · prototype

```
void UWorldPartitionStreamingSourceComponent::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323670)

Комментарий исходника

```
Displays a debug visualizer of the streaming source. Useful when using Shapes.
```

<a id="sym-1289916"></a>

## UE::CubicBezier::Eval

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 15 · function

```
FVector UE::CubicBezier::Eval(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float t)
```

AST · строки 15–24

```
18 Объявляет — const FVector P01 = FMath::Lerp(P0, P1, t);
19 Объявляет — const FVector P12 = FMath::Lerp(P1, P2, t);
20 Объявляет — const FVector P23 = FMath::Lerp(P2, P3, t);
21 Объявляет — const FVector P012 = FMath::Lerp(P01, P12, t);
22 Объявляет — const FVector P123 = FMath::Lerp(P12, P23, t);
23 Возвращает FMath::Lerp(P012, P123, t)
```

<a id="sym-1289917"></a>

## UE::CubicBezier::EvalDerivate

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 27 · function

```
FVector UE::CubicBezier::EvalDerivate(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float t)
```

AST · строки 27–33

```
29 Объявляет — const FVector P01 = FMath::Lerp(P0, P1, t);
30 Объявляет — const FVector P12 = FMath::Lerp(P1, P2, t);
31 Объявляет — const FVector P23 = FMath::Lerp(P2, P3, t);
32 Возвращает 3.0f * (FMath::Lerp(P12, P23, t) - FMath::Lerp(P01, P12, t))
```

<a id="sym-1289918"></a>

## UE::CubicBezier::SplitAt

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 37 · prototype

```
void UE::CubicBezier::SplitAt(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float t,FVector OutResult[5])
```

[Разбор связанной реализации](symbols-1324.md#sym-1323959)

Комментарий исходника

```
Splits cubic bezier curve at specified time, returns new points.
The new curves are (P0, Result[0], Result[1], Result[2]) and (P0, Result[2], Result[3], Result[4], P3)
```

<a id="sym-1289919"></a>

## UE::CubicBezier::CalcBounds

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 40 · prototype

```
FBox UE::CubicBezier::CalcBounds(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323960)

Комментарий исходника

```
Returns bounding box of cubic bezier curve.
```

<a id="sym-1289920"></a>

## UE::CubicBezier::ClosestPointApproximate

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 43 · prototype

```
void UE::CubicBezier::ClosestPointApproximate(const FVector & FromPoint,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,FVector & OutClosestPoint,float & OutClosestT,const int Steps=16)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323961)

Комментарий исходника

```
Returns closest point to cubic bezier segment. The curve is split to up to Steps linear segments for approximate calculation.
```

<a id="sym-1289921"></a>

## UE::CubicBezier::SegmentClosestPointApproximate

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 46 · prototype

```
void UE::CubicBezier::SegmentClosestPointApproximate(const FVector & SegStart,const FVector & SegEnd,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,FVector & OutClosestPoint,float & OutClosestT,const int Steps=16)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323962)

Комментарий исходника

```
Returns closest point between a linear segment and cubic bezier segment. The curve is split to up to Steps linear segments for approximate calculation.
```

<a id="sym-1289922"></a>

## UE::CubicBezier::ArcLengthApproximate

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 49 · prototype

```
float UE::CubicBezier::ArcLengthApproximate(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323963)

Комментарий исходника

```
Returns approximate arc length of cubic bezier. The length is calculated based on control point hull with one subdivision.
```

<a id="sym-1289923"></a>

## UE::CubicBezier::Tessellate

Source/Runtime/Engine/Classes/Curves/BezierUtilities.h, строка 54 · prototype

```
void UE::CubicBezier::Tessellate(TArray<FVector> & Output,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float Tolerance,const int MaxLevel=6)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323965)

Комментарий исходника

```
Recursively tessellate a bezier curve until the segments are within Tolerance from the curve, or until max recursion level is reached.
Output will contain points describing linear segments of the flattened curve.
Note that the points are appended, and that the first point is omitted so that the function can be used to flatten a bezier shape.
```

<a id="sym-1289924"></a>

## UCurveBase::GetTimeRange

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 25 · prototype

```
void UCurveBase::GetTimeRange(float & MinTime,float & MaxTime) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323967)

Комментарий исходника

```
Get the time range across all curves
```

<a id="sym-1289925"></a>

## UCurveBase::GetTimeRange

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 26 · prototype

```
void UCurveBase::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323968)

<a id="sym-1289926"></a>

## UCurveBase::GetValueRange

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 30 · prototype

```
void UCurveBase::GetValueRange(float & MinValue,float & MaxValue) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323969)

Комментарий исходника

```
Get the value range across all curves
```

<a id="sym-1289927"></a>

## UCurveBase::GetValueRange

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 31 · prototype

```
void UCurveBase::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323970)

<a id="sym-1289928"></a>

## UCurveBase::CreateCurveFromCSVString

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 38 · prototype

```
TArray<FString> UCurveBase::CreateCurveFromCSVString(const FString & InString)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323977)

Комментарий исходника

```
Create curve from CSV style comma-separated string.

@param InString The input string to parse.
@return	Set of problems encountered while processing input
```

<a id="sym-1289929"></a>

## UCurveBase::ImportFromJSONString

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 46 · prototype

```
void UCurveBase::ImportFromJSONString(const FString & InString,TArray<FString> & OutProblems)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323978)

Комментарий исходника

```
Imports the curve data from a JSON string.

@param InString The input string to parse.
@param OutProblems Set of problems encountered while processing input
```

<a id="sym-1289930"></a>

## UCurveBase::ExportAsJSONString

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 53 · prototype

```
FString UCurveBase::ExportAsJSONString() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323979)

Комментарий исходника

```
Exports the curve as a JSON string

@return The curve data as a JSON string
```

<a id="sym-1289931"></a>

## UCurveBase::ResetCurve

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 56 · prototype

```
void UCurveBase::ResetCurve()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323976)

Комментарий исходника

```
Reset all curve data
```

<a id="sym-1289932"></a>

## UCurveBase::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 63 · function

```
TArray<FRichCurveEditInfoConst> UCurveBase::GetCurves() const
```

AST · строки 63–67

```
65 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
66 Возвращает Curves
```

<a id="sym-1289933"></a>

## UCurveBase::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 69 · function

```
void UCurveBase::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST с фрагментами · строки 69–81

```
73 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FRichCurveEditInfoConst> TempCurves = GetCurves();
75 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1289934"></a>

## UCurveBase::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 83 · function

```
TArray<FRichCurveEditInfo> UCurveBase::GetCurves()
```

AST · строки 83–87

```
85 Объявляет — TArray<FRichCurveEditInfo> Curves;
86 Возвращает Curves
```

<a id="sym-1289935"></a>

## UCurveBase::ModifyOwner

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 89 · prototype

```
void UCurveBase::ModifyOwner()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323971)

<a id="sym-1289936"></a>

## UCurveBase::GetOwners

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 90 · prototype

```
TArray<const UObject * > UCurveBase::GetOwners() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323972)

<a id="sym-1289937"></a>

## UCurveBase::MakeTransactional

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 91 · prototype

```
void UCurveBase::MakeTransactional()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323973)

<a id="sym-1289938"></a>

## UCurveBase::OnCurveChanged

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 92 · prototype

```
void UCurveBase::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323975)

<a id="sym-1289939"></a>

## UCurveBase::SetOnCurveChangedIsInteractive

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 93 · prototype

```
void UCurveBase::SetOnCurveChangedIsInteractive(bool bInteractive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323974)

<a id="sym-1289940"></a>

## UCurveBase::RepointCurveOwner

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 95 · function

```
bool UCurveBase::RepointCurveOwner(const FPackageReloadedEvent & InPackageReloadedEvent,FCurveOwnerInterface * & OutNewCurveOwner) const
```

Возвращает результат RepointCurveOwnerAsset с аргументами InPackageReloadedEvent, this, OutNewCurveOwner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает RepointCurveOwnerAsset(InPackageReloadedEvent, this, OutNewCurveOwner)
```

<a id="sym-1289941"></a>

## UCurveBase::IsValidCurve

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 100 · function

```
bool UCurveBase::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-1289942"></a>

## UCurveBase::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 112 · prototype

```
void UCurveBase::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323980)

Комментарий исходника

```
Override to ensure we write out the asset import data
```

<a id="sym-1289943"></a>

## UCurveBase::PostInitProperties

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 113 · prototype

```
void UCurveBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323981)

<a id="sym-1289944"></a>

## UCurveBase::PostLoad

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 114 · prototype

```
void UCurveBase::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323982)

<a id="sym-1289945"></a>

## UCurveBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 117 · prototype

```
void UCurveBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323983)

<a id="sym-1289946"></a>

## UCurveBase::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Curves/CurveBase.h, строка 130 · prototype

```
UCurveBase::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateCurve,UCurveBase *,EPropertyChangeType::Type)
```

Явное объявление · строки 130–130

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateCurve,UCurveBase *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1289947"></a>

## FRuntimeFloatCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 14 · prototype

```
FRuntimeFloatCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289948"></a>

## FRuntimeFloatCurve::FRuntimeFloatCurve

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 22 · prototype

```
FRuntimeFloatCurve::FRuntimeFloatCurve()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323992)

<a id="sym-1289949"></a>

## FRuntimeFloatCurve::GetRichCurve

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 25 · prototype

```
FRichCurve * FRuntimeFloatCurve::GetRichCurve()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323993)

Комментарий исходника

```
Get the current curve struct
```

<a id="sym-1289950"></a>

## FRuntimeFloatCurve::GetRichCurveConst

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 26 · prototype

```
const FRichCurve * FRuntimeFloatCurve::GetRichCurveConst() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323994)

<a id="sym-1289951"></a>

## UCurveFloat::GetFloatValue

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 44 · prototype

```
float UCurveFloat::GetFloatValue(float InTime) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323996)

Комментарий исходника

```
Evaluate this float curve at the specified time
```

<a id="sym-1289952"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 48 · prototype

```
TArray<FRichCurveEditInfoConst> UCurveFloat::GetCurves() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323997)

Комментарий исходника

```
Begin FCurveOwnerInterface
```

<a id="sym-1289953"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 49 · prototype

```
void UCurveFloat::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323998)

<a id="sym-1289954"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 50 · prototype

```
TArray<FRichCurveEditInfo> UCurveFloat::GetCurves()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323999)

<a id="sym-1289955"></a>

## UCurveFloat::IsValidCurve

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 51 · prototype

```
bool UCurveFloat::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1324.md#sym-1324000)

<a id="sym-1289956"></a>

## UCurveFloat::operator ==

Source/Runtime/Engine/Classes/Curves/CurveFloat.h, строка 54 · prototype

```
bool UCurveFloat::operator ==(const UCurveFloat & Curve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324001)

Комментарий исходника

```
Determine if Curve is the same
```

<a id="sym-1289957"></a>

## FRuntimeCurveLinearColor::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 16 · prototype

```
FRuntimeCurveLinearColor::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1289958"></a>

## FRuntimeCurveLinearColor::GetLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 24 · prototype

```
FLinearColor FRuntimeCurveLinearColor::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324002)

<a id="sym-1289959"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 38 · prototype

```
TArray<FRichCurveEditInfoConst> UCurveLinearColor::GetCurves() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324008)

Комментарий исходника

```
Begin FCurveOwnerInterface
```

<a id="sym-1289960"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 39 · prototype

```
void UCurveLinearColor::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324009)

<a id="sym-1289961"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 40 · prototype

```
TArray<FRichCurveEditInfo> UCurveLinearColor::GetCurves()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324010)

<a id="sym-1289962"></a>

## UCurveLinearColor::IsLinearColorCurve

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 41 · function

```
bool UCurveLinearColor::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1289963"></a>

## UCurveLinearColor::GetLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 46 · prototype

```
FLinearColor UCurveLinearColor::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324004)

Комментарий исходника

```
GetLinearColorValue allows RGB > 1 for HDR
if the input curves are LDR (<= 1) then the output is clamped to stay LDR, even if Adjustments would have changed it
```

<a id="sym-1289964"></a>

## UCurveLinearColor::GetClampedLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 50 · prototype

```
FLinearColor UCurveLinearColor::GetClampedLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324005)

Комментарий исходника

```
GetClampedLinearColorValue always clamps RGB in [0,1] , eg. returns LDR colors
```

<a id="sym-1289965"></a>

## UCurveLinearColor::GetUnadjustedLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 55 · prototype

```
FLinearColor UCurveLinearColor::GetUnadjustedLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324007)

Комментарий исходника

```
GetUnadjustedLinearColorValue returns the raw curve values without color adjustments
also does NOT clamp in [0,1] , beware how the RGBA is used, you may want clamping, at least >= 0
```

<a id="sym-1289966"></a>

## UCurveLinearColor::HasAnyAlphaKeys

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 57 · function

```
bool UCurveLinearColor::HasAnyAlphaKeys() const
```

AST · строки 57–57

```
57 Возвращает FloatCurves[3].GetNumKeys() > 0
```

<a id="sym-1289967"></a>

## UCurveLinearColor::IsValidCurve

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 59 · prototype

```
bool UCurveLinearColor::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324012)

<a id="sym-1289968"></a>

## UCurveLinearColor::operator ==

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 63 · prototype

```
bool UCurveLinearColor::operator ==(const UCurveLinearColor & Curve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324011)

Комментарий исходника

```
Determine if Curve is the same
```

<a id="sym-1289969"></a>

## UCurveLinearColor::PostEditChangeProperty

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 68 · prototype

```
void UCurveLinearColor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324013)

<a id="sym-1289970"></a>

## UCurveLinearColor::DrawThumbnail

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 70 · prototype

```
void UCurveLinearColor::DrawThumbnail(class FCanvas * Canvas,FVector2D StartXY,FVector2D SizeXY)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324014)

<a id="sym-1289971"></a>

## UCurveLinearColor::PushToSourceData

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 72 · prototype

```
void UCurveLinearColor::PushToSourceData(TArrayView<FFloat16Color> & SrcData,int32 Start,int32 Width)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324015)

<a id="sym-1289972"></a>

## UCurveLinearColor::PushUnadjustedToSourceData

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 74 · prototype

```
void UCurveLinearColor::PushUnadjustedToSourceData(TArrayView<FFloat16Color> & SrcData,int32 Start,int32 Width)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324016)

<a id="sym-1289973"></a>

## UCurveLinearColor::OnCurveChanged

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 76 · prototype

```
void UCurveLinearColor::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324017)

<a id="sym-1289974"></a>

## UCurveLinearColor::PostLoad

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 78 · prototype

```
void UCurveLinearColor::PostLoad()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324018)

<a id="sym-1289975"></a>

## UCurveLinearColor::Serialize

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 80 · prototype

```
void UCurveLinearColor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324019)

<a id="sym-1289976"></a>

## UCurveLinearColor::GetAdjustedColorValue

Source/Runtime/Engine/Classes/Curves/CurveLinearColor.h, строка 109 · prototype

```
FLinearColor UCurveLinearColor::GetAdjustedColorValue(float InTime,bool bClampOver1Always) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324006)

Комментарий исходника

```
if bClampOver1Always is true, clamping in [0,1] is always done
if bClampOver1Always is false, clamp in [0,1] is still done if the source RGB is in [0,1] , but NOT if source RGB is > 1
```

<a id="sym-1289977"></a>

## FCurveAtlasColorAdjustments::FCurveAtlasColorAdjustments

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FCurveAtlasColorAdjustments::FCurveAtlasColorAdjustments()
```

AST · строки 27–37

```
28 Инициализирует — : bChromaKeyTexture(false) , AdjustBrightness(1.0f) , AdjustBrightnessCurve(1.0f) , AdjustVibrance(0.0f) , AdjustSaturation(1.0f) , AdjustRGBCurve(1.0f) , AdjustHue(0.0f) , AdjustMinAlpha(0.0f) , AdjustMaxAlpha(1.0f)
37 Пустое тело функции.
```

<a id="sym-1289978"></a>

## UCurveLinearColorAtlas::CanEditChange

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 77 · prototype

```
bool UCurveLinearColorAtlas::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324021)

<a id="sym-1289979"></a>

## UCurveLinearColorAtlas::PostEditChangeProperty

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 79 · prototype

```
void UCurveLinearColorAtlas::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324022)

<a id="sym-1289980"></a>

## UCurveLinearColorAtlas::OnCurveUpdated

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 82 · prototype

```
void UCurveLinearColorAtlas::OnCurveUpdated(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324027)

Комментарий исходника

```
Immediately render a new material to the specified slot index(SlotIndex must be within this section's range)
```

<a id="sym-1289981"></a>

## UCurveLinearColorAtlas::UpdateTextures

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 85 · prototype

```
void UCurveLinearColorAtlas::UpdateTextures()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324028)

Комментарий исходника

```
Re-render all texture groups
```

<a id="sym-1289982"></a>

## UCurveLinearColorAtlas::BuildLightingGuid

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 91 · prototype

```
FGuid UCurveLinearColorAtlas::BuildLightingGuid()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324029)

<a id="sym-1289983"></a>

## UCurveLinearColorAtlas::PostLoad

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 95 · prototype

```
void UCurveLinearColorAtlas::PostLoad()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324025)

<a id="sym-1289984"></a>

## UCurveLinearColorAtlas::GetCurveIndex

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 97 · prototype

```
bool UCurveLinearColorAtlas::GetCurveIndex(UCurveLinearColor * InCurve,int32 & Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324030)

<a id="sym-1289985"></a>

## UCurveLinearColorAtlas::GetCurvePosition

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 100 · prototype

```
bool UCurveLinearColorAtlas::GetCurvePosition(UCurveLinearColor * InCurve,float & Position)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324031)

<a id="sym-1289986"></a>

## UCurveLinearColorAtlas::CacheAndResetColorAdjustments

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 123 · prototype

```
void UCurveLinearColorAtlas::CacheAndResetColorAdjustments()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324023)

<a id="sym-1289987"></a>

## UCurveLinearColorAtlas::RestoreCachedColorAdjustments

Source/Runtime/Engine/Classes/Curves/CurveLinearColorAtlas.h, строка 124 · prototype

```
void UCurveLinearColorAtlas::RestoreCachedColorAdjustments()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324024)

<a id="sym-1289988"></a>

## FCurveOwnerInterface::~FCurveOwnerInterface

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 17 · prototype

```
FCurveOwnerInterface::~FCurveOwnerInterface()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1289989"></a>

## FCurveOwnerInterface::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 20 · prototype

```
TArray<FRichCurveEditInfoConst> FCurveOwnerInterface::GetCurves() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289990"></a>

## FCurveOwnerInterface::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 23 · prototype

```
void FCurveOwnerInterface::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289991"></a>

## FCurveOwnerInterface::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 26 · prototype

```
TArray<FRichCurveEditInfo> FCurveOwnerInterface::GetCurves()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289992"></a>

## FCurveOwnerInterface::ModifyOwner

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 29 · prototype

```
void FCurveOwnerInterface::ModifyOwner()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289993"></a>

## FCurveOwnerInterface::ModifyOwnerChange

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 32 · function

```
void FCurveOwnerInterface::ModifyOwnerChange()
```

Передаёт управление ModifyOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает ModifyOwner()
```

<a id="sym-1289994"></a>

## FCurveOwnerInterface::GetOwners

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 35 · prototype

```
TArray<const UObject * > FCurveOwnerInterface::GetOwners() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289995"></a>

## FCurveOwnerInterface::MakeTransactional

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 38 · prototype

```
void FCurveOwnerInterface::MakeTransactional()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289996"></a>

## FCurveOwnerInterface::OnCurveChanged

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 41 · prototype

```
void FCurveOwnerInterface::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1289997"></a>

## FCurveOwnerInterface::SetOnCurveChangedIsInteractive

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 44 · function

```
void FCurveOwnerInterface::SetOnCurveChangedIsInteractive(bool bInteractive)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1289998"></a>

## FCurveOwnerInterface::IsLinearColorCurve

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 47 · function

```
bool FCurveOwnerInterface::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1289999"></a>

## FCurveOwnerInterface::HasRichCurves

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 53 · function

```
bool FCurveOwnerInterface::HasRichCurves() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-1290000"></a>

## FCurveOwnerInterface::GetLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 59 · function

```
FLinearColor FCurveOwnerInterface::GetLinearColorValue(float InTime) const
```

AST · строки 59–62

```
61 Возвращает FLinearColor::Black
```

