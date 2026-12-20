# InterchangeNodes

[Все модули](README.md)

## `` InterchangeAnimationTrackBaseNode:GetCustomCompletionMode ``

Получить поведение анимационного свойства актора после завершения анимации.
Выходное значение ограничивается диапазоном значений, определённых в EInterchangeAimationCompletionMode.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackBaseNode:GetCustomCompletionMode ``

## `` InterchangeAnimationTrackBaseNode:SetCustomCompletionMode ``

Задать поведение анимационного свойства актора после завершения воспроизведения анимации.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackBaseNode:SetCustomCompletionMode ``

## `` InterchangeAnimationTrackNode:GetCustomActorDependencyUid ``

Получить зависимость актора к этому объекту.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:GetCustomActorDependencyUid ``

## `` InterchangeAnimationTrackNode:GetCustomAnimationPayloadKey ``

Получить опорный кадр полезной нагрузки, необходимый для получения анимации для этой дорожки.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationPayLoadKey `` | `` FInterchangeAnimationPayLoadKey `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:GetCustomAnimationPayloadKey ``

## `` InterchangeAnimationTrackNode:GetCustomFrameCount ``

Получить количество кадров для анимации этой дорожки.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:GetCustomFrameCount ``

## `` InterchangeAnimationTrackNode:GetCustomPropertyTrack ``

Получить свойство, анимированное этой дорожкой.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyTrack `` | `` EInterchangePropertyTracks `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:GetCustomPropertyTrack ``

## `` InterchangeAnimationTrackNode:SetCustomActorDependencyUid ``

Установить зависимость актора к данному объекту.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:SetCustomActorDependencyUid ``

## `` InterchangeAnimationTrackNode:SetCustomAnimationPayloadKey ``

Установить опорный кадр полезной нагрузки, необходимый для получения анимации для этой дорожки.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InUniqueId `` | `` FString `` | — | — |
| `` InType `` | `` EInterchangeAnimationPayLoadType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:SetCustomAnimationPayloadKey ``

## `` InterchangeAnimationTrackNode:SetCustomFrameCount ``

Установить количество кадров для анимации этой дорожки.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:SetCustomFrameCount ``

## `` InterchangeAnimationTrackNode:SetCustomPropertyTrack ``

Установить свойство, анимированное этой дорожкой.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyTrack `` | `` EInterchangePropertyTracks `` | — | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackNode:SetCustomPropertyTrack ``

## `` InterchangeAnimationTrackSetInstanceNode:GetCustomDuration ``

Получить длительность экземпляра видеоряда в количестве кадров.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:GetCustomDuration ``

## `` InterchangeAnimationTrackSetInstanceNode:GetCustomStartFrame ``

Получить кадр для начальной точки экземпляра видеоряда.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:GetCustomStartFrame ``

## `` InterchangeAnimationTrackSetInstanceNode:GetCustomTimeScale ``

Получить шкалу времени, используемую для экземпляра видеоряда.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:GetCustomTimeScale ``

## `` InterchangeAnimationTrackSetInstanceNode:GetCustomTrackSetDependencyUid ``

Получить уникальный идентификатор видеоряда, на который ссылается этот экземпляр.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:GetCustomTrackSetDependencyUid ``

## `` InterchangeAnimationTrackSetInstanceNode:SetCustomDuration ``

Задать длительность экземпляра видеоряда в количестве кадров.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:SetCustomDuration ``

## `` InterchangeAnimationTrackSetInstanceNode:SetCustomStartFrame ``

Задать кадр для начальной точки экземпляра видеоряда.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:SetCustomStartFrame ``

## `` InterchangeAnimationTrackSetInstanceNode:SetCustomTimeScale ``

Задать шкалу времени, используемую для экземпляра видеоряда.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:SetCustomTimeScale ``

## `` InterchangeAnimationTrackSetInstanceNode:SetCustomTrackSetDependencyUid ``

Задать уникальный идентификатор видеоряда, на который ссылается этот экземпляр.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSetInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetInstanceNode:SetCustomTrackSetDependencyUid ``

## `` InterchangeAnimationTrackSetNode:AddCustomAnimationTrackUid ``

Добавить одну зависимость дорожки к данному объекту.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationTrackUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:AddCustomAnimationTrackUid ``

## `` InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUid ``

Получить одну зависимость дорожки для данного объекта.

Результат — `` void ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutAnimationTrackUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUid ``

## `` InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUidCount ``

Получить количество зависимостей дорожки для этого объекта.

Результат — `` int32 ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUidCount ``

## `` InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUids ``

Получить зависимость дорожки для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutAnimationTrackUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:GetCustomAnimationTrackUids ``

## `` InterchangeAnimationTrackSetNode:GetCustomFrameRate ``

Получить частоту кадров для анимаций в видеоряде.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:GetCustomFrameRate ``

## `` InterchangeAnimationTrackSetNode:RemoveCustomAnimationTrackUid ``

Удалить одну зависимость дорожки из этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationTrackUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:RemoveCustomAnimationTrackUid ``

## `` InterchangeAnimationTrackSetNode:SetCustomFrameRate ``

Задать частоту кадров для анимаций в видеоряде.

Результат — `` bool ``.

Категория — Interchange | Node | AnimationTrackSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeAnimationTrackSetNode:SetCustomFrameRate ``

## `` InterchangeBaseCameraNode:GetCustomAutoExposureMethod ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeAutoExposureMethod `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomAutoExposureMethod ``

## `` InterchangeBaseCameraNode:GetCustomExposureCompensation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomExposureCompensation ``

## `` InterchangeBaseCameraNode:GetCustomExposureFstop ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomExposureFstop ``

## `` InterchangeBaseCameraNode:GetCustomExposureISO ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomExposureISO ``

## `` InterchangeBaseCameraNode:GetCustomExposureShutterSpeed ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomExposureShutterSpeed ``

## `` InterchangeBaseCameraNode:GetCustomNearClipPlane ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:GetCustomNearClipPlane ``

## `` InterchangeBaseCameraNode:SetCustomAutoExposureMethod ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeAutoExposureMethod `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomAutoExposureMethod ``

## `` InterchangeBaseCameraNode:SetCustomExposureCompensation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomExposureCompensation ``

## `` InterchangeBaseCameraNode:SetCustomExposureFstop ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomExposureFstop ``

## `` InterchangeBaseCameraNode:SetCustomExposureISO ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomExposureISO ``

## `` InterchangeBaseCameraNode:SetCustomExposureShutterSpeed ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomExposureShutterSpeed ``

## `` InterchangeBaseCameraNode:SetCustomNearClipPlane ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseCameraNode:SetCustomNearClipPlane ``

## `` InterchangeBaseLightNode:GetCustomIntensity ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:GetCustomIntensity ``

## `` InterchangeBaseLightNode:GetCustomLightColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FLinearColor `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:GetCustomLightColor ``

## `` InterchangeBaseLightNode:GetCustomTemperature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:GetCustomTemperature ``

## `` InterchangeBaseLightNode:GetCustomUseTemperature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:GetCustomUseTemperature ``

## `` InterchangeBaseLightNode:SetCustomIntensity ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:SetCustomIntensity ``

## `` InterchangeBaseLightNode:SetCustomLightColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:SetCustomLightColor ``

## `` InterchangeBaseLightNode:SetCustomTemperature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:SetCustomTemperature ``

## `` InterchangeBaseLightNode:SetCustomUseTemperature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | BaseLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeBaseLightNode:SetCustomUseTemperature ``

## `` InterchangeDecalNode:GetCustomDecalMaterialPathName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:GetCustomDecalMaterialPathName ``

## `` InterchangeDecalNode:GetCustomDecalSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector `` | out | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:GetCustomDecalSize ``

## `` InterchangeDecalNode:GetCustomSortOrder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:GetCustomSortOrder ``

## `` InterchangeDecalNode:SetCustomDecalMaterialPathName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:SetCustomDecalMaterialPathName ``

## `` InterchangeDecalNode:SetCustomDecalSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:SetCustomDecalSize ``

## `` InterchangeDecalNode:SetCustomSortOrder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Decal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeDecalNode:SetCustomSortOrder ``

## `` InterchangeDirectionalLightNode:GetCustomLightSourceAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | DirectionalLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeDirectionalLightNode:GetCustomLightSourceAngle ``

## `` InterchangeDirectionalLightNode:SetCustomLightSourceAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | DirectionalLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeDirectionalLightNode:SetCustomLightSourceAngle ``

## `` InterchangeFunctionCallShaderNode:GetCustomMaterialFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeFunctionCallShaderNode:GetCustomMaterialFunction ``

## `` InterchangeFunctionCallShaderNode:SetCustomMaterialFunction ``

Задать уникальный идентификатор функции материала, на который ссылается выражение вызова функции.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeFunctionCallShaderNode:SetCustomMaterialFunction ``

## `` InterchangeGeometryCacheNode:GetCustomEndFrame ``

Запросить конечный кадр анимированной сетки. Возвращает false, если атрибут не задан.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:GetCustomEndFrame ``

## `` InterchangeGeometryCacheNode:GetCustomFrameRate ``

Запросить частоту кадров анимированной сетки. Возвращает false, если атрибут не задан.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:GetCustomFrameRate ``

## `` InterchangeGeometryCacheNode:GetCustomHasConstantTopology ``

Запросить наличие постоянной топологии в этой анимированной сетке. Возвращает false, если атрибут не задан.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:GetCustomHasConstantTopology ``

## `` InterchangeGeometryCacheNode:GetCustomStartFrame ``

Запросить начальный кадр анимированной сетки. Возвращает false, если атрибут не задан.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:GetCustomStartFrame ``

## `` InterchangeGeometryCacheNode:SetCustomEndFrame ``

Задать конечный кадр анимированной сетки. Возвращает false, если атрибут не удалось задать.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:SetCustomEndFrame ``

## `` InterchangeGeometryCacheNode:SetCustomFrameRate ``

Задать частоту кадров для анимированной сетки. Возвращает false, если атрибут не удалось задать.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:SetCustomFrameRate ``

## `` InterchangeGeometryCacheNode:SetCustomHasConstantTopology ``

Задать атрибут постоянной топологии для этой анимированной сетки. Возвращает false, если атрибут не удалось задать.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:SetCustomHasConstantTopology ``

## `` InterchangeGeometryCacheNode:SetCustomStartFrame ``

Задать начальный кадр анимированной сетки. Возвращает false, если атрибут не удалось задать.

Результат — `` bool ``.

Категория — Interchange | Node | GeometryCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGeometryCacheNode:SetCustomStartFrame ``

## `` InterchangeGroomBindingNode:GetGroomDependencyUid ``

Получить ресурс причёски для создания привязки

Результат — `` bool ``.

Категория — Interchange | Node | Groom Binding.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomBindingNode:GetGroomDependencyUid ``

## `` InterchangeGroomBindingNode:GetTargetMeshDependencyUid ``

Получить целевую сетку для создания привязки

Результат — `` bool ``.

Категория — Interchange | Node | Groom Binding.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomBindingNode:GetTargetMeshDependencyUid ``

## `` InterchangeGroomBindingNode:SetGroomDependencyUid ``

Задать ресурс причёски для создания привязки

Результат — `` bool ``.

Категория — Interchange | Node | Groom Binding.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeGroomBindingNode:SetGroomDependencyUid ``

## `` InterchangeGroomBindingNode:SetTargetMeshDependencyUid ``

Задать целевую сетку для создания привязки

Результат — `` bool ``.

Категория — Interchange | Node | Groom Binding.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeGroomBindingNode:SetTargetMeshDependencyUid ``

## `` InterchangeGroomComponentNode:GetGroomBindingDependencyUid ``

Получить ресурс привязки причёски для применения к компоненту причёски

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Groom.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomComponentNode:GetGroomBindingDependencyUid ``

## `` InterchangeGroomComponentNode:GetGroomDependencyUid ``

Получить ресурс причёски для применения к компоненту причёски

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Groom.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomComponentNode:GetGroomDependencyUid ``

## `` InterchangeGroomComponentNode:SetGroomBindingDependencyUid ``

Задать ресурс привязки причёски для применения к компоненту причёски

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Groom.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeGroomComponentNode:SetGroomBindingDependencyUid ``

## `` InterchangeGroomComponentNode:SetGroomDependencyUid ``

Задать ресурс причёски для применения к компоненту причёски

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Groom.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeGroomComponentNode:SetGroomDependencyUid ``

## `` InterchangeGroomNode:GetCustomEndFrame ``

Получить индекс конечного кадра анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:GetCustomEndFrame ``

## `` InterchangeGroomNode:GetCustomFrameRate ``

Получить частоту кадров анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:GetCustomFrameRate ``

## `` InterchangeGroomNode:GetCustomGroomCacheAttributes ``

Получить анимированные атрибуты причёски

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeGroomCacheAttributes `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:GetCustomGroomCacheAttributes ``

## `` InterchangeGroomNode:GetCustomNumFrames ``

Получить количество кадров в анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:GetCustomNumFrames ``

## `` InterchangeGroomNode:GetCustomStartFrame ``

Получить индекс начального кадра анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:GetCustomStartFrame ``

## `` InterchangeGroomNode:SetCustomEndFrame ``

Задать индекс конечного кадра анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetCustomEndFrame ``

## `` InterchangeGroomNode:SetCustomFrameRate ``

Установить частоту кадров анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetCustomFrameRate ``

## `` InterchangeGroomNode:SetCustomGroomCacheAttributes ``

Задать атрибуты анимации причёски

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeGroomCacheAttributes `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetCustomGroomCacheAttributes ``

## `` InterchangeGroomNode:SetCustomNumFrames ``

Задать количество кадров в анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetCustomNumFrames ``

## `` InterchangeGroomNode:SetCustomStartFrame ``

Задать индекс начального кадра анимации

Результат — `` bool ``.

Категория — Interchange | Node | Groom Cache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetCustomStartFrame ``

## `` InterchangeGroomNode:SetPayloadKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Groom.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PayloadKey `` | `` FString `` | — | — |
| `` PayLoadType `` | `` EInterchangeGroomPayLoadType `` | — | `` STATIC `` |

`` /Script/InterchangeNodes.InterchangeGroomNode:SetPayloadKey ``

## `` InterchangeInstancedStaticMeshComponentNode:AddInstanceTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeInstancedStaticMeshComponentNode:AddInstanceTransform ``

## `` InterchangeInstancedStaticMeshComponentNode:AddInstanceTransforms ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInstanceTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeInstancedStaticMeshComponentNode:AddInstanceTransforms ``

## `` InterchangeInstancedStaticMeshComponentNode:GetCustomInstancedAssetUid ``

Узнать, экземпляр какого ресурса создаёт узел сцены, если это происходит. Возвращает значение false, если атрибут не был задан ранее.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeInstancedStaticMeshComponentNode:GetCustomInstancedAssetUid ``

## `` InterchangeInstancedStaticMeshComponentNode:GetInstanceTransforms ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutInstanceTransforms `` | `` TArray<FTransform> `` | out | — |

`` /Script/InterchangeNodes.InterchangeInstancedStaticMeshComponentNode:GetInstanceTransforms ``

## `` InterchangeInstancedStaticMeshComponentNode:SetCustomInstancedAssetUid ``

Добавить ресурс для создания экземпляра для этого узла сцены.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeInstancedStaticMeshComponentNode:SetCustomInstancedAssetUid ``

## `` InterchangeJointNode:GetBindPoseGlobalTransform ``

Получить глобальное преобразование узла сцены в позе привязки. Это значение вычисляется на основе локальных преобразований всех родительских поз привязки.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` GlobalOffsetTransform `` | `` FTransform `` | out, reference, const | — |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetBindPoseGlobalTransform ``

## `` InterchangeJointNode:GetBindPoseLocalTransform ``

Получить локальное преобразование узла сцены в связанной позе.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetBindPoseLocalTransform ``

## `` InterchangeJointNode:GetGlobalBindPoseReferenceFromMeshUID ``

Получить глобальную ссылку привязки позы для указанного MeshUID.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshUID `` | `` FString `` | — | — |
| `` GlobalBindPoseReference `` | `` FMatrix `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetGlobalBindPoseReferenceFromMeshUID ``

## `` InterchangeJointNode:GetGlobalMatrixForT0Rebinding ``

Получает матрицу глобальной трансформации, используемую для повторной привязки T0.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FMatrix `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetGlobalMatrixForT0Rebinding ``

## `` InterchangeJointNode:GetHasInvalidBindPose ``

Получает сведения о наличии недопустимой привязки позы у шарнира (если использовался блок задания значения, иначе возвращает false, и расчёт T0 предполагает, что bHasInvalidBindPose == false).

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHasInvalidBindPose `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetHasInvalidBindPose ``

## `` InterchangeJointNode:GetTimeZeroGlobalTransform ``

Получить глобальное преобразование узла сцены с нулевым временем. Это значение вычисляется на основе локальных преобразований всех родительских узлов сцены с нулевым временем.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` GlobalOffsetTransform `` | `` FTransform `` | out, reference, const | — |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetTimeZeroGlobalTransform ``

## `` InterchangeJointNode:GetTimeZeroLocalTransform ``

Получить локальное преобразование узла сцены с нулевым временем.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeJointNode:GetTimeZeroLocalTransform ``

## `` InterchangeJointNode:SetBindPoseLocalTransform ``

Задать локальное преобразование узла сцены в позе привязки.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeJointNode:SetBindPoseLocalTransform ``

## `` InterchangeJointNode:SetGlobalMatrixForT0Rebinding ``

Задаёт матрицу глобальной трансформации, используемую для повторной привязки T0.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FMatrix `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeJointNode:SetGlobalMatrixForT0Rebinding ``

## `` InterchangeJointNode:SetHasInvalidBindPose ``

Задаётся, если у шарнира недействительная поза привязки. Если скелет содержит хотя бы 1 шарнир с недействительной позой привязки, будет настроено автоматическое использование T0.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHasInvalidBindPose `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeJointNode:SetHasInvalidBindPose ``

## `` InterchangeJointNode:SetMeshUIDToGlobalBindPoseReferenceMap ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMeshToGlobalBindPoseReferences `` | `` TMap<FString,FMatrix> `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeJointNode:SetMeshUIDToGlobalBindPoseReferenceMap ``

## `` InterchangeJointNode:SetTimeZeroLocalTransform ``

Задать локальное преобразование узла сцены с нулевым временем.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeJointNode:SetTimeZeroLocalTransform ``

## `` InterchangeLightNode:GetCustomAttenuationRadius ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomAttenuationRadius ``

## `` InterchangeLightNode:GetCustomIESBrightnessScale ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomIESBrightnessScale ``

## `` InterchangeLightNode:GetCustomIESTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomIESTexture ``

## `` InterchangeLightNode:GetCustomIntensityUnits ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeLightUnits `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomIntensityUnits ``

## `` InterchangeLightNode:GetCustomRotation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FRotator `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomRotation ``

## `` InterchangeLightNode:GetCustomUseIESBrightness ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeLightNode:GetCustomUseIESBrightness ``

## `` InterchangeLightNode:SetCustomAttenuationRadius ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomAttenuationRadius ``

## `` InterchangeLightNode:SetCustomIESBrightnessScale ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |
| `` bAddApplyDelegate `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomIESBrightnessScale ``

## `` InterchangeLightNode:SetCustomIESTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomIESTexture ``

## `` InterchangeLightNode:SetCustomIntensityUnits ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeLightUnits `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomIntensityUnits ``

## `` InterchangeLightNode:SetCustomRotation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FRotator `` | out, reference, const | — |
| `` bAddApplyDelegate `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomRotation ``

## `` InterchangeLightNode:SetCustomUseIESBrightness ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Light.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |
| `` bAddApplyDelegate `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeLightNode:SetCustomUseIESBrightness ``

## `` InterchangeMaterialInstanceNode:AddScalarParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:AddScalarParameterValue ``

## `` InterchangeMaterialInstanceNode:AddStaticSwitchParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:AddStaticSwitchParameterValue ``

## `` InterchangeMaterialInstanceNode:AddTextureParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:AddTextureParameterValue ``

## `` InterchangeMaterialInstanceNode:AddVectorParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:AddVectorParameterValue ``

## `` InterchangeMaterialInstanceNode:GetCustomBlendMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetCustomBlendMode ``

## `` InterchangeMaterialInstanceNode:GetCustomEnableTessellation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetCustomEnableTessellation ``

## `` InterchangeMaterialInstanceNode:GetCustomParent ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetCustomParent ``

## `` InterchangeMaterialInstanceNode:GetCustomTwoSided ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetCustomTwoSided ``

## `` InterchangeMaterialInstanceNode:GetScalarParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetScalarParameterValue ``

## `` InterchangeMaterialInstanceNode:GetStaticSwitchParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetStaticSwitchParameterValue ``

## `` InterchangeMaterialInstanceNode:GetTextureParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetTextureParameterValue ``

## `` InterchangeMaterialInstanceNode:GetVectorParameterValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FLinearColor `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:GetVectorParameterValue ``

## `` InterchangeMaterialInstanceNode:SetCustomBlendMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:SetCustomBlendMode ``

## `` InterchangeMaterialInstanceNode:SetCustomEnableTessellation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:SetCustomEnableTessellation ``

## `` InterchangeMaterialInstanceNode:SetCustomParent ``

Путь к существующему материалу или уникальному идентификатору ShaderGraphNode

Результат — `` bool ``.

Категория — Interchange | Node | Material Instance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:SetCustomParent ``

## `` InterchangeMaterialInstanceNode:SetCustomTwoSided ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialInstanceNode:SetCustomTwoSided ``

## `` InterchangeMaterialReferenceNode:GetCustomContentPath ``

Получает путь к контенту целевого материала (например, "/Game/MyFolder/Red.Red")

Результат — `` bool ``.

Категория — Interchange | Node | Material Reference.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMaterialReferenceNode:GetCustomContentPath ``

## `` InterchangeMaterialReferenceNode:SetCustomContentPath ``

Задаёт путь к контенту целевого материала (например, "/Game/MyFolder/Red.Red")

Результат — `` bool ``.

Категория — Interchange | Node | Material Reference.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMaterialReferenceNode:SetCustomContentPath ``

## `` InterchangeMeshBundleNode:AddMeshNodeTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshNodeUid `` | `` FString `` | — | — |
| `` Transform `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:AddMeshNodeTransform ``

## `` InterchangeMeshBundleNode:AddMeshNodeTransforms ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshNodeUid `` | `` FString `` | — | — |
| `` Transforms `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:AddMeshNodeTransforms ``

## `` InterchangeMeshBundleNode:GetCustomSkeletonDependencyUid ``

Получить уникальный идентификатор зависимости скелета для этого пакета. Возвращает значение false, если не задано.

Результат — `` bool ``.

Категория — Interchange | Node | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:GetCustomSkeletonDependencyUid ``

## `` InterchangeMeshBundleNode:GetMeshNodeTransforms ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshNodeUid `` | `` FString `` | — | — |
| `` OutNodeTransforms `` | `` TArray<FTransform> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:GetMeshNodeTransforms ``

## `` InterchangeMeshBundleNode:GetMeshNodeUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMeshNodeUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:GetMeshNodeUids ``

## `` InterchangeMeshBundleNode:RemoveMeshNodeUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshLODNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:RemoveMeshNodeUid ``

## `` InterchangeMeshBundleNode:ResetMeshNodeUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:ResetMeshNodeUids ``

## `` InterchangeMeshBundleNode:SetCustomSkeletonDependencyUid ``

Задать уникальный идентификатор зависимости скелета. Если задано, этот пакет представляет собой группу обтянутых сеток.

Результат — `` bool ``.

Категория — Interchange | Node | MeshBundle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshBundleNode:SetCustomSkeletonDependencyUid ``

## `` InterchangeMeshLODContainerNode:AddMeshForLODIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LODIndex `` | `` int32 `` | const | — |
| `` MeshUid `` | `` FString `` | — | — |
| `` Transform `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:AddMeshForLODIndex ``

## `` InterchangeMeshLODContainerNode:AddMeshLODNodeUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshLODNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:AddMeshLODNodeUid ``

## `` InterchangeMeshLODContainerNode:GetAllReferencedMeshUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMeshUids `` | `` TSet<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:GetAllReferencedMeshUids ``

## `` InterchangeMeshLODContainerNode:GetMeshLODNodeUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMeshLODNodeUid `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:GetMeshLODNodeUids ``

## `` InterchangeMeshLODContainerNode:RemoveMeshLODNodeUid ``

Завершить, если функции устарели

Результат — `` bool ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshLODNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:RemoveMeshLODNodeUid ``

## `` InterchangeMeshLODContainerNode:ResetMeshLODNodeUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component | LODContainer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeNodes.InterchangeMeshLODContainerNode:ResetMeshLODNodeUids ``

## `` InterchangeMeshNode:AddAssemblyPartDependencyUid ``

Добавить к этому объекту указанную зависимость части сборки Nanite.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:AddAssemblyPartDependencyUid ``

## `` InterchangeMeshNode:GetAssemblyPartDependencies ``

Получить зависимости части сборки Nanite для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencies `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetAssemblyPartDependencies ``

## `` InterchangeMeshNode:GetAssemblyPartDependenciesCount ``

Получить количество зависимостей части сборки Nanite для этого объекта.

Результат — `` int32 ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:GetAssemblyPartDependenciesCount ``

## `` InterchangeMeshNode:GetAssemblyPartDependency ``

Получить указанную зависимость части сборки Nanite для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetAssemblyPartDependency ``

## `` InterchangeMeshNode:GetCustomBoundingBox ``

Запросить ограничительную область этой сетки. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FBox `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomBoundingBox ``

## `` InterchangeMeshNode:GetCustomCollisionType ``

Получить тип форм коллизий,которые нужно сгенерировать из этой сетки.
Примечание: этот механизм отличается от системы префиксов имён форм коллизий, используемой в FBX. На данный момент эти
формы коллизий используются только для статичной сетки, сгенерированной из текущего узла сетки

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeMeshCollision `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomCollisionType ``

## `` InterchangeMeshNode:GetCustomHasSmoothGroup ``

Запросить наличие групп сглаживания в этой сетке. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomHasSmoothGroup ``

## `` InterchangeMeshNode:GetCustomHasVertexBinormal ``

Запросить наличие бинормалей вершин в этой сетке. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomHasVertexBinormal ``

## `` InterchangeMeshNode:GetCustomHasVertexColor ``

Запросить наличие цветов вершин в этой сетке. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomHasVertexColor ``

## `` InterchangeMeshNode:GetCustomHasVertexNormal ``

Запросить наличие нормалей вершин в этой сетке. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomHasVertexNormal ``

## `` InterchangeMeshNode:GetCustomHasVertexTangent ``

Запросить наличие касательных вершин в этой сетке. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomHasVertexTangent ``

## `` InterchangeMeshNode:GetCustomPolygonCount ``

Запросить количество полигонов этой сетки. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomPolygonCount ``

## `` InterchangeMeshNode:GetCustomUVCount ``

Запросить количество UV-развёрток для этой сетки. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomUVCount ``

## `` InterchangeMeshNode:GetCustomVertexCount ``

Запросить количество вершин для этой сетки. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetCustomVertexCount ``

## `` InterchangeMeshNode:GetMorphTargetDependeciesCount ``

Получить количество зависимостей целевых объектов морфинга для этого объекта.

Результат — `` int32 ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:GetMorphTargetDependeciesCount ``

## `` InterchangeMeshNode:GetMorphTargetDependencies ``

Получить все зависимости целевых объектов морфинга для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencies `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetMorphTargetDependencies ``

## `` InterchangeMeshNode:GetMorphTargetDependency ``

Получить указанную зависимость целевого объекта морфинга для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetMorphTargetDependency ``

## `` InterchangeMeshNode:GetMorphTargetName ``

Получить название целевого объекта морфинга.
Вернуть значение true, если атрибут MorphTargetName будет успешно получен.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMorphTargetName `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetMorphTargetName ``

## `` InterchangeMeshNode:GetSceneInstanceUid ``

Получить экземпляр ресурса, на который ссылается этот узел сцены.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSceneInstanceUid ``

## `` InterchangeMeshNode:GetSceneInstanceUids ``

Получить экземпляры ресурсов, на которые ссылается этот узел сцены.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencies `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSceneInstanceUids ``

## `` InterchangeMeshNode:GetSceneInstanceUidsCount ``

Получить количество узлов сцены, создающих экземпляры этой сетки.

Результат — `` int32 ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSceneInstanceUidsCount ``

## `` InterchangeMeshNode:GetSkeletonDependeciesCount ``

Получить количество зависимостей скелета для этого объекта.

Результат — `` int32 ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSkeletonDependeciesCount ``

## `` InterchangeMeshNode:GetSkeletonDependencies ``

Получить зависимость скелета для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencies `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSkeletonDependencies ``

## `` InterchangeMeshNode:GetSkeletonDependency ``

Получить указанную зависимость скелета для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSkeletonDependency ``

## `` InterchangeMeshNode:GetSlotMaterialDependencies ``

Получить таблицу соответствия между названиями ячеек и назначенными материалами для данного объекта.

Результат — `` void ``.

Категория — Interchange | Node | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMaterialDependencies `` | `` TMap<FString,FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSlotMaterialDependencies ``

## `` InterchangeMeshNode:GetSlotMaterialDependencyUid ``

Получить указанную зависимость материала для заданной ячейки этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |
| `` OutMaterialDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:GetSlotMaterialDependencyUid ``

## `` InterchangeMeshNode:IsMorphTarget ``

Вернуть значение true, если этот узел представляет целевой объект морфинга.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:IsMorphTarget ``

## `` InterchangeMeshNode:IsSkinnedMesh ``

Вернуть значение true, если этот узел представляет собой обтянутую сетку.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeMeshNode:IsSkinnedMesh ``

## `` InterchangeMeshNode:RemoveAssemblyPartDependencyUid ``

Удалить указанную зависимость части сборки Nanite для этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:RemoveAssemblyPartDependencyUid ``

## `` InterchangeMeshNode:RemoveMorphTargetDependencyUid ``

Удалить указанную зависимость целевого объекта морфинга из этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:RemoveMorphTargetDependencyUid ``

## `` InterchangeMeshNode:RemoveSceneInstanceUid ``

Удалить указанный экземпляр ресурса, на который ссылается этот узел сцены.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:RemoveSceneInstanceUid ``

## `` InterchangeMeshNode:RemoveSkeletonDependencyUid ``

Удалить указанную зависимость скелета из этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:RemoveSkeletonDependencyUid ``

## `` InterchangeMeshNode:RemoveSlotMaterialDependencyUid ``

Удалить из этого объекта зависимость материала, связанную с названием данной ячейки.

Результат — `` bool ``.

Категория — Interchange | Node | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:RemoveSlotMaterialDependencyUid ``

## `` InterchangeMeshNode:SetCustomBoundingBox ``

Задать ограничительную область этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FBox `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomBoundingBox ``

## `` InterchangeMeshNode:SetCustomCollisionType ``

Задать тип форм коллизий, которые нужно сгенерировать из этой сетки.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeMeshCollision `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomCollisionType ``

## `` InterchangeMeshNode:SetCustomHasSmoothGroup ``

Задать атрибут группы сглаживания этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomHasSmoothGroup ``

## `` InterchangeMeshNode:SetCustomHasVertexBinormal ``

Задать атрибут бинормали вершины этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomHasVertexBinormal ``

## `` InterchangeMeshNode:SetCustomHasVertexColor ``

Задать атрибут цвета вершины этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomHasVertexColor ``

## `` InterchangeMeshNode:SetCustomHasVertexNormal ``

Задать атрибут нормали вершины этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomHasVertexNormal ``

## `` InterchangeMeshNode:SetCustomHasVertexTangent ``

Задать атрибут касательной вершины этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomHasVertexTangent ``

## `` InterchangeMeshNode:SetCustomPolygonCount ``

Задать количество полигонов этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomPolygonCount ``

## `` InterchangeMeshNode:SetCustomUVCount ``

Задать атрибут количества UV-развёрток для этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomUVCount ``

## `` InterchangeMeshNode:SetCustomVertexCount ``

Задать количество вершин для этой сетки. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetCustomVertexCount ``

## `` InterchangeMeshNode:SetMorphTarget ``

Задать атрибут IsMorphTarget, определяющий статус этого узла как целевого объекта морфинга.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsMorphTarget `` | `` bool `` | const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetMorphTarget ``

## `` InterchangeMeshNode:SetMorphTargetDependencyUid ``

Добавить к этому объекту указанную зависимость целевого объекта морфинга.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetMorphTargetDependencyUid ``

## `` InterchangeMeshNode:SetMorphTargetName ``

Задать атрибут MorphTargetName, определяющий название целевого объекта морфинга.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MorphTargetName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetMorphTargetName ``

## `` InterchangeMeshNode:SetPayLoadKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Mesh.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PayLoadKey `` | `` FString `` | — | — |
| `` PayLoadType `` | `` EInterchangeMeshPayLoadType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetPayLoadKey ``

## `` InterchangeMeshNode:SetSceneInstanceUid ``

Добавить указанный экземпляр ресурса, на который ссылается этот узел сцены.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetSceneInstanceUid ``

## `` InterchangeMeshNode:SetSkeletonDependencyUid ``

Добавить к этому объекту указанную зависимость скелета.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetSkeletonDependencyUid ``

## `` InterchangeMeshNode:SetSkinnedMesh ``

Задать атрибут IsSkinnedMesh, чтобы определить, представляет данный узел обтянутую сетку или нет.

Результат — `` bool ``.

Категория — Interchange | Node | Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsSkinnedMesh `` | `` bool `` | const | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetSkinnedMesh ``

## `` InterchangeMeshNode:SetSlotMaterialDependencyUid ``

Добавить указанную зависимость материала к названию определённой ячейки данного объекта.

Результат — `` bool ``.

Категория — Interchange | Node | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |
| `` MaterialDependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeMeshNode:SetSlotMaterialDependencyUid ``

## `` InterchangePhysicalCameraNode:GetCustomDepthOfFieldFstop ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomDepthOfFieldFstop ``

## `` InterchangePhysicalCameraNode:GetCustomEnableDepthOfField ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomEnableDepthOfField ``

## `` InterchangePhysicalCameraNode:GetCustomFocalLength ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomFocalLength ``

## `` InterchangePhysicalCameraNode:GetCustomFocusDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomFocusDistance ``

## `` InterchangePhysicalCameraNode:GetCustomSensorHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomSensorHeight ``

## `` InterchangePhysicalCameraNode:GetCustomSensorHorizontalOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomSensorHorizontalOffset ``

## `` InterchangePhysicalCameraNode:GetCustomSensorVerticalOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomSensorVerticalOffset ``

## `` InterchangePhysicalCameraNode:GetCustomSensorWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:GetCustomSensorWidth ``

## `` InterchangePhysicalCameraNode:SetCustomDepthOfFieldFstop ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomDepthOfFieldFstop ``

## `` InterchangePhysicalCameraNode:SetCustomEnableDepthOfField ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomEnableDepthOfField ``

## `` InterchangePhysicalCameraNode:SetCustomFocalLength ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomFocalLength ``

## `` InterchangePhysicalCameraNode:SetCustomFocusDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomFocusDistance ``

## `` InterchangePhysicalCameraNode:SetCustomSensorHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomSensorHeight ``

## `` InterchangePhysicalCameraNode:SetCustomSensorHorizontalOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomSensorHorizontalOffset ``

## `` InterchangePhysicalCameraNode:SetCustomSensorVerticalOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomSensorVerticalOffset ``

## `` InterchangePhysicalCameraNode:SetCustomSensorWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangePhysicalCameraNode:SetCustomSensorWidth ``

## `` InterchangePointLightNode:GetCustomLightFalloffExponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:GetCustomLightFalloffExponent ``

## `` InterchangePointLightNode:GetCustomSourceRadius ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:GetCustomSourceRadius ``

## `` InterchangePointLightNode:GetCustomUseInverseSquaredFalloff ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:GetCustomUseInverseSquaredFalloff ``

## `` InterchangePointLightNode:SetCustomLightFalloffExponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:SetCustomLightFalloffExponent ``

## `` InterchangePointLightNode:SetCustomSourceRadius ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:SetCustomSourceRadius ``

## `` InterchangePointLightNode:SetCustomUseInverseSquaredFalloff ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | PointLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangePointLightNode:SetCustomUseInverseSquaredFalloff ``

## `` InterchangeRectLightNode:GetCustomSourceHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | RectLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeRectLightNode:GetCustomSourceHeight ``

## `` InterchangeRectLightNode:GetCustomSourceWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | RectLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeRectLightNode:GetCustomSourceWidth ``

## `` InterchangeRectLightNode:SetCustomSourceHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | RectLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeRectLightNode:SetCustomSourceHeight ``

## `` InterchangeRectLightNode:SetCustomSourceWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | RectLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeRectLightNode:SetCustomSourceWidth ``

## `` InterchangeSceneComponentNode:AddComponentUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:AddComponentUid ``

## `` InterchangeSceneComponentNode:GetComponentUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutComponentUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:GetComponentUids ``

## `` InterchangeSceneComponentNode:GetCustomComponentVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:GetCustomComponentVisibility ``

## `` InterchangeSceneComponentNode:GetCustomLocalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:GetCustomLocalTransform ``

## `` InterchangeSceneComponentNode:GetParentSceneNodeAndTransform ``

Получает SceneNode, которому принадлежит SceneComponentNode, а также рассчитывает GlobalTransform в пространстве SceneNode.

Результат — `` UInterchangeSceneNode* ``.

Категория — Interchange | Scene | Component | Instanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` SceneNodeTransform `` | `` FTransform `` | out | — |
| `` bForceRecache `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:GetParentSceneNodeAndTransform ``

## `` InterchangeSceneComponentNode:SetCustomComponentVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:SetCustomComponentVisibility ``

## `` InterchangeSceneComponentNode:SetCustomLocalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneComponentNode:SetCustomLocalTransform ``

## `` InterchangeSceneNode:AddComponentUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:AddComponentUid ``

## `` InterchangeSceneNode:AddSpecializedType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpecializedType `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:AddSpecializedType ``

## `` InterchangeSceneNode:GetAnimationCurveTypeForCurveName ``

Получает тип кривой анимации для заданного CurveName.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurveName `` | `` FString `` | — | — |
| `` OutCurveAnimationType `` | `` EInterchangeAnimationPayLoadType `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetAnimationCurveTypeForCurveName ``

## `` InterchangeSceneNode:GetComponentUids ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutComponentUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetComponentUids ``

## `` InterchangeSceneNode:GetCustomActorVisibility ``

Получает информацию о требованиях к видимости акторов, появляющихся из этого узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOutIsVisible `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomActorVisibility ``

## `` InterchangeSceneNode:GetCustomAnimationAssetUidToPlay ``

Получить ресурс анимации для воспроизведения этим узлом сцены.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomAnimationAssetUidToPlay ``

## `` InterchangeSceneNode:GetCustomAssetInstanceUid ``

Узнать, экземпляр какого ресурса создаёт узел сцены, если это происходит. Возвращает false, если атрибут не был задан ранее.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomAssetInstanceUid ``

## `` InterchangeSceneNode:GetCustomBindPoseGlobalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` GlobalOffsetTransform `` | `` FTransform `` | out, reference, const | — |
| `` AttributeValue `` | `` FTransform `` | out | — |
| `` bForceRecache `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomBindPoseGlobalTransform ``

## `` InterchangeSceneNode:GetCustomBindPoseLocalTransform ``

UInterchangeJointNode перестаёт поддерживаться

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomBindPoseLocalTransform ``

## `` InterchangeSceneNode:GetCustomComponentVisibility ``

Получает информацию, должны ли быть видимы компоненты, появляющиеся из этого узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOutIsVisible `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomComponentVisibility ``

## `` InterchangeSceneNode:GetCustomDoNotInstantiateInLevel ``

Возвращает, был ли узел сцены частью именованной группы уровней детализации, указывая, должен ли он отображаться в сцене.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOutDoNotInstantiateInLevel `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomDoNotInstantiateInLevel ``

## `` InterchangeSceneNode:GetCustomGeometricTransform ``

Получить геометрическое смещение. Любая сетка, прикреплённая к этому узлу сцены, будет смещена с помощью этого преобразования.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomGeometricTransform ``

## `` InterchangeSceneNode:GetCustomGlobalMatrixForT0Rebinding ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FMatrix `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomGlobalMatrixForT0Rebinding ``

## `` InterchangeSceneNode:GetCustomGlobalTransform ``

Получить глобальное преобразование узла сцены по умолчанию. Это значение вычисляется на основе локальных преобразований всех узлов родительской сцены.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` GlobalOffsetTransform `` | `` FTransform `` | out, reference, const | — |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomGlobalTransform ``

## `` InterchangeSceneNode:GetCustomHasBindPose ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHasBindPose `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomHasBindPose ``

## `` InterchangeSceneNode:GetCustomIsSceneRoot ``

Получает IsSceneRoot, который указывает, является SceneNode корневым узлом сцены или нет.

Результат — `` bool ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IsSceneRoot `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomIsSceneRoot ``

## `` InterchangeSceneNode:GetCustomLocalTransform ``

Получить локальное преобразование узла сцены по умолчанию.
Преобразование по умолчанию — это локальное преобразование узла (без позы привязки, без расчёта времени).

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomLocalTransform ``

## `` InterchangeSceneNode:GetCustomPivotNodeTransform ``

Получить геометрическое смещение поворота узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomPivotNodeTransform ``

## `` InterchangeSceneNode:GetCustomTimeZeroGlobalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` GlobalOffsetTransform `` | `` FTransform `` | out, reference, const | — |
| `` AttributeValue `` | `` FTransform `` | out | — |
| `` bForceRecache `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomTimeZeroGlobalTransform ``

## `` InterchangeSceneNode:GetCustomTimeZeroLocalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetCustomTimeZeroLocalTransform ``

## `` InterchangeSceneNode:GetGlobalBindPoseReferenceForMeshUID ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshUID `` | `` FString `` | — | — |
| `` GlobalBindPoseReference `` | `` FMatrix `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetGlobalBindPoseReferenceForMeshUID ``

## `` InterchangeSceneNode:GetMorphTargetCurveWeights ``

Получить MorphTargets и их веса.

Результат — `` void ``.

Категория — Interchange | Node | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMorphTargetCurveWeights `` | `` TMap<FString,float> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetMorphTargetCurveWeights ``

## `` InterchangeSceneNode:GetSlotMaterialDependencies ``

Получить таблицу соответствия между названиями ячеек и назначенными материалами для данного объекта.

Результат — `` void ``.

Категория — Interchange | Node | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMaterialDependencies `` | `` TMap<FString,FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetSlotMaterialDependencies ``

## `` InterchangeSceneNode:GetSlotMaterialDependencyUid ``

Получить зависимость материала для заданной ячейки этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |
| `` OutMaterialDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetSlotMaterialDependencyUid ``

## `` InterchangeSceneNode:GetSpecializedType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutSpecializedType `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetSpecializedType ``

## `` InterchangeSceneNode:GetSpecializedTypeCount ``

Получить специализированный тип, который представляет этот узел сцены (например, шарнир или LODGroup).

Результат — `` int32 ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeSceneNode:GetSpecializedTypeCount ``

## `` InterchangeSceneNode:GetSpecializedTypes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutSpecializedTypes `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:GetSpecializedTypes ``

## `` InterchangeSceneNode:IsSpecializedTypeContains ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpecializedType `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:IsSpecializedTypeContains ``

## `` InterchangeSceneNode:RemoveSlotMaterialDependencyUid ``

Удалить из этого объекта зависимость материала, связанную с названием данной ячейки.

Результат — `` bool ``.

Категория — Interchange | Node | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:RemoveSlotMaterialDependencyUid ``

## `` InterchangeSceneNode:RemoveSpecializedType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpecializedType `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:RemoveSpecializedType ``

## `` InterchangeSceneNode:SetAnimationCurveTypeForCurveName ``

Задаёт тип кривой анимации для заданного CurveName (StepCurve или Curve). (Используется главным образом для отслеживания типов анимации пользовательских атрибутов)

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurveName `` | `` FString `` | — | — |
| `` AnimationCurveType `` | `` EInterchangeAnimationPayLoadType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetAnimationCurveTypeForCurveName ``

## `` InterchangeSceneNode:SetCustomActorVisibility ``

Устанавливает, должны ли быть видимы акторы, появляющиеся из этого узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsVisible `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomActorVisibility ``

## `` InterchangeSceneNode:SetCustomAnimationAssetUidToPlay ``

Задать ресурс анимации для воспроизведения этим узлом сцены. Актуально только для SkeletalMeshActors (SceneNodes, которые создают экземпляры скелетных сеток).

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomAnimationAssetUidToPlay ``

## `` InterchangeSceneNode:SetCustomAssetInstanceUid ``

Добавить ресурс для создания экземпляра для этого узла сцены.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomAssetInstanceUid ``

## `` InterchangeSceneNode:SetCustomBindPoseLocalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |
| `` bResetCache `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomBindPoseLocalTransform ``

## `` InterchangeSceneNode:SetCustomComponentVisibility ``

Устанавливает, должны ли быть видимы компоненты, появляющиеся из этого узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsVisible `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomComponentVisibility ``

## `` InterchangeSceneNode:SetCustomDoNotInstantiateInLevel ``

Устанавливает, был ли узел сцены частью именованной группы уровней детализации, указывая, должен ли он отображаться в сцене.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInDoNotInstantiateInLevel `` | `` bool `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomDoNotInstantiateInLevel ``

## `` InterchangeSceneNode:SetCustomGeometricTransform ``

Задать геометрическое смещение. Любая сетка, прикреплённая к этому узлу сцены, будет смещена с помощью этого преобразования.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomGeometricTransform ``

## `` InterchangeSceneNode:SetCustomGlobalMatrixForT0Rebinding ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FMatrix `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomGlobalMatrixForT0Rebinding ``

## `` InterchangeSceneNode:SetCustomHasBindPose ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHasBindPose `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomHasBindPose ``

## `` InterchangeSceneNode:SetCustomIsSceneRoot ``

Определяет IsSceneRootNode, который указывает, является ли SceneNode корневым узлом сцены.

Результат — `` bool ``.

Категория — Interchange | Scene | Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IsSceneRoot `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomIsSceneRoot ``

## `` InterchangeSceneNode:SetCustomLocalTransform ``

Установить локальное преобразование узла сцены по умолчанию.
Преобразование по умолчанию — это локальное преобразование узла (без позы привязки, без расчёта времени).

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomLocalTransform ``

## `` InterchangeSceneNode:SetCustomPivotNodeTransform ``

Задать геометрическое смещение поворота узла.

Результат — `` bool ``.

Категория — Interchange | Node | Scene.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomPivotNodeTransform ``

## `` InterchangeSceneNode:SetCustomTimeZeroLocalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |
| `` bResetCache `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetCustomTimeZeroLocalTransform ``

## `` InterchangeSceneNode:SetGlobalBindPoseReferenceForMeshUIDs ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Joint.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GlobalBindPoseReferenceForMeshUIDs `` | `` TMap<FString,FMatrix> `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetGlobalBindPoseReferenceForMeshUIDs ``

## `` InterchangeSceneNode:SetMorphTargetCurveWeight ``

Установить MorphTarget с заданным весом.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MorphTargetName `` | `` FString `` | — | — |
| `` Weight `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetMorphTargetCurveWeight ``

## `` InterchangeSceneNode:SetSlotMaterialDependencyUid ``

Добавить указанную зависимость материала к названию определённой ячейки данного объекта.

Результат — `` bool ``.

Категория — Interchange | Node | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotName `` | `` FString `` | — | — |
| `` MaterialDependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneNode:SetSlotMaterialDependencyUid ``

## `` InterchangeSceneVariantSetsNode:AddCustomVariantSetUid ``

Добавить уникальный идентификатор заданного VariantSet к этому объекту.

Результат — `` bool ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneVariantSetsNode:AddCustomVariantSetUid ``

## `` InterchangeSceneVariantSetsNode:GetCustomVariantSetUid ``

Получить уникальный идентификатор указанного VariantSet для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutVariantUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneVariantSetsNode:GetCustomVariantSetUid ``

## `` InterchangeSceneVariantSetsNode:GetCustomVariantSetUidCount ``

Получить количество VariantSet для этого объекта.

Результат — `` int32 ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeSceneVariantSetsNode:GetCustomVariantSetUidCount ``

## `` InterchangeSceneVariantSetsNode:GetCustomVariantSetUids ``

Получить все уникальные идентификаторы VariantSet для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutVariantUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSceneVariantSetsNode:GetCustomVariantSetUids ``

## `` InterchangeSceneVariantSetsNode:RemoveCustomVariantSetUid ``

Удалить уникальный идентификатор указанного VariantSet из этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSceneVariantSetsNode:RemoveCustomVariantSetUid ``

## `` InterchangeShaderGraphNode:GetCustomBlendMode ``

Установить режим смешивания с помощью EBlendMode, чтобы избежать зависимости от движка.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomBlendMode ``

## `` InterchangeShaderGraphNode:GetCustomDisplacementCenterMode ``

Установить центр смещения

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomDisplacementCenterMode ``

## `` InterchangeShaderGraphNode:GetCustomDisplacementMagnitude ``

Задать величину смещения

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomDisplacementMagnitude ``

## `` InterchangeShaderGraphNode:GetCustomIsAShaderFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomIsAShaderFunction ``

## `` InterchangeShaderGraphNode:GetCustomOpacityMaskClipValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomOpacityMaskClipValue ``

## `` InterchangeShaderGraphNode:GetCustomScreenSpaceReflections ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomScreenSpaceReflections ``

## `` InterchangeShaderGraphNode:GetCustomTwoSided ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomTwoSided ``

## `` InterchangeShaderGraphNode:GetCustomTwoSidedTransmission ``

Применяет двусторонний вариант даже для материалов передачи.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:GetCustomTwoSidedTransmission ``

## `` InterchangeShaderGraphNode:SetCustomBlendMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomBlendMode ``

## `` InterchangeShaderGraphNode:SetCustomDisplacementCenterMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomDisplacementCenterMode ``

## `` InterchangeShaderGraphNode:SetCustomDisplacementMagnitude ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomDisplacementMagnitude ``

## `` InterchangeShaderGraphNode:SetCustomIsAShaderFunction ``

Выбрать, чем должен считаться этот граф шейдера — материалом (false) или функцией материала (true).

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomIsAShaderFunction ``

## `` InterchangeShaderGraphNode:SetCustomOpacityMaskClipValue ``

Шейдер будет прозрачным, если его значение альфа-канала меньше значения ограничения, или непрозрачным, если оно выше.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |
| `` bAddApplyDelegate `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomOpacityMaskClipValue ``

## `` InterchangeShaderGraphNode:SetCustomScreenSpaceReflections ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomScreenSpaceReflections ``

## `` InterchangeShaderGraphNode:SetCustomTwoSided ``

Установить, должен или нет этот граф шейдера отрисовываться с двух сторон. По умолчанию отключено.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomTwoSided ``

## `` InterchangeShaderGraphNode:SetCustomTwoSidedTransmission ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderGraphNode:SetCustomTwoSidedTransmission ``

## `` InterchangeShaderNode:AddFloatInput ``

Установить атрибут с плавающей запятой в узле шейдера. Если для параметра bIsAParameter установлено значение true, он будет рассматриваться как ScalarParameter
при создании материалов конвейером материалов. В противном случае это было бы постоянное выражение в графе шейдера.
Примечание: предполагается, что название входа будет названием параметра, если для bIsAParameter установлено значение true.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` float `` | out, reference, const | — |
| `` bIsAParameter `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeShaderNode:AddFloatInput ``

## `` InterchangeShaderNode:AddLinearColorInput ``

Установить атрибут линейного цвета в узле шейдера. Если для параметра bIsAParameter установлено значение true, он будет рассматриваться как VectorParameter
при создании материалов конвейером материалов. В противном случае это было бы постоянное выражение вектора 3 в графе шейдера.
Примечание: предполагается, что название входа будет названием параметра, если для bIsAParameter установлено значение true.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FLinearColor `` | out, reference, const | — |
| `` bIsAParameter `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeShaderNode:AddLinearColorInput ``

## `` InterchangeShaderNode:AddStringInput ``

Установить атрибут строки в узле шейдера. Если для параметра bIsAParameter установлено значение true, он будет рассматриваться как переопределяемая текстура,
в противном случае его следует рассматривать как текстуру LUT.
Примечание: предполагается, что название входа будет названием параметра, если для bIsAParameter установлено значение true.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |
| `` AttributeValue `` | `` FString `` | — | — |
| `` bIsAParameter `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeNodes.InterchangeShaderNode:AddStringInput ``

## `` InterchangeShaderNode:GetCustomShaderType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderNode:GetCustomShaderType ``

## `` InterchangeShaderNode:SetCustomShaderType ``

Задаёт, какой тип шейдера представляет этот узел. Может быть произвольным или одним из предопределённых типов шейдеров.
Конвейер материалов, обрабатывающий узел шейдера, должен знать о типе шейдера, который здесь задаётся.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderNode:SetCustomShaderType ``

## `` InterchangeShaderPortsAPI:ConnectDefaultOuputToInput ``

Добавляет атрибут подключения ввода.
@param InterchangeNode       Узел, в котором создаётся вход.
@param InputName                     Название, присваиваемое входу.
@param ExpressionUid         Уникальный идентификатор узла, подключаемого к входу.
@return                                      Принимает значение true, если подключение входа успешно добавлено в узел.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` InputName `` | `` FString `` | — | — |
| `` ExpressionUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:ConnectDefaultOuputToInput ``

## `` InterchangeShaderPortsAPI:ConnectOuputToInputByIndex ``

Добавляет атрибут подключения ввода.
@param InterchangeNode       Узел, в котором создаётся вход.
@param InputName                     Название, присваиваемое входу.
@param ExpressionUid         Уникальный идентификатор узла, подключаемого к входу.
@param OutputIndex           Индекс выхода от ExpressionUid для подключения ко входу.
@return                                      Принимает значение true, если подключение входа успешно добавлено в узел.
OutputIndex кодируется в строке по следующей схеме: ExpressionUid:OutputByIndex:FString::FromInt(OutputIndex)
Индекс следует получать с помощью UInterchangeShaderPortsAPI::GetOutputIndexFromName().

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` InputName `` | `` FString `` | — | — |
| `` ExpressionUid `` | `` FString `` | — | — |
| `` OutputIndex `` | `` int32 `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:ConnectOuputToInputByIndex ``

## `` InterchangeShaderPortsAPI:ConnectOuputToInputByName ``

Добавляет атрибут подключения ввода.
@param InterchangeNode       Узел, в котором создаётся вход.
@param InputName                     Название, присваиваемое входу.
@param ExpressionUid         Уникальный идентификатор узла, подключаемого к входу.
@param OutputName            Название выхода от ExpressionUid для подключения ко входу.
@return                                      Принимает значение true, если подключение входа успешно добавлено в узел.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` InputName `` | `` FString `` | — | — |
| `` ExpressionUid `` | `` FString `` | — | — |
| `` OutputName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:ConnectOuputToInputByName ``

## `` InterchangeShaderPortsAPI:DisconnectInput ``

Удалить атрибут входного соединения.
@param InterchangeNode       Узел, от которого следует отсоединить вход.
@param InputName                     Название отсоединяемого входа.
@return                                      True, если входное соединение было успешно удалено из узла.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` InputName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:DisconnectInput ``

## `` InterchangeShaderPortsAPI:DisconnectInputFromOutputNode ``

Удалить атрибут входного соединения, а также получить уникальный идентификатор узла и название выхода, подключённого к данному входу (если имеется).
@param InterchangeNode       Узел, от которого следует отсоединить вход.
@param InputName                     Название отсоединяемого входа.
@param OutExpressionUid  Уникальный идентификатор узла, отключённого от входа.
@param OutputName        Название выхода узла.
@return                                      True, если входное соединение было успешно удалено из узла.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` InputName `` | `` FString `` | — | — |
| `` OutExpressionUid `` | `` FString `` | out | — |
| `` OutputName `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:DisconnectInputFromOutputNode ``

## `` InterchangeShaderPortsAPI:GatherInputs ``

Извлекает названия всех входов данного узла.

Результат — `` void ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` OutInputNames `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:GatherInputs ``

## `` InterchangeShaderPortsAPI:GetInputConnection ``

Получает уникальный идентификатор узла и название вывода, подключённого к указанному вводу (при наличии).

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` InputName `` | `` FString `` | — | — |
| `` OutExpressionUid `` | `` FString `` | out | — |
| `` OutputName `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:GetInputConnection ``

## `` InterchangeShaderPortsAPI:HasInput ``

Проверяет наличие у заданного узла конкретного входа.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` InInputName `` | `` FName `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:HasInput ``

## `` InterchangeShaderPortsAPI:HasParameter ``

Проверяет наличие у заданного узла конкретного входа в качестве параметра.

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` InInputName `` | `` FName `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:HasParameter ``

## `` InterchangeShaderPortsAPI:IsAParameter ``

Возвращает значение true, если ключ атрибута — это ввод, представляющий параметры (заканчивается на ":Parameter").

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeKey `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:IsAParameter ``

## `` InterchangeShaderPortsAPI:IsAnInput ``

Возвращает true, если ключ атрибута связан с входом (начинается с "Inputs:").

Результат — `` bool ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeKey `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:IsAnInput ``

## `` InterchangeShaderPortsAPI:MakeInputConnectionKey ``

Создаёт ключ атрибута для представления узла, подключаемого к входу (т. е. Inputs:InputName:Connect).

Результат — `` FString ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:MakeInputConnectionKey ``

## `` InterchangeShaderPortsAPI:MakeInputName ``

От ключа атрибута, связанного с входом (т. е. Inputs:InputName:Value), получает название входа.

Результат — `` FString ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputKey `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:MakeInputName ``

## `` InterchangeShaderPortsAPI:MakeInputParameterKey ``

Создаёт ключ атрибута для представления параметра, передаваемого входу (т. е. Inputs:InputName:Parameter).
Больше относится к материалам, но может использоваться для установления различия между постоянными значениями и параметрами.

Результат — `` FString ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:MakeInputParameterKey ``

## `` InterchangeShaderPortsAPI:MakeInputValueKey ``

Создаёт ключ атрибута для представления значения, передаваемого входу (т. е. Inputs:InputName:Value).

Результат — `` FString ``.

Категория — Interchange | Node | Material.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeShaderPortsAPI:MakeInputValueKey ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomAnimationSampleRate ``

Получить частоту дискретизации анимации. Возвращает false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SampleRate `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomAnimationSampleRate ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomAnimationStartTime ``

Получить время начала анимации. Возвращает false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartTime `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomAnimationStartTime ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomAnimationStopTime ``

Получить время остановки анимации. Возвращает false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StopTime `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomAnimationStopTime ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomSkeletonNodeUid ``

Получить уникальный идентификатор узла фабрики скелета. Вернуть значение false, если атрибут не установлен.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomSkeletonNodeUid ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomSourceTimelineAnimationStartTime ``

Получить время начала анимации на исходной временной шкале. Вернуть значение false, если атрибут не установлен.
Примечание: это настройка времени для анимации во время создания цифрового контента.
Необязательно: если не задано, будет использоваться CustomAnimationStartTime

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartTime `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomSourceTimelineAnimationStartTime ``

## `` InterchangeSkeletalAnimationTrackNode:GetCustomSourceTimelineAnimationStopTime ``

Получить время окончания анимации на исходной временной шкале. Вернуть значение false, если атрибут не установлен.
Примечание: это настройка времени для анимации во время создания цифрового контента.
Необязательно: если не задано, будет использоваться CustomAnimationStopTime

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StopTime `` | `` double `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetCustomSourceTimelineAnimationStopTime ``

## `` InterchangeSkeletalAnimationTrackNode:GetMorphTargetNodeAnimationPayloadKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMorphTargetNodeAnimationPayloadKeyUids `` | `` TMap<FString,FString> `` | out | — |
| `` OutMorphTargetNodeAnimationPayloadKeyTypes `` | `` TMap<FString,uint8> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetMorphTargetNodeAnimationPayloadKeys ``

## `` InterchangeSkeletalAnimationTrackNode:GetSceneNodeAnimationPayloadKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutSceneNodeAnimationPayloadKeyUids `` | `` TMap<FString,FString> `` | out | — |
| `` OutSceneNodeAnimationPayloadKeyTypes `` | `` TMap<FString,uint8> `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:GetSceneNodeAnimationPayloadKeys ``

## `` InterchangeSkeletalAnimationTrackNode:IsNodeAnimatedWithBakedCurve ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SceneNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:IsNodeAnimatedWithBakedCurve ``

## `` InterchangeSkeletalAnimationTrackNode:SetAnimationPayloadKeyForMorphTargetNodeUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MorphTargetNodeUid `` | `` FString `` | — | — |
| `` InUniqueId `` | `` FString `` | — | — |
| `` InType `` | `` EInterchangeAnimationPayLoadType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetAnimationPayloadKeyForMorphTargetNodeUid ``

## `` InterchangeSkeletalAnimationTrackNode:SetAnimationPayloadKeyForSceneNodeUid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SceneNodeUid `` | `` FString `` | — | — |
| `` InUniqueId `` | `` FString `` | — | — |
| `` InType `` | `` EInterchangeAnimationPayLoadType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetAnimationPayloadKeyForSceneNodeUid ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomAnimationSampleRate ``

Установить частоту дискретизации анимации. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SampleRate `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomAnimationSampleRate ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomAnimationStartTime ``

Установить время начала анимации. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartTime `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomAnimationStartTime ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomAnimationStopTime ``

Установить время остановки анимации. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StopTime `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomAnimationStopTime ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomSkeletonNodeUid ``

Задать уникальный идентификатор узла фабрики скелета. Вернуть значение false, если атрибут не удастся задать.

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomSkeletonNodeUid ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomSourceTimelineAnimationStartTime ``

Устанавливает время запуска анимации на исходной временной шкале. Возвращает false, если атрибут не удалось задать.
Примечание: это настройка времени для анимации во время создания цифрового контента.
Необязательно: если не задано, будет использоваться CustomAnimationStartTime

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartTime `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomSourceTimelineAnimationStartTime ``

## `` InterchangeSkeletalAnimationTrackNode:SetCustomSourceTimelineAnimationStopTime ``

Устанавливает время остановки анимации на исходной временной шкале. Возвращает false, если атрибут не удалось задать.
Примечание: это настройка времени для анимации во время создания цифрового контента.
Необязательно: если не задано, будет использоваться CustomAnimationStopTime

Результат — `` bool ``.

Категория — Interchange | Node | SkeletalAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StopTime `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeSkeletalAnimationTrackNode:SetCustomSourceTimelineAnimationStopTime ``

## `` InterchangeSkyLightNode:GetCustomCubemapDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkyLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureCubeNodeUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkyLightNode:GetCustomCubemapDependency ``

## `` InterchangeSkyLightNode:GetCustomSourceType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkyLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceType `` | `` EInterchangeSkyLightSourceType `` | out | — |

`` /Script/InterchangeNodes.InterchangeSkyLightNode:GetCustomSourceType ``

## `` InterchangeSkyLightNode:SetCustomCubemapDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkyLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureCubeNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSkyLightNode:SetCustomCubemapDependency ``

## `` InterchangeSkyLightNode:SetCustomSourceType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SkyLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceType `` | `` EInterchangeSkyLightSourceType `` | — | — |

`` /Script/InterchangeNodes.InterchangeSkyLightNode:SetCustomSourceType ``

## `` InterchangeSpecularProfileNode:GetCustomFormat ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpecularProfile.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Format `` | `` uint8 `` | out | — |

`` /Script/InterchangeNodes.InterchangeSpecularProfileNode:GetCustomFormat ``

## `` InterchangeSpecularProfileNode:GetCustomTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpecularProfile.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeSpecularProfileNode:GetCustomTexture ``

## `` InterchangeSpecularProfileNode:SetCustomFormat ``

Задать/получить формат на основе ESpecularProfileFormat

Результат — `` bool ``.

Категория — Interchange | Node | SpecularProfile.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Format `` | `` uint8 `` | — | — |

`` /Script/InterchangeNodes.InterchangeSpecularProfileNode:SetCustomFormat ``

## `` InterchangeSpecularProfileNode:SetCustomTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpecularProfile.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeSpecularProfileNode:SetCustomTexture ``

## `` InterchangeSpotLightNode:GetCustomInnerConeAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpotLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeSpotLightNode:GetCustomInnerConeAngle ``

## `` InterchangeSpotLightNode:GetCustomOuterConeAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpotLight.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeSpotLightNode:GetCustomOuterConeAngle ``

## `` InterchangeSpotLightNode:SetCustomInnerConeAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpotLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeSpotLightNode:SetCustomInnerConeAngle ``

## `` InterchangeSpotLightNode:SetCustomOuterConeAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | SpotLight.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | — | — |

`` /Script/InterchangeNodes.InterchangeSpotLightNode:SetCustomOuterConeAngle ``

## `` InterchangeStandardCameraNode:GetCustomAspectRatio ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:GetCustomAspectRatio ``

## `` InterchangeStandardCameraNode:GetCustomFarClipPlane ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:GetCustomFarClipPlane ``

## `` InterchangeStandardCameraNode:GetCustomFieldOfView ``

Поле зрения в градусах.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:GetCustomFieldOfView ``

## `` InterchangeStandardCameraNode:GetCustomProjectionMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeCameraProjectionType `` | out | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:GetCustomProjectionMode ``

## `` InterchangeStandardCameraNode:GetCustomWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:GetCustomWidth ``

## `` InterchangeStandardCameraNode:SetCustomAspectRatio ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:SetCustomAspectRatio ``

## `` InterchangeStandardCameraNode:SetCustomFarClipPlane ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:SetCustomFarClipPlane ``

## `` InterchangeStandardCameraNode:SetCustomFieldOfView ``

Поле зрения в градусах.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:SetCustomFieldOfView ``

## `` InterchangeStandardCameraNode:SetCustomProjectionMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeCameraProjectionType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:SetCustomProjectionMode ``

## `` InterchangeStandardCameraNode:SetCustomWidth ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Camera.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeStandardCameraNode:SetCustomWidth ``

## `` InterchangeTexture2DNode:GetCustomWrapU ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureWrapMode `` | out | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:GetCustomWrapU ``

## `` InterchangeTexture2DNode:GetCustomWrapV ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureWrapMode `` | out | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:GetCustomWrapV ``

## `` InterchangeTexture2DNode:GetForceLongLatCubemap ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:GetForceLongLatCubemap ``

## `` InterchangeTexture2DNode:GetSourceBlocks ``

Получить исходные блоки для текстуры.
Если карта пуста, текстура будет импортирована как нормальная текстура с использованием ключа полезных данных.

Результат — `` TMap<int32,FString> ``.

Категория — Interchange | Node | Texture | UDIMs.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeTexture2DNode:GetSourceBlocks ``

## `` InterchangeTexture2DNode:SetCustomWrapU ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureWrapMode `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:SetCustomWrapU ``

## `` InterchangeTexture2DNode:SetCustomWrapV ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureWrapMode `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:SetCustomWrapV ``

## `` InterchangeTexture2DNode:SetForceLongLatCubemap ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTexture2DNode:SetForceLongLatCubemap ``

## `` InterchangeTextureNode:GetCustomColorSpace ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureColorSpace `` | out | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:GetCustomColorSpace ``

## `` InterchangeTextureNode:GetCustomFilter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureFilterMode `` | out | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:GetCustomFilter ``

## `` InterchangeTextureNode:GetCustomSRGB ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:GetCustomSRGB ``

## `` InterchangeTextureNode:GetCustombFlipGreenChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:GetCustombFlipGreenChannel ``

## `` InterchangeTextureNode:SetCustomColorSpace ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureColorSpace `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:SetCustomColorSpace ``

## `` InterchangeTextureNode:SetCustomFilter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EInterchangeTextureFilterMode `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:SetCustomFilter ``

## `` InterchangeTextureNode:SetCustomSRGB ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:SetCustomSRGB ``

## `` InterchangeTextureNode:SetCustombFlipGreenChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:SetCustombFlipGreenChannel ``

## `` InterchangeTextureNode:SetPayLoadKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | Texture.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PayloadKey `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeTextureNode:SetPayLoadKey ``

## `` InterchangeTransformAnimationTrackNode:GetCustomUsedChannels ``

Получить используемые каналы этой анимации. Это битовая маска.
Описание битовой маски см. в SetCustomUsedChannels

Результат — `` bool ``.

Категория — Interchange | Node | TransformAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeTransformAnimationTrackNode:GetCustomUsedChannels ``

## `` InterchangeTransformAnimationTrackNode:SetCustomUsedChannels ``

Установить, какие каналы этой анимации следует использовать. Это битовая маска.
Биты интерпретируются следующим образом:
   Нет          = 0x000,
   ПереносX  = 0x001,
   ПереносY  = 0x002,
   ПереносZ  = 0x004,
   Перенос   = ПереносX | ПереносY | ПереносZ,
   ПоворотX     = 0x008,
   ПоворотY     = 0x010,
   ПоворотZ     = 0x020,
   Поворот      = ПоворотX | ПоворотY | ПоворотZ,
   МасштабX        = 0x040,
   МасштабY        = 0x080,
   МасштабZ        = 0x100,
   Масштаб         = МасштабX | МасштабY | МасштабZ,
   AllTransform  = Перенос | Поворот | Масштаб,
   Вес        = 0x200,
   All           = Перенос | Поворот | Масштаб | Вес,

Результат — `` bool ``.

Категория — Interchange | Node | TransformAnimationTrack.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeTransformAnimationTrackNode:SetCustomUsedChannels ``

## `` InterchangeVariantSetNode:AddCustomDependencyUid ``

Добавить уникальный идентификатор указанного перенесённого узла к этому VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:AddCustomDependencyUid ``

## `` InterchangeVariantSetNode:GetCustomDependencyUid ``

Получить уникальный идентификатор указанного перенесённого узла для данного VariantSet.

Результат — `` void ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependencyUid `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:GetCustomDependencyUid ``

## `` InterchangeVariantSetNode:GetCustomDependencyUidCount ``

Получить количество уникальных идентификаторов перенесённого узла для данного VariantSet.

Результат — `` int32 ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeVariantSetNode:GetCustomDependencyUidCount ``

## `` InterchangeVariantSetNode:GetCustomDependencyUids ``

Получить все уникальные идентификаторы перенесённого узла для данного VariantSet.

Результат — `` void ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencyUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:GetCustomDependencyUids ``

## `` InterchangeVariantSetNode:GetCustomDisplayText ``

Получить текст, отображаемый в интерфейсе для данного VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | VariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:GetCustomDisplayText ``

## `` InterchangeVariantSetNode:GetCustomVariantsPayloadKey ``

Получить ключ полезной нагрузки, необходимый для получения вариантов этого VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | VariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:GetCustomVariantsPayloadKey ``

## `` InterchangeVariantSetNode:RemoveCustomDependencyUid ``

Удалить уникальный идентификатор указанного перенесённого узла из этого VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | SceneVariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:RemoveCustomDependencyUid ``

## `` InterchangeVariantSetNode:SetCustomDisplayText ``

Задать текст, который будет отображаться в интерфейсе для этого VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:SetCustomDisplayText ``

## `` InterchangeVariantSetNode:SetCustomVariantsPayloadKey ``

Установить ключ полезной нагрузки, необходимый для получения вариантов этого VariantSet.

Результат — `` bool ``.

Категория — Interchange | Node | VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PayloadKey `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVariantSetNode:SetCustomVariantsPayloadKey ``

## `` InterchangeVolumeGridNode:GetCustomElementType ``

Получает тип данных значения каждого вокселя в решётке

Результат — `` bool ``.

Категория — Interchange | Node | Texture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EVolumeGridElementType `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomElementType ``

## `` InterchangeVolumeGridNode:GetCustomGridActiveAABBMax ``

Получает максимальные значения X, Y и Z активной выровненной по осям ограничительной области решётки.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomGridActiveAABBMax ``

## `` InterchangeVolumeGridNode:GetCustomGridActiveAABBMin ``

Получает минимальные значения X, Y и Z активной выровненной по осям ограничительной области решётки.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomGridActiveAABBMin ``

## `` InterchangeVolumeGridNode:GetCustomGridActiveDimensions ``

Получает размер решётки в вокселях.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomGridActiveDimensions ``

## `` InterchangeVolumeGridNode:GetCustomGridTransform ``

Получает преобразование решётки, содержащееся в файле данных областей

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomGridTransform ``

## `` InterchangeVolumeGridNode:GetCustomNumComponents ``

Получает количество компонентов в каждом вокселе решётки (например, 3 компонента в векторной решётке)

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumComponents `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:GetCustomNumComponents ``

## `` InterchangeVolumeGridNode:SetCustomElementType ``

Задаёт тип данных значения каждого вокселя решётки

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EVolumeGridElementType `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomElementType ``

## `` InterchangeVolumeGridNode:SetCustomGridActiveAABBMax ``

Задаёт максимальные значения X, Y и Z активной выровненной по осям ограничительной области решётки.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomGridActiveAABBMax ``

## `` InterchangeVolumeGridNode:SetCustomGridActiveAABBMin ``

Задаёт минимальные значения X, Y и Z активной выровненной по осям ограничительной области решётки.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomGridActiveAABBMin ``

## `` InterchangeVolumeGridNode:SetCustomGridActiveDimensions ``

Задаёт размер решётки в вокселях.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FIntVector `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomGridActiveDimensions ``

## `` InterchangeVolumeGridNode:SetCustomGridTransform ``

Задаёт преобразование решётки, содержащееся в файле данных областей

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomGridTransform ``

## `` InterchangeVolumeGridNode:SetCustomNumComponents ``

Задаёт количество компонентов в каждом вокселе решётки (например, 3 компонента в векторной решётке)

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumComponents `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeNodes.InterchangeVolumeGridNode:SetCustomNumComponents ``

## `` InterchangeVolumeNode:AddCustomFrameIndexInAnimation ``

Добавляет индекс кадра, для которого эта область отображается в анимации, к которой он принадлежит, если таковая имеется

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:AddCustomFrameIndexInAnimation ``

## `` InterchangeVolumeNode:AddCustomGridDependency ``

Устанавливает идентификатор узла зависимости UInterchangeVolumeGridNode

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:AddCustomGridDependency ``

## `` InterchangeVolumeNode:GetCustomAnimationID ``

Получает идентификатор, который является общим для всех узлов областей, соответствующих одной и той же анимации
(т. е. каждый узел области в рамках одной анимации будет иметь один и тот же AnimationID)

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomAnimationID ``

## `` InterchangeVolumeNode:GetCustomFileName ``

Получает имя файла с данными областей (например, "C:/MyFolder/File.vdb").

Это имя сохраняется в преобразованном узле и в исходных данных, поскольку при импорте данных областей могут быть обнаружены другие
дополнительные файлы, необходимые для обработки импорта анимации данных областей.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomFileName ``

## `` InterchangeVolumeNode:GetCustomFrameIndexInAnimation ``

Получает один из индексов кадров, для которого эта область отображается в анимации, к которой он принадлежит, если таковая имеется

Результат — `` void ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexIndex `` | `` int32 `` | — | — |
| `` OutIndex `` | `` int32 `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomFrameIndexInAnimation ``

## `` InterchangeVolumeNode:GetCustomFrameIndicesInAnimation ``

Получает индексы кадров, для которых эта область отображается в анимации, к которой он принадлежит, если таковая имеется
(например, если указаны [2, 3], то область отображается в кадрах 2 и 3 анимации с соответствующим AnimationID)

Результат — `` void ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutAnimationIndices `` | `` TArray<int32> `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomFrameIndicesInAnimation ``

## `` InterchangeVolumeNode:GetCustomGridDependecies ``

Получает идентификаторы узлов UInterchangeVolumeGridNodes, объявленные как зависимости этим узлом области

Результат — `` void ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDependencies `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomGridDependecies ``

## `` InterchangeVolumeNode:GetCustomGridDependeciesCount ``

Получает количество узлов UInterchangeVolumeGridNodes, объявленные как зависимости этим узлом области
(т. е. возвращает количество решёток области в этом файле)

Результат — `` int32 ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomGridDependeciesCount ``

## `` InterchangeVolumeNode:GetCustomGridDependency ``

Получает идентификатор узла зависимости UInterchangeVolumeGridNode

Результат — `` void ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:GetCustomGridDependency ``

## `` InterchangeVolumeNode:RemoveCustomFrameIndexInAnimation ``

Удаляет индекс кадра, для которого эта область отображается в анимации, к которой он принадлежит, если таковая имеется

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:RemoveCustomFrameIndexInAnimation ``

## `` InterchangeVolumeNode:RemoveCustomGridDependency ``

Удаляет идентификатор узла зависимости UInterchangeVolumeGridNode

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:RemoveCustomGridDependency ``

## `` InterchangeVolumeNode:SetCustomAnimationID ``

Задаёт идентификатор, который является общим для всех узлов областей, соответствующих одной и той же анимации
(т. е. каждый узел области в рамках одной анимации будет иметь один и тот же AnimationID)

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:SetCustomAnimationID ``

## `` InterchangeVolumeNode:SetCustomFileName ``

Задаёт имя файла, содержащего данные объёма (например, "C:/MyFolder/File.vdb").

Это имя сохраняется в преобразованном узле и в исходных данных, поскольку при импорте данных областей могут быть обнаружены другие
дополнительные файлы, необходимые для обработки импорта анимации данных областей.

Результат — `` bool ``.

Категория — Interchange | Node | Volume.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeNodes.InterchangeVolumeNode:SetCustomFileName ``

