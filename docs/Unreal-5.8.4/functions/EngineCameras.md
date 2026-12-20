# EngineCameras

[Все модули](README.md)

## `` CameraAnimationCameraModifier:GetCameraAnimationCameraModifier ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCameraAnimationCameraModifier* ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` PlayerIndex `` | `` int32 `` | — | — |

`` /Script/EngineCameras.CameraAnimationCameraModifier:GetCameraAnimationCameraModifier ``

## `` CameraAnimationCameraModifier:GetCameraAnimationCameraModifierFromID ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCameraAnimationCameraModifier* ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ControllerID `` | `` int32 `` | — | — |

`` /Script/EngineCameras.CameraAnimationCameraModifier:GetCameraAnimationCameraModifierFromID ``

## `` CameraAnimationCameraModifier:GetCameraAnimationCameraModifierFromPlayerController ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCameraAnimationCameraModifier* ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | const | — |

`` /Script/EngineCameras.CameraAnimationCameraModifier:GetCameraAnimationCameraModifierFromPlayerController ``

## `` CameraAnimationCameraModifier:IsCameraAnimationActive ``

Возвращает статус воспроизведения заданной анимации камеры.
@param Handle                Дескриптор запущенной ранее анимации камеры.
@return                              Статус воспроизведения соответствующей анимации камеры.

Результат — `` bool ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Handle `` | `` FCameraAnimationHandle `` | out, reference, const | — |

`` /Script/EngineCameras.CameraAnimationCameraModifier:IsCameraAnimationActive ``

## `` CameraAnimationCameraModifier:PlayCameraAnimation ``

Воспроизвести новую последовательность анимации камеры.
@param Sequence              Последовательность, используемая для новой анимации камеры.
@param Params                Параметры нового экземпляра анимации камеры.

Результат — `` FCameraAnimationHandle ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UCameraAnimationSequence* `` | — | — |
| `` Params `` | `` FCameraAnimationParams `` | — | — |

`` /Script/EngineCameras.CameraAnimationCameraModifier:PlayCameraAnimation ``

## `` CameraAnimationCameraModifier:StopAllCameraAnimations ``

Остановить все экземпляры анимации камеры.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.CameraAnimationCameraModifier:StopAllCameraAnimations ``

## `` CameraAnimationCameraModifier:StopAllCameraAnimationsOf ``

Остановить воспроизведение всех экземпляров данной последовательности анимации камеры.
@param Sequence              Последовательность, в которой необходимо остановить все экземпляры.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UCameraAnimationSequence* `` | — | — |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.CameraAnimationCameraModifier:StopAllCameraAnimationsOf ``

## `` CameraAnimationCameraModifier:StopCameraAnimation ``

Останавливает данный экземпляр анимации камеры.
@param Handle                Дескриптор запущенной ранее анимации камеры.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Handle `` | `` FCameraAnimationHandle `` | out, reference, const | — |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.CameraAnimationCameraModifier:StopCameraAnimation ``

## `` EngineCameraAnimationFunctionLibrary:Conv_CameraAnimationCameraModifier ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCameraAnimationCameraModifier* ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerCameraManager `` | `` APlayerCameraManager* `` | — | — |

`` /Script/EngineCameras.EngineCameraAnimationFunctionLibrary:Conv_CameraAnimationCameraModifier ``

## `` EngineCameraAnimationFunctionLibrary:Conv_CameraAnimationPlaySpace ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECameraAnimationPlaySpace ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraShakePlaySpace `` | `` ECameraShakePlaySpace `` | — | — |

`` /Script/EngineCameras.EngineCameraAnimationFunctionLibrary:Conv_CameraAnimationPlaySpace ``

## `` EngineCameraAnimationFunctionLibrary:Conv_CameraShakePlaySpace ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECameraShakePlaySpace ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraAnimationPlaySpace `` | `` ECameraAnimationPlaySpace `` | — | — |

`` /Script/EngineCameras.EngineCameraAnimationFunctionLibrary:Conv_CameraShakePlaySpace ``

## `` EngineCamerasSubsystem:IsCameraAnimationActive ``

Возвращает статус воспроизведения заданной анимации камеры.
@param PlayerController Контроллер игрока, на котором будет воспроизводиться анимация.
@param Handle                Дескриптор запущенной ранее анимации камеры.
@return                              Статус воспроизведения соответствующей анимации камеры.

Результат — `` bool ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` Handle `` | `` FCameraAnimationHandle `` | out, reference, const | — |

`` /Script/EngineCameras.EngineCamerasSubsystem:IsCameraAnimationActive ``

## `` EngineCamerasSubsystem:PlayCameraAnimation ``

Воспроизвести новую последовательность анимации камеры.
@param PlayerController Контроллер игрока, на котором будет воспроизводиться анимация.
@param Sequence              Последовательность, используемая для новой анимации камеры.
@param Params                Параметры нового экземпляра анимации камеры.

Результат — `` FCameraAnimationHandle ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` Sequence `` | `` UCameraAnimationSequence* `` | — | — |
| `` Params `` | `` FCameraAnimationParams `` | — | — |

`` /Script/EngineCameras.EngineCamerasSubsystem:PlayCameraAnimation ``

## `` EngineCamerasSubsystem:StopAllCameraAnimations ``

Остановить все экземпляры анимации камеры.
@param PlayerController Контроллер игрока, на котором будет воспроизводиться анимация.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.EngineCamerasSubsystem:StopAllCameraAnimations ``

## `` EngineCamerasSubsystem:StopAllCameraAnimationsOf ``

Остановить воспроизведение всех экземпляров данной последовательности анимации камеры.
@param PlayerController Контроллер игрока, на котором будет воспроизводиться анимация.
@param Sequence              Последовательность, в которой необходимо остановить все экземпляры.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` Sequence `` | `` UCameraAnimationSequence* `` | — | — |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.EngineCamerasSubsystem:StopAllCameraAnimationsOf ``

## `` EngineCamerasSubsystem:StopCameraAnimation ``

Останавливает данный экземпляр анимации камеры.
@param PlayerController Контроллер игрока, на котором будет воспроизводиться анимация.
@param Handle                Дескриптор запущенной ранее анимации камеры.
@param bImmediate    Значение true для остановки сразу и игнорирования завершения смешивания, false — для возможности завершения смешивания как указано.

Результат — `` void ``.

Категория — Camera Animation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` Handle `` | `` FCameraAnimationHandle `` | out, reference, const | — |
| `` bImmediate `` | `` bool `` | — | `` false `` |

`` /Script/EngineCameras.EngineCamerasSubsystem:StopCameraAnimation ``

## `` LegacyCameraShake:BlueprintUpdateCameraShake ``

Вызывается каждый такт, чтобы дать дрожанию изменить точку обзора

Результат — `` void ``.

Категория — CameraShake.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | — | — |
| `` Alpha `` | `` float `` | — | — |
| `` POV `` | `` FMinimalViewInfo `` | out, reference, const | — |
| `` ModifiedPOV `` | `` FMinimalViewInfo `` | out | — |

`` /Script/EngineCameras.LegacyCameraShake:BlueprintUpdateCameraShake ``

## `` LegacyCameraShake:ReceiveIsFinished ``

Вызывается для определения завершения воспроизведения дрожания.

Результат — `` bool ``.

Категория — CameraShake.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/EngineCameras.LegacyCameraShake:ReceiveIsFinished ``

## `` LegacyCameraShake:ReceivePlayShake ``

Вызывается при начале воспроизведения дрожания

Результат — `` void ``.

Категория — CameraShake.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Scale `` | `` float `` | — | — |

`` /Script/EngineCameras.LegacyCameraShake:ReceivePlayShake ``

## `` LegacyCameraShake:ReceiveStopShake ``

Вызывается при явном прекращении тряски.
@param bImmediatly           Если true, тряска прекращается немедленно, независимо от настроек смешивания. Если false, тряска может смешиваться в соответствии с настройками.

Результат — `` void ``.

Категория — CameraShake.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bImmediately `` | `` bool `` | — | — |

`` /Script/EngineCameras.LegacyCameraShake:ReceiveStopShake ``

## `` LegacyCameraShake:StartLegacyCameraShake ``

Метод с обратной совместимостью, используемый основными указателями перенаправления схемы. Требуется, потому что возвращаемое значение является старой функцией дрожания камеры,
которую логика схемы часто использует для задания свойств осциллятора или анимации.

Результат — `` ULegacyCameraShake* ``.

Категория — Camera Shakes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerCameraManager `` | `` APlayerCameraManager* `` | — | — |
| `` ShakeClass `` | `` TSubclassOf<ULegacyCameraShake> `` | — | — |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` PlaySpace `` | `` ECameraShakePlaySpace `` | — | `` CameraLocal `` |
| `` UserPlaySpaceRot `` | `` FRotator `` | — | — |

`` /Script/EngineCameras.LegacyCameraShake:StartLegacyCameraShake ``

## `` LegacyCameraShake:StartLegacyCameraShakeFromSource ``

Метод с обратной совместимостью, используемый основными указателями перенаправления схемы. Требуется, потому что возвращаемое значение является старой функцией дрожания камеры,
которую логика схемы часто использует для задания свойств осциллятора или анимации.

Результат — `` ULegacyCameraShake* ``.

Категория — Camera Shakes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerCameraManager `` | `` APlayerCameraManager* `` | — | — |
| `` ShakeClass `` | `` TSubclassOf<ULegacyCameraShake> `` | — | — |
| `` SourceComponent `` | `` UCameraShakeSourceComponent* `` | — | — |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` PlaySpace `` | `` ECameraShakePlaySpace `` | — | `` CameraLocal `` |
| `` UserPlaySpaceRot `` | `` FRotator `` | — | — |

`` /Script/EngineCameras.LegacyCameraShake:StartLegacyCameraShakeFromSource ``

## `` LegacyCameraShakeFunctionLibrary:Conv_LegacyCameraShake ``

В метаданных движка назначение этой функции не описано.

Результат — `` ULegacyCameraShake* ``.

Категория — Camera Shakes.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraShake `` | `` UCameraShakeBase* `` | — | — |

`` /Script/EngineCameras.LegacyCameraShakeFunctionLibrary:Conv_LegacyCameraShake ``

