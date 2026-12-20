# Water

[Все модули](README.md)

## `` BuoyancyComponent:GetCurrentWaterBodyComponents ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UWaterBodyComponent*> ``.

Категория — Buoyancy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.BuoyancyComponent:GetCurrentWaterBodyComponents ``

## `` BuoyancyComponent:GetLastWaterSurfaceInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Buoyancy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutWaterPlaneLocation `` | `` FVector `` | out | — |
| `` OutWaterPlaneNormal `` | `` FVector `` | out | — |
| `` OutWaterSurfacePosition `` | `` FVector `` | out | — |
| `` OutWaterDepth `` | `` float `` | out | — |
| `` OutWaterBodyIdx `` | `` int32 `` | out | — |
| `` OutWaterVelocity `` | `` FVector `` | out | — |

`` /Script/Water.BuoyancyComponent:GetLastWaterSurfaceInfo ``

## `` BuoyancyComponent:IsInWaterBody ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Buoyancy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.BuoyancyComponent:IsInWaterBody ``

## `` BuoyancyComponent:IsOverlappingWaterBody ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Buoyancy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.BuoyancyComponent:IsOverlappingWaterBody ``

## `` BuoyancyComponent:OnPontoonEnteredWater ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Cosmetic.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pontoon `` | `` FSphericalPontoon `` | out, reference, const | — |

`` /Script/Water.BuoyancyComponent:OnPontoonEnteredWater ``

## `` BuoyancyComponent:OnPontoonExitedWater ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Cosmetic.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pontoon `` | `` FSphericalPontoon `` | out, reference, const | — |

`` /Script/Water.BuoyancyComponent:OnPontoonExitedWater ``

## `` BuoyancyManager:GetBuoyancyComponentManager ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Manager `` | `` ABuoyancyManager* `` | out | — |

`` /Script/Water.BuoyancyManager:GetBuoyancyComponentManager ``

## `` GerstnerWaterWaveGeneratorBase:GenerateGerstnerWaves ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Generation.

Флаги — Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutWaves `` | `` TArray<FGerstnerWave> `` | out | — |

`` /Script/Water.GerstnerWaterWaveGeneratorBase:GenerateGerstnerWaves ``

## `` NiagaraWaterFunctionLibrary:SetWaterBody ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` WaterBody `` | `` AWaterBody* `` | — | — |

`` /Script/Water.NiagaraWaterFunctionLibrary:SetWaterBody ``

## `` NiagaraWaterFunctionLibrary:SetWaterBodyComponent ``

Устанавливает компонент водоёма в интерфейсе данных воды Niagara системы частиц Niagara

Результат — `` void ``.

Категория — Water.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` WaterBodyComponent `` | `` UWaterBodyComponent* `` | — | — |

`` /Script/Water.NiagaraWaterFunctionLibrary:SetWaterBodyComponent ``

## `` OnCameraUnderwaterStateChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsUnderWater `` | `` bool `` | — | — |
| `` DepthUnderwater `` | `` float `` | — | — |

`` /Script/Water.OnCameraUnderwaterStateChanged__DelegateSignature ``

## `` OnPontoonEnteredWater__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pontoon `` | `` FSphericalPontoon `` | out, reference, const | — |

`` /Script/Water.OnPontoonEnteredWater__DelegateSignature ``

## `` OnPontoonExitedWater__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pontoon `` | `` FSphericalPontoon `` | out, reference, const | — |

`` /Script/Water.OnPontoonExitedWater__DelegateSignature ``

## `` OnWaterInfoTextureArrayCreated__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WaterInfoTextureArray `` | `` UTextureRenderTarget2DArray* `` | const | — |

`` /Script/Water.OnWaterInfoTextureArrayCreated__DelegateSignature ``

## `` OnWaterScalabilityChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/Water.OnWaterScalabilityChanged__DelegateSignature ``

## `` WaterBody:GetAudioIntensityAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — WaterBody.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBody:GetAudioIntensityAtSplineInputKey ``

## `` WaterBody:GetExclusionVolumes ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AWaterBodyExclusionVolume*> ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBody:GetExclusionVolumes ``

## `` WaterBody:GetIslands ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AWaterBodyIsland*> ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBody:GetIslands ``

## `` WaterBody:GetRiverToLakeTransitionMaterialInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBody:GetRiverToLakeTransitionMaterialInstance ``

## `` WaterBody:GetRiverToOceanTransitionMaterialInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBody:GetRiverToOceanTransitionMaterialInstance ``

## `` WaterBody:GetWaterBodyComponent ``

Возвращает компонент водоёма

Результат — `` UWaterBodyComponent* ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBody:GetWaterBodyComponent ``

## `` WaterBody:GetWaterBodyType ``

Возвращает тип тела

Результат — `` EWaterBodyType ``.

Категория — Water.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBody:GetWaterBodyType ``

## `` WaterBody:GetWaterMaterialInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBody:GetWaterMaterialInstance ``

## `` WaterBody:GetWaterSpline ``

Возвращает компонент сплайна воды

Результат — `` UWaterSplineComponent* ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBody:GetWaterSpline ``

## `` WaterBody:GetWaterVelocityAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — WaterBody.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBody:GetWaterVelocityAtSplineInputKey ``

## `` WaterBody:GetWaterVelocityVectorAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — WaterBody.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBody:GetWaterVelocityVectorAtSplineInputKey ``

## `` WaterBody:OnWaterBodyChanged ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bShapeOrPositionChanged `` | `` bool `` | — | — |
| `` bWeightmapSettingsChanged `` | `` bool `` | — | `` false `` |

`` /Script/Water.WaterBody:OnWaterBodyChanged ``

## `` WaterBody:SetWaterMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBody:SetWaterMaterial ``

## `` WaterBody:SetWaterWaves ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Wave.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWaterWaves `` | `` UWaterWavesBase* `` | — | — |

`` /Script/Water.WaterBody:SetWaterWaves ``

## `` WaterBodyComponent:GetAudioIntensityAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — WaterBody.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBodyComponent:GetAudioIntensityAtSplineInputKey ``

## `` WaterBodyComponent:GetCollisionComponents ``

Возвращает компоненты столкновения тела

Результат — `` TArray<UPrimitiveComponent*> ``.

Категория — Collision.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInOnlyEnabledComponents `` | `` bool `` | — | `` true `` |

`` /Script/Water.WaterBodyComponent:GetCollisionComponents ``

## `` WaterBodyComponent:GetExclusionVolumes ``

Получает область исключения, влияющую на этот водоём

Результат — `` TArray<AWaterBodyExclusionVolume*> ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetExclusionVolumes ``

## `` WaterBodyComponent:GetIslands ``

Получает острова, влияющие на этот водоём

Результат — `` TArray<AWaterBodyIsland*> ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetIslands ``

## `` WaterBodyComponent:GetMaxWaveHeight ``

Возвращает максимальную высоту, на которую могут попасть волны этого водоёма. Может вызываться независимо от того, поддерживает ли водоём волны или нет

Результат — `` float ``.

Категория — Wave.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetMaxWaveHeight ``

## `` WaterBodyComponent:GetRiverToLakeTransitionMaterial ``

Возвращает материал перехода реки в озеро

Результат — `` UMaterialInterface* ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetRiverToLakeTransitionMaterial ``

## `` WaterBodyComponent:GetRiverToLakeTransitionMaterialInstance ``

Возвращает экземпляр материала перехода реки в озеро (для внутреннего использования; используйте вместо этого AWaterBodyRiver)

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetRiverToLakeTransitionMaterialInstance ``

## `` WaterBodyComponent:GetRiverToOceanTransitionMaterial ``

Возвращает материал перехода реки в океан

Результат — `` UMaterialInterface* ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetRiverToOceanTransitionMaterial ``

## `` WaterBodyComponent:GetRiverToOceanTransitionMaterialInstance ``

Возвращает экземпляр материала перехода реки в океан (для внутреннего использования; используйте вместо этого AWaterBodyRiver)

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetRiverToOceanTransitionMaterialInstance ``

## `` WaterBodyComponent:GetStandardRenderableComponents ``

Получает список компонентов примитивов, используемых данным водоёмом, когда он не отрисовывается сеткой воды (например, компонент статичной сетки, используемый, когда включена настройка WaterMeshOverride)

Результат — `` TArray<UPrimitiveComponent*> ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetStandardRenderableComponents ``

## `` WaterBodyComponent:GetUnderwaterPostProcessMaterialInstance ``

Возвращает MID постобработки под водой

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetUnderwaterPostProcessMaterialInstance ``

## `` WaterBodyComponent:GetWaterBodyActor ``

Возвращает WaterBodyActor, которому принадлежит данный компонент

Результат — `` AWaterBody* ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetWaterBodyActor ``

## `` WaterBodyComponent:GetWaterInfoMaterialInstance ``

Возвращает MID информации о воде

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetWaterInfoMaterialInstance ``

## `` WaterBodyComponent:GetWaterLODMaterialInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetWaterLODMaterialInstance ``

## `` WaterBodyComponent:GetWaterMaterial ``

Возвращает материал воды

Результат — `` UMaterialInterface* ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetWaterMaterial ``

## `` WaterBodyComponent:GetWaterMaterialInstance ``

Возвращает MID воды

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetWaterMaterialInstance ``

## `` WaterBodyComponent:GetWaterSpline ``

Возвращает компонент сплайна воды

Результат — `` UWaterSplineComponent* ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetWaterSpline ``

## `` WaterBodyComponent:GetWaterStaticMeshMaterialInstance ``

Возвращает MID статичной сетки воды

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Water.WaterBodyComponent:GetWaterStaticMeshMaterialInstance ``

## `` WaterBodyComponent:GetWaterSurfaceInfoAtLocation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLocation `` | `` FVector `` | out, reference, const | — |
| `` OutWaterSurfaceLocation `` | `` FVector `` | out | — |
| `` OutWaterSurfaceNormal `` | `` FVector `` | out | — |
| `` OutWaterVelocity `` | `` FVector `` | out | — |
| `` OutWaterDepth `` | `` float `` | out | — |
| `` bIncludeDepth `` | `` bool `` | — | `` false `` |

`` /Script/Water.WaterBodyComponent:GetWaterSurfaceInfoAtLocation ``

## `` WaterBodyComponent:GetWaterVelocityAtSplineInputKey ``

Запросы сплайнов, характерные для типа метаданных

Результат — `` float ``.

Категория — WaterBody.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBodyComponent:GetWaterVelocityAtSplineInputKey ``

## `` WaterBodyComponent:GetWaterVelocityVectorAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — WaterBody.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBodyComponent:GetWaterVelocityVectorAtSplineInputKey ``

## `` WaterBodyComponent:GetWaterWaves ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWaterWavesBase* ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyComponent:GetWaterWaves ``

## `` WaterBodyComponent:OnWaterBodyChanged ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bShapeOrPositionChanged `` | `` bool `` | — | — |
| `` bWeightmapSettingsChanged `` | `` bool `` | — | `` false `` |
| `` bUserTriggeredChanged `` | `` bool `` | — | `` false `` |

`` /Script/Water.WaterBodyComponent:OnWaterBodyChanged ``

## `` WaterBodyComponent:SetAudioIntensityAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |
| `` InAudioIntensity `` | `` float `` | — | — |

`` /Script/Water.WaterBodyComponent:SetAudioIntensityAtSplineInputKey ``

## `` WaterBodyComponent:SetUnderwaterPostProcessMaterial ``

Устанавливает материал постобработки под водой

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyComponent:SetUnderwaterPostProcessMaterial ``

## `` WaterBodyComponent:SetWaterAndUnderWaterPostProcessMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWaterMaterial `` | `` UMaterialInterface* `` | — | — |
| `` InUnderWaterPostProcessMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterAndUnderWaterPostProcessMaterial ``

## `` WaterBodyComponent:SetWaterBodyStaticMeshEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterBodyStaticMeshEnabled ``

## `` WaterBodyComponent:SetWaterInfoMaterial ``

Задаёт материалы, используемые для отрисовки текстуры с информацией о воде этого водоёма.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterInfoMaterial ``

## `` WaterBodyComponent:SetWaterMaterial ``

Устанавливает материал воды

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterMaterial ``

## `` WaterBodyComponent:SetWaterStaticMeshMaterial ``

Устанавливает материал статичной сетки воды

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterStaticMeshMaterial ``

## `` WaterBodyComponent:SetWaterVelocityAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |
| `` InVelocity `` | `` float `` | — | — |

`` /Script/Water.WaterBodyComponent:SetWaterVelocityAtSplineInputKey ``

## `` WaterBodyComponent:SetWaterZoneOverride ``

Переопределить стандартное поведение водоёмов, определяя их водную зону на основе границ, и установить определённую водную зону, в которой должен быть зарегистрирован данный водоём.

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWaterZoneOverride `` | `` TSoftObjectPtr<AWaterZone> `` | out, reference, const | — |

`` /Script/Water.WaterBodyComponent:SetWaterZoneOverride ``

## `` WaterBodyIsland:GetWaterSpline ``

~Конец интерфейса AActor

Результат — `` UWaterSplineComponent* ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterBodyIsland:GetWaterSpline ``

## `` WaterBodyOceanComponent:FillWaterZoneWithOcean ``

Перестраивает сетку океана, чтобы полностью заполнить зону, к которой она относится.

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly.

`` /Script/Water.WaterBodyOceanComponent:FillWaterZoneWithOcean ``

## `` WaterBodyRiverComponent:GetRiverDepthAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:GetRiverDepthAtSplineInputKey ``

## `` WaterBodyRiverComponent:GetRiverWidthAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:GetRiverWidthAtSplineInputKey ``

## `` WaterBodyRiverComponent:SetLakeAndOceanTransitionMaterials ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLakeTransition `` | `` UMaterialInterface* `` | — | — |
| `` InOceanTransition `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:SetLakeAndOceanTransitionMaterials ``

## `` WaterBodyRiverComponent:SetLakeTransitionMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMat `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:SetLakeTransitionMaterial ``

## `` WaterBodyRiverComponent:SetOceanTransitionMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMat `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:SetOceanTransitionMaterial ``

## `` WaterBodyRiverComponent:SetRiverDepthAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |
| `` InDepth `` | `` float `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:SetRiverDepthAtSplineInputKey ``

## `` WaterBodyRiverComponent:SetRiverWidthAtSplineInputKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — WaterBody.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` float `` | — | — |
| `` InWidth `` | `` float `` | — | — |

`` /Script/Water.WaterBodyRiverComponent:SetRiverWidthAtSplineInputKey ``

## `` WaterMeshComponent:IsEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterMeshComponent:IsEnabled ``

## `` WaterSplineComponent:K2_SynchronizeAndBroadcastDataChange ``

Вызвать для обновления сплайна воды
Требуется при использовании USplineComponent::AddPoint(s) вместо редактирования сплайна в редакторе

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Water.WaterSplineComponent:K2_SynchronizeAndBroadcastDataChange ``

## `` WaterSubsystem:GetCameraUnderwaterDepth ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetCameraUnderwaterDepth ``

## `` WaterSubsystem:GetOceanBaseHeight ``

Возвращает базовую высоту океана. Должно соответствовать положению мира Z

Результат — `` float ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetOceanBaseHeight ``

## `` WaterSubsystem:GetOceanFloodHeight ``

Возвращает относительный уровень затопления

Результат — `` float ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetOceanFloodHeight ``

## `` WaterSubsystem:GetOceanTotalHeight ``

Возвращает общую высоту океана. Должно соответствовать базовой высоте плюс любой дополнительной высоте, например, уровню затопления

Результат — `` float ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetOceanTotalHeight ``

## `` WaterSubsystem:GetShallowWaterMaxDynamicForces ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/Water.WaterSubsystem:GetShallowWaterMaxDynamicForces ``

## `` WaterSubsystem:GetShallowWaterMaxImpulseForces ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/Water.WaterSubsystem:GetShallowWaterMaxImpulseForces ``

## `` WaterSubsystem:GetShallowWaterSimulationRenderTargetSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/Water.WaterSubsystem:GetShallowWaterSimulationRenderTargetSize ``

## `` WaterSubsystem:GetSmoothedWorldTimeSeconds ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetSmoothedWorldTimeSeconds ``

## `` WaterSubsystem:GetUnderwaterCollisionTraceDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/Water.WaterSubsystem:GetUnderwaterCollisionTraceDistance ``

## `` WaterSubsystem:GetUnderwaterPreciseTraceDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/Water.WaterSubsystem:GetUnderwaterPreciseTraceDistance ``

## `` WaterSubsystem:GetWaterTimeSeconds ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:GetWaterTimeSeconds ``

## `` WaterSubsystem:IsShallowWaterSimulationEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:IsShallowWaterSimulationEnabled ``

## `` WaterSubsystem:IsUnderwaterPostProcessEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:IsUnderwaterPostProcessEnabled ``

## `` WaterSubsystem:IsWaterRenderingEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterSubsystem:IsWaterRenderingEnabled ``

## `` WaterSubsystem:PrintToWaterLog ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FString `` | — | — |
| `` bWarning `` | `` bool `` | — | — |

`` /Script/Water.WaterSubsystem:PrintToWaterLog ``

## `` WaterSubsystem:SetOceanFloodHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Water.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFloodHeight `` | `` float `` | — | — |

`` /Script/Water.WaterSubsystem:SetOceanFloodHeight ``

## `` WaterZone:ForceUpdateWaterInfoTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Debug.

Флаги — Final, RequiredAPI, Native, Private, EditorOnly.

`` /Script/Water.WaterZone:ForceUpdateWaterInfoTexture ``

## `` WaterZone:GetWaterZoneIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Water.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Water.WaterZone:GetWaterZoneIndex ``

## `` WaterZone:SetFarMeshMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFarMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Water.WaterZone:SetFarMeshMaterial ``

