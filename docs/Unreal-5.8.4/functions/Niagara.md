# Niagara

[Все модули](README.md)

## `` AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCache ``

Запись кэша симуляции с настраиваемыми параметрами записи.

Результат — `` UAsyncNiagaraCaptureSimCache* ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimCache `` | `` UNiagaraSimCache* `` | — | — |
| `` CreateParameters `` | `` FNiagaraSimCacheCreateParameters `` | — | — |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` CaptureParameters `` | `` FNiagaraSimCacheCaptureParameters `` | — | — |
| `` OutSimCache `` | `` UNiagaraSimCache* `` | out | — |

`` /Script/Niagara.AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCache ``

## `` AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCacheMultiFrame ``

Записывать кадры из указанной симуляции в SimCache, пока симуляция не станет неактивной, не завершится или не будет достигнуто предельное значение NumFrames.
Запись выполняется в конце каждого кадра, начиная с этого.
CaptureRate позволяет снизить частоту записи. Так, при частоте 2 будут записаны кадры 0, 2, 4 и т. д.
Когда параметру AdvanceSimulation присвоено значение true, вместо считывания каждого кадра из компонента цикл симуляции продвигается вручную, пока не будет записано необходимое количество кадров.

Результат — `` UAsyncNiagaraCaptureSimCache* ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimCache `` | `` UNiagaraSimCache* `` | — | — |
| `` CreateParameters `` | `` FNiagaraSimCacheCreateParameters `` | — | — |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OutSimCache `` | `` UNiagaraSimCache* `` | out | — |
| `` NumFrames `` | `` int32 `` | — | `` 16 `` |
| `` CaptureRate `` | `` int32 `` | — | `` 1 `` |
| `` bAdvanceSimulation `` | `` bool `` | — | `` false `` |
| `` AdvanceDeltaTime `` | `` float `` | — | `` 0.016660 `` |

`` /Script/Niagara.AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCacheMultiFrame ``

## `` AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCacheUntilComplete ``

Записывать кадры из указанной симуляции в SimCache, пока симуляция не станет неактивной или не завершится.
Запись выполняется в конце каждого кадра, начиная с этого.
CaptureRate позволяет снизить частоту записи. Так, при частоте 2 будут записаны кадры 0, 2, 4 и т. д.
Когда параметру AdvanceSimulation присвоено значение true, вместо считывания каждого кадра из компонента симуляция продвигается вручную до тех пор, пока не будет завершена запись цикла.

Результат — `` UAsyncNiagaraCaptureSimCache* ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimCache `` | `` UNiagaraSimCache* `` | — | — |
| `` CreateParameters `` | `` FNiagaraSimCacheCreateParameters `` | — | — |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OutSimCache `` | `` UNiagaraSimCache* `` | out | — |
| `` CaptureRate `` | `` int32 `` | — | `` 1 `` |
| `` bAdvanceSimulation `` | `` bool `` | — | `` false `` |
| `` AdvanceDeltaTime `` | `` float `` | — | `` 0.016660 `` |

`` /Script/Niagara.AsyncNiagaraCaptureSimCache:CaptureNiagaraSimCacheUntilComplete ``

## `` AsyncNiagaraCaptureSimCache:OnCaptureComplete__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/Niagara.AsyncNiagaraCaptureSimCache:OnCaptureComplete__DelegateSignature ``

## `` MovieSceneNiagaraSystemSpawnSection:GetAgeUpdateMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraAgeUpdateMode ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:GetAgeUpdateMode ``

## `` MovieSceneNiagaraSystemSpawnSection:GetAllowScalability ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Niagara|Life Cycle.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:GetAllowScalability ``

## `` MovieSceneNiagaraSystemSpawnSection:GetSectionEndBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraSystemSpawnSectionEndBehavior ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:GetSectionEndBehavior ``

## `` MovieSceneNiagaraSystemSpawnSection:GetSectionEvaluateBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraSystemSpawnSectionEvaluateBehavior ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:GetSectionEvaluateBehavior ``

## `` MovieSceneNiagaraSystemSpawnSection:GetSectionStartBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraSystemSpawnSectionStartBehavior ``.

Категория — Niagara|Life Cycle.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:GetSectionStartBehavior ``

## `` MovieSceneNiagaraSystemSpawnSection:SetAgeUpdateMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMode `` | `` ENiagaraAgeUpdateMode `` | — | — |

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:SetAgeUpdateMode ``

## `` MovieSceneNiagaraSystemSpawnSection:SetAllowScalability ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Life Cycle.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInAllowScalability `` | `` bool `` | — | — |

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:SetAllowScalability ``

## `` MovieSceneNiagaraSystemSpawnSection:SetSectionEndBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBehavior `` | `` ENiagaraSystemSpawnSectionEndBehavior `` | — | — |

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:SetSectionEndBehavior ``

## `` MovieSceneNiagaraSystemSpawnSection:SetSectionEvaluateBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBehavior `` | `` ENiagaraSystemSpawnSectionEvaluateBehavior `` | — | — |

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:SetSectionEvaluateBehavior ``

## `` MovieSceneNiagaraSystemSpawnSection:SetSectionStartBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Life Cycle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBehavior `` | `` ENiagaraSystemSpawnSectionStartBehavior `` | — | — |

`` /Script/Niagara.MovieSceneNiagaraSystemSpawnSection:SetSectionStartBehavior ``

## `` NiagaraActor:GetDestroyOnSystemFinish ``

Возвращает значение true, если система выполнит уничтожение по завершении

Результат — `` bool ``.

Категория — NiagaraActor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraActor:GetDestroyOnSystemFinish ``

## `` NiagaraActor:OnNiagaraSystemFinished ``

Обратный вызов после завершения работы системы Niagara.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FinishedComponent `` | `` UNiagaraComponent* `` | — | — |

`` /Script/Niagara.NiagaraActor:OnNiagaraSystemFinished ``

## `` NiagaraActor:SetDestroyOnSystemFinish ``

Задайте значение "true", чтобы этот актор самоуничтожался после завершения работы системы Niagara, в противном случае "false"

Результат — `` void ``.

Категория — NiagaraActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bShouldDestroyOnSystemFinish `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraActor:SetDestroyOnSystemFinish ``

## `` NiagaraBaselineController:GetSystem ``

Возвращает систему для этой базовой линии. При необходимости будет загружать систему синхронно.

Результат — `` UNiagaraSystem* ``.

Категория — Baseline.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraBaselineController:GetSystem ``

## `` NiagaraBaselineController:OnBeginTest ``

Вызывается из системы статистики, когда начинается сбор статистики для указанного ресурса системы.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/Niagara.NiagaraBaselineController:OnBeginTest ``

## `` NiagaraBaselineController:OnEndTest ``

Вызывается из системы статистики по завершении теста, с окончательной статистикой для указанного ресурса системы.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Stats `` | `` FNiagaraPerfBaselineStats `` | — | — |

`` /Script/Niagara.NiagaraBaselineController:OnEndTest ``

## `` NiagaraBaselineController:OnOwnerTick ``

Вызывается при выполнении такта владеющего актора.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraBaselineController:OnOwnerTick ``

## `` NiagaraBaselineController:OnTickTest ``

Возвращает информацию о том, завершён или нет базовый тест.

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/Niagara.NiagaraBaselineController:OnTickTest ``

## `` NiagaraComponent:AdvanceSimulation ``

Ускоряет симуляцию этой системы на заданное количество тактов и разницу времени.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TickCount `` | `` int32 `` | — | — |
| `` TickDeltaSeconds `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:AdvanceSimulation ``

## `` NiagaraComponent:AdvanceSimulationByTime ``

Ускоряет симуляцию этой системы на заданное время в секундах и дельта-время. Ускорение выполняется в целых тактах в TickDeltaSeconds, поэтому фактическое симулируемое время будет ближайшим меньшим значением, кратным TickDeltaSeconds.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimulateTime `` | `` float `` | — | — |
| `` TickDeltaSeconds `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:AdvanceSimulationByTime ``

## `` NiagaraComponent:ClearEmitterFixedBounds ``

Очистить все ранее установленные фиксированные границы для экземпляра генератора.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EmitterName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraComponent:ClearEmitterFixedBounds ``

## `` NiagaraComponent:ClearParameterCollectionOverrides ``

Сбросить все переопределения набора параметров.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraComponent:ClearParameterCollectionOverrides ``

## `` NiagaraComponent:ClearSimCache ``

Очистить кэш любой активной симуляции.
При очистке кэша выполняющейся симуляции может потребоваться выполнить сброс или продолжить, при этом данная опция применима только
при использовании всего кэша симуляции.  Отдельный кэш модуля отрисовки всегда будет сбрасываться, поскольку продолжение
симуляции невозможно из-за отсутствующих данных симуляции.

Результат — `` void ``.

Категория — SimCache.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bResetSystem `` | `` bool `` | — | `` false `` |

`` /Script/Niagara.NiagaraComponent:ClearSimCache ``

## `` NiagaraComponent:ClearSystemFixedBounds ``

Очистить все ранее установленные фиксированные границы для экземпляра системы.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraComponent:ClearSystemFixedBounds ``

## `` NiagaraComponent:GetAgeUpdateMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraAgeUpdateMode ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetAgeUpdateMode ``

## `` NiagaraComponent:GetAllowScalability ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetAllowScalability ``

## `` NiagaraComponent:GetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraSystem* ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetAsset ``

## `` NiagaraComponent:GetCustomTimeDilation ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetCustomTimeDilation ``

## `` NiagaraComponent:GetDataInterface ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraDataInterface* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraComponent:GetDataInterface ``

## `` NiagaraComponent:GetDesiredAge ``

Получает требуемый возраст экземпляра системы.  Функция актуальна только при использовании режима обновления возраста DesiredAge.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetDesiredAge ``

## `` NiagaraComponent:GetEmitterFixedBounds ``

Получает фиксированные границы экземпляра генератора.
Возвращает установленные пользователем фиксированные границы, если они заданы, или фиксированные границы генератора, если заданы они.
Примечание: возвращённое поле может быть неверным, если фиксированные границы не существуют

Результат — `` FBox ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EmitterName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraComponent:GetEmitterFixedBounds ``

## `` NiagaraComponent:GetForceLocalPlayerEffect ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetForceLocalPlayerEffect ``

## `` NiagaraComponent:GetForceSolo ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetForceSolo ``

## `` NiagaraComponent:GetLockDesiredAgeDeltaTimeToSeekDelta ``

Получает информацию о том, привязана ли к дельте поиска дельта времени, используемая для выполнения такта экземпляра системы при использовании требуемого возраста.  Если true, такт экземпляра системы
 будет выполняться только тогда, когда требуемый возраст изменился больше чем на дельту поиска.  Если false, такт экземпляра системы будет выполняться при изменении требуемого возраста,
   когда поиск не производится.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetLockDesiredAgeDeltaTimeToSeekDelta ``

## `` NiagaraComponent:GetMaxSimTime ``

Получить максимальное время ЦП в секундах, используемое для симуляции необходимого возраста, при превышении этого лимита такты обрабатываются в следующем кадре.
Функция актуальна только при использовании режима обновления возраста DesiredAge.
Примечание: компонент невидим, если обработаны не все такты, а для SetCanRenderWhileSeeking установлено значение "true"

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetMaxSimTime ``

## `` NiagaraComponent:GetOcclusionQueryMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraOcclusionQueryMode ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetOcclusionQueryMode ``

## `` NiagaraComponent:GetPreviewLODDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Preview.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetPreviewLODDistance ``

## `` NiagaraComponent:GetPreviewLODDistanceEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Preview.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetPreviewLODDistanceEnabled ``

## `` NiagaraComponent:GetRandomSeedOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetRandomSeedOffset ``

## `` NiagaraComponent:GetSeekDelta ``

Получает дельта-значение, которое используется при поиске от текущего возраста до желаемого возраста.  Функция актуальна
      только при использовании режима обновления возраста DesiredAge.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetSeekDelta ``

## `` NiagaraComponent:GetSimCache ``

Получение кэша активной симуляции. Возвращает пустое значение (null), если активная симуляция отсутствует.

Результат — `` UNiagaraSimCache* ``.

Категория — SimCache.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetSimCache ``

## `` NiagaraComponent:GetSystemFixedBounds ``

Получает фиксированные границы экземпляра системы.
Возвращает установленные пользователем фиксированные границы, если они заданы, или фиксированные границы системы, если заданы они.
Примечание: возвращённое поле может быть неверным, если фиксированные границы не существуют

Результат — `` FBox ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetSystemFixedBounds ``

## `` NiagaraComponent:GetTickBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` ENiagaraTickBehavior ``.

Категория — Niagara.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:GetTickBehavior ``

## `` NiagaraComponent:GetVariableBool ``

Получает логический параметр Niagara по названию.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableBool ``

## `` NiagaraComponent:GetVariableColor ``

Получает параметр линейного цвета Niagara по названию.

Результат — `` FLinearColor ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableColor ``

## `` NiagaraComponent:GetVariableFloat ``

Получает параметр с плавающей запятой Niagara по названию.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableFloat ``

## `` NiagaraComponent:GetVariableInt ``

Получает целочисленный параметр Niagara по названию.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableInt ``

## `` NiagaraComponent:GetVariableMatrix ``

Получает матричный параметр Niagara по названию.

Результат — `` FMatrix ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableMatrix ``

## `` NiagaraComponent:GetVariablePosition ``

Получает параметр положения Niagara по названию.

Результат — `` FVector ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariablePosition ``

## `` NiagaraComponent:GetVariableQuat ``

Получает параметр кватерниона Niagara по названию.

Результат — `` FQuat ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableQuat ``

## `` NiagaraComponent:GetVariableVec2 ``

Получает параметр типа Vector2 Niagara по названию.

Результат — `` FVector2D ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableVec2 ``

## `` NiagaraComponent:GetVariableVec3 ``

Получает параметр типа Vector3 Niagara по названию.

Результат — `` FVector ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableVec3 ``

## `` NiagaraComponent:GetVariableVec4 ``

Получает параметр типа Vector4 Niagara по названию.

Результат — `` FVector4 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraComponent:GetVariableVec4 ``

## `` NiagaraComponent:InitForPerformanceBaseline ``

Инициализирует этот компонент для захвата базовой линии производительности.
В этом случае будут выполняться такие действия, как отключение дистанции видимости и установка LODDistance на уровне 0, чтобы обеспечить максимальную оптимизацию потребления памяти эффектом.

Результат — `` void ``.

Категория — Performance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraComponent:InitForPerformanceBaseline ``

## `` NiagaraComponent:IsPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraComponent:IsPaused ``

## `` NiagaraComponent:ReinitializeSystem ``

Вызывается, когда внешний объект желает заставить эту систему повторно инициализироваться из данных системы.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraComponent:ReinitializeSystem ``

## `` NiagaraComponent:RemoveParameterCollectionOverride ``

При удалении группы переопределения выполняет восстановление экземпляра по умолчанию.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OverrideCollection `` | `` UNiagaraParameterCollectionInstance* `` | — | — |

`` /Script/Niagara.NiagaraComponent:RemoveParameterCollectionOverride ``

## `` NiagaraComponent:ResetSystem ``

Сбрасывает систему в исходное состояние до симуляции.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraComponent:ResetSystem ``

## `` NiagaraComponent:SeekToDesiredAge ``

Устанавливает желаемый возраст экземпляра системы и указывает, что это изменение является поисковым запросом.  При поиске желаемого возраста
         компонент может также предотвращать отрисовку.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredAge `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SeekToDesiredAge ``

## `` NiagaraComponent:SetAgeUpdateMode ``

Задаёт режим обновления возраста для экземпляра системы.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAgeUpdateMode `` | `` ENiagaraAgeUpdateMode `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetAgeUpdateMode ``

## `` NiagaraComponent:SetAllowScalability ``

Устанавливает, может ли этот компонент выполнять проверки масштабируемости, подвергаться исключению и т. д. Иногда полезно отключить эту функцию для определённых компонентов. Например, это могут быть эффекты в локальном плеере.

Результат — `` void ``.

Категория — Scalability.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAllow `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetAllowScalability ``

## `` NiagaraComponent:SetAsset ``

Переключить ресурс, используемый компонентом.
Это требует от Niagara ожидания одновременного исполнения и переопределения хранилищ параметров для синхронизации с новым ресурсом.
Существующие параметры по умолчанию сбрасываются при вызове SetAsset. Чтобы оставить данные существующего параметра как есть, нужно изменить bResetExistingOverrideParameters.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UNiagaraSystem* `` | — | — |
| `` bResetExistingOverrideParameters `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraComponent:SetAsset ``

## `` NiagaraComponent:SetAutoDestroy ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInAutoDestroy `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetAutoDestroy ``

## `` NiagaraComponent:SetCanRenderWhileSeeking ``

Устанавливает, может ли система выполнять отрисовку во время поиска.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInCanRenderWhileSeeking `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetCanRenderWhileSeeking ``

## `` NiagaraComponent:SetCustomTimeDilation ``

Устанавливает пользовательское значение замедления времени для компонента.
Примечание: это доступно только для компонентов, которые в настоящее время находятся в одиночном режиме.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dilation `` | `` float `` | — | `` 1.000000 `` |

`` /Script/Niagara.NiagaraComponent:SetCustomTimeDilation ``

## `` NiagaraComponent:SetDesiredAge ``

Устанавливает требуемый возраст экземпляра системы.  Функция актуальна только при использовании режима обновления возраста DesiredAge.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredAge `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetDesiredAge ``

## `` NiagaraComponent:SetEmitterFixedBounds ``

Задаёт фиксированные границы экземпляра генератора, переопределяет все остальные пределы.
Поле должно находиться не в пространстве мира, а в локальном пространстве.
Неинициализированное поле по умолчанию очищает фиксированные пределы и восстанавливает фиксированные/динамические пределы генератора.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EmitterName `` | `` FName `` | — | — |
| `` LocalBounds `` | `` FBox `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetEmitterFixedBounds ``

## `` NiagaraComponent:SetForceLocalPlayerEffect ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Scalability.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsPlayerEffect `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetForceLocalPlayerEffect ``

## `` NiagaraComponent:SetForceSolo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInForceSolo `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetForceSolo ``

## `` NiagaraComponent:SetGpuComputeDebug ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnableDebug `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetGpuComputeDebug ``

## `` NiagaraComponent:SetLockDesiredAgeDeltaTimeToSeekDelta ``

Устанавливает, привязана ли к дельте поиска дельта времени, используемая для выполнения такта экземпляра системы при использовании требуемого возраста.  Если true, такт экземпляра системы
 будет выполняться только тогда, когда требуемый возраст изменился больше чем на дельту поиска.  Если false, такт экземпляра системы будет выполняться при изменении требуемого возраста,
   когда поиск не производится.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bLock `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetLockDesiredAgeDeltaTimeToSeekDelta ``

## `` NiagaraComponent:SetMaxSimTime ``

Задаёт максимальное время ЦП в секундах, используемое для симуляции необходимого возраста, при превышении этого лимита такты обрабатываются в следующем кадре.
Функция актуальна только при использовании режима обновления возраста DesiredAge.
Примечание: компонент невидим, если обработаны не все такты, а для SetCanRenderWhileSeeking установлено значение "true"

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaxTime `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetMaxSimTime ``

## `` NiagaraComponent:SetNiagaraVariableActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableActor ``

## `` NiagaraComponent:SetNiagaraVariableBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableBool ``

## `` NiagaraComponent:SetNiagaraVariableFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableFloat ``

## `` NiagaraComponent:SetNiagaraVariableInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableInt ``

## `` NiagaraComponent:SetNiagaraVariableLinearColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableLinearColor ``

## `` NiagaraComponent:SetNiagaraVariableMatrix ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FMatrix `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableMatrix ``

## `` NiagaraComponent:SetNiagaraVariableObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableObject ``

## `` NiagaraComponent:SetNiagaraVariablePosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariablePosition ``

## `` NiagaraComponent:SetNiagaraVariableQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FQuat `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableQuat ``

## `` NiagaraComponent:SetNiagaraVariableVec2 ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector2D `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableVec2 ``

## `` NiagaraComponent:SetNiagaraVariableVec3 ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableVec3 ``

## `` NiagaraComponent:SetNiagaraVariableVec4 ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector4 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetNiagaraVariableVec4 ``

## `` NiagaraComponent:SetOcclusionQueryMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mode `` | `` ENiagaraOcclusionQueryMode `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetOcclusionQueryMode ``

## `` NiagaraComponent:SetParameterCollectionOverride ``

Переопределить набор используемых параметров.
Порядок перерасчёта наборов: Компонент -> Система -> Мир.
При использовании переопределения набора симуляция может применяться в одиночном режиме, что менее производительно.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterCollection `` | `` UNiagaraParameterCollectionInstance* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetParameterCollectionOverride ``

## `` NiagaraComponent:SetPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInPaused `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetPaused ``

## `` NiagaraComponent:SetPreviewLODDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Preview.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnablePreviewLODDistance `` | `` bool `` | — | — |
| `` PreviewLODDistance `` | `` float `` | — | — |
| `` PreviewMaxDistance `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetPreviewLODDistance ``

## `` NiagaraComponent:SetRandomSeedOffset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewRandomSeedOffset `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetRandomSeedOffset ``

## `` NiagaraComponent:SetRenderingEnabled ``

Указывает, включена или нет отрисовка для этого компонента.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInRenderingEnabled `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetRenderingEnabled ``

## `` NiagaraComponent:SetSeekDelta ``

Задаёт дельта-значение, которое используется при поиске от текущего возраста до желаемого возраста.  Функция актуальна
      только при использовании режима обновления возраста DesiredAge.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeekDelta `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetSeekDelta ``

## `` NiagaraComponent:SetSimCache ``

Устанавливает кэш симуляции для использования с компонентом.
Если параметр SimCache пуст (null), кэш активной симуляции будет очищен.
При очистке кэша выполняющейся симуляции может потребоваться выполнить сброс или продолжить, при этом данная опция применима только
при использовании всего кэша симуляции.  Отдельный кэш модуля отрисовки всегда будет сбрасываться, поскольку продолжение
симуляции невозможно из-за отсутствующих данных симуляции.

Результат — `` void ``.

Категория — SimCache.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimCache `` | `` UNiagaraSimCache* `` | — | — |
| `` bResetSystem `` | `` bool `` | — | `` false `` |

`` /Script/Niagara.NiagaraComponent:SetSimCache ``

## `` NiagaraComponent:SetSystemFixedBounds ``

Задаёт фиксированные границы экземпляра системы, переопределяет все остальные пределы.
Поле должно находиться не в пространстве мира, а в локальном пространстве.
Неинициализированное поле по умолчанию очищает фиксированные пределы и восстанавливает фиксированные/динамические пределы системы.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalBounds `` | `` FBox `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetSystemFixedBounds ``

## `` NiagaraComponent:SetTickBehavior ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTickBehavior `` | `` ENiagaraTickBehavior `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetTickBehavior ``

## `` NiagaraComponent:SetVariableActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableActor ``

## `` NiagaraComponent:SetVariableBool ``

Устанавливает логический параметр Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableBool ``

## `` NiagaraComponent:SetVariableFloat ``

Устанавливает параметр Niagara с плавающей запятой по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableFloat ``

## `` NiagaraComponent:SetVariableInt ``

Устанавливает целочисленный параметр Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableInt ``

## `` NiagaraComponent:SetVariableLinearColor ``

Устанавливает параметр Niagara FLinearColor по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetVariableLinearColor ``

## `` NiagaraComponent:SetVariableMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` Object `` | `` UMaterialInterface* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableMaterial ``

## `` NiagaraComponent:SetVariableMatrix ``

Устанавливает параметр матрицы Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FMatrix `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetVariableMatrix ``

## `` NiagaraComponent:SetVariableObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableObject ``

## `` NiagaraComponent:SetVariablePosition ``

Устанавливает параметр положения Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariablePosition ``

## `` NiagaraComponent:SetVariableQuat ``

Устанавливает параметр кватерниона Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FQuat `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetVariableQuat ``

## `` NiagaraComponent:SetVariableStaticMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` UStaticMesh* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableStaticMesh ``

## `` NiagaraComponent:SetVariableTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` Texture `` | `` UTexture* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableTexture ``

## `` NiagaraComponent:SetVariableTextureRenderTarget ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` TextureRenderTarget `` | `` UTextureRenderTarget* `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableTextureRenderTarget ``

## `` NiagaraComponent:SetVariableVec2 ``

Устанавливает параметр Niagara Vector2 по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FVector2D `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableVec2 ``

## `` NiagaraComponent:SetVariableVec3 ``

Устанавливает параметр Niagara Vector3 по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraComponent:SetVariableVec3 ``

## `` NiagaraComponent:SetVariableVec4 ``

Устанавливает параметр Vector4 Niagara по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | — | — |
| `` InValue `` | `` FVector4 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraComponent:SetVariableVec4 ``

## `` NiagaraDIRigidMeshCollisionFunctionLibrary:SetSourceActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` SourceActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDIRigidMeshCollisionFunctionLibrary:SetSourceActors ``

## `` NiagaraDataChannelHandler:GetDataChannelReader ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraDataChannelReader* ``.

Категория — Data Channel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraDataChannelHandler:GetDataChannelReader ``

## `` NiagaraDataChannelHandler:GetDataChannelWriter ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraDataChannelWriter* ``.

Категория — Data Channel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraDataChannelHandler:GetDataChannelWriter ``

## `` NiagaraDataChannelHandler:SubscribeToDataChannelUpdates ``

Предоставленный делегат будет вызываться при каждом добавлении новых записей в соответствующий канал данных. Это означает, что делегат может вызываться несколько раз за такт.
Это актуально только для данных, публикуемых в игровом потоке, поэтому отсутствуют данные графического процессора или данные, видимые только системам Niagara.

Результат — `` void ``.

Категория — Data Channel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateDelegate `` | `` FOnNewNiagaraDataChannelPublish `` | — | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` UnsubscribeToken `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataChannelHandler:SubscribeToDataChannelUpdates ``

## `` NiagaraDataChannelHandler:SubscribeToDataChannelUpdates_WithContext ``

Предоставленный делегат будет вызываться при каждом добавлении новых записей в соответствующий канал данных. Это означает, что делегат может вызываться несколько раз за такт.
Это актуально только для данных, публикуемых в игровом потоке, поэтому отсутствуют данные графического процессора или данные, видимые только системам Niagara.

Результат — `` void ``.

Категория — Data Channel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateDelegate `` | `` FOnNewNiagaraDataChannelPublish `` | — | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out | — |
| `` UnsubscribeToken `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataChannelHandler:SubscribeToDataChannelUpdates_WithContext ``

## `` NiagaraDataChannelHandler:UnsubscribeFromDataChannelUpdates ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Data Channel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UnsubscribeToken `` | `` int32 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataChannelHandler:UnsubscribeFromDataChannelUpdates ``

## `` NiagaraDataChannelLibrary:GetDataChannelElementCount ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Возвращает количество доступных для считывания элементов в указанном канале данных
Эта функция является устаревшей и в скором времени перестанет поддерживаться. Используйте новую функцию.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал, с которого будет производиться чтение
@param SearchParams                  Параметры, используемые при извлечении определённого набора канала данных для их чтения или записи, например, тип канала данных островов.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.

Результат — `` int32 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetDataChannelElementCount ``

## `` NiagaraDataChannelLibrary:GetDataChannelElementCount_WithContext ``

Возвращает количество доступных для считывания элементов в указанном канале данных

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для чтения
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.

Результат — `` int32 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetDataChannelElementCount_WithContext ``

## `` NiagaraDataChannelLibrary:GetMembersInNDCAccessContextInstance ``

Получает составляющие из внутренней структуры FNDCAccessContextIns. Расширяется при компиляции до отдельных вызовов к GetSinglePropertyInNDCAccessContextInstance для каждого свойства.

Результат — `` void ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference, const | — |
| `` ContextStruct `` | `` UScriptStruct* `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetMembersInNDCAccessContextInstance ``

## `` NiagaraDataChannelLibrary:GetNiagaraDataChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraDataChannelHandler* ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetNiagaraDataChannel ``

## `` NiagaraDataChannelLibrary:GetSinglePropertyInNDCAccessContextInstance ``

Получает конкретное свойство во внутренних данных FNDCAccessContextInst.

Результат — `` void ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference, const | — |
| `` ContextStruct `` | `` UScriptStruct* `` | — | — |
| `` PropertyName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetSinglePropertyInNDCAccessContextInstance ``

## `` NiagaraDataChannelLibrary:GetUsableAccessContextFromNDC ``

Возвращает контекст обращения для использования при обращении к каналу данных Niagara.

Результат — `` FNDCAccessContextInst ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataChannel `` | `` UNiagaraDataChannelAsset* `` | const | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetUsableAccessContextFromNDC ``

## `` NiagaraDataChannelLibrary:GetUsableAccessContextFromNDCRef ``

Возвращает контекст обращения для использования при обращении к каналу данных Niagara.

Результат — `` FNDCAccessContextInst ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NDCRef `` | `` FNiagaraDataChannelReference `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:GetUsableAccessContextFromNDCRef ``

## `` NiagaraDataChannelLibrary:MakeNDCAccessContextInstance ``

Создаёт новый NDCAccessContext с указанным типом внутренней структуры. Структура должна быть дочерней по отношению к FNDCAccessContextBase.

Результат — `` FNDCAccessContextInst ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextStruct `` | `` UScriptStruct* `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:MakeNDCAccessContextInstance ``

## `` NiagaraDataChannelLibrary:PrepareAccessContextFromNDCRef ``

Готовит контекст обращения для обращения к каналу данных Niagara.
Если переданная ссылка канала данных имеет действительный пользовательский AccessContext, то будут применены его значения. В противном случае будут использоваться значения по умолчанию.
Позволяет задать дополнительные параметры для составляющих контекста обращения. Переходные свойства, отображаемые по умолчанию. При этом изменяемые свойства можно выбрать на панели "Сведения".

Результат — `` FNDCAccessContextInst ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NDCRef `` | `` FNiagaraDataChannelReference `` | out, reference | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:PrepareAccessContextFromNDCRef ``

## `` NiagaraDataChannelLibrary:ReadFromNiagaraDataChannel ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Инициализирует и возвращает считыватель канала данных Niagara для заданного канала.
Эта функция является устаревшей и в скором времени перестанет поддерживаться. Используйте новую функцию.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал, с которого будет производиться чтение
@param SearchParams                  Параметры, используемые при извлечении определённого набора канала данных для их чтения или записи, например, тип канала данных островов.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.

Результат — `` UNiagaraDataChannelReader* ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:ReadFromNiagaraDataChannel ``

## `` NiagaraDataChannelLibrary:ReadFromNiagaraDataChannelSingle ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Считывает одну запись из данного канала данных, если это возможно.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал, с которого будет производиться чтение
@param Index                                 Индекс данных для чтения
@param SearchParams                  Параметры, используемые при извлечении определённого набора канала данных для их чтения или записи, например, тип канала данных островов.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.
@param ReadResult                    Используется схемой для возвращаемого значения

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` Index `` | `` int32 `` | — | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |
| `` ReadResult `` | `` ENiagartaDataChannelReadResult `` | out | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:ReadFromNiagaraDataChannelSingle ``

## `` NiagaraDataChannelLibrary:ReadFromNiagaraDataChannelSingle_WithContext ``

Считывает одну запись из данного канала данных, если это возможно.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для чтения
@param Index                                 Индекс данных для чтения
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.
@param ReadResult                    Используется схемой для возвращаемого значения

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` Index `` | `` int32 `` | — | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |
| `` ReadResult `` | `` ENiagartaDataChannelReadResult `` | out | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:ReadFromNiagaraDataChannelSingle_WithContext ``

## `` NiagaraDataChannelLibrary:ReadFromNiagaraDataChannel_WithContext ``

Инициализирует и возвращает считыватель канала данных Niagara для заданного канала.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для чтения
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param bReadPreviousFrame    True, если этот считыватель будет считывать данные предыдущего кадра. Если установлено значение false, будет считываться текущий кадр.
                                                             Считывание текущего кадра позволяет считывать данные с нулевой задержкой, но все элементы данных, созданные после использования этого считывателя, пропускаются.
                                                             Считывание данных предыдущего кадра приводит к задержке кадра, но благодаря этому никакие данные не будут пропущены, поскольку есть доступ ко всему кадру.

Результат — `` UNiagaraDataChannelReader* ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` bReadPreviousFrame `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:ReadFromNiagaraDataChannel_WithContext ``

## `` NiagaraDataChannelLibrary:SetMembersInNDCAccessContextInstance ``

Задаёт составляющие во внутренней структуре FNDCAccessContextIns. Расширяется при компиляции до отдельных вызовов к SetSinglePropertyInNDCAccessContextInstance для каждого свойства.

Результат — `` void ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` ContextStruct `` | `` UScriptStruct* `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:SetMembersInNDCAccessContextInstance ``

## `` NiagaraDataChannelLibrary:SetSinglePropertyInNDCAccessContextInstance ``

Задаёт конкретное свойство во внутренних данных FNDCAccessContextInst.

Результат — `` void ``.

Категория — Niagara Data Channel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` ContextStruct `` | `` UScriptStruct* `` | — | — |
| `` PropertyName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:SetSinglePropertyInNDCAccessContextInstance ``

## `` NiagaraDataChannelLibrary:SubscribeToNiagaraDataChannel ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Подписывается на одиночный канал данных и вызывает делегата при каждой записи новых данных в канал данных.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для подписки на обновления
@param SearchParams                  Параметры, используемые при получении определённого набора данных канала данных для чтения (используется только каналами данных некоторых типов, например, типы островов).
@param UpdateDelegate                Делегат, вызываемый при наличии новых данных в канале данных. Может вызываться несколько раз за такт.
@param UnsubscribeToken              Этот токен можно использовать для отмены подписки на канал данных.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` UpdateDelegate `` | `` FOnNewNiagaraDataChannelPublish `` | out, reference, const | — |
| `` UnsubscribeToken `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:SubscribeToNiagaraDataChannel ``

## `` NiagaraDataChannelLibrary:SubscribeToNiagaraDataChannel_WithContext ``

Подписывается на одиночный канал данных и вызывает делегата при каждой записи новых данных в канал данных.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал, на обновления которого выполняется подписка
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param UpdateDelegate                Делегат, вызываемый при наличии новых данных в канале данных. Может вызываться несколько раз за такт.
@param UnsubscribeToken              Этот токен можно использовать для отмены подписки на канал данных.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` UpdateDelegate `` | `` FOnNewNiagaraDataChannelPublish `` | out, reference, const | — |
| `` UnsubscribeToken `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:SubscribeToNiagaraDataChannel_WithContext ``

## `` NiagaraDataChannelLibrary:UnsubscribeFromNiagaraDataChannel ``

Удаляет предшествующую регистрацию из канала данных

@param WorldContextObject    Мир, в котором выполняется действие
@param Channel                               Канал, подписка на который отменяется
@param UnsubscribeToken              Токен, возвращаемый вызовом подписки

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` UnsubscribeToken `` | `` int32 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:UnsubscribeFromNiagaraDataChannel ``

## `` NiagaraDataChannelLibrary:WriteToNiagaraDataChannel ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Инициализирует и возвращает средство записи канала данных Niagara для записи N элементов в заданный канал данных.
Эта функция является устаревшей и в скором времени перестанет поддерживаться. Используйте новую функцию.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для записи
@param SearchParams                  Параметры, используемые при получении определённого набора данных канала данных для чтения или записи (например, тип канала данных островов).
@param Count                                 Количество элементов для записи
@param bVisibleToGame        Если true, данные, записанные в этот канал данных, являются видимыми для Blueprint и логики C++, которая выполняет считывание из него
@param bVisibleToCPU Если true, данные, записанные в этот канал данных, являются видимыми для генераторов ЦП Niagara
@param bVisibleToGPU Если true, данные, записанные в этот канал данных, являются видимыми для генераторов графического процессора Niagara
@param DebugSource   Инициатор записи; используется в HUD-интерфейсе отладки для отслеживания записи в канал данных из различных источников

Результат — `` UNiagaraDataChannelWriter* ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` Count `` | `` int32 `` | — | — |
| `` bVisibleToGame `` | `` bool `` | — | — |
| `` bVisibleToCPU `` | `` bool `` | — | — |
| `` bVisibleToGPU `` | `` bool `` | — | — |
| `` DebugSource `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:WriteToNiagaraDataChannel ``

## `` NiagaraDataChannelLibrary:WriteToNiagaraDataChannelSingle ``

УСТАРЕВШАЯ ФУНКЦИЯ: используйте новую версию.
Записывает одиночный элемент в канал данных Niagara. Элемент становится доступным для считывателей не сразу, так как необходимо сначала выполнить его обработку. Самое раннее, когда его можно будет прочесть — это следующая группа тактов.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для записи
@param SearchParams                  Параметры, используемые при получении определённого набора данных канала данных для чтения или записи (например, тип канала данных островов).
@param bVisibleToBlueprint   Если true, данные, записанные в этот канал данных, видны для считывания логическими схемами C++ и Blueprint
@param bVisibleToNiagaraCPU  Если true, данные в этом канале данных видны для генераторов ЦП Niagara
@param bVisibleToNiagaraGPU  Если true, данные в этом канале данных видны для генераторов ГП Niagara

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` bVisibleToBlueprint `` | `` bool `` | — | — |
| `` bVisibleToNiagaraCPU `` | `` bool `` | — | — |
| `` bVisibleToNiagaraGPU `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:WriteToNiagaraDataChannelSingle ``

## `` NiagaraDataChannelLibrary:WriteToNiagaraDataChannelSingle_WithContext ``

Записывает одиночный элемент в канал данных Niagara. Элемент становится доступным для считывателей не сразу, так как необходимо сначала выполнить его обработку. Самое раннее, когда его можно будет прочесть — это следующая группа тактов.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для записи
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param bVisibleToBlueprint   Если true, данные, записанные в этот канал данных, видны для считывания логическими схемами C++ и Blueprint
@param bVisibleToNiagaraCPU  Если true, данные в этом канале данных видны для генераторов ЦП Niagara
@param bVisibleToNiagaraGPU  Если true, данные в этом канале данных видны для генераторов ГП Niagara

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` bVisibleToBlueprint `` | `` bool `` | — | — |
| `` bVisibleToNiagaraCPU `` | `` bool `` | — | — |
| `` bVisibleToNiagaraGPU `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:WriteToNiagaraDataChannelSingle_WithContext ``

## `` NiagaraDataChannelLibrary:WriteToNiagaraDataChannel_WithContext ``

Инициализирует и возвращает средство записи канала данных Niagara для записи N элементов в заданный канал данных.

@param WorldContextObject    Мир, в котором происходит выполнение
@param Channel                               Канал для записи
@param AccessContext                 Контекст, позволяющий передавать конкретную информацию типа NDC между вызывающим и внутренним каналом данных, который может управлять внутренней маршрутизацией и помогать передавать информацию обратно вызывающему.
@param Count                                 Количество элементов для записи
@param bVisibleToGame        Если true, данные, записанные в этот канал данных, являются видимыми для Blueprint и логики C++, которая выполняет считывание из него
@param bVisibleToCPU Если true, данные, записанные в этот канал данных, являются видимыми для генераторов ЦП Niagara
@param bVisibleToGPU Если true, данные, записанные в этот канал данных, являются видимыми для генераторов графического процессора Niagara
@param DebugSource   Инициатор записи; используется в HUD-интерфейсе отладки для отслеживания записи в канал данных из различных источников

Результат — `` UNiagaraDataChannelWriter* ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Channel `` | `` UNiagaraDataChannelAsset* `` | const | — |
| `` AccessContext `` | `` FNDCAccessContextInst `` | out, reference | — |
| `` Count `` | `` int32 `` | — | — |
| `` bVisibleToBlueprint `` | `` bool `` | — | — |
| `` bVisibleToNiagaraCPU `` | `` bool `` | — | — |
| `` bVisibleToNiagaraGPU `` | `` bool `` | — | — |
| `` DebugSource `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraDataChannelLibrary:WriteToNiagaraDataChannel_WithContext ``

## `` NiagaraDataChannelReader:InitAccess ``

Вызывать перед каждым доступом к каналу данных, чтобы получать правильные данные для чтения.
ПРИМЕЧАНИЕ: инициализировать обращение можно только для поддержки устаревших потоков. В данном случае используйте метод Begin Read.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` bReadPrevFrameData `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelReader:InitAccess ``

## `` NiagaraDataChannelReader:Num ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraDataChannelReader:Num ``

## `` NiagaraDataChannelReader:ReadBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadBool ``

## `` NiagaraDataChannelReader:ReadEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadEnum ``

## `` NiagaraDataChannelReader:ReadFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadFloat ``

## `` NiagaraDataChannelReader:ReadID ``

В метаданных движка назначение этой функции не описано.

Результат — `` FNiagaraID ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadID ``

## `` NiagaraDataChannelReader:ReadInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadInt ``

## `` NiagaraDataChannelReader:ReadLinearColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FLinearColor ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadLinearColor ``

## `` NiagaraDataChannelReader:ReadPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadPosition ``

## `` NiagaraDataChannelReader:ReadQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadQuat ``

## `` NiagaraDataChannelReader:ReadSpawnInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` FNiagaraSpawnInfo ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadSpawnInfo ``

## `` NiagaraDataChannelReader:ReadVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadVector ``

## `` NiagaraDataChannelReader:ReadVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadVector2D ``

## `` NiagaraDataChannelReader:ReadVector4 ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/Niagara.NiagaraDataChannelReader:ReadVector4 ``

## `` NiagaraDataChannelWriter:InitWrite ``

Вызов перед каждым пакетом записи, чтобы выделить данные, в которые будет вестись запись.
ПРИМЕЧАНИЕ: инициализировать запись можно только для поддержки устаревших потоков. В данном случае используйте метод Begin Write.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SearchParams `` | `` FNiagaraDataChannelSearchParameters `` | — | — |
| `` Count `` | `` int32 `` | — | — |
| `` bVisibleToGame `` | `` bool `` | — | — |
| `` bVisibleToCPU `` | `` bool `` | — | — |
| `` bVisibleToGPU `` | `` bool `` | — | — |
| `` DebugSource `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:InitWrite ``

## `` NiagaraDataChannelWriter:Num ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraDataChannelWriter:Num ``

## `` NiagaraDataChannelWriter:WriteBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteBool ``

## `` NiagaraDataChannelWriter:WriteEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` uint8 `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteEnum ``

## `` NiagaraDataChannelWriter:WriteFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` double `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteFloat ``

## `` NiagaraDataChannelWriter:WriteID ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FNiagaraID `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteID ``

## `` NiagaraDataChannelWriter:WriteInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteInt ``

## `` NiagaraDataChannelWriter:WriteLinearColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FLinearColor `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteLinearColor ``

## `` NiagaraDataChannelWriter:WritePosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WritePosition ``

## `` NiagaraDataChannelWriter:WriteQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FQuat `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteQuat ``

## `` NiagaraDataChannelWriter:WriteSpawnInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FNiagaraSpawnInfo `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteSpawnInfo ``

## `` NiagaraDataChannelWriter:WriteVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteVector ``

## `` NiagaraDataChannelWriter:WriteVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FVector2D `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteVector2D ``

## `` NiagaraDataChannelWriter:WriteVector4 ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — NiagaraDataChannel.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VarName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` InData `` | `` FVector4 `` | — | — |

`` /Script/Niagara.NiagaraDataChannelWriter:WriteVector4 ``

## `` NiagaraDataInterfaceArrayDistributionInt:SetNiagaraArrayDistributionInt ``

Конец интерфейса UNiagaraDataInterface

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FNDIDistributionIntArrayEntry> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayDistributionInt:SetNiagaraArrayDistributionInt ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayBool ``

Получает копию логических данных Niagara.

Результат — `` TArray<bool> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayBool ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayBoolValue ``

Получает одиночное значение в пределах массива Niagara Bool.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayBoolValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayColor ``

Получает копию данных Niagara FLinearColor.

Результат — `` TArray<FLinearColor> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayColor ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayColorValue ``

Получает одиночное значение в пределах массива Niagara FLinearColor.

Результат — `` FLinearColor ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayColorValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayFloat ``

Получает копию данных с плавающей запятой Niagara.

Результат — `` TArray<float> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayFloat ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayFloatValue ``

Получает одиночное значение в пределах массива Niagara Float.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayFloatValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayInt32 ``

Получает копию данных Niagara Int32.

Результат — `` TArray<int32> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayInt32 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayInt32Value ``

Получает одиночное значение в пределах массива Niagara Int32.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayInt32Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayMatrix ``

Получает копию данных Niagara FMatrix.
@param bApplyLWCRebase Если этот параметр включён, к переносу матрицы будет добавлено смещение клетки симуляции

Результат — `` TArray<FMatrix> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` bApplyLWCRebase `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayMatrix ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayMatrixValue ``

Получает одиночное значение в пределах массива Niagara FMatrix.
@param bApplyLWCRebase Если этот параметр включён, к переносу матрицы будет добавлено смещение клетки симуляции

Результат — `` FMatrix ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bApplyLWCRebase `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayMatrixValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayPosition ``

Получает копию данных о местоположении Niagara.

Результат — `` TArray<FVector> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayPosition ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayPositionValue ``

Получает одиночное значение в пределах массива Niagara Position.

Результат — `` FVector ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayPositionValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayQuat ``

Получает копию данных Niagara FQuat.

Результат — `` TArray<FQuat> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayQuat ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayQuatValue ``

Получает одиночное значение в пределах массива Niagara FQuat.

Результат — `` FQuat ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayQuatValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayUInt8 ``

Получает копию данных Niagara UInt8.

Результат — `` TArray<int32> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayUInt8 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayUInt8Value ``

Получает одиночное значение в пределах массива Niagara UInt8.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayUInt8Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector ``

Получает копию данных Niagara FVector.

Результат — `` TArray<FVector> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector2D ``

Получает копию данных Niagara FVector2D.

Результат — `` TArray<FVector2D> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector2D ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector2DValue ``

Получает одиночное значение в пределах массива Niagara FVector2D.

Результат — `` FVector2D ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector2DValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector4 ``

Получает копию данных Niagara FVector4.

Результат — `` TArray<FVector4> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector4 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector4Value ``

Получает одиночное значение в пределах массива Niagara FVector4.

Результат — `` FVector4 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVector4Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVectorValue ``

Получает одиночное значение в пределах массива Niagara FVector.

Результат — `` FVector ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:GetNiagaraArrayVectorValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayBool ``

Устанавливает данные массива логических значений для Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayBool ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayBoolValue ``

Устанавливает одиночное значение в пределах массива Niagara Bool.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` bool `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayBoolValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayColor ``

Задаёт данные FLinearColor для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FLinearColor> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayColor ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayColorValue ``

Устанавливает одиночное значение в пределах массива Niagara FLinearColor.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FLinearColor `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayColorValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayFloat ``

Задаёт данные с плавающей запятой для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayFloat ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayFloatValue ``

Устанавливает одиночное значение в пределах массива Niagara Float.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` float `` | — | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayFloatValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayInt32 ``

Задаёт данные Int32 для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayInt32 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayInt32Value ``

Устанавливает одиночное значение в пределах массива Niagara Int32.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` int32 `` | — | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayInt32Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayMatrix ``

Задаёт данные FMatrix для массива Niagara.
@param bApplyLWCRebase Если этот параметр включён, из переноса матрицы будет вычтено смещение клетки симуляции

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FMatrix> `` | out, reference, const | — |
| `` bApplyLWCRebase `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayMatrix ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayMatrixValue ``

Устанавливает одиночное значение в пределах массива Niagara FMatrix.
@param bApplyLWCRebase Если этот параметр включён, из переноса матрицы будет вычтено смещение клетки симуляции

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FMatrix `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |
| `` bApplyLWCRebase `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayMatrixValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayPosition ``

Задаёт данные FVector для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayPosition ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayPositionValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FVector `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayPositionValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayQuat ``

Задаёт данные FQuat для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FQuat> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayQuat ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayQuatValue ``

Устанавливает одиночное значение в пределах массива Niagara FQuat.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FQuat `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayQuatValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayUInt8 ``

Задаёт данные UInt8 для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayUInt8 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayUInt8Value ``

Устанавливает одиночное значение в пределах массива Niagara UInt8.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` int32 `` | — | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayUInt8Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector ``

Задаёт данные FVector для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector2D ``

Задаёт данные FVector2D для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FVector2D> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector2D ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector2DValue ``

Устанавливает одиночное значение в пределах массива Niagara FVector2D.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FVector2D `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector2DValue ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector4 ``

Задаёт данные FVector4 для массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FVector4> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector4 ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector4Value ``

Устанавливает одиночное значение в пределах массива Niagara FVector4.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FVector4 `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVector4Value ``

## `` NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVectorValue ``

Устанавливает одиночное значение в пределах массива Niagara FVector.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Value `` | `` FVector `` | out, reference, const | — |
| `` bSizeToFit `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayFunctionLibrary:SetNiagaraArrayVectorValue ``

## `` NiagaraDataInterfaceArrayMesh:SetNiagaraArrayMesh ``

Завершение интерфейса INiagaraRenderableMeshArrayInterface

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<FNiagaraMeshRendererMeshPropertiesBase> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayMesh:SetNiagaraArrayMesh ``

## `` NiagaraDataInterfaceArrayMesh:SetNiagaraArrayMeshSM ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FName `` | — | — |
| `` ArrayData `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraDataInterfaceArrayMesh:SetNiagaraArrayMeshSM ``

## `` NiagaraDataInterfaceGrid2DCollection:FillRawTexture2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` Dest `` | `` UTextureRenderTarget2D* `` | — | — |
| `` TilesX `` | `` int32 `` | out | — |
| `` TilesY `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid2DCollection:FillRawTexture2D ``

## `` NiagaraDataInterfaceGrid2DCollection:FillTexture2D ``

Заполняет динамическую текстуру в 2D текущими данными из симуляции
#todo(dmp): со временем мы откажемся от этой функции, как только установим официальную процедуру вывода данных из Niagara

Результат — `` bool ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` dest `` | `` UTextureRenderTarget2D* `` | — | — |
| `` AttributeIndex `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid2DCollection:FillTexture2D ``

## `` NiagaraDataInterfaceGrid2DCollection:GetRawTextureSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` SizeX `` | `` int32 `` | out | — |
| `` SizeY `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid2DCollection:GetRawTextureSize ``

## `` NiagaraDataInterfaceGrid2DCollection:GetTextureSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` SizeX `` | `` int32 `` | out | — |
| `` SizeY `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid2DCollection:GetTextureSize ``

## `` NiagaraDataInterfaceGrid3DCollection:FillRawVolumeTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` Dest `` | `` UVolumeTexture* `` | — | — |
| `` TilesX `` | `` int32 `` | out | — |
| `` TilesY `` | `` int32 `` | out | — |
| `` TileZ `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid3DCollection:FillRawVolumeTexture ``

## `` NiagaraDataInterfaceGrid3DCollection:FillVolumeTexture ``

Заполняет динамическую текстуру текстур в 2D текущими данными из симуляции
#todo(dmp): со временем мы откажемся от этой функции, как только установим официальную процедуру вывода данных из Niagara
#todo(dmp): для 3D реализовать заново

Результат — `` bool ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` dest `` | `` UVolumeTexture* `` | — | — |
| `` AttributeIndex `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid3DCollection:FillVolumeTexture ``

## `` NiagaraDataInterfaceGrid3DCollection:GetRawTextureSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` SizeX `` | `` int32 `` | out | — |
| `` SizeY `` | `` int32 `` | out | — |
| `` SizeZ `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid3DCollection:GetRawTextureSize ``

## `` NiagaraDataInterfaceGrid3DCollection:GetTextureSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | const | — |
| `` SizeX `` | `` int32 `` | out | — |
| `` SizeY `` | `` int32 `` | out | — |
| `` SizeZ `` | `` int32 `` | out | — |

`` /Script/Niagara.NiagaraDataInterfaceGrid3DCollection:GetTextureSize ``

## `` NiagaraDataInterfaceSceneCapture2D:SetSceneCapture2DManagedShowOnlyActors ``

Разрешает устанавливать акторов только для показа, если компонентом управляет Niagara.  Если Niagara не управляет компонентом, следует использовать обычные методы схемы.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` ParameterName `` | `` FName `` | const | — |
| `` ShowOnlyActors `` | `` TArray<AActor*> `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceSceneCapture2D:SetSceneCapture2DManagedShowOnlyActors ``

## `` NiagaraDataInterfaceSkeletalMesh:OnSourceEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` AActor* `` | — | — |
| `` Reason `` | `` TEnumAsByte<EEndPlayReason::Type> `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceSkeletalMesh:OnSourceEndPlay ``

## `` NiagaraDataInterfaceStaticMesh:OnSourceEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` AActor* `` | — | — |
| `` Reason `` | `` TEnumAsByte<EEndPlayReason::Type> `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceStaticMesh:OnSourceEndPlay ``

## `` NiagaraDataInterfaceStaticMesh:SetNiagaraStaticMeshDIInstanceIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` UserParameterName `` | `` FName `` | const | — |
| `` NewInstanceIndex `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceStaticMesh:SetNiagaraStaticMeshDIInstanceIndex ``

## `` NiagaraDataInterfaceUObjectPropertyReader:SetUObjectReaderPropertyRemap ``

Переназначает модуль чтения свойств, где

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` UserParameterName `` | `` FName `` | — | — |
| `` GraphName `` | `` FName `` | — | — |
| `` RemapName `` | `` FName `` | — | — |

`` /Script/Niagara.NiagaraDataInterfaceUObjectPropertyReader:SetUObjectReaderPropertyRemap ``

## `` NiagaraDataManager:OnReferencingSystemFinished ``

Обратный вызов, когда компонент Niagara завершён, позволяет убрать любые отслеживаемые данные, которые с ним связаны.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UNiagaraComponent* `` | — | — |

`` /Script/Niagara.NiagaraDataManager:OnReferencingSystemFinished ``

## `` NiagaraEditorPreviewActor:CalculateLocation ``

Конец интерфейса AActor

Результат — `` void ``.

Категория — ActorMotion.

Флаги — Event, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MotionTime `` | `` float `` | — | — |
| `` OutLocation `` | `` FVector `` | out | — |

`` /Script/Niagara.NiagaraEditorPreviewActor:CalculateLocation ``

## `` NiagaraEditorPreviewActor:CalculateRotation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ActorMotion.

Флаги — Event, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MotionTime `` | `` float `` | — | — |
| `` OutRotation `` | `` FQuat `` | out | — |

`` /Script/Niagara.NiagaraEditorPreviewActor:CalculateRotation ``

## `` NiagaraFunctionLibrary:AcquireNiagaraGPURayTracedCollisionGroup ``

Возвращает свободную группу столкновений для использования в фильтрации групп столкновений HWRT. Возвращает –1 при сбое.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:AcquireNiagaraGPURayTracedCollisionGroup ``

## `` NiagaraFunctionLibrary:CreateNiagaraParameterCollectionInstance ``

Создать экземпляр группы параметров для предоставленной группы параметров.
Может вернуть null, если вы не находитесь в игровом мире или передали группу с null.

Результат — `` UNiagaraParameterCollectionInstance* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` ParentCollection `` | `` UNiagaraParameterCollection* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:CreateNiagaraParameterCollectionInstance ``

## `` NiagaraFunctionLibrary:GetAllEmitters ``

Возвращает базовую информацию по всем генераторам в системе Niagara.

Результат — `` TArray<FNiagaraMinimalEmitterInfo> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraSystem* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:GetAllEmitters ``

## `` NiagaraFunctionLibrary:GetAllUserParameters ``

Возвращает базовую информацию по всем пользовательским параметрам в системе Niagara.

Результат — `` TArray<FNiagaraUserParameterInfo> ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraSystem* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:GetAllUserParameters ``

## `` NiagaraFunctionLibrary:GetNiagaraParameterCollection ``

Этот параметр будет полностью изменён
       UFUNCTION(BlueprintCallable, Category = Niagara, meta = (Keywords = "niagara System", UnsafeDuringActorConstruction = true))
       static void SetUpdateScriptConstant(UNiagaraComponent* Component, FName EmitterName, FName ConstantName, FVector Value);

Результат — `` UNiagaraParameterCollectionInstance* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Collection `` | `` UNiagaraParameterCollection* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:GetNiagaraParameterCollection ``

## `` NiagaraFunctionLibrary:OverrideSystemUserVariableSkeletalMeshComponent ``

Устанавливает параметр Niagara StaticMesh по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:OverrideSystemUserVariableSkeletalMeshComponent ``

## `` NiagaraFunctionLibrary:OverrideSystemUserVariableStaticMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:OverrideSystemUserVariableStaticMesh ``

## `` NiagaraFunctionLibrary:OverrideSystemUserVariableStaticMeshComponent ``

Устанавливает параметр Niagara StaticMesh по названию, при необходимости переопределяя его локально.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` StaticMeshComponent `` | `` UStaticMeshComponent* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:OverrideSystemUserVariableStaticMeshComponent ``

## `` NiagaraFunctionLibrary:ReleaseNiagaraGPURayTracedCollisionGroup ``

Освобождает группу столкновений для использования другими.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` CollisionGroup `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:ReleaseNiagaraGPURayTracedCollisionGroup ``

## `` NiagaraFunctionLibrary:SetActorNiagaraGPURayTracedCollisionGroup ``

Устанавливает группу коллизий с трассировкой лучей графического процессора Niagara для всех примитивных компонентов заданного актора.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` CollisionGroup `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetActorNiagaraGPURayTracedCollisionGroup ``

## `` NiagaraFunctionLibrary:SetComponentNiagaraGPURayTracedCollisionGroup ``

Устанавливает группу коллизий с трассировкой лучей графического процессора Niagara для заданного примитивного компонента.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Primitive `` | `` UPrimitiveComponent* `` | — | — |
| `` CollisionGroup `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetComponentNiagaraGPURayTracedCollisionGroup ``

## `` NiagaraFunctionLibrary:SetSceneCapture2DDataInterfaceManagedMode ``

Задаёт параметры управляемого режима для интерфейса двухмерных данных записи схемы. Имеет разрушительный характер, поскольку изменяет интерфейс данных.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` DIName `` | `` FName `` | out, reference, const | — |
| `` ManagedCaptureSource `` | `` TEnumAsByte<ESceneCaptureSource> `` | — | — |
| `` ManagedTextureSize `` | `` FIntPoint `` | — | — |
| `` ManagedTextureFormat `` | `` TEnumAsByte<ETextureRenderTargetFormat> `` | — | — |
| `` ManagedProjectionType `` | `` TEnumAsByte<ECameraProjectionMode::Type> `` | — | — |
| `` ManagedFOVAngle `` | `` float `` | — | — |
| `` ManagedOrthoWidth `` | `` float `` | — | — |
| `` bManagedCaptureEveryFrame `` | `` bool `` | — | — |
| `` bManagedCaptureOnMovement `` | `` bool `` | — | — |
| `` ShowOnlyActors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ManagedLODDistanceFactor `` | `` float `` | — | `` 1.000000 `` |

`` /Script/Niagara.NiagaraFunctionLibrary:SetSceneCapture2DDataInterfaceManagedMode ``

## `` NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceFilteredBones ``

Устанавливает отфильтрованные кости для использования с интерфейсом данных скелетной сетки. Оказывает разрушительное воздействие, поскольку модифицирует интерфейс данных.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` FilteredBones `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceFilteredBones ``

## `` NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceFilteredSockets ``

Устанавливает отфильтрованные держатели для использования с интерфейсом данных скелетной сетки. Оказывает разрушительное воздействие, поскольку модифицирует интерфейс данных.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` FilteredSockets `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceFilteredSockets ``

## `` NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceSamplingRegions ``

Устанавливает SamplingRegion для использования с интерфейсом данных скелетной сетки. Оказывает разрушительное воздействие, поскольку модифицирует интерфейс данных.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` SamplingRegions `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetSkeletalMeshDataInterfaceSamplingRegions ``

## `` NiagaraFunctionLibrary:SetTexture2DArrayObject ``

Переопределяет текстуру 2D-массива для пользовательского параметра интерфейса данных текстуры 2D-массива Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` Texture `` | `` UTexture2DArray* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetTexture2DArrayObject ``

## `` NiagaraFunctionLibrary:SetTextureObject ``

Переопределяет объект текстуры для пользовательского параметра интерфейса данных текстуры Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` Texture `` | `` UTexture* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetTextureObject ``

## `` NiagaraFunctionLibrary:SetVolumeTextureObject ``

Переопределяет текстуру области для пользовательского параметра интерфейса данных текстуры области Niagara.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NiagaraSystem `` | `` UNiagaraComponent* `` | — | — |
| `` OverrideName `` | `` FString `` | — | — |
| `` Texture `` | `` UVolumeTexture* `` | — | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SetVolumeTextureObject ``

## `` NiagaraFunctionLibrary:SpawnSystemAtLocation ``

Создаёт систему Niagara в указанном местоположении/вращении мира
@return                       Созданный UNiagaraComponent

Результат — `` UNiagaraComponent* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SystemTemplate `` | `` UNiagaraSystem* `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` Scale `` | `` FVector `` | — | `` 1.000000,1.000000,1.000000 `` |
| `` bAutoDestroy `` | `` bool `` | — | `` true `` |
| `` bAutoActivate `` | `` bool `` | — | `` true `` |
| `` PoolingMethod `` | `` ENCPoolMethod `` | — | `` None `` |
| `` bPreCullCheck `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraFunctionLibrary:SpawnSystemAtLocation ``

## `` NiagaraFunctionLibrary:SpawnSystemAtLocationWithParams ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraComponent* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpawnParams `` | `` FFXSystemSpawnParameters `` | out, reference, const | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SpawnSystemAtLocationWithParams ``

## `` NiagaraFunctionLibrary:SpawnSystemAttached ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraComponent* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SystemTemplate `` | `` UNiagaraSystem* `` | — | — |
| `` AttachToComponent `` | `` USceneComponent* `` | — | — |
| `` AttachPointName `` | `` FName `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` LocationType `` | `` TEnumAsByte<EAttachLocation::Type> `` | — | — |
| `` bAutoDestroy `` | `` bool `` | — | — |
| `` bAutoActivate `` | `` bool `` | — | `` true `` |
| `` PoolingMethod `` | `` ENCPoolMethod `` | — | `` None `` |
| `` bPreCullCheck `` | `` bool `` | — | `` true `` |

`` /Script/Niagara.NiagaraFunctionLibrary:SpawnSystemAttached ``

## `` NiagaraFunctionLibrary:SpawnSystemAttachedWithParams ``

В метаданных движка назначение этой функции не описано.

Результат — `` UNiagaraComponent* ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpawnParams `` | `` FFXSystemSpawnParameters `` | out, reference, const | — |

`` /Script/Niagara.NiagaraFunctionLibrary:SpawnSystemAttachedWithParams ``

## `` NiagaraParameterCollectionInstance:GetBoolParameter ``

Методы доступа из схемы. В настоящее время предоставляются только общие типы, но в идеале в будущем можно будет предоставить любые типы.

Результат — `` bool ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetBoolParameter ``

## `` NiagaraParameterCollectionInstance:GetColorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FLinearColor ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetColorParameter ``

## `` NiagaraParameterCollectionInstance:GetFloatParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetFloatParameter ``

## `` NiagaraParameterCollectionInstance:GetIntParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetIntParameter ``

## `` NiagaraParameterCollectionInstance:GetQuatParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetQuatParameter ``

## `` NiagaraParameterCollectionInstance:GetVector2DParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetVector2DParameter ``

## `` NiagaraParameterCollectionInstance:GetVector4Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetVector4Parameter ``

## `` NiagaraParameterCollectionInstance:GetVectorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:GetVectorParameter ``

## `` NiagaraParameterCollectionInstance:SetBoolParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetBoolParameter ``

## `` NiagaraParameterCollectionInstance:SetColorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FLinearColor `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetColorParameter ``

## `` NiagaraParameterCollectionInstance:SetFloatParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` float `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetFloatParameter ``

## `` NiagaraParameterCollectionInstance:SetIntParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetIntParameter ``

## `` NiagaraParameterCollectionInstance:SetQuatParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FQuat `` | out, reference, const | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetQuatParameter ``

## `` NiagaraParameterCollectionInstance:SetVector2DParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector2D `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetVector2DParameter ``

## `` NiagaraParameterCollectionInstance:SetVector4Parameter ``

TODO[mg]: добавить метод задания позиции для LWC

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector4 `` | out, reference, const | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetVector4Parameter ``

## `` NiagaraParameterCollectionInstance:SetVectorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FString `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/Niagara.NiagaraParameterCollectionInstance:SetVectorParameter ``

## `` NiagaraParticleCallbackHandler:ReceiveParticleData ``

Эта функция вызывается один раз за такт при наличии собранных данных о частицах. Она не будет вызываться, если для её вызова нет данных о частицах.

Результат — `` void ``.

Категория — Niagara.

Флаги — Native, Event, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Data `` | `` TArray<FBasicParticleData> `` | out, reference, const | — |
| `` NiagaraSystem `` | `` UNiagaraSystem* `` | — | — |
| `` SimulationPositionOffset `` | `` FVector `` | out, reference, const | — |

`` /Script/Niagara.NiagaraParticleCallbackHandler:ReceiveParticleData ``

## `` NiagaraPreviewAxis:ApplyToPreview ``

Применяет эту ось к предпросмотру в PreviewIndex на данной оси.

Результат — `` void ``.

Флаги — Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PreviewComponent `` | `` UNiagaraComponent* `` | — | — |
| `` PreviewIndex `` | `` int32 `` | — | — |
| `` bIsXAxis `` | `` bool `` | — | — |
| `` OutLabelText `` | `` FString `` | out | — |

`` /Script/Niagara.NiagaraPreviewAxis:ApplyToPreview ``

## `` NiagaraPreviewAxis:Num ``

Возвращает число предпросмотров этой оси.

Результат — `` int32 ``.

Флаги — Native, Event, Public, BlueprintEvent.

`` /Script/Niagara.NiagaraPreviewAxis:Num ``

## `` NiagaraPreviewBase:SetLabelText ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Niagara|Preview.

Флаги — Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InXAxisText `` | `` FText `` | out, reference, const | — |
| `` InYAxisText `` | `` FText `` | out, reference, const | — |

`` /Script/Niagara.NiagaraPreviewBase:SetLabelText ``

## `` NiagaraPreviewBase:SetSystem ``

Конец интерфейса AActor

Результат — `` void ``.

Категория — Niagara|Preview.

Флаги — Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSystem `` | `` UNiagaraSystem* `` | — | — |

`` /Script/Niagara.NiagaraPreviewBase:SetSystem ``

## `` NiagaraPreviewGrid:ActivatePreviews ``

Конец интерфейса AActor

Результат — `` void ``.

Категория — Preview.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bReset `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraPreviewGrid:ActivatePreviews ``

## `` NiagaraPreviewGrid:DeactivatePreviews ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Preview.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraPreviewGrid:DeactivatePreviews ``

## `` NiagaraPreviewGrid:GetPreviews ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Preview.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutPreviews `` | `` TArray<UNiagaraComponent*> `` | out | — |

`` /Script/Niagara.NiagaraPreviewGrid:GetPreviews ``

## `` NiagaraPreviewGrid:SetPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Preview.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bPaused `` | `` bool `` | — | — |

`` /Script/Niagara.NiagaraPreviewGrid:SetPaused ``

## `` NiagaraScript:RaiseOnGPUCompilationComplete ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/Niagara.NiagaraScript:RaiseOnGPUCompilationComplete ``

## `` NiagaraSimCache:GetAttributeCaptureMode ``

Каким способом были захвачены атрибуты для этого кэша симуляции.

Результат — `` ENiagaraSimCacheAttributeCaptureMode ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:GetAttributeCaptureMode ``

## `` NiagaraSimCache:GetEmitterName ``

Получить название генератора частиц для указанного индекса.

Результат — `` FName ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EmitterIndex `` | `` int32 `` | — | — |

`` /Script/Niagara.NiagaraSimCache:GetEmitterName ``

## `` NiagaraSimCache:GetEmitterNames ``

Возвращает список генераторов частиц, записанных в SimCache.

Результат — `` TArray<FName> ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:GetEmitterNames ``

## `` NiagaraSimCache:GetNumEmitters ``

Получить количество генераторов, сохранённых в кэше.

Результат — `` int32 ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:GetNumEmitters ``

## `` NiagaraSimCache:GetNumFrames ``

Получить количество кадров, сохранённых в кэше.

Результат — `` int32 ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:GetNumFrames ``

## `` NiagaraSimCache:GetStartSeconds ``

Получить время симуляции на момент записи.

Результат — `` float ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:GetStartSeconds ``

## `` NiagaraSimCache:IsCacheValid ``

Допустимым является кэш, содержащий как минимум 1 кадр с данными.

Результат — `` bool ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:IsCacheValid ``

## `` NiagaraSimCache:IsEmpty ``

Пустой кэш не содержит данные кадров и не может быть использован

Результат — `` bool ``.

Категория — NiagaraSimCache.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSimCache:IsEmpty ``

## `` NiagaraSimCache:ReadColorAttribute ``

Считывает из кэша кадра атрибуты цвета Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FLinearColor> `` | out | — |
| `` AttributeName `` | `` FName `` | — | `` Color `` |
| `` EmitterName `` | `` FName `` | — | `` None `` |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadColorAttribute ``

## `` NiagaraSimCache:ReadDataInterfaceAs ``

Считывает данные интерфейса из кэша в виде запрашиваемого типа.
Этот метод возвращает значение nullptr, если атрибут не существует или тип запросов не поддерживается типом хранения.

Результат — `` UObject* ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RequestedType `` | `` UClass* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadDataInterfaceAs ``

## `` NiagaraSimCache:ReadFloatAttribute ``

Считывает из кэша кадра атрибуты значения с плавающей запятой Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<float> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadFloatAttribute ``

## `` NiagaraSimCache:ReadIDAttribute ``

Считывает из кадра кэша атрибуты идентификатора Niagara по имени и добавляет их в массив OutValues.
EmitterName: если оставить пустым, будут возвращаться атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FNiagaraID> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadIDAttribute ``

## `` NiagaraSimCache:ReadIntAttribute ``

Считывает из кэша кадра атрибуты целого числа Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<int32> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadIntAttribute ``

## `` NiagaraSimCache:ReadPositionAttribute ``

Считывает из кэша кадра атрибуты положения Niagara по имени и дополняет ими массив OutValues.
Локальные генераторы пространства предоставляют данные в локальных местоположениях, если только для bLocalSpaceToWorld не задано значение true.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.
LocalSpaceToWorld: кэши всегда хранятся в пространстве генераторов, то есть в локальном пространстве или пространстве мира.  Для этого параметра можно установить значение false, если требуется локальная позиция, а не позиция в мире.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FVector> `` | out | — |
| `` AttributeName `` | `` FName `` | — | `` Position `` |
| `` EmitterName `` | `` FName `` | — | `` None `` |
| `` bLocalSpaceToWorld `` | `` bool `` | — | `` true `` |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadPositionAttribute ``

## `` NiagaraSimCache:ReadPositionAttributeWithRebase ``

Считывает из кэша кадра атрибуты положения Niagara по имени и дополняет ими массив OutValues.
Все атрибуты, прочитанные с использованием этого метода, будут заново перебазированы из записанного пространства в предоставленное пространство преобразования.
Это произойдёт даже в случае, если кэш не был записан с включённым перебазированием.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FVector> `` | out | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` AttributeName `` | `` FName `` | — | `` Position `` |
| `` EmitterName `` | `` FName `` | — | `` None `` |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadPositionAttributeWithRebase ``

## `` NiagaraSimCache:ReadQuatAttribute ``

Считывает из кэша кадра атрибуты кватерниона Niagara по имени и дополняет ими массив OutValues.
Локальные генераторы пространства предоставляют данные при локальном вращении, если только для bLocalSpaceToWorld не задано значение true.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.
LocalSpaceToWorld: кэши всегда хранятся в пространстве генераторов, то есть в локальном пространстве или пространстве мира.  Вы можете установить для этого параметра значение false, если вам нужен локальный кватернион, а не кватернион в мире.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FQuat> `` | out | — |
| `` AttributeName `` | `` FName `` | — | `` MeshOrientation `` |
| `` EmitterName `` | `` FName `` | — | `` None `` |
| `` bLocalSpaceToWorld `` | `` bool `` | — | `` true `` |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadQuatAttribute ``

## `` NiagaraSimCache:ReadQuatAttributeWithRebase ``

Считывает из кэша кадра атрибуты кватерниона Niagara по имени и дополняет ими массив OutValues.
Только атрибуты из списка перебазирования будут преобразованы в указанное пространство кватерниона.  Для этого кэш
необходимо записывать с включенным перебазированием.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FQuat> `` | out | — |
| `` Quat `` | `` FQuat `` | — | — |
| `` AttributeName `` | `` FName `` | — | `` MeshOrientation `` |
| `` EmitterName `` | `` FName `` | — | `` None `` |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadQuatAttributeWithRebase ``

## `` NiagaraSimCache:ReadVector2Attribute ``

Считывает из кэша кадра атрибуты Vec2 Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FVector2D> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadVector2Attribute ``

## `` NiagaraSimCache:ReadVector4Attribute ``

Считывает из кэша кадра атрибуты Vec4 Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FVector4> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadVector4Attribute ``

## `` NiagaraSimCache:ReadVectorAttribute ``

Считывает из кэша кадра атрибуты Vec3 Niagara по имени и дополняет ими массив OutValues.
EmitterName: если оставить пустым, будут возвращены атрибуты симуляции системы.

Результат — `` void ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValues `` | `` TArray<FVector> `` | out | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` EmitterName `` | `` FName `` | — | — |
| `` FrameIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Niagara.NiagaraSimCache:ReadVectorAttribute ``

## `` NiagaraSimCacheFunctionLibrary:CaptureNiagaraSimCacheImmediate ``

Захватывает данные текущего кадра симуляции в SimCache.
Это происходит мгновенно, поэтому, возможно, придётся быть внимательно следить за порядком тактов компонента, из которого производится захват.
Возвращаемое значение может быть недопустимым, если компонент не может быть захвачен по какой-либо причине (т.е. не является активным).
Если параметру AdvanceSimulation присвоено значение true, симуляция вручную продвигается на один кадр, используя предоставленное время AdvanceDeltaTime перед захватом.

Результат — `` bool ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimCache `` | `` UNiagaraSimCache* `` | — | — |
| `` CreateParameters `` | `` FNiagaraSimCacheCreateParameters `` | — | — |
| `` NiagaraComponent `` | `` UNiagaraComponent* `` | — | — |
| `` OutSimCache `` | `` UNiagaraSimCache* `` | out | — |
| `` bAdvanceSimulation `` | `` bool `` | — | `` false `` |
| `` AdvanceDeltaTime `` | `` float `` | — | `` 0.016660 `` |

`` /Script/Niagara.NiagaraSimCacheFunctionLibrary:CaptureNiagaraSimCacheImmediate ``

## `` NiagaraSimCacheFunctionLibrary:CreateNiagaraSimCache ``

Захватывает объект кэша симуляции, который может быть захвачен с использованием различных вызовов API.

Результат — `` UNiagaraSimCache* ``.

Категория — NiagaraSimCache.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/Niagara.NiagaraSimCacheFunctionLibrary:CreateNiagaraSimCache ``

## `` NiagaraStatelessModule_DecalAttributes:IsOrientationEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/Niagara.NiagaraStatelessModule_DecalAttributes:IsOrientationEnabled ``

## `` NiagaraStatelessModule_MeshIndex:NeedsMeshIndexWeights ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/Niagara.NiagaraStatelessModule_MeshIndex:NeedsMeshIndexWeights ``

## `` NiagaraStatelessModule_ScaleMeshSize:UseScaleCurveRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/Niagara.NiagaraStatelessModule_ScaleMeshSize:UseScaleCurveRange ``

## `` NiagaraStatelessModule_ScaleRibbonWidth:UseScaleCurveRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/Niagara.NiagaraStatelessModule_ScaleRibbonWidth:UseScaleCurveRange ``

## `` NiagaraStatelessModule_ScaleSpriteSize:UseScaleCurveRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/Niagara.NiagaraStatelessModule_ScaleSpriteSize:UseScaleCurveRange ``

## `` NiagaraSystemCollection:GetSystems ``

Возвращает системы в виде массива, при необходимости загружая их.

Результат — `` TArray<UNiagaraSystem*> ``.

Категория — System Collection.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSystemCollection:GetSystems ``

## `` NiagaraSystemCollection:LoadAsync ``

Активирует асинхронную загрузку всех систем в этом наборе.

Результат — `` void ``.

Категория — System Collection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

`` /Script/Niagara.NiagaraSystemCollection:LoadAsync ``

## `` NiagaraSystemCollection:LoadSynchronous ``

Активирует синхронную (блокирующую) загрузку всех систем в этом наборе.

Результат — `` void ``.

Категория — System Collection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

`` /Script/Niagara.NiagaraSystemCollection:LoadSynchronous ``

## `` NiagaraSystemCollection:Num ``

Количество систем в этом наборе.

Результат — `` int32 ``.

Категория — System Collection.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Niagara.NiagaraSystemCollection:Num ``

## `` NiagaraSystemCollection:Release ``

Освободить все загруженные в данный момент системы Niagara. Отменить любые ожидаемые загрузки.

Результат — `` void ``.

Категория — System Collection.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Niagara.NiagaraSystemCollection:Release ``

## `` OnNewNiagaraDataChannelPublish__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDataContext `` | `` FNiagaraDataChannelUpdateContext `` | out, reference, const | — |

`` /Script/Niagara.OnNewNiagaraDataChannelPublish__DelegateSignature ``

## `` OnNiagaraSystemFinished__DelegateSignature ``

Called when the particle system is done

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PSystem `` | `` UNiagaraComponent* `` | — | — |

`` /Script/Niagara.OnNiagaraSystemFinished__DelegateSignature ``

