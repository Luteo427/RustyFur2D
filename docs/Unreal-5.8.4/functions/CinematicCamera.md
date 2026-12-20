# CinematicCamera

[Все модули](README.md)

## `` CameraRig_Rail:GetRailSplineComponent ``

Возвращает компонент сплайна, определяющий путь рельса

Результат — `` USplineComponent* ``.

Категория — Rail Components.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/CinematicCamera.CameraRig_Rail:GetRailSplineComponent ``

## `` CineCameraActor:GetCineCameraComponent ``

Возвращает CineCameraComponent этой CineCamera

Результат — `` UCineCameraComponent* ``.

Категория — Camera.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraActor:GetCineCameraComponent ``

## `` CineCameraComponent:GetCropPresetName ``

Возвращает название объектива камеры с текущими настройками.

Результат — `` FString ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetCropPresetName ``

## `` CineCameraComponent:GetDefaultFilmbackPresetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetDefaultFilmbackPresetName ``

## `` CineCameraComponent:GetFilmbackPresetName ``

Возвращает название кадра плёнки камеры с текущими настройками.

Результат — `` FString ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetFilmbackPresetName ``

## `` CineCameraComponent:GetFilmbackPresetsCopy ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FNamedFilmbackPreset> ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/CinematicCamera.CineCameraComponent:GetFilmbackPresetsCopy ``

## `` CineCameraComponent:GetHorizontalFieldOfView ``

Возвращает горизонтальное поле зрения камеры с текущими настройками.

Результат — `` float ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetHorizontalFieldOfView ``

## `` CineCameraComponent:GetHorizontalProjectionOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetHorizontalProjectionOffset ``

## `` CineCameraComponent:GetLensPresetName ``

Возвращает название объектива камеры с текущими настройками.

Результат — `` FString ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetLensPresetName ``

## `` CineCameraComponent:GetLensPresetsCopy ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FNamedLensPreset> ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/CinematicCamera.CineCameraComponent:GetLensPresetsCopy ``

## `` CineCameraComponent:GetVerticalFieldOfView ``

Возвращает вертикальное поле зрения камеры с текущими настройками.

Результат — `` float ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetVerticalFieldOfView ``

## `` CineCameraComponent:GetVerticalProjectionOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CinematicCamera.CineCameraComponent:GetVerticalProjectionOffset ``

## `` CineCameraComponent:SetCropPresetByName ``

Задать текущие параметры объектива по названию набора настроек.

Результат — `` void ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPresetName `` | `` FString `` | — | — |

`` /Script/CinematicCamera.CineCameraComponent:SetCropPresetByName ``

## `` CineCameraComponent:SetCropSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewCropSettings `` | `` FPlateCropSettings `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetCropSettings ``

## `` CineCameraComponent:SetCurrentAperture ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewCurrentAperture `` | `` float `` | const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetCurrentAperture ``

## `` CineCameraComponent:SetCurrentFocalLength ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFocalLength `` | `` float `` | — | — |

`` /Script/CinematicCamera.CineCameraComponent:SetCurrentFocalLength ``

## `` CineCameraComponent:SetCustomNearClippingPlane ``

Задаёт расстояние до ближней плоскости пересечения кинокамеры.

Результат — `` void ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewCustomNearClippingPlane `` | `` float `` | const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetCustomNearClippingPlane ``

## `` CineCameraComponent:SetFilmback ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFilmback `` | `` FCameraFilmbackSettings `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetFilmback ``

## `` CineCameraComponent:SetFilmbackPresetByName ``

Задать текущие параметры готовых настроек по названию набора настроек.

Результат — `` void ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPresetName `` | `` FString `` | — | — |

`` /Script/CinematicCamera.CineCameraComponent:SetFilmbackPresetByName ``

## `` CineCameraComponent:SetFocusSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFocusSettings `` | `` FCameraFocusSettings `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetFocusSettings ``

## `` CineCameraComponent:SetLensPresetByName ``

Задать текущие параметры объектива по названию набора настроек.

Результат — `` void ``.

Категория — Cine Camera.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPresetName `` | `` FString `` | — | — |

`` /Script/CinematicCamera.CineCameraComponent:SetLensPresetByName ``

## `` CineCameraComponent:SetLensSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewLensSettings `` | `` FCameraLensSettings `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraComponent:SetLensSettings ``

## `` CineCameraSettings:GetCineCameraSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCineCameraSettings* ``.

Категория — Cinematics.

Флаги — Final, Native, Static, Private, BlueprintCallable.

`` /Script/CinematicCamera.CineCameraSettings:GetCineCameraSettings ``

## `` CineCameraSettings:GetCropPresetByName ``

Получает параметры обрезки, связанные с данным названием заготовки
Возвращает true, если заготовка с данным названием не была найдена

Результат — `` bool ``.

Категория — Cinematics.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PresetName `` | `` FString `` | const | — |
| `` CropSettings `` | `` FPlateCropSettings `` | out | — |

`` /Script/CinematicCamera.CineCameraSettings:GetCropPresetByName ``

## `` CineCameraSettings:GetCropPresetNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Private, Const.

`` /Script/CinematicCamera.CineCameraSettings:GetCropPresetNames ``

## `` CineCameraSettings:GetFilmbackPresetByName ``

Получает настройки плёнки, связанные с заданным названием готовой настройки
Возвращает значение true, если готовая настройка с данным названием была найдена

Результат — `` bool ``.

Категория — Cinematics.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PresetName `` | `` FString `` | const | — |
| `` FilmbackSettings `` | `` FCameraFilmbackSettings `` | out | — |

`` /Script/CinematicCamera.CineCameraSettings:GetFilmbackPresetByName ``

## `` CineCameraSettings:GetFilmbackPresetNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Private, Const.

`` /Script/CinematicCamera.CineCameraSettings:GetFilmbackPresetNames ``

## `` CineCameraSettings:GetLensPresetByName ``

Получает параметры объектива, связанные с данным названием заготовки
Возвращает true, если заготовка с данным названием не была найдена

Результат — `` bool ``.

Категория — Cinematics.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PresetName `` | `` FString `` | const | — |
| `` LensSettings `` | `` FCameraLensSettings `` | out | — |

`` /Script/CinematicCamera.CineCameraSettings:GetLensPresetByName ``

## `` CineCameraSettings:GetLensPresetNames ``

Функции, используемые для метаданных GetOptions

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Private, Const.

`` /Script/CinematicCamera.CineCameraSettings:GetLensPresetNames ``

## `` CineCameraSettings:SetCropPresets ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCropPresets `` | `` TArray<FNamedPlateCropPreset> `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetCropPresets ``

## `` CineCameraSettings:SetDefaultCropPresetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultCropPresetName `` | `` FString `` | const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetDefaultCropPresetName ``

## `` CineCameraSettings:SetDefaultFilmbackPreset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultFilmbackPreset `` | `` FString `` | const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetDefaultFilmbackPreset ``

## `` CineCameraSettings:SetDefaultLensFStop ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultLensFStop `` | `` float `` | const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetDefaultLensFStop ``

## `` CineCameraSettings:SetDefaultLensFocalLength ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultLensFocalLength `` | `` float `` | const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetDefaultLensFocalLength ``

## `` CineCameraSettings:SetDefaultLensPresetName ``

Внутренние функции задающего метода Blueprint, вызывающие SaveConfig после настройки переменной для сохранения настроек

Результат — `` void ``.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultLensPresetName `` | `` FString `` | const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetDefaultLensPresetName ``

## `` CineCameraSettings:SetFilmbackPresets ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilmbackPresets `` | `` TArray<FNamedFilmbackPreset> `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetFilmbackPresets ``

## `` CineCameraSettings:SetLensPresets ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLensPresets `` | `` TArray<FNamedLensPreset> `` | out, reference, const | — |

`` /Script/CinematicCamera.CineCameraSettings:SetLensPresets ``

